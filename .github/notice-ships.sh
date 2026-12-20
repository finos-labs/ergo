#!/bin/sh
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo_root=$(cd "$here/.." && pwd)
fail=0

for crate in cli engine sentences; do
  dir=$repo_root/engines/rust/$crate
  if [ ! -L "$dir/NOTICE" ] || [ "$(readlink "$dir/NOTICE")" != ../../../NOTICE ]; then
    echo "engines/rust/$crate/NOTICE should be a link to ../../../NOTICE" >&2
    fail=1
  fi
  if ! grep -q '^include = \[.*"NOTICE"' "$dir/Cargo.toml"; then
    echo "engines/rust/$crate/Cargo.toml should list NOTICE in include" >&2
    fail=1
  fi
done

release=$repo_root/.github/workflows/release.yml
for pattern in 'cp .* LICENSE NOTICE ' '7z a .* LICENSE NOTICE$' 'tar .* ergo LICENSE NOTICE$'; do
  if ! grep -q "$pattern" "$release"; then
    echo "release.yml should pack NOTICE next to LICENSE: no line matches $pattern" >&2
    fail=1
  fi
done

if ! grep -q '"NOTICE"' "$repo_root/packages/vscode/build.mjs"; then
  echo "packages/vscode/build.mjs should copy NOTICE next to LICENSE" >&2
  fail=1
fi
if ! grep -qx '!NOTICE' "$repo_root/packages/vscode/.vscodeignore"; then
  echo "packages/vscode/.vscodeignore should keep NOTICE in the package" >&2
  fail=1
fi

exit $fail
