import { test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { activate, deactivate } from "../src/extension.ts";

const { shown, settings } = createRequire(import.meta.url)("./vscode-stub.cjs");
const context = { subscriptions: [] as unknown[] };

test("a program that isn't there is said to be missing, with the install hint", async () => {
  settings.path = "no-such-ergo-for-the-test";
  await activate(context as never);
  const ours = shown.errors.filter((text: string) => text.startsWith("Can't start"));
  assert.equal(ours.length, 1);
  assert.match(ours[0], /no program named `no-such-ergo-for-the-test` was found/);
  assert.match(ours[0], /Install ergo/);
  assert.equal(shown.texts.at(-1), "$(error) Ergo");
});

const fakeServer = (record: string) => `#!/usr/bin/env node
require("node:fs").writeFileSync(${JSON.stringify(record)}, process.argv.slice(2).join(" "));
const reply = (id, result) => {
  const out = JSON.stringify({ jsonrpc: "2.0", id, result });
  process.stdout.write("Content-Length: " + Buffer.byteLength(out) + "\\r\\n\\r\\n" + out);
};
const ergo = { spec: "v0.10", version: "0.8.0" };
let buffer = "";
process.stdin.on("data", (chunk) => {
  buffer += chunk;
  for (;;) {
    const head = buffer.match(/^Content-Length: (\\d+)\\r\\n\\r\\n/);
    if (!head || buffer.length < head[0].length + Number(head[1])) return;
    const message = JSON.parse(buffer.slice(head[0].length, head[0].length + Number(head[1])));
    buffer = buffer.slice(head[0].length + Number(head[1]));
    if (message.method === "exit") process.exit(0);
    if (message.id === undefined) continue;
    reply(message.id, message.method === "initialize" ? { capabilities: { experimental: { ergo } } } : null);
  }
});
`;

test("the client starts the configured program with the argument lsp, shows the spec version it follows, and a change of ergo.path restarts it", async () => {
  const dir = mkdtempSync(join(tmpdir(), "ergo-vscode-"));
  const fake = join(dir, "my-ergo");
  const record = join(dir, "argv.txt");
  writeFileSync(fake, fakeServer(record));
  chmodSync(fake, 0o755);
  settings.path = fake;
  settings.handlers.length = 0;
  try {
    await activate(context as never);
    assert.equal(readFileSync(record, "utf8"), "lsp");
    assert.equal(shown.texts.at(-1), "Ergo spec v0.10");
    assert.equal(shown.tooltips.at(-1), "ergo 0.8.0 follows spec v0.10");
    const before = shown.texts.length;
    await settings.handlers[0]({ affectsConfiguration: () => false });
    assert.equal(shown.texts.length, before);
    await settings.handlers[0]({ affectsConfiguration: (key: string) => key === "ergo.path" });
    assert.equal(shown.texts.at(-1), "Ergo spec v0.10");
    assert.equal(shown.texts.length, before + 1);
  } finally {
    await deactivate();
    rmSync(dir, { recursive: true, force: true });
  }
});
