import { test } from "node:test";
import assert from "node:assert/strict";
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

