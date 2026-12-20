import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const version = process.env.ERGO_VSCODE_VERSION ?? JSON.parse(readFileSync(join(here, "package.json"), "utf8")).version;

await build({
  entryPoints: [join(here, "src", "extension.ts")],
  bundle: true,
  platform: "node",
  format: "cjs",
  target: "node20",
  external: ["vscode"],
  minify: true,
  outfile: join(here, "dist", "extension.cjs"),
});

mkdirSync(join(here, "dist"), { recursive: true });
copyFileSync(join(here, "..", "..", "LICENSE"), join(here, "LICENSE"));
execFileSync(
  join(here, "node_modules", ".bin", "vsce"),
  ["package", version, "--no-dependencies", "--no-update-package-json", "--out", join(here, "dist", `ergo-${version}.vsix`)],
  { cwd: here, stdio: "inherit" },
);
