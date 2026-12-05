import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";

export const schemaFiles = ["schema.json", "schema.unstable.json"];

export function createAjv(version) {
  const ajv = new Ajv2020({ strict: true, validateFormats: true });
  // Annotations for documentation, SDK generators and lenient readers. List them
  // by name so that a typo or a new extension requires a deliberate change here.
  ajv.addVocabulary([
    "x-docs-ignore",
    "x-method",
    "x-side",
    "x-state",
    "x-scope",
    "x-deserialize-default-on-error",
    "x-deserialize-default-on-null",
    "x-deserialize-skip-invalid-items",
  ]);
  if (version === "v1") {
    ajv.addKeyword("discriminator"); // Codegen hint, not an assertion.
  } else {
    ajv.addKeyword("x-methods"); // Lookup for validators that know the originating method.
    // Ajv 8 resolves 2020-12 anchors, but strict schema compilation needs the name registered.
    ajv.addKeyword("$anchor");
  }

  addFormats(ajv, ["uri", "date-time"]);
  // Rust numeric type hints. Wire limits belong in minimum/maximum, not here.
  for (const name of ["int32", "int64", "uint16", "uint32", "uint64", "double"])
    ajv.addFormat(name, true);
  return ajv;
}

export function validators(version, file) {
  const url = new URL(`../../schema/${version}/${file}`, import.meta.url);
  const ajv = createAjv(version);
  const schema = JSON.parse(readFileSync(url, "utf8"));
  ajv.addSchema(schema, url.href);
  return {
    schema,
    at(fragment = "") {
      const ref = `${url.href}#${fragment}`;
      const validate = ajv.getSchema(ref);
      assert.ok(validate, `No schema at ${ref}`);
      return validate;
    },
  };
}

// A v1 root accepts the union of payloads without dispatching on method. Guide
// requests and notifications also need their own method's parameter schema.
// Responses have no method and still need the originating request to do that.
export function guideExampleChecker({ schema, at }) {
  const root = at();
  const routes = { request: new Map(), notification: new Map() };
  const collect = (node, kind) => {
    if (node.$ref) {
      const def = schema.$defs[node.$ref.split("/").at(-1)];
      const method = def["x-method"];
      if (!method) return; // Extension payloads have no fixed method.
      assert.ok(!routes[kind].has(method), `Duplicate ${kind}: ${method}`);
      routes[kind].set(method, at(node.$ref.slice(1)));
      return;
    }
    for (const key of ["allOf", "anyOf", "oneOf"]) {
      for (const child of node[key] ?? []) collect(child, kind);
    }
  };
  for (const side of ["Agent", "Client", "Proxy"]) {
    for (const [suffix, kind] of [
      ["Request", "request"],
      ["Notification", "notification"],
    ]) {
      const envelope = schema.$defs[side + suffix];
      if (envelope) collect(envelope.properties.params, kind);
    }
  }
  const protocol = schema.anyOf.find((node) => node.title === "ProtocolLevel");
  collect(protocol.properties.params, "notification");

  return (example, location) => {
    assert.ok(
      root(example),
      `Invalid JSON-RPC example in ${location}: ${JSON.stringify(root.errors)}`,
    );
    if (!Object.hasOwn(example, "method")) return;
    const kind = Object.hasOwn(example, "id") ? "request" : "notification";
    const payload = routes[kind].get(example.method);
    if (!payload) {
      assert.ok(
        !routes.request.has(example.method) &&
          !routes.notification.has(example.method),
        `Invalid ${kind} method in ${location}: ${example.method}`,
      );
      // Only extension methods have no payload schema. Anything else is a
      // misspelled or removed method that the v1 root accepts as an extension.
      assert.ok(
        example.method.startsWith("_"),
        `Unknown ${kind} method in ${location}: ${example.method}`,
      );
      return;
    }
    const params = Object.hasOwn(example, "params") ? example.params : {};
    assert.ok(
      payload(params),
      `Invalid ${example.method} params in ${location}: ${JSON.stringify(payload.errors)}`,
    );
  };
}
