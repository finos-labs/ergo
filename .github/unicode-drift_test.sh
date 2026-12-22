#!/bin/sh
set -eu
script=$(cd "$(dirname "$0")" && pwd)/unicode-drift.sh
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT

mkdir "$dir/bin"
printf 'package ergo\n' > "$dir/ergo.rego"

report() {
  printf '{"results":['
  sep=
  for id in 11F04 10D4A 10940 16EA0 18E00 A7DD; do
    case " $1 " in *" $id "*) p=true ;; *) p=false ;; esac
    printf '%s{"subject":{"id":"%s","type":"letter"},"passed":%s}' "$sep" "$id" "$p"
    sep=,
  done
  printf ']}\n'
}

cat > "$dir/bin/opa" <<SH
#!/bin/sh
echo "\$@" > "$dir/opa-args"
if [ -n "\${FAKE_FAIL:-}" ]; then echo boom >&2; exit 1; fi
cat <<'JSON'
$(report "11F04 10D4A 10940 16EA0")
JSON
SH
cat > "$dir/bin/ergo" <<SH
#!/bin/sh
echo "\$@" > "$dir/ergo-args"
cat <<'JSON'
$(report "11F04 10D4A")
JSON
SH
chmod +x "$dir/bin/opa" "$dir/bin/ergo"

run() {
  UNICODE_DRIFT_OPA=$dir/bin/opa UNICODE_DRIFT_ERGO=$dir/bin/ergo UNICODE_DRIFT_ERGO_REGO=$dir/ergo.rego sh "$script" "$@"
}

fail() {
  echo "unicode-drift.sh should $1, and printed: $out" >&2
  exit 1
}

echo "unicode-drift.sh prints one row per code point and says which engine is behind"
out=$(run) || fail "exit 0"
case $out in *"15  U+11F04  yes  yes"*) ;; *) fail "show U+11F04 as yes in both" ;; esac
case $out in *"16  U+10D4A  yes  yes"*) ;; *) fail "show U+10D4A as yes in both" ;; esac
case $out in *"17  U+10940  yes  no"*) ;; *) fail "show U+10940 as yes in rego and no in rust" ;; esac
case $out in *"17  U+16EA0  yes  no"*) ;; *) fail "show U+16EA0 as yes in rego and no in rust" ;; esac
case $out in *"18  U+18E00  no   no"*) ;; *) fail "show U+18E00 as no in both" ;; esac
case $out in *"18  U+A7DD   no   no"*) ;; *) fail "show U+A7DD as no in both" ;; esac
case $out in *"rego is on Unicode 17, rust is on Unicode 16"*) ;; *) fail "end with the newest version of each engine" ;; esac

echo "unicode-drift.sh reads the rego engine with opa and the rust engine with ergo"
grep -q "eval" "$dir/opa-args" || fail "run opa eval"
grep -q "report" "$dir/ergo-args" || fail "run ergo report"

echo "unicode-drift.sh exits 2 and says why when a tool fails"
set +e
out=$(FAKE_FAIL=1 run 2>&1)
code=$?
set -e
[ "$code" = 2 ] || fail "exit 2 when opa fails"
case $out in *"opa"*) ;; *) fail "name the tool that failed" ;; esac

echo "unicode-drift.sh exits 2 when ergo.rego is missing"
set +e
out=$(UNICODE_DRIFT_ERGO_REGO=$dir/none.rego UNICODE_DRIFT_OPA=$dir/bin/opa UNICODE_DRIFT_ERGO=$dir/bin/ergo sh "$script" 2>&1)
code=$?
set -e
[ "$code" = 2 ] || fail "exit 2 when ergo.rego is missing"

echo "unicode-drift.sh says so when an engine matches no version"
cat > "$dir/bin/ergo" <<SH
#!/bin/sh
cat <<'JSON'
$(report "")
JSON
SH
out=$(run) || fail "exit 0"
case $out in *"rust is on Unicode 14 or older"*) ;; *) fail "say rust is on 14 or older" ;; esac

echo "ok"
