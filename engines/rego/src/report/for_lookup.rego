package ergo

import rego.v1

_check_row(req, check, flaw, subj, anchor, where) := _looked_up_row(req, check, flaw, subj, anchor, where) if _for_looks_up_first(check)

else := _plain_row(req, inlined, flaw, subj, anchor, object.union(where, {"check": inlined})) if {
	_for_looks_up_later(check)
	inlined := _lookup_inlined(check)
} else := _plain_row(req, check, flaw, subj, anchor, where)

_plain_row(req, check, flaw, subj, anchor, where) := _parted_in(_anchored_row(_outcome(req, check, flaw, subj), anchor, subj, req, check), anchor, where)

_looked_up_row(req, check, flaw, subj, anchor, where) := _lookup_found_row(row, check, read, subj, anchor) if {
	read := _lookup_read(subj, check.items[0].path)
	read.cause == "satisfied"
	rest := _lookup_rest(check)
	row := _second_row(req, rest, flaw, subj, anchor, object.union(where, {"check": rest})) with input as _lookup_input(check, read)
} else := _lookup_failed_row(check, read, subj, anchor) if {
	read := _lookup_read(subj, check.items[0].path)
}

_second_row(req, check, flaw, subj, anchor, where) := _looked_up_last(req, check, flaw, subj, anchor, where) if _for_looks_up_first(check)

else := _plain_row(req, check, flaw, subj, anchor, where)

_looked_up_last(req, check, flaw, subj, anchor, where) := _lookup_found_row(row, check, read, subj, anchor) if {
	read := _lookup_read(subj, check.items[0].path)
	read.cause == "satisfied"
	rest := _lookup_rest(check)
	row := _plain_row(req, rest, flaw, subj, anchor, object.union(where, {"check": rest})) with input as _lookup_input(check, read)
} else := _lookup_failed_row(check, read, subj, anchor) if {
	read := _lookup_read(subj, check.items[0].path)
}

_lookup_input(check, read) := object.union(_lookup_base_input, {"ergo/names": object.union(
	_bound(_for_names, check.items[0].as, read.value, read.locations[0]),
	{"$lookups": {
		"values": object.union(_held_lookups.values, {check.items[0].as: read.value}),
		"ats": object.union(_held_lookups.ats, {check.items[0].as: read.locations[0]}),
	}},
)})

default _lookup_base_input := {}

_lookup_base_input := input

_lookup_found_row(raw, check, read, subj, anchor) := object.union(row, {"inputs": _lookup_sorted(array.concat(kept, _anchored_all(added, anchor)))}) if {
	row := _lookup_unmarked(raw)
	lookup := check.items[0]
	lists := {trim_prefix(_m_aliased(_input_name(item.path)), "$") | some item in array.slice(check.items, 1, count(check.items))}
	kept := [i | some i in row.inputs; _lookup_kept(i.name, lookup.as, lists)]
	added := [_lookup_shown(i, row.passed) | some i in array.concat(
		[{"name": _input_name(lookup.path), "value": read.value, "locations": read.locations}],
		_lookup_field_inputs(subj, lookup.path),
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

_lookup_failed_row(check, read, subj, anchor) := {
	"passed": false,
	"cause": read.cause,
	"message": _m_lookup_text(subj, lookup.path, read),
	"inputs": _anchored_all(ins, anchor),
	"failures": [],
} if {
	lookup := check.items[0]
	read.cause != "satisfied"
	ins := array.concat(
		[{"name": _input_name(lookup.path), "value": null, "locations": read.locations, "outcome": read.cause}],
		array.concat(_lookup_key_inputs(lookup.path), [object.union(i, {"outcome": _lookup_field_outcome(subj, i.name)}) | some i in _lookup_field_inputs(subj, lookup.path)]),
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

_lookup_names_alias(name, alias) if startswith(name, concat("", [alias, "["]))

_lookup_shown(i, true) := {"name": i.name, "value": i.value, "locations": i.locations}

_lookup_shown(i, false) := {"name": i.name, "value": i.value, "locations": i.locations, "outcome": "usable"}

_lookup_field_inputs(subj, path) := [i |
	some seg in path
	f := seg.named_by_field
	is_string(f)
	i := object.remove(_path_input(subj, [f]), _input_stash_keys)
]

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

_lookup_field_outcome(subj, f) := s if s := _lookup_step_flaw(subj, {"named_by_field": f})

else := "usable"
