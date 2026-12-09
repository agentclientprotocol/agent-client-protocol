import assert from "node:assert/strict";
import test from "node:test";
import { validators } from "./publications.mjs";

const method = "example/operation";
const valid = [
  { method },
  { method, params: null },
  { method, params: { nested: [1, true] } },
  { method, params: [1, { nested: null }] },
];
const invalid = [42, "bad", false].map((params) => ({ method, params }));

function checkParams(validate, wrap = (payload) => payload) {
  for (const [payloads, expected] of [
    [valid, true],
    [invalid, false],
  ]) {
    for (const payload of payloads) {
      const input = wrap(payload);
      assert.equal(validate(input), expected, JSON.stringify(input));
    }
  }
}

for (const version of ["v1", "v2"]) {
  const { at } = validators(version, "schema.unstable.json");
  for (const name of ["ProxySuccessorRequest", "ProxySuccessorNotification"]) {
    test(`${version}: ${name} requires structured or null params when present`, () => {
      checkParams(at(`/$defs/${name}`));
    });
  }
}

test("v2: proxy/successor frames validate the wrapped request and notification params", () => {
  const { at } = validators("v2", "schema.unstable.json");
  for (const validate of [at(), at("proxyExchange")]) {
    for (const fields of [{ id: 1 }, {}]) {
      checkParams(validate, (params) => ({
        jsonrpc: "2.0",
        method: "proxy/successor",
        ...fields,
        params,
      }));
    }
  }
});
