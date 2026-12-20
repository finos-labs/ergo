import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { documentSelector, filePatterns, serverCommand } from "../src/server.ts";

test("without a setting the server is ergo lsp on the PATH", () => {
  assert.deepEqual(serverCommand(undefined), { command: "ergo", args: ["lsp"] });
});

test("an empty setting is the same as no setting", () => {
  assert.deepEqual(serverCommand("   "), { command: "ergo", args: ["lsp"] });
});

test("the setting names the ergo that is started, as written", () => {
  assert.deepEqual(serverCommand(" /path/to/project/bin/ergo "), {
    command: "/path/to/project/bin/ergo",
    args: ["lsp"],
  });
});

test("the files are the three the server reads, at any depth", () => {
  assert.deepEqual(filePatterns, ["**/*.ergo.yaml", "**/*.ergo.yml", "**/*.ergo.json"]);
});

test("the document selector asks for those files and nothing else", () => {
  assert.deepEqual(documentSelector, [
    { scheme: "file", pattern: "**/*.ergo.yaml" },
    { scheme: "file", pattern: "**/*.ergo.yml" },
    { scheme: "file", pattern: "**/*.ergo.json" },
  ]);
});

test("the command starts the configured program with the argument lsp", () => {
  const dir = mkdtempSync(join(tmpdir(), "ergo-vscode-"));
  const fake = join(dir, "my-ergo");
  const record = join(dir, "argv.txt");
  writeFileSync(fake, `#!/bin/sh\nprintf '%s' "$*" > '${record}'\n`);
  chmodSync(fake, 0o755);
  const { command, args } = serverCommand(fake);
  const run = spawnSync(command, args);
  assert.equal(run.status, 0);
  assert.equal(readFileSync(record, "utf8"), "lsp");
});
