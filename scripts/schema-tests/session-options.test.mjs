import assert from "node:assert/strict";
import test from "node:test";
import { validators } from "./publications.mjs";

for (const version of ["v1", "v2"]) {
  const { at } = validators(version, "schema.unstable.json");
  const workspace = { cwd: "/workspace" };
  const newSession = { ...workspace, mcpServers: [] };
  const existingSession = { ...newSession, sessionId: "s" };
  const requests = [
    ["SessionOptionsRequest", "additionalDirectories", workspace],
    ["NewSessionRequest", "configOptions", newSession],
    ["ResumeSessionRequest", "configOptions", existingSession],
    ["ForkSessionRequest", "configOptions", existingSession],
  ];
  if (version === "v1") {
    requests.push(["LoadSessionRequest", "configOptions", existingSession]);
  }

  for (const [request, field, params] of requests) {
    test(`${version}: ${request}.${field} is an optional array`, () => {
      const validate = at(`/$defs/${request}`);
      assert.equal(validate(params), true);
      assert.equal(validate({ ...params, [field]: [] }), true);
      assert.equal(validate({ ...params, [field]: null }), false);
    });
  }
}
