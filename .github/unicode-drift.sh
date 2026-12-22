#!/bin/sh
set -eu
opa=${UNICODE_DRIFT_OPA:-opa}
ergo=${UNICODE_DRIFT_ERGO:-ergo}
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
rego=${UNICODE_DRIFT_ERGO_REGO:-$root/dist/ergo.rego}
letters="15:11F04 16:10D4A 17:10940 17:16EA0 18:18E00 18:A7DD"

die() {
  echo "unicode-drift.sh: $1" >&2
  exit 2
}

command -v jq > /dev/null || die "jq is not installed"
[ -f "$rego" ] || die "no $rego, run .github/build-ergo.sh first"
spec=$(sed -n 's/^_spec := "\(.*\)"$/\1/p' "$root/engines/rego/src/shared/basics.rego")
[ -n "$spec" ] || die "can't read the spec version from engines/rego/src/shared/basics.rego"

work=$(mktemp -d)
trap '/bin/rm -rf "$work"' EXIT

items=
for entry in $letters; do
  items="$items ${entry#*:}"
done
jq -n --arg spec "$spec" '{ergo_spec: $spec, subjects: {letter: {from: "letters", identified_by: "id"}}, requirements: {"is a letter": {subject: "letter", checks: {"is a letter": "x matches \"^\\\\pL$\""}}}}' > "$work/policy.json"
jq -n --arg ids "$items" 'def hex: explode | map(if . >= 97 then . - 87 elif . >= 65 then . - 55 else . - 48 end) | reduce .[] as $d (0; . * 16 + $d); {letters: [$ids | split(" ")[] | select(. != "") | {id: ., x: ([hex] | implode)}]}' > "$work/input.json"
jq -n --slurpfile p "$work/policy.json" '{policy: $p[0]}' > "$work/data.json"

"$opa" eval -d "$rego" -d "$work/data.json" -i "$work/input.json" --format raw 'data.ergo.report(input, data.policy, {})' > "$work/rego.json" 2> "$work/rego.err" || { cat "$work/rego.err" >&2; die "opa eval failed"; }
"$ergo" report --policy "$work/policy.json" --input "$work/input.json" > "$work/rust.json" 2> "$work/rust.err" || { cat "$work/rust.err" >&2; die "ergo report failed"; }

answer() {
  jq -r --arg id "$2" '[.results[] | select(.subject.id == $id) | .passed] | if length == 1 then (if .[0] then "yes" else "no" end) else "?" end' "$1" 2> /dev/null || echo "?"
}

printf "%-2s  %-7s  %-3s  %s\n" Ver letter rego rust
rego_on=14
rust_on=14
for entry in $letters; do
  v=${entry%%:*}
  id=${entry#*:}
  r=$(answer "$work/rego.json" "$id")
  u=$(answer "$work/rust.json" "$id")
  [ "$r" != "?" ] || die "the rego report has no row for U+$id"
  [ "$u" != "?" ] || die "the rust report has no row for U+$id"
  printf '%-2s  %-7s  %-3s  %s\n' "$v" "U+$id" "$r" "$u"
  eval "rego_ok_$v=\${rego_ok_$v:-yes}"
  eval "rust_ok_$v=\${rust_ok_$v:-yes}"
  [ "$r" = yes ] || eval "rego_ok_$v=no"
  [ "$u" = yes ] || eval "rust_ok_$v=no"
done
for v in 15 16 17 18; do
  eval "[ \"\$rego_ok_$v\" = yes ]" && rego_on=$v
  eval "[ \"\$rust_ok_$v\" = yes ]" && rust_on=$v
done
name() {
  if [ "$1" = 14 ]; then echo "14 or older"; else echo "$1"; fi
}
echo "rego is on Unicode $(name "$rego_on"), rust is on Unicode $(name "$rust_on")"
