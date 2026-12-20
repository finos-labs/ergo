import { createRequire } from "node:module";

const stub = createRequire(import.meta.url)("./vscode-stub.cjs");

export const workspace = stub.workspace;
export const window = stub.window;
export const StatusBarAlignment = stub.StatusBarAlignment;
