#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
dir=$(mktemp -d)
trap 'rm -rf "$dir" "$root/.github/matrix/__pycache__"' EXIT

.github/build-ergo.sh > /dev/null
python3 .github/matrix/field_named_by.py "$dir/a.json" > /dev/null
python3 .github/matrix/field_named_by.py "$dir/b.json" > /dev/null
python3 .github/matrix/field_named_by.py "$dir/c.json" --seed 2 > /dev/null
python3 .github/matrix/field_named_by.py "$dir/few.json" --limit 40 --shape count --shape left_from > /dev/null

echo "field_named_by.py writes the same pairs twice, others for another seed, and twins that read ergo.rego"
python3 - "$dir" <<'PY'
import json
import os
import shutil
import sys

sys.path.insert(0, "spec")
import sweep

dir_ = sys.argv[1]
a, b, c, few = (json.load(open(os.path.join(dir_, n + ".json"))) for n in ("a", "b", "c", "few"))
problems = []
if a != b:
    problems.append("two runs with the same seed differ")
if a == c:
    problems.append("another seed gives the same pairs")
if not 400 <= len(a) <= 500:
    problems.append(f"the default run writes {len(a)} pairs")
if len({p["name"] for p in a}) != len(a):
    problems.append("two pairs have the same name")
if {p["name"].split("/")[1] for p in few} != {"count", "left_from"}:
    problems.append("--shape does not pick the positions it names")
if len(few) > 40:
    problems.append("--limit is not kept")
by_name = {p["name"]: p for p in a}


def without_w(value):
    if isinstance(value, list):
        return [without_w(v) for v in value]
    if isinstance(value, dict):
        return {k: without_w(v) for k, v in value.items() if k != "w"}
    return value


def without_id(value):
    return {k: v for k, v in value.items() if k != "id"} if isinstance(value, dict) else value


def copies_of_roots(value):
    if isinstance(value, list):
        return sum(copies_of_roots(v) for v in value)
    if isinstance(value, dict):
        own = 1 if "w" in value else 0
        if own and without_id(value["w"]) != without_id(without_w(value)):
            return -(10**9)
        return own + sum(copies_of_roots(v) for v in value.values())
    return 0


copied = 0
for name, pair in by_name.items():
    if not name.endswith("/field"):
        continue
    twin = by_name.get(name[: -len("field")] + "twin")
    if twin is None:
        problems.append(f"{name} has no twin")
        continue
    text = json.dumps(pair["policy"])
    if "field named by" not in text:
        problems.append(f"{name} has no field named by")
    start = "$input" if name.split("/")[1].startswith("from_") else "w"
    if json.dumps(twin["policy"]) != text.replace("field named by", start + " named by"):
        problems.append(f"the twin of {name} says something else")
    if pair["params"] != twin["params"]:
        problems.append(f"the twin of {name} has other params")
    if without_w(twin["input"]) != pair["input"]:
        problems.append(f"the twin of {name} has another input")
    n = copies_of_roots(twin["input"])
    if n < 0:
        problems.append(f"the w of a root in the twin of {name} is not a copy of the root")
    copied += n
if copied == 0:
    problems.append("no twin holds a copy of a root under w")
if problems:
    print("\n".join(problems[:5]), file=sys.stderr)
    sys.exit(1)

built = sweep.load_pairs(os.path.join(dir_, "a.json"))
built = [p for p in built if p["name"].endswith("/twin") and "/part/" not in p["name"]]
for i, pair in enumerate(built):
    pair["id"] = str(i)
sweep.write_cells(built)
try:
    reports = sweep.run_rego("opa", [p["id"] for p in built])
finally:
    shutil.rmtree(sweep.WORK, ignore_errors=True)
bad = [p["name"] for p, r in zip(built, reports) if "error" in r or sweep.written_wrong(r)]
if bad:
    print(f"{len(bad)} twins are written wrong or fail to run, like:", file=sys.stderr)
    print("\n".join(bad[:5]), file=sys.stderr)
    sys.exit(1)
PY
