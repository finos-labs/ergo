#!/bin/sh
set -eu
script=$(cd "$(dirname "$0")" && pwd)/pages-hidden.sh
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
printf '%s\n' '    steps:' '      - uses: actions/upload-pages-artifact@v5' '        with:' '          path: site/public' '  deploy:' '    steps:' '      - run: echo include-hidden-files: true' > "$dir/without.yml"
printf '%s\n' '    steps:' '      - uses: actions/upload-pages-artifact@v5' '        with:' '          path: site/public' '          include-hidden-files: true' > "$dir/with.yml"
printf '%s\n' '    steps:' '      - run: echo nothing' > "$dir/none.yml"
if "$script" "$dir/without.yml" > "$dir/out" 2>&1; then
  echo "pages-hidden.sh should reject an upload without include-hidden-files" >&2
  exit 1
fi
if "$script" "$dir/none.yml" > "$dir/out" 2>&1; then
  echo "pages-hidden.sh should reject a workflow with no site upload" >&2
  exit 1
fi
"$script" "$dir/with.yml"
printf '%s\n' 'pages-hidden.sh wants include-hidden-files next to the site upload'
