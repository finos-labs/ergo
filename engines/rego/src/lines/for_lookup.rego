package ergo

import rego.v1

_for_looks_up_first(check) if {
	check.op == "for"
	check.items[0].q == "lookup"
}

_later_root_key(check, subj) := {"step": seg, "cause": cause} if {
	some seg in check.later.path
	cause := _later_root_key_flaw(subj, seg)
}

_later_root_key_flaw(_, seg) := _ref_step_flaw(seg) if seg.ref[0] in {"$$params", "$$input"}

_later_root_key_flaw(subj, seg) := _lookup_step_flaw(subj, seg) if is_string(seg.named_by_field)

_later_root_key_flaw(subj, seg) := _lookup_step_flaw(subj, seg) if _parent_key_step(seg)

_lookup_read(subj, path) := {"cause": "unusable", "value": null, "locations": ["$params:"]} if {
	path[0] == "$$params"
	_params_not_an_object
} else := {"cause": _worst_of(((flaws | _lookup_before_unfit(subj, path)) | (_lookup_before_gone(subj, path) - {"not_an_object"}))), "value": null, "locations": _path_input(subj, _lookup_before_key(path)).locations} if {
	flaws := {f | some seg in path; f := _ref_step_flaw(seg)}
	count(flaws) > 0
} else := {"cause": _worst_of(((flaws | _lookup_before_unfit(subj, path)) | _lookup_before_gone(subj, path))), "value": null, "locations": _path_input(subj, _lookup_before_key(path)).locations} if {
	flaws := {f | some seg in path; _alias_key_path(seg); f := _lookup_step_flaw(subj, seg)}
	count(flaws) > 0
} else := {"cause": _read_state(subj, before), "value": null, "locations": _path_input(subj, before).locations} if {
	before := _lookup_before_key(path)
	_read_state(subj, before) != "value"
} else := {"cause": _worst_of(flaws | _lookup_before_unfit(subj, path)), "value": null, "locations": _path_input(subj, _lookup_before_key(path)).locations} if {
	flaws := {f | some seg in path; f := _lookup_step_flaw(subj, seg)}
	count(flaws) > 0
} else := {"cause": "satisfied", "value": i.value, "locations": i.locations} if {
	_read_state(subj, path) == "value"
	i := _path_input(subj, path)
} else := {"cause": _read_state(subj, path), "value": null, "locations": _path_input(subj, path).locations}

_lookup_before_unfit(subj, path) := {"unusable"} if {
	before := _lookup_before_key(path)
	_read_state(subj, before) == "value"
	not is_object(_resolved(subj, before))
} else := set()

_lookup_before_gone(subj, path) := {s} if {
	s := _read_state(subj, _lookup_before_key(path))
	s != "value"
} else := set()

_lookup_key_unread(_, path) if {
	some seg in path
	_ref_step_flaw(seg)
}

_lookup_key_unread(subj, path) if {
	some seg in path
	_lookup_step_flaw(subj, seg)
}

_lookup_before_key(path) := array.slice(path, 0, min({i | some i, seg in path; is_object(seg)}))

_lookup_step_flaw(subj, seg) := s if {
	_field_step(seg)
	_fk_steps(seg) != []
	s := _fk_state(_fb(subj, seg), seg)
	s != "value"
} else := "unusable" if {
	f := seg.named_by_field
	is_string(f)
	_fk_steps(seg) == []
	_read_state(subj, [f]) == "value"
	not is_string(_resolved(subj, [f]))
} else := s if {
	f := seg.named_by_field
	is_string(f)
	_fk_steps(seg) == []
	s := _read_state(subj, [f])
	s != "value"
} else := "unusable" if {
	kp := _alias_key_path(seg)
	_read_state(subj, kp) == "value"
	not is_string(_resolved(subj, kp))
} else := s if {
	kp := _alias_key_path(seg)
	s := _read_state(subj, kp)
	s != "value"
}

_alias_key_path(seg) := [concat("", ["$", seg.named_by])] if {
	_name_step(seg)
	not _name_path_step(seg)
}

_alias_key_path(seg) := _name_key_path(seg) if _name_path_step(seg)

_lookup_rest(check) := object.union(check, {"items": array.slice(check.items, 1, count(check.items))}) if count(check.items) > 1

else := object.union(check.checks[0], {"expression": check.assertions[0]}) if count(check.checks) == 1

else := {"op": "all_of", "checks": check.checks, "assertions": check.assertions, "expression": concat(" and ", check.assertions)}

default _held_lookups := {"values": {}, "ats": {}}

_held_lookups := input["ergo/names"]["$lookups"]
