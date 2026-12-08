import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cp, mkdtemp, rm } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

import { runSpellcheck } from "./spellcheck.mjs";

const scriptPath = fileURLToPath(new URL("./spellcheck.mjs", import.meta.url));

function captureRunner(args, result) {
  let stderr = "";
  let command;
  let receivedArgs;
  let options;
  const code = runSpellcheck(
    args,
    (file, childArgs, childOptions) => {
      command = file;
      receivedArgs = childArgs;
      options = childOptions;
      return result;
    },
    { write: (text) => (stderr += text) },
  );
  return { code, stderr, command, args: receivedArgs, options };
}

test("reports installation instructions when typos is missing", () => {
  const result = captureRunner([], {
    error: Object.assign(new Error("not found"), { code: "ENOENT" }),
  });
  assert.equal(result.code, 1);
  assert.match(result.stderr, /cargo install typos-cli/);
  assert.match(result.stderr, /https:\/\/github.com\/crate-ci\/typos/);
});

test("reports other spawn errors without installation instructions", () => {
  const result = captureRunner([], {
    error: Object.assign(new Error("permission denied"), { code: "EACCES" }),
  });
  assert.equal(result.code, 1);
  assert.match(result.stderr, /permission denied/);
  assert.doesNotMatch(result.stderr, /install it/);
});

test("reports signal termination as failure", () => {
  const result = captureRunner([], { status: null, signal: "SIGTERM" });
  assert.equal(result.code, 1);
  assert.match(result.stderr, /terminated by signal SIGTERM/);
});

test("forwards fix and spaced arguments without a shell", () => {
  const result = captureRunner(["--write-changes", "folder name/file.txt"], {
    status: 0,
  });
  assert.equal(result.code, 0);
  assert.equal(result.command, "typos");
  assert.deepEqual(result.args, [
    "--config",
    "./typos.toml",
    "--write-changes",
    "folder name/file.txt",
  ]);
  assert.equal(result.options.shell, false);
  assert.equal(result.options.stdio, "inherit");
});

test("forwards the child's nonzero exit status", () => {
  assert.equal(captureRunner([], { status: 7 }).code, 7);
});

test("spawns a real native executable from PATH", async (t) => {
  const tempDir = await mkdtemp(path.join(os.tmpdir(), "spellcheck-test-"));
  t.after(() => rm(tempDir, { recursive: true, force: true }));

  const executable = process.platform === "win32" ? "typos.exe" : "typos";
  const executablePath = path.join(tempDir, executable);
  if (process.platform === "win32") {
    await cp(process.execPath, executablePath);
  } else {
    const { writeFile, chmod } = await import("node:fs/promises");
    await writeFile(executablePath, "#!/bin/sh\nexit 23\n");
    await chmod(executablePath, 0o755);
  }

  const env = {
    ...process.env,
    PATH: `${tempDir}${path.delimiter}${process.env.PATH ?? ""}`,
  };
  const result = spawnSync(process.execPath, [scriptPath], {
    env,
    encoding: "utf8",
  });
  assert.equal(result.error, undefined, result.error?.message);
  if (process.platform === "win32") {
    // node.exe is a native executable and rejects typos' --config option.
    const direct = spawnSync(executablePath, ["--config", "./typos.toml"], {
      encoding: "utf8",
    });
    assert.equal(direct.error, undefined, direct.error?.message);
    assert.equal(typeof direct.status, "number");
    assert.notEqual(direct.status, 0);
    assert.equal(result.status, direct.status);
    assert.doesNotMatch(result.stderr, /typos is not installed/);
  } else {
    assert.equal(result.status, 23, result.stderr);
  }
});
