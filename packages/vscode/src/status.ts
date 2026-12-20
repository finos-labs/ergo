export type Status = { text: string; tooltip: string };

const unknown: Status = {
  text: "Ergo spec unknown",
  tooltip: "This ergo didn't say which spec version it follows",
};

const record = (value: unknown): Record<string, unknown> =>
  typeof value === "object" && value !== null ? (value as Record<string, unknown>) : {};

/**
 * The status bar text for the result of the `initialize` request.
 *
 * @param result what `ergo lsp` answered, with `capabilities.experimental.ergo.spec`
 * @returns the text and the tooltip, which say the spec is unknown when the server gives none
 */
export const specStatus = (result: unknown): Status => {
  const ergo = record(record(record(record(result).capabilities).experimental).ergo);
  if (typeof ergo.spec !== "string") return unknown;
  const text = `Ergo spec ${ergo.spec}`;
  return typeof ergo.version === "string"
    ? { text, tooltip: `ergo ${ergo.version} follows spec ${ergo.spec}` }
    : { text, tooltip: `This ergo follows spec ${ergo.spec}` };
};

/**
 * The message for a server that couldn't be started.
 *
 * @param error what the start failed with
 * @param path the program that was started, as `ergo.path` says it
 * @returns plain words that say what to do
 */
export const startFailureText = (error: unknown, path: string): string => {
  if (record(error).code === "ENOENT") {
    return `Can't start \`ergo lsp\`: no program named \`${path}\` was found. Install ergo (https://github.com/finos-labs/ergo/blob/main/CLI.md#install) or set \`ergo.path\` to the ergo you want.`;
  }
  const said = error instanceof Error ? error.message : String(error);
  return `Can't start \`${path} lsp\`: ${said}. Check that \`ergo.path\` names a program you can run.`;
};
