import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";
import {
  createAjv,
  guideExampleChecker,
  schemaFiles,
  validators,
} from "./publications.mjs";

test("new keywords and formats need an explicit registration", () => {
  for (const version of ["v1", "v2"]) {
    const ajv = createAjv(version);
    assert.throws(
      () => ajv.compile({ type: "object", "x-unregistered": true }),
      /unknown keyword: "x-unregistered"/,
    );
    assert.throws(
      () => ajv.compile({ type: "integer", format: "uint128" }),
      /unknown format "uint128"/,
    );
  }
});

for (const version of ["v1", "v2"]) {
  for (const file of schemaFiles) {
    const label = `${version}/${file}`;
    const publication = validators(version, file);
    const { at, schema } = publication;
    const checkExample = guideExampleChecker(publication);

    test(`${label}: guide examples use the named method's payload`, () => {
      const prompt = {
        jsonrpc: "2.0",
        id: 1,
        method: "session/prompt",
        params: { sessionId: "s", prompt: [{ type: "text", text: "Hello" }] },
      };
      checkExample(prompt, "valid prompt");
      checkExample(
        { ...prompt, params: { ...prompt.params, futureField: true } },
        "future field",
      );
      for (const params of [
        { prompt: prompt.params.prompt },
        { sessionId: "s", prompt: "wrong" },
        null,
      ]) {
        assert.throws(() => checkExample({ ...prompt, params }, "bad prompt"));
      }
      const { params, ...withoutParams } = prompt;
      assert.throws(() => checkExample(withoutParams, "missing params"));
      const { id, ...promptNotification } = prompt;
      assert.throws(() =>
        checkExample(promptNotification, "request without id"),
      );
      checkExample(
        {
          jsonrpc: "2.0",
          id: 2,
          method: version === "v1" ? "logout" : "auth/logout",
        },
        "optional params",
      );
      checkExample(
        {
          jsonrpc: "2.0",
          method: "session/cancel",
          params: { sessionId: "s" },
        },
        "valid notification",
      );
      assert.throws(() =>
        checkExample(
          { jsonrpc: "2.0", method: "session/cancel", params: {} },
          "bad notification",
        ),
      );
      checkExample({ jsonrpc: "2.0", id: 1, result: {} }, "response");
      checkExample({ jsonrpc: "2.0", method: "_example/ping" }, "extension");
      for (const misspelled of [
        { ...prompt, method: "session/promt" },
        { jsonrpc: "2.0", method: "session/updat", params: {} },
      ]) {
        assert.throws(
          () => checkExample(misspelled, "misspelled method"),
          /method/,
        );
      }
      checkExample(
        {
          jsonrpc: "2.0",
          method: "$/cancel_request",
          params: { requestId: 1 },
        },
        "protocol notification",
      );
      assert.throws(() =>
        checkExample(
          { jsonrpc: "2.0", method: "$/cancel_request", params: {} },
          "bad protocol notification",
        ),
      );
      if (file === "schema.unstable.json") {
        for (const fields of [{}, { id: 3 }]) {
          checkExample(
            {
              jsonrpc: "2.0",
              method: "proxy/successor",
              params: { method: "initialize" },
              ...fields,
            },
            "shared request and notification method",
          );
        }
      }
    });

    test(`${label}: compile the root and each public definition`, (t) => {
      at();
      const names = Object.keys(schema.$defs);
      assert.ok(names.length > 0);
      // Ajv need not visit a definition that nothing in the root references.
      for (const name of names) at(`/$defs/${name}`);
      t.diagnostic(`${names.length} public definitions`);
    });

    test(`${label}: assert published formats and numeric bounds`, () => {
      const uri = at("/$defs/ElicitationUrlMode/properties/url");
      assert.equal(uri("urn:example:settings"), true);
      assert.equal(uri("relative/path"), false);

      if (version === "v2") {
        // The v1 timestamp does not declare a format.
        const timestamp = at("/$defs/SessionInfo/properties/updatedAt");
        assert.equal(timestamp("2024-02-29T12:00:00+05:30"), true);
        assert.equal(timestamp("2024-02-30T12:00:00Z"), false);
        assert.equal(timestamp("2024-02-29T12:00:00"), false);
      }

      const protocolVersion = at("/$defs/ProtocolVersion");
      for (const value of [0, 65535])
        assert.equal(protocolVersion(value), true);
      for (const value of [-1, 65536])
        assert.equal(protocolVersion(value), false);
    });

    test(`${label}: validate complete JSON-RPC examples in its guides`, (t) => {
      const guide = `docs/protocol/${version}/${file === "schema.unstable.json" ? "draft/" : ""}`;
      const dir = new URL(`../../${guide}`, import.meta.url);
      let checked = 0;
      for (const name of readdirSync(dir)) {
        // The migration guide intentionally shows both versions side by side.
        if (!name.endsWith(".mdx") || name === "migration.mdx") continue;
        const text = readFileSync(new URL(name, dir), "utf8");
        const fences =
          /^[ \t]*```json(?:[ \t][^\r\n]*)?\r?\n([\s\S]*?)^[ \t]*```[ \t]*\r?$/gm;
        for (const match of text.matchAll(fences)) {
          const line = text.slice(0, match.index).split("\n").length;
          const location = `${guide}${name}:${line}`;
          let example;
          try {
            example = JSON.parse(match[1]);
          } catch (cause) {
            throw new Error(`Invalid JSON in ${location}`, { cause });
          }
          if (!example || !Object.hasOwn(example, "jsonrpc")) continue; // Payload fragment.
          checkExample(example, location);
          checked++;
        }
      }
      assert.ok(checked > 0, `No JSON-RPC examples found under ${guide}`);
      t.diagnostic(`${checked} complete JSON-RPC examples`);
    });
  }
}
