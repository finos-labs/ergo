#!/bin/sh
set -eu
workflow=${1:-.github/workflows/pages.yml}
awk '
  /uses: actions\/upload-pages-artifact@/ { step = 1; found = 1; next }
  step && /^ *- / { step = 0 }
  step && /include-hidden-files: true/ { ok = 1 }
  END { exit !(found && ok) }
' "$workflow" || {
  echo "$workflow uploads the site without include-hidden-files: true, so .well-known/security.txt would not be served" >&2
  exit 1
}
