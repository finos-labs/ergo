# Ergo for VS Code (experimental)

Starts `ergo lsp` for files named `*.ergo.yaml`, `*.ergo.yml` and `*.ergo.json`. It isn't published: the release of the Ergo CLI has the `.vsix`. [`CLI.md`](https://github.com/finos-labs/ergo/blob/main/CLI.md#use-ergo-in-your-editor-experimental) says how to install it.

`pnpm bundle` writes `dist/ergo-<version>.vsix`. The version is the one in `package.json`, or the one in `ERGO_VSCODE_VERSION`, which the release workflow sets to the version of the tag.
