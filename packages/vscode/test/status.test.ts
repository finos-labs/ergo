import { test } from "node:test";
import assert from "node:assert/strict";
import { specStatus, startFailureText } from "../src/status.ts";

const result = (ergo: unknown) => ({
  capabilities: { experimental: { ergo } },
  serverInfo: { name: "ergo", version: "0.8.0" },
});

test("the status says the spec version the server follows", () => {
  assert.deepEqual(specStatus(result({ spec: "v0.10", version: "0.8.0" })), {
    text: "Ergo spec v0.10",
    tooltip: "ergo 0.8.0 follows spec v0.10",
  });
});

test("the status still names the spec when the server gives no version", () => {
  assert.deepEqual(specStatus(result({ spec: "v0.10" })), {
    text: "Ergo spec v0.10",
    tooltip: "This ergo follows spec v0.10",
  });
});

test("a server that gives no spec version is said to give none", () => {
  const expected = {
    text: "Ergo spec unknown",
    tooltip: "This ergo didn't say which spec version it follows",
  };
  assert.deepEqual(specStatus(result({})), expected);
  assert.deepEqual(specStatus(result(undefined)), expected);
  assert.deepEqual(specStatus({ capabilities: {} }), expected);
  assert.deepEqual(specStatus({}), expected);
  assert.deepEqual(specStatus(undefined), expected);
  assert.deepEqual(specStatus(result({ spec: 10 })), expected);
});

const installText =
  "Can't start `ergo lsp`: no program named `ergo` was found. Install ergo (https://github.com/finos-labs/ergo/blob/main/CLI.md#install) or set `ergo.path` to the ergo you want.";

test("a program that isn't there, as the language client says it, says to install ergo or set ergo.path", () => {
  const said = "Launching server using command ergo failed. Error: spawn ergo ENOENT";
  assert.equal(startFailureText(said, "ergo"), installText);
});

test("an error that names ENOENT says the same", () => {
  assert.equal(startFailureText(new Error("spawn ergo ENOENT"), "ergo"), installText);
});

test("a path that isn't there is named as written", () => {
  assert.match(startFailureText("Error: spawn /x/ergo ENOENT", "/x/ergo"), /no program named `\/x\/ergo` was found/);
});

test("any other failure says what the system said and where to look", () => {
  assert.equal(
    startFailureText(new Error("spawn /x/ergo EACCES"), "/x/ergo"),
    "Can't start `/x/ergo lsp`: spawn /x/ergo EACCES. Check that `ergo.path` names a program you can run.",
  );
});

test("a failure that isn't an error is still said", () => {
  assert.equal(
    startFailureText("boom", "ergo"),
    "Can't start `ergo lsp`: boom. Check that `ergo.path` names a program you can run.",
  );
});
