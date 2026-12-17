package ergo

import rego.v1

_for_looks_up_first(check) if {
	check.op == "for"
	check.items[0].q == "lookup"
}

_for_looks_up_later(check) if {
	check.op == "for"
	count(check.items) == 2
	check.items[0].q != "lookup"
	check.items[1].q == "lookup"
}

_lookup_inlined(check) := object.union(check, {
	"items": [check.items[0]],
	"checks": json.unmarshal(replace(replace(json.marshal(check.checks), whole, p), start, concat("", [substring(p, 0, count(p) - 1), ","]))),
}) if {
	lookup := check.items[1]
	whole := concat("", [`["$`, lookup.as, `"]`])
	start := concat("", [`["$`, lookup.as, `",`])
	p := json.marshal(lookup.path)
}

_lookup_read(subj, path) := {"cause": _worst_of(flaws), "value": null, "locations": []} if {
	flaws := {f | some seg in path; f := _ref_step_flaw(seg)}
	count(flaws) > 0
} else := {"cause": _read_state(subj, before), "value": null, "locations": _path_input(subj, before).locations} if {
	before := _lookup_before_key(path)
	_read_state(subj, before) != "value"
} else := {"cause": _worst_of(flaws), "value": null, "locations": []} if {
	flaws := {f | some seg in path; f := _lookup_step_flaw(subj, seg)}
	count(flaws) > 0
} else := {"cause": "satisfied", "value": i.value, "locations": i.locations} if {
	_read_state(subj, path) == "value"
	i := _path_input(subj, path)
} else := {"cause": _read_state(subj, path), "value": null, "locations": _path_input(subj, path).locations}

_lookup_before_key(path) := array.slice(path, 0, min({i | some i, seg in path; is_object(seg)}))

_lookup_step_flaw(_, seg) := f if f := _ref_step_flaw(seg)

_lookup_step_flaw(subj, seg) := "unusable" if {
	f := seg.named_by_field
	is_string(f)
	_read_state(subj, [f]) == "value"
	not is_string(_resolved(subj, [f]))
} else := s if {
	f := seg.named_by_field
	is_string(f)
	s := _read_state(subj, [f])
	s != "value"
}

_lookup_rest(check) := object.union(check, {"items": array.slice(check.items, 1, count(check.items))}) if count(check.items) > 1

else := object.union(check.checks[0], {"expression": check.assertions[0]}) if count(check.checks) == 1

else := {"op": "all_of", "checks": check.checks, "assertions": check.assertions, "expression": concat(" and ", check.assertions)}

default _held_lookups := {"values": {}, "ats": {}}

_held_lookups := input["ergo/names"]["$lookups"]
