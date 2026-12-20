import Module, { register } from "node:module";
import { pathToFileURL } from "node:url";
import { fileURLToPath } from "node:url";

const stub = fileURLToPath(new URL("./vscode-stub.cjs", import.meta.url));
const load = Module._load;
Module._load = function (request, ...rest) {
  return load.call(this, request === "vscode" ? stub : request, ...rest);
};
register("./vscode-hooks.mjs", pathToFileURL(import.meta.filename));
