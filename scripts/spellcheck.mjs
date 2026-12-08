import { spawnSync } from "node:child_process";
import path from "node:path";
import { pathToFileURL } from "node:url";

const INSTALL_INSTRUCTIONS = `Error: typos is not installed.
Please install it using one of the following methods:

  Using Cargo:
    cargo install typos-cli

For more installation options, see: https://github.com/crate-ci/typos`;

export function runSpellcheck(
  args,
  spawn = spawnSync,
  stderr = process.stderr,
) {
  let result;
  try {
    result = spawn("typos", ["--config", "./typos.toml", ...args], {
      stdio: "inherit",
      shell: false,
    });
  } catch (error) {
    stderr.write(`Error: failed to start typos: ${error.message}\n`);
    return 1;
  }

  if (result.error) {
    if (result.error.code === "ENOENT") {
      stderr.write(`${INSTALL_INSTRUCTIONS}\n`);
    } else {
      stderr.write(`Error: failed to start typos: ${result.error.message}\n`);
    }
    return 1;
  }

  if (result.status === null) {
    stderr.write(
      `Error: typos terminated by signal ${result.signal ?? "unknown"}.\n`,
    );
    return 1;
  }

  return result.status;
}

if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href
) {
  process.exitCode = runSpellcheck(process.argv.slice(2));
}
