import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";
import { createAjv, schemaFiles, validators } from "./publications.mjs";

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
    const { at, schema } = validators(version, file);

    // The v1 roots accept any params through their extension variants, so also
    // check each request and notification against its own method's params.
    const byMethod = new Map();
    for (const [name, def] of Object.entries(schema.$defs)) {
      const method = def["x-method"];
      if (!method || name.endsWith("Response")) continue;
      // A method can have both a request and a notification payload.
      byMethod.set(method, [
        ...(byMethod.get(method) ?? []),
        at(`/$defs/${name}`),
      ]);
    }
    const root = at();
    const checkExample = (example, location) => {
      if (!root(example))
        assert.fail(
          `Invalid JSON-RPC example in ${location}: ${JSON.stringify(root.errors)}`,
        );
      if (!Object.hasOwn(example, "method")) return;
      const payloads = byMethod.get(example.method);
      if (!payloads) {
        assert.ok(
          example.method.startsWith("_"),
          `Unknown method in ${location}: ${example.method}`,
        );
        return;
      }
      const params = example.params ?? {};
      if (!payloads.some((validate) => validate(params)))
        assert.fail(
          `Invalid ${example.method} params in ${location}: ${JSON.stringify(payloads.at(-1).errors)}`,
        );
    };

    // The v2 roots already reject these examples.
    if (version === "v1")
      test(`${label}: check params against the named method`, () => {
        const prompt = {
          jsonrpc: "2.0",
          id: 1,
          method: "session/prompt",
          params: { sessionId: "s", prompt: [{ type: "text", text: "Hello" }] },
        };
        checkExample(prompt, "valid prompt");
        assert.throws(
          () => checkExample({ ...prompt, params: { prompt: "Hello" } }, "bad"),
          /Invalid session\/prompt params/,
        );
        assert.throws(
          () => checkExample({ ...prompt, method: "session/promt" }, "typo"),
          /Unknown method/,
        );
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

    test(`${label}: validate session_rewound against the published SessionUpdate`, () => {
      const validateUpdate = at("/$defs/SessionUpdate");
      const sessionUpdate = "session_rewound";
      // v1 rejects unknown updates. Baseline v2 accepts session_rewound as
      // an unknown update. The v2 draft recognizes it and requires cursorId.
      const acceptsAsUnknown = version === "v2" && file === "schema.json";
      assert.equal(
        validateUpdate({ sessionUpdate, cursorId: "cur_1" }),
        version === "v2",
      );
      assert.equal(validateUpdate({ sessionUpdate }), acceptsAsUnknown);
      assert.equal(
        validateUpdate({ sessionUpdate, cursorId: null }),
        acceptsAsUnknown,
      );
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
