export const filePatterns = ["**/*.ergo.yaml", "**/*.ergo.yml", "**/*.ergo.json"];

export const documentSelector = filePatterns.map((pattern) => ({ scheme: "file", pattern }));

/**
 * The command that starts the language server.
 *
 * @param configured the `ergo.path` setting, or undefined when it isn't set
 * @returns the program and its arguments, `ergo lsp` when the setting is empty
 */
export const serverCommand = (configured: string | undefined): { command: string; args: string[] } => ({
  command: configured?.trim() || "ergo",
  args: ["lsp"],
});
