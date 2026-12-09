import assert from "node:assert/strict";
import test from "node:test";
import { schemaFiles, validators } from "./publications.mjs";

for (const file of schemaFiles) {
  const { at } = validators("v1", file);

  test(`v1/${file}: a malformed terminal method is not an agent method`, () => {
    const validate = at("/$defs/AuthMethod");
    const agent = { id: "x", name: "n" };
    const terminal = { ...agent, type: "terminal" };

    assert.equal(validate(agent), true);
    assert.equal(validate({ ...agent, type: "agent" }), true);
    assert.equal(validate(terminal), true);
    assert.equal(validate({ ...terminal, args: "invalid" }), false);
  });

  test(`v1/${file}: stdio accepts only an omitted or explicit stdio type`, () => {
    const validate = at("/$defs/McpServer");
    const stdio = { name: "s", command: "/bin/x", args: [], env: [] };

    assert.equal(validate(stdio), true);
    assert.equal(validate({ ...stdio, type: "stdio" }), true);
    for (const type of ["http", "sse", "acp", "unknown", null]) {
      assert.equal(validate({ ...stdio, type }), false, JSON.stringify(type));
    }
  });
}
