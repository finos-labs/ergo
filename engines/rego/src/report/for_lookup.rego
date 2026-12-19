package ergo

import rego.v1

_check_row(req, check, flaw, subj, anchor, where) := _looked_up_row(req, check, flaw, subj, anchor, where) if _for_looks_up_first(check)

else := _with_free_rows(_later_key_failed_in(req, check, key, subj, anchor), _free_rows(req, check, flaw, subj, anchor, where)) if key := _later_root_key_in(req, check, subj)

else := _plain_row(req, check, flaw, subj, anchor, where)

_plain_row(req, check, flaw, subj, anchor, where) := _parted_in(_anchored_row(_outcome(req, check, flaw, subj), anchor, subj, req, check), anchor, where)

_looked_up_row(req, check, flaw, subj, anchor, where) := _lookup_found_row(req, row, check, read, subj, anchor) if {
	read := _lookup_read_in(req, subj, check.items[0].path)
	read.cause == "satisfied"
	rest := _lookup_rest(check)
	row := _second_lookup_row(req, rest, flaw, subj, anchor, object.union(where, {"check": rest})) with input as _lookup_input(check, read)
} else := _with_free_rows(_lookup_failed_in(req, check, read, subj, anchor), _free_rows(req, check, flaw, subj, anchor, where)) if {
	read := _lookup_read_in(req, subj, check.items[0].path)
}

_second_lookup_row(req, check, flaw, subj, anchor, where) := _lookup_found_row(req, row, check, read, subj, anchor) if {
	_for_looks_up_first(check)
	read := _lookup_read_in(req, subj, check.items[0].path)
	read.cause == "satisfied"
	rest := _lookup_rest(check)
	row := _plain_row(req, rest, flaw, subj, anchor, object.union(where, {"check": rest})) with input as _lookup_input(check, read)
} else := _with_free_rows(_lookup_failed_in(req, check, read, subj, anchor), _free_rows(req, check, flaw, subj, anchor, where)) if {
	_for_looks_up_first(check)
	read := _lookup_read_in(req, subj, check.items[0].path)
} else := _plain_row(req, check, flaw, subj, anchor, where)

_free_rows(req, check, flaw, subj, anchor, where) := [] if flaw != ""

else := [_free_row(_anchored_row(_outcome(req, c, flaw, subj), anchor, subj, req, c), anchor, object.union(object.remove(where, ["check", "ats"]), {"check": c, "ats": {"": [a | a := where.ats[""][i]]}})) |
	some i, sentence in check.checks
	not _for_reads_an_alias(check, sentence)
	c := object.union(sentence, {"expression": check.assertions[i]})
]

_free_row(raw, anchor, where) := _parted_in(raw, anchor, where) if raw.passed == false

else := {"passed": true, "inputs": _with_outcomes(raw.inputs)}

_with_free_rows(row, frees) := object.union(row, {
	"cause": _worst_of({row.cause} | {f.cause | some f in failed}),
	"message": concat("; ", _once(array.concat([f.message | some f in failed], [row.message]))),
	"inputs": _free_inputs(row.inputs, [i | some f in frees; some i in f.inputs]),
	"failures": array.concat(row.failures, [e | some f in failed; some e in f.failures]),
}) if failed := [f | some f in frees; f.passed == false]

_free_inputs(own, added) := own if count(added) == 0

else := _lookup_sorted(array.concat(own, added))

_lookup_read_in(req, subj, path) := read if {
	_scoped(req)
	read := _lookup_read(subj, path) with input as _scope_of(req, subj)
} else := _lookup_read(subj, path)

_lookup_failed_in(req, check, read, subj, anchor) := row if {
	_scoped(req)
	row := _lookup_failed_row(req, check, read, subj, anchor) with input as _scope_of(req, subj)
} else := _lookup_failed_row(req, check, read, subj, anchor)

_lookup_input(check, read) := object.union(input, {"ergo/names": object.union(
	_bound(_for_names, check.items[0].as, read.value, read.locations[0]),
	{"$lookups": {"values": {check.items[0].as: read.value}, "ats": {check.items[0].as: read.locations[0]}}},
)})

_lookup_found_row(req, raw, check, read, subj, anchor) := object.union(row, {"inputs": _lookup_sorted(array.concat(kept, _anchored_all(_tagged(added, check, req, subj), anchor)))}) if {
	row := _lookup_unmarked(raw)
	lookup := check.items[0]
	lists := {trim_prefix(_m_aliased(_input_name(item.path)), "$") | some item in array.slice(check.items, 1, count(check.items))}
	kept := [i | some i in row.inputs; _lookup_kept(i.name, lookup.as, lists)]
	added := [_lookup_shown(i, row.passed) | some i in array.concat(
		[{"name": _input_name(lookup.path), "value": read.value, "locations": read.locations}],
		array.concat(_lookup_field_inputs(subj, lookup.path), _lookup_parent_key_inputs_in(req, subj, lookup.path)),
	)]
}

_lookup_unmarked(row) := object.union(row, object.filter(
	{
		"message": _m_aliased(object.get(row, "message", "")),
		"inputs": [object.union(i, {"name": _m_aliased(i.name)}) | some i in row.inputs],
		"failures": _lookup_unmarked_entries(object.get(row, "failures", [])),
	},
	object.keys(row),
))

_lookup_unmarked_entries(es) := [_unmarked_entry(e, [_unmarked_entry(g, [_unmarked_entry(h, _lookup_unmarked_leaves(h.failures)) | some h in g.failures]) | some g in e.failures]) | some e in es]

_lookup_unmarked_leaves(es) := [_unmarked_entry(e, e.failures) | some e in es]

_lookup_failed_row(req, check, read, subj, anchor) := {
	"passed": false,
	"cause": read.cause,
	"message": _m_lookup_text(subj, lookup.path, read),
	"inputs": _anchored_all(_tagged(ins, check, req, subj), anchor),
	"failures": [],
} if {
	lookup := check.items[0]
	read.cause != "satisfied"
	ins := array.concat(
		[{"name": _input_name(lookup.path), "value": null, "locations": read.locations, "outcome": read.cause}],
		array.concat(array.concat(_lookup_key_inputs(lookup.path), _lookup_field_outcomes(subj, lookup.path)), _lookup_parent_key_inputs(subj, lookup.path)),
	)
}

_later_root_key_in(req, check, subj) := key if {
	is_object(object.get(check, "later", null))
	_scoped(req)
	key := _later_root_key(check, subj) with input as _scope_of(req, subj)
} else := _later_root_key(check, subj) if not _scoped(req)

_later_key_failed_in(req, check, key, subj, anchor) := row if {
	_scoped(req)
	row := _later_key_failed_row(req, check, key, subj, anchor) with input as _scope_of(req, subj)
} else := _later_key_failed_row(req, check, key, subj, anchor)

_later_key_failed_row(req, check, key, subj, anchor) := {
	"passed": false,
	"cause": key.cause,
	"message": _m_later_key_text(subj, key.step),
	"inputs": _anchored_all(_tagged(ins, check, req, subj), anchor),
	"failures": [],
} if {
	path := check.later.path
	ins := array.concat(
		[{"name": _for_item_name(check, path), "value": null, "locations": [], "outcome": key.cause}],
		array.concat(array.concat(_lookup_key_inputs(path), _lookup_field_outcomes(subj, path)), _lookup_parent_key_inputs(subj, path)),
	)
}

_lookup_kept(name, _, lists) if {
	some list in lists
	startswith(name, list)
}

_lookup_kept(name, alias, _) if not _lookup_alias_read(name, alias)

_lookup_alias_read(name, alias) if {
	some read in _lookup_read_forms(name)
	_lookup_names_alias(read, alias)
}

_lookup_read_forms(name) := {name} | {substring(name, count(tally), -1) |
	some tally in ["count of ", "sum of "]
	startswith(name, tally)
}

_lookup_names_alias(name, alias) if name == alias

_lookup_names_alias(name, alias) if startswith(name, concat("", [alias, "."]))

_lookup_shown(i, true) := {"name": i.name, "value": i.value, "locations": i.locations}

_lookup_shown(i, false) := {"name": i.name, "value": i.value, "locations": i.locations, "outcome": "usable"}

_lookup_parent_key_inputs_in(req, subj, path) := ins if {
	some seg in path
	_parent_key_step(seg)
	_scoped(req)
	ins := _lookup_parent_key_inputs(subj, path) with input as _scope_of(req, subj)
} else := _lookup_parent_key_inputs(subj, path)

_lookup_parent_key_inputs(subj, path) := [_later_key_input(subj, _name_key_path(seg)) | some seg in path; _parent_key_step(seg)]

_lookup_field_inputs(subj, path) := [_lookup_field_input(subj, seg) | some seg in path; _lookup_field_seg(seg)]

_lookup_field_outcomes(subj, path) := [object.union(_lookup_field_input(subj, seg), {"outcome": _lookup_field_outcome(subj, seg)}) | some seg in path; _lookup_field_seg(seg)]

_lookup_field_seg(seg) if is_string(seg.named_by_field)

_lookup_field_input(subj, seg) := object.remove(_key_path_input(subj, _key_field(seg)), _input_stash_keys)

_lookup_key_inputs(path) := [{"name": _ref_label(r), "value": _ref_shown(r), "locations": _ref_locations(r), "outcome": _lookup_key_outcome(r)} |
	some seg in path
	_is_ref(seg)
	r := seg.ref
]

_lookup_key_outcome(r) := "unusable" if {
	_ref_state(r) == "value"
	not is_string(_ref_read(r))
} else := _outcome_word(_ref_state(r))

_lookup_sorted(ins) := [t[2] | some t in sort({[trim_prefix(i.name, "$"), i.locations, i] | some i in ins})]

_later_lookup_inputs(looked, path) := array.concat(
	[{"name": looked.read.name, "value": null, "locations": looked.read.locations, "outcome": looked.read.cause}],
	keys,
) if {
	subj := object.get(looked.names, "ergo/subject", null)
	fields := _lookup_field_outcomes(subj, path)
	keys := array.concat(array.concat(_lookup_key_inputs(path), fields), [_later_key_input(subj, kp) | some seg in path; kp := _alias_key_path(seg)]) with input as {"ergo/names": looked.names}
}

_later_key_input(subj, kp) := {"name": _m_aliased(i.name), "value": i.value, "locations": i.locations, "outcome": _later_key_outcome(subj, kp)} if i := _path_input(subj, kp)

_later_key_outcome(subj, kp) := "unusable" if {
	_read_state(subj, kp) == "value"
	not is_string(_resolved(subj, kp))
} else := _outcome_word(_read_state(subj, kp))

_lookup_field_outcome(subj, seg) := s if s := _lookup_step_flaw(subj, seg)

else := "usable"
