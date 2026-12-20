export const resolve = (specifier, context, next) =>
  specifier === "vscode"
    ? { url: new URL("./vscode-stub.mjs", import.meta.url).href, shortCircuit: true }
    : next(specifier, context);
