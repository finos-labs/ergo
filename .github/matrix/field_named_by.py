import argparse
import copy
import json
import os
import random
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "spec"))

TARGET = "target"
GONE = "gone"
TWIN = "w"
INPUT_TWIN = "$input"
MISSING = object()

KEY_STATES = ["ok", "missing", "null", "number", "names_missing"]
ALL_KINDS = ["bare", "path", "params", "input", "alias", "alias_many", "alias_odd", "alias_none", "lookup", "part"]
ALIAS_KINDS = ("alias", "alias_many", "alias_odd", "alias_none")
SCALAR_STATES = ["match", "other", "null", "wrong"]
LIST_STATES = ["empty", "items", "mixed", "null", "text"]
ITEM_STATES = ["empty", "items", "differ", "mixed", "null", "text"]
OBJECT_STATES = ["match", "other", "null", "text"]

SCALAR_OPS = ['is "z"', "exists", "does not exist"]
SHAPES = {}
LINE_ITEMS = ("for_second", "count_for", "every_for")


def shape(name, where, root, target, text, ops, kinds=ALL_KINDS, line=None, subject_text=None, beside=None, values=None):
    SHAPES[name] = {
        "values": values,
        "name": name,
        "where": where,
        "root": root,
        "target": target,
        "text": text,
        "ops": ops,
        "kinds": kinds,
        "line": line,
        "subject_text": subject_text,
        "beside": beside or {},
    }


ITEM_KINDS = ["bare", "path", "params", "input", "alias"]
FROM_KINDS = ["bare", "params", "input"]
SORT_KINDS = ["bare", "path", "params", "input", "alias", "part_path"]
ROOT_KINDS = ["params", "input"]

shape("top", "top of an assertion on the subject", "subject", "scalar", "{F} {OP}", SCALAR_OPS)
shape("count", "after count of", "subject", "list", "count of {F} {OP}", ["is 0", "is 2", "is at least 1"])
shape("sum", "after sum of", "subject", "list", "sum of {F} {OP}", ["is 3", "is at least 1", "is 0"])
shape("every", "after every", "subject", "list", "every {F} {OP}", ["is 1", "is at least 1", "exists"])
shape("some", "after some", "subject", "list", "some {F} {OP}", ["is 1", "exists", "does not exist"])
shape("pick", "after a position pick", "subject", "list", "first of {F} {OP}", ["is 1", "exists"])
shape("left_count", "left of a whose in count of", "item", "item", 'count of runs whose {F} is "z" {OP}', ["is 0", "is 1", "is at least 1"], ITEM_KINDS)
shape("left_sum", "left of a whose in sum of", "item", "item", 'sum of n of runs whose {F} is "z" {OP}', ["is 0", "is 4", "is at least 1"], ITEM_KINDS)
shape("left_every", "left of a whose in every", "item", "item", 'every runs whose {F} is "z" {OP}', ["exists", "is 2"], ITEM_KINDS)
shape("left_some", "left of a whose in some", "item", "item", 'some runs whose {F} is "z" {OP}', ["exists", "does not exist"], ITEM_KINDS)
shape("left_for", "left of a whose in a for item", "item", "item", 'every runs whose {F} is "z" as r', ["r.n is 2"], ITEM_KINDS, line=True)
shape("left_from", "left of a whose in a from line", "item", "item", 'runs whose {F} is "z"', ["n is 2"], FROM_KINDS, subject_text=True)
shape("right_count", "right of a whose in count of", "item", "item", "count of runs whose v is {F} {OP}", ["is 0", "is 1", "is at least 1"], ITEM_KINDS)
shape("right_every", "right of a whose in every", "item", "item", "every runs whose v is {F} {OP}", ["exists", "is 2"], ITEM_KINDS)
shape("right_some", "right of a whose in some", "item", "item", "some runs whose v is {F} {OP}", ["exists", "does not exist"], ITEM_KINDS)
shape("right_for", "right of a whose in a for item", "item", "item", "every runs whose v is {F} as r", ["r.n is 2"], ITEM_KINDS, line=True)
shape("right_from", "right of a whose in a from line", "item", "item", "runs whose v is {F}", ["n is 2"], FROM_KINDS, subject_text=True)
shape("for_line", "a for line", "subject", "items_list", "every {F} as r", ["r.n is 2", "r.ok is true"], line=True)
shape("for_pick", "a for line with a position pick", "subject", "items_list", "first of {F} as r", ["r.n is 2"], line=True)
shape("for_lookup", "a for item with a whose after the lookup", "subject", "items_list", "every {F} whose ok is true as r", ["r.n is 2"], line=True)
shape("for_assertion", "a sentence under a for line", "subject", "scalar", "{F} {OP}", SCALAR_OPS, line="every ks as x")
shape("every_if_any", "after every with if any", "subject", "list", "every {F}, if any, {OP}", ["is 1", "exists"])
shape("item_pick", "after a numbered position", "subject", "list", "item 2 of {F} {OP}", ["is 2", "exists"])
shape("for_named", "a for line that looks one value up", "subject", "scalar", "{F} as r", ['r is "z"', "r exists"], line=True)
shape("for_second", "the second item of a for line", "subject", "items_list", "every ks as x, every {F} as r", ["r.n is 2"], ["bare", "path", "params", "input", "part"], line=True)
shape("sorted_by", "after sorted by in a for item", "item", "item", "first of runs sorted by {F} alphabetically as r", ["r.n is 2", 'r.v is "z"'], SORT_KINDS, line=True)
shape("sorted_by_last", "after sorted by in a for item, with last of", "item", "item", "last of runs sorted by {F} alphabetically as r", ["r.n is 2"], SORT_KINDS, line=True)
shape("count_for", "after count of in a sentence under a for line", "subject", "list", "count of {F} {OP}", ["is 2", "is at least 1"], line="every ks as x")
shape("every_for", "after every in a sentence under a for line", "subject", "list", "every {F} {OP}", ["is 1", "exists"], line="every ks as x")
shape("from_path", "a from line's path, on one object", "input", "object", "{F}", ["n is 2"], ROOT_KINDS, subject_text=True)
shape("from_every", "a from line's path after every", "input", "items_list", "every {F}", ["n is 2", "ok is true"], ROOT_KINDS, subject_text=True)
shape("from_first", "a from line's path after first of", "input", "items_list", "first of {F}", ["n is 2"], ROOT_KINDS, subject_text=True)
shape("from_each", "the list after named by each of on a from line", "input", "keys", "m named by each of {F}", ["n is 2", "n exists"], ROOT_KINDS, subject_text=True)
shape("from_each_child", "the list after named by each of on a child's from line", "input", "keys", "art.m named by each of {F}", ["n is 2", "n exists"], ROOT_KINDS, subject_text=True)
shape("right_of_every", "right of an every", "subject", "scalar", "every zs {OP} {F}", ["is", "is not"], beside={"zs": ["z", "z"]})
shape("right_of_every_if_any", "right of an every with if any", "subject", "scalar", "every zs, if any, {OP} {F}", ["is", "is not"], beside={"zs": []})
shape("right_of_some", "right of a some", "subject", "scalar", "some zs {OP} {F}", ["is", "is not"], beside={"zs": ["z", "y"]})
shape("list_right_of_some", "the list on the right of a some", "subject", "list", "some ns {OP} {F}", ["is in", "is not in"], beside={"ns": [1, 5]})
shape("right_of_count", "right of a count of", "subject", "number", "count of zs {OP} {F}", ["is", "is at most"], beside={"zs": ["z", "z"]})
shape("right_of_sum", "right of a sum of", "subject", "number", "sum of ns {OP} {F}", ["is", "is at least"], beside={"ns": [1, 1]})
shape("right_of_every_of", "right of an every with a field in front of the list", "subject", "number", "every n of rows {OP} {F}", ["is", "is at most"], beside={"rows": [{"n": 2}, {"n": 2}]})
shape("right_of_count_of", "right of a count of with a field in front of the list", "subject", "number", "count of n of rows {OP} {F}", ["is", "is at least"], beside={"rows": [{"n": 2}, {"n": 2}]})
shape("right_of_count_whose", "right of a count of with a whose", "subject", "number", 'count of rows whose n is 2 {OP} {F}', ["is", "is at most"], beside={"rows": [{"n": 2}, {"n": 2}]})
shape("right_of_from_every", "right of the every in the whose of a from line", "item", "item", "runs whose every zs is {F}", ["n is 2"], FROM_KINDS, subject_text=True, beside={"zs": ["z"]})
TIMES = {"match": "2026-01-01", "other": "2025-06-01", "null": None, "wrong": "nope"}
DONE = {"done": "2026-01-02", "start": "2026-01-01", "age": 1}
shape("elapsed_from", "the start of a time elapsed at the top", "subject", "time", "days elapsed from {F} to done {OP}", ["is at most 2", "is 1"], beside=DONE)
shape("elapsed_to", "the end of a time elapsed at the top", "subject", "time", "days elapsed from start to {F} {OP}", ["is at least 0", "is 0"], beside=DONE)
shape("elapsed_right", "a time elapsed on the right of a phrase", "subject", "time", "age {OP} days elapsed from {F} to done", ["is at most", "is"], beside=DONE)
shape("right_of_elapsed", "the right of a time elapsed at the top", "subject", "number", "days elapsed from start to done {OP} {F}", ["is", "is at most"], beside=DONE)
shape("elapsed_left_count", "a time elapsed on the left of a whose in count of", "item", "item", "count of runs whose days elapsed from {F} to done is at most 2 {OP}", ["is 0", "is 1"], ITEM_KINDS, beside=DONE, values=TIMES)
shape("elapsed_right_count", "a time elapsed on the right of a whose in count of", "item", "item", "count of runs whose age is at most days elapsed from start to {F} {OP}", ["is 0", "is 1"], ITEM_KINDS, beside=DONE, values=TIMES)
shape("elapsed_left_for", "a time elapsed on the left of a whose in a for item", "item", "item", "every runs whose days elapsed from {F} to done is at most 2 as r", ["r.n is 2"], ITEM_KINDS, line=True, beside=DONE, values=TIMES)
shape("plus_left", "the first term of a plus at the top", "subject", "number", "{F} plus 1 {OP}", ["is 3", "is at least 1"])
shape("plus_later", "a later term of a plus at the top", "subject", "number", "v plus {F} {OP}", ["is 3", "is at most 2"], beside={"v": 1})
shape("plus_right", "a term of a plus on the right of a phrase", "subject", "number", "v plus 1 {OP} {F} plus 1", ["is", "is at most"], beside={"v": 1})
shape("plus_count", "the list of a count of that is a term of a plus", "subject", "list", "count of {F} plus 1 {OP}", ["is 3", "is at least 1"])
shape("plus_sum_later", "the list of a sum of that is a later term of a plus", "subject", "list", "v plus sum of {F} {OP}", ["is 4", "is at least 1"], beside={"v": 1})
shape("plus_count_right", "the list of a count of on the right of a phrase", "subject", "list", "v {OP} count of {F} plus 1", ["is", "is at most"], beside={"v": 3})
shape("plus_left_whose", "left of the whose of a count of that is a later term of a plus", "item", "item", '1 plus count of runs whose {F} is "z" {OP}', ["is 1", "is 3"], ITEM_KINDS)
shape("plus_right_whose", "right of the whose of a count of that is a later term of a plus", "item", "item", "1 plus count of runs whose v is {F} {OP}", ["is 1", "is 3"], ITEM_KINDS)
LISTS = {"match": [1, 2], "other": [1], "null": None, "wrong": "s"}
shape("list_left_count", "the list of a count of on the left of a whose in count of", "item", "item", "count of runs whose count of {F} is 2 {OP}", ["is 0", "is 1"], ITEM_KINDS, values=LISTS)
shape("list_left_sum", "the list of a sum of on the left of a whose in count of", "item", "item", "count of runs whose sum of {F} is 3 {OP}", ["is 0", "is 1"], ITEM_KINDS, values=LISTS)
shape("list_left_every", "the list of a count of on the left of a whose in every", "item", "item", "every runs whose count of {F} is 2 {OP}", ["exists"], ITEM_KINDS, values=LISTS)
shape("list_left_plus", "the list of a count of on the left of the whose of a later term of a plus", "item", "item", "1 plus count of runs whose count of {F} is 2 {OP}", ["is 1", "is 3"], ITEM_KINDS, values=LISTS)
shape("list_left_for", "the list of a count of on the left of a whose in a for item", "item", "item", "every runs whose count of {F} is 2 as r", ["r.n is 2"], ITEM_KINDS, line=True, values=LISTS)
shape("list_left_from", "the list of a count of on the left of a whose in a from line", "item", "item", "runs whose count of {F} is 2", ["n is 2"], FROM_KINDS, subject_text=True, values=LISTS)
shape("list_every_from", "the list of the every in the whose of a from line", "item", "item", "runs whose every {F} is 1", ["n is 2"], FROM_KINDS, subject_text=True, values=LISTS)
shape("list_some_from", "the list of the some in the whose of a from line", "item", "item", "runs whose some {F} is 1", ["n is 2"], FROM_KINDS, subject_text=True, values=LISTS)
shape("join_last", "the last piece of followed by on the right of a phrase", "subject", "scalar", 'sx {OP} "a" followed by {F}', ["is", "is not", "ends with"], beside={"sx": "az"})
shape("join_first", "the first piece of followed by on the right of a phrase", "subject", "scalar", 'sx {OP} {F} followed by "-"', ["starts with", "is"], beside={"sx": "z-"})
shape("join_contains", "a piece of followed by after contains", "subject", "scalar", 'tags {OP} {F} followed by "x"', ["contains", "does not contain"], beside={"tags": ["zx"]})
shape("join_for", "a piece of followed by in a sentence under a for line", "subject", "scalar", 'sx {OP} "a" followed by {F}', ["is", "is not"], line="every ks as x", beside={"sx": "az"})
shape("in_part", "a part's path", "subject", "scalar", "q {OP}", SCALAR_OPS, ROOT_KINDS)
shape("in_id", "a subject's identified_by, on two subjects", "subject", "scalar", "{OP}", ["id exists"], ROOT_KINDS)
shape("in_part_id", "a part's identified_by", "subject", "scalar", "{OP}", ["q.v is 1"], ROOT_KINDS)


def key_text(kind):
    if kind in ALIAS_KINDS:
        return "x.which"
    return {"bare": "which", "path": "cfg.which", "params": "$params.which", "input": "$input.which", "lookup": "x", "part": "cov", "part_path": "cov.which"}[kind]


def key_value(state):
    return {"ok": TARGET, "number": 3, "null": None, "names_missing": GONE, "missing": MISSING}[state]


def scalar_value(state):
    return {"match": "z", "other": "y", "null": None, "wrong": ["z"]}[state]


def number_value(state):
    return {"match": 2, "other": 9, "null": None, "wrong": "2"}[state]


def list_value(sh, state):
    if state == "null":
        return None
    if state == "text":
        return "abc"
    if sh["target"] == "object":
        return {"match": {"ok": True, "n": 2}, "other": {"ok": False, "n": 9}}[state]
    if sh["target"] == "keys":
        return {"empty": [], "items": ["a", "b"], "mixed": ["a", 3, None]}[state]
    if sh["target"] == "items_list":
        good = {"ok": True, "n": 2}
        return {"empty": [], "items": [dict(good), dict(good)], "mixed": [dict(good), {"ok": "s", "n": "s"}, {}, 5]}[state]
    return {"empty": [], "items": [1, 2], "mixed": [1, "s", None, 2]}[state]


def item_states(state):
    return {"items": ["match", "match"], "differ": ["other", "other"], "mixed": ["match", "missing", "null", "wrong", "not_object", "other"]}.get(state, [])


def make_item(state, values=None):
    if state == "not_object":
        return 5
    item = {"v": "z", "n": 2}
    if state == "missing":
        return item
    item[TARGET] = (values or {"match": "z", "other": "y", "null": None, "wrong": ["z"]})[state]
    return item


def lstates(sh):
    if sh["target"] in ("scalar", "number", "time"):
        return SCALAR_STATES
    if sh["target"] == "item":
        return ITEM_STATES
    if sh["target"] == "object":
        return OBJECT_STATES
    return LIST_STATES


def base_data(sh, kind, kstate, lstate):
    thing = {"id": "t"}
    if sh["root"] == "subject":
        thing.update(copy.deepcopy(sh["beside"]))
    params = {}
    extra = {}
    value = key_value(kstate)
    if sh["root"] == "subject":
        if sh["target"] == "scalar":
            target = scalar_value(lstate)
        elif sh["target"] == "time":
            target = TIMES[lstate]
        elif sh["target"] == "number":
            target = number_value(lstate)
        else:
            target = list_value(sh, lstate)
        if kstate != "names_missing":
            thing[TARGET] = target
        roots = [thing]
    else:
        if lstate == "null":
            runs = None
        elif lstate == "text":
            runs = "abc"
        else:
            runs = [make_item(s, sh["values"]) for s in item_states(lstate)]
            for item in runs:
                if isinstance(item, dict):
                    item.update(copy.deepcopy(sh["beside"]))
        if kstate == "names_missing" and isinstance(runs, list):
            for item in runs:
                if isinstance(item, dict):
                    item.pop(TARGET, None)
        roots = [item for item in runs if isinstance(item, dict)] if isinstance(runs, list) else []
    if value is not MISSING:
        if kind == "params":
            params["which"] = value
        elif kind == "input":
            extra["which"] = value
        elif kind in ("part", "part_path"):
            thing["d"] = {"which": value}
        elif kind == "path":
            for root in roots:
                root["cfg"] = {"which": value}
        elif kind == "bare":
            for root in roots:
                root["which"] = value
    elif kind in ("part", "part_path"):
        thing["d"] = {}
    first = {} if value is MISSING else {"which": value}
    if kind == "alias":
        thing["ks"] = [first]
    if kind == "alias_many":
        thing["ks"] = [first, {"which": TARGET}]
    if kind == "alias_odd":
        thing["ks"] = [{"which": TARGET}, 7, first]
    if kind == "alias_none":
        thing["ks"] = []
    if kind == "lookup":
        thing["pick"] = "p"
        thing["cfg"] = {} if value is MISSING else {"p": value}
    return thing, params, extra, roots, runs if sh["root"] == "item" else None


def decoy(sh):
    if sh["target"] == "time":
        return "2000-01-01"
    if sh["target"] in ("scalar", "item"):
        return "decoy"
    if sh["target"] == "number":
        return 7
    if sh["target"] == "items_list":
        return [{"ok": False, "n": 9}] * 5
    if sh["target"] == "object":
        return {"ok": False, "n": 7}
    return [5, 5, 5, 5, 5]


def build_from_input(sh, kind, kstate, lstate, op, twin):
    params = {}
    inp = {"field": {TARGET: decoy(sh), GONE: decoy(sh)}}
    value = key_value(kstate)
    if value is not MISSING:
        if kind == "params":
            params["which"] = value
        else:
            inp["which"] = value
    if kstate != "names_missing":
        inp[TARGET] = list_value(sh, lstate)
    keyed = {"a": {"n": 2}, "b": {"n": 9}}
    if sh["target"] == "keys":
        inp["m"] = keyed
    if sh["name"] == "from_each_child":
        inp["arts"] = [{"id": "x", "m": keyed}, {"id": "y", "m": {"a": {"n": 9}}}]
    if twin and sh["target"] != "keys":
        inp[TWIN] = copy.deepcopy(inp)
    start = (INPUT_TWIN if sh["target"] == "keys" else TWIN) if twin else "field"
    text = sh["text"].replace("{F}", f"{start} named by {key_text(kind)}")
    subjects = {"thing": {"from": text, "identified_by": "its location"}}
    if sh["target"] == "keys":
        subjects = {"thing": {"from": text}}
    if sh["name"] == "from_each_child":
        subjects = {"art": {"from": "arts", "identified_by": "id"}, "thing": {"from": text}}
    return policy_of(subjects, "thing", op), inp, params


def build(sh, kind, kstate, lstate, op, twin):
    if sh["root"] == "input":
        return build_from_input(sh, kind, kstate, lstate, op, twin)
    thing, params, extra, roots, runs = base_data(sh, kind, kstate, lstate)
    if sh["name"] in LINE_ITEMS and "ks" not in thing:
        thing["ks"] = [{}]
    things = [thing]
    if sh["name"] == "in_id":
        second = copy.deepcopy(thing)
        second["id"] = "u"
        if TARGET in second:
            second[TARGET] = "z"
        things.append(second)
        roots = things
    if sh["name"] == "in_part_id":
        part = {"v": 1}
        if TARGET in thing:
            part[TARGET] = thing.pop(TARGET)
        thing["pt"] = part
        roots = [part]
    for root in roots:
        root["field"] = {TARGET: decoy(sh), GONE: decoy(sh)}
    if twin:
        for root in roots:
            root[TWIN] = copy.deepcopy(root)
    start = TWIN if twin else "field"
    fnb = f"{start} named by {key_text(kind)}"
    text = sh["text"].replace("{F}", fnb).replace("{OP}", op)
    subjects = {"thing": {"from": "things", "identified_by": "id"}}
    if sh["name"] == "in_part":
        subjects["thing"]["has"] = {"q": fnb}
    if sh["name"] == "in_id":
        subjects["thing"]["identified_by"] = fnb
    if sh["name"] == "in_part_id":
        subjects["thing"]["has"] = {"q": {"from": "pt", "identified_by": fnb}}
    if kind == "part":
        subjects["thing"]["has"] = {"cov": "d.which"}
    if kind == "part_path":
        subjects["thing"]["has"] = {"cov": "d"}
    if sh["root"] == "item":
        thing["runs"] = runs
    inp = {"things": things}
    inp.update(extra)
    if sh["subject_text"]:
        subjects = {"thing": {"from": text, "identified_by": "id"}}
        inp = dict(extra, runs=thing.pop("runs") if "runs" in thing else runs)
        if isinstance(inp["runs"], list):
            for i, item in enumerate(inp["runs"]):
                if isinstance(item, dict):
                    item["id"] = f"r{i}"
        check = op
        return policy_of(subjects, "thing", check), inp, params
    wrap = None
    if sh["line"] is True:
        wrap = {"for": text, "assert": op}
    elif sh["line"]:
        wrap = {"for": sh["line"], "assert": text}
    if kind in ALIAS_KINDS or kind == "lookup":
        line = "cfg named by pick as x" if kind == "lookup" else "every ks as x"
        if wrap is None:
            wrap = {"for": line, "assert": text}
        elif sh["line"] is True:
            wrap = {"for": line + ", " + text, "assert": op}
        else:
            wrap = {"for": line, "assert": text}
    return policy_of(subjects, "thing", wrap if wrap is not None else text), inp, params


def policy_of(subjects, subject, check):
    return {"subjects": subjects, "requirements": {"r": {"subject": subject, "checks": {"c": check}}}}


def cells_for(sh, kinds=None):
    out = []
    for kind in sh["kinds"]:
        if kinds and kind not in kinds:
            continue
        for kstate in KEY_STATES:
            for lstate in lstates(sh):
                for op in sh["ops"]:
                    out.append((sh["name"], kind, kstate, lstate, op))
    return out


def pick(shape_names, limit, seed, kinds=None):
    rng = random.Random(seed)
    chosen = []
    for at, name in enumerate(shape_names):
        cells = cells_for(SHAPES[name], kinds)
        if not cells:
            continue
        by_state = {}
        for cell in cells:
            by_state.setdefault(cell[2], []).append(cell)
        for group in by_state.values():
            rng.shuffle(group)
        want = max(1, limit // len(shape_names) + (1 if at < limit % len(shape_names) else 0))
        taken = []
        while len(taken) < want and any(by_state.values()):
            for state in KEY_STATES:
                if by_state.get(state) and len(taken) < want:
                    taken.append(by_state[state].pop())
        chosen.extend(taken)
    return chosen


def cell_name(cell):
    return "fnb/" + "/".join(str(x).replace(" ", "-") for x in cell)


def make_pairs(shape_names, limit, seed, kinds=None):
    pairs = []
    for cell in pick(shape_names, max(1, limit // 2), seed, kinds):
        sh = SHAPES[cell[0]]
        for twin in (False, True):
            policy, inp, params = build(sh, *cell[1:], twin)
            pairs.append({"name": cell_name(cell) + ("/twin" if twin else "/field"), "policy": policy, "input": inp, "params": params})
    return pairs


def strip_twin(value):
    if isinstance(value, list):
        return [strip_twin(v) for v in value]
    if isinstance(value, dict):
        return {k: strip_twin(v) for k, v in value.items() if k != TWIN}
    if isinstance(value, str):
        value = value.replace(INPUT_TWIN + " named by", "field named by")
        value = re.sub(r"\]\." + TWIN + r" named by", "] named by", value)
        value = re.sub(r"\b" + TWIN + r" named by", "field named by", value)
        value = re.sub(r"(?<![\w.$])" + TWIN + r"\.", "", value)
        return re.sub(r"/" + TWIN + r"(?=/|$)", "", value)
    return value


def inputs_by_name(value):
    if isinstance(value, list):
        return [inputs_by_name(v) for v in value]
    if isinstance(value, dict):
        out = {k: inputs_by_name(v) for k, v in value.items()}
        for key in ("inputs", "$refs"):
            if isinstance(out.get(key), list) and all(isinstance(i, dict) for i in out[key]):
                out[key] = sorted(out[key], key=lambda i: json.dumps(i, sort_keys=True))
        return out
    return value


def twin_kind(sweep, field_report, twin_report):
    return sweep.kind(inputs_by_name(field_report), inputs_by_name(strip_twin(twin_report)))


def run(args, pairs):
    import sweep

    found = {1: [], 2: [], 3: []}
    twins = {1: [], 2: [], 3: []}
    loaded = sweep.load_pairs(args.out)
    for i, pair in enumerate(loaded):
        pair["id"] = str(i)
    subprocess.run([os.path.join(ROOT, ".github", "build-ergo.sh")], cwd=ROOT, check=True)
    rust_command = args.rust
    if args.ergo:
        rust_command = f"PATH={os.path.dirname(os.path.abspath(args.ergo))}:$PATH sh -s"
    try:
        sweep.write_cells(loaded)
        ids = [pair["id"] for pair in loaded]
        rego = sweep.run_rego(args.opa, ids)
        version, rust = sweep.run_rust(rust_command, ids)
        print(f"rust engine: {version}")
        reports = {"rego": rego, "rust": rust}
        by_name = {pair["name"]: i for i, pair in enumerate(loaded)}
        for i, pair in enumerate(loaded):
            k = sweep.kind(rego[i], rust[i])
            if k:
                found[k].append(pair["name"])
        for name, i in by_name.items():
            if not name.endswith("/field"):
                continue
            j = by_name[name[: -len("field")] + "twin"]
            for engine, rows in reports.items():
                k = twin_kind(sweep, rows[i], rows[j])
                if k:
                    twins[k].append(f"{engine}: {name[: -len('/field')]}")
        wrong = [pair["name"] for i, pair in enumerate(loaded) if any(sweep.written_wrong(rows[i]) for rows in reports.values())]
        print(f"{len(wrong)} of {len(loaded)} pairs are written wrong in an engine" + (", like " + ", ".join(wrong[:3]) if wrong else ""))
        print()
        print("engines differ (Rust against ergo.rego):")
        print("\n".join(sweep.type_lines(found)))
        print()
        print("twins differ (field named by against w named by, in one engine):")
        print("\n".join(sweep.type_lines(twins)))
        print()
    finally:
        shutil.rmtree(sweep.WORK, ignore_errors=True)
    return 1 if args.require_no_type_1 and (found[1] or twins[1]) else 0


def main():
    parser = argparse.ArgumentParser(description="Write pairs that read a key with field named by, each with a twin that reads the same list under another name.")
    parser.add_argument("out", help="file to write the pairs to")
    parser.add_argument("--limit", type=int, default=500, help="most pairs to write, two for each cell (default 500)")
    parser.add_argument("--seed", type=int, default=1, help="seed of the sample (default 1)")
    parser.add_argument("--shape", action="append", help="write only this position (repeatable)")
    parser.add_argument("--kind", action="append", help="write only this kind of key, like alias_many (repeatable)")
    parser.add_argument("--list", action="store_true", help="print the position names and stop")
    parser.add_argument("--run", action="store_true", help="also run the pairs in both engines and print where the engines differ and where a twin differs")
    parser.add_argument("--opa", default="opa", help="command that runs OPA (default: opa)")
    parser.add_argument("--rust", default="sh -s", help="command that reads a shell script and runs it with ergo on PATH (default: sh -s)")
    parser.add_argument("--ergo", default=os.environ.get("ERGO_BIN"), help="path of the ergo command (default: the ERGO_BIN variable, else the one on PATH)")
    parser.add_argument("--require-no-type-1", action="store_true", help="with --run, exit with 1 when a verdict differs between the engines or between twins")
    args = parser.parse_args()
    if args.list:
        print("\n".join(f"{name}: {sh['where']}" for name, sh in SHAPES.items()))
        return 0
    names = args.shape or list(SHAPES)
    for name in names:
        if name not in SHAPES:
            sys.exit(f"no position called {name}; --list shows them")
    if args.limit < 2:
        sys.exit("--limit must be 2 or more")
    if args.kind:
        for kind in args.kind:
            if kind not in ALL_KINDS + ITEM_KINDS + SORT_KINDS:
                sys.exit(f"no kind of key called {kind}")
        names = [name for name in names if any(kind in SHAPES[name]["kinds"] for kind in args.kind)]
    pairs = make_pairs(names, args.limit, args.seed, args.kind)
    with open(args.out, "w") as handle:
        json.dump(pairs, handle, indent=1)
    print(len(pairs), "pairs")
    if args.run:
        return run(args, pairs)
    return 0


sys.exit(main())
