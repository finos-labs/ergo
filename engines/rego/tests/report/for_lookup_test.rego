package ergo_test

import data.ergo
import rego.v1

test_a_first_lookup_that_finds_nothing_fails_once_with_no_failures_and_lists_the_lookup_then_its_key if {
	check := ergo._s_written_check({"for": "obj named by $params.k as o", "assert": "o.v is 1"})
	read := ergo._lookup_read({"obj": {}}, check.items[0].path) with data.ergo_params as {"k": "b"}
	row := ergo._lookup_failed_row({}, check, read, {"obj": {}}, "/things/0") with data.ergo_params as {"k": "b"}
	row.cause == "absent"
	row.message == "obj named by $params.k is missing"
	row.failures == []
	[i.name | some i in row.inputs] == ["obj named by $params.k", "$params.k"]
	row.inputs[0].locations == ["/things/0/obj"]
}

test_a_first_lookup_that_fails_lists_a_key_field_that_isnt_text_as_unusable if {
	check := ergo._s_written_check({"for": "obj named by k as o", "assert": "o.v is 1"})
	read := ergo._lookup_read({"obj": {}, "k": 3}, check.items[0].path)
	row := ergo._lookup_failed_row({}, check, read, {"obj": {}, "k": 3}, "/things/0")
	row.cause == "unusable"
	[[i.name, i.outcome] | some i in row.inputs] == [["obj named by k", "unusable"], ["k", "unusable"]]
}

test_a_first_lookup_keeps_no_read_of_its_alias_in_the_row_but_keeps_the_list_a_later_item_walks if {
	ergo._lookup_kept("age", "limit", set())
	not ergo._lookup_kept("limit.days", "limit", set())
	not ergo._lookup_kept("limit", "limit", set())
	ergo._lookup_kept("e.hosts[]", "e", {"e.hosts"})
}

test_a_first_lookup_keeps_no_count_or_sum_read_through_its_alias if {
	not ergo._lookup_kept("count of limit.xs", "limit", set())
	not ergo._lookup_kept("sum of limit.xs", "limit", set())
	ergo._lookup_kept("count of limits.xs", "limit", set())
}

test_a_first_lookup_reads_a_parent_subjects_field_as_an_assert_line_does if {
	path := ["$build", "cfg", {"ref": ["$$params", "env"]}]
	read := ergo._lookup_read_in({}, {"n": 3}, path) with data.ergo_parent as {"build": {"cfg": {"prod": {"min": 2}}}} with data.ergo_params as {"env": "prod"}
	read.cause == "satisfied"
	read.value == {"min": 2}
}

test_a_first_lookup_that_fails_on_a_parent_subjects_field_says_what_an_assert_line_says if {
	check := {"items": [{"q": "lookup", "as": "c", "path": ["$build", "cfg", {"ref": ["$$params", "env"]}]}]}
	read := {"cause": "null", "value": null, "locations": ["/builds/0/cfg"]}
	row := ergo._lookup_failed_in({}, check, read, {"n": 3}, "/builds/0/arts/0") with data.ergo_parent as {"build": {"cfg": null}} with data.ergo_params as {"env": "qa"}
	row.message == "build.cfg is null"
	row.cause == "null"
}

_part_marker := `${"alias":"p","n":1,"of":null,"old":false}`

_part_req := {"subject": "thing", "ergo/fixed": {"each_step": [], "has_parts": true, "mark": set(), "names_subject": true, "scoped": true, "tagging": true}}

_part_sentences := {"parts": {"thing": {"p": {"from": {"path": ["att"], "text": "att"}, "identified_by": null, "problems": []}}}}

test_a_first_lookup_through_a_part_tags_its_entry_with_the_part_as_an_assert_line_does if {
	check := {"op": "for", "items": [{"q": "lookup", "as": "o", "path": [_part_marker, "att", {"ref": ["$$params", "k"]}]}], "checks": [], "assertions": []}
	subj := {"att": {"b": {"v": 1}}}
	found := ergo._lookup_found_row(_part_req, {"passed": true, "inputs": []}, check, {"cause": "satisfied", "value": {"v": 1}, "locations": ["~~/att/b"]}, subj, "/things/0") with data.ergo_subject_sentences as _part_sentences with data.ergo_params as {"k": "b"}
	[i.part | some i in found.inputs] == [{"id": null, "name": "p"}]
	failed := ergo._lookup_failed_row(_part_req, check, {"cause": "absent", "value": null, "locations": ["~~/att"]}, {"att": {}}, "/things/0") with data.ergo_subject_sentences as _part_sentences with data.ergo_params as {"k": "b"}
	[i.part | some i in failed.inputs; i.name == "p named by $params.k"] == [{"id": null, "name": "p"}]
}

test_a_first_lookup_of_a_requirement_without_parents_or_parts_reads_and_fails_on_the_subject_alone if {
	check := ergo._s_written_check({"for": "obj named by $params.k as o", "assert": "o.v is 1"})
	found := ergo._lookup_read_in({}, {"obj": {"b": {"v": 1}}}, check.items[0].path) with data.ergo_params as {"k": "b"}
	found.value == {"v": 1}
	read := ergo._lookup_read_in({}, {"obj": {}}, check.items[0].path) with data.ergo_params as {"k": "b"}
	row := ergo._lookup_failed_in({}, check, read, {"obj": {}}, "/things/0") with data.ergo_params as {"k": "b"}
	row.message == "obj named by $params.k is missing"
}

_marked_leaf := {"name": "\u0002o.v", "message": "\u0002o.v is 2", "inputs": [{"name": "\u0002o.v"}], "failures": []}

_nested(e) := {"name": "e", "message": "", "inputs": [], "failures": [e]}

test_a_first_lookup_takes_the_alias_marker_out_of_every_entry_at_every_level if {
	row := ergo._lookup_unmarked({"message": "", "inputs": [], "failures": [_nested(_nested(_nested(_marked_leaf)))]})
	deep := row.failures[0].failures[0].failures[0].failures[0]
	[deep.name, deep.message, deep.inputs[0].name] == ["o.v", "o.v is 2", "o.v"]
}

_later_looked(f, line, params) := looked if {
	path := ergo._s_written_check({"for": line, "assert": "r.v is 1"}).later.path
	names := ergo._bound({}, "f", f, "/f/0")
	read := object.union(ergo._lookup_read({}, path), {"name": "L"}) with input as {"ergo/names": names} with data.ergo_params as params
	looked := {"read": read, "names": names}
}

_later_entry_ins(f, line, params) := ins if {
	looked := _later_looked(f, line, params)
	ins := ergo._later_lookup_inputs(looked, ergo._s_written_check({"for": line, "assert": "r.v is 1"}).later.path) with data.ergo_params as params
}

test_a_later_lookup_that_fails_lists_the_lookup_then_its_key_read_in_the_alias if {
	line := "every findings as f, f.refs named by f.k as r"
	_later_entry_ins({"k": "a", "refs": {}}, line, {}) == [
		{"name": "L", "value": null, "locations": ["/f/0/refs"], "outcome": "absent"},
		{"name": "f.k", "value": "a", "locations": ["/f/0/k"], "outcome": "usable"},
	]
	_later_entry_ins({"k": 3, "refs": {}}, line, {})[1] == {"name": "f.k", "value": 3, "locations": ["/f/0/k"], "outcome": "unusable"}
	_later_entry_ins({"k": null, "refs": {}}, line, {})[1] == {"name": "f.k", "value": null, "locations": ["/f/0/k"], "outcome": "null"}
	_later_entry_ins({"refs": {}}, line, {})[1] == {"name": "f.k", "value": null, "locations": ["/f/0"], "outcome": "absent"}
}

test_a_later_lookup_that_fails_lists_a_key_from_the_params_as_a_first_lookup_does if {
	ins := _later_entry_ins({"refs": {}}, "every findings as f, f.refs named by $params.w as r", {"w": 3})
	ins[1] == {"name": "$params.w", "value": 3, "locations": ["$params:/w"], "outcome": "unusable"}
	count(ins) == 2
}

test_a_later_lookup_that_fails_lists_a_key_that_is_a_field_of_the_subject_as_the_rule_says if {
	path := ergo._s_written_check({"for": "every findings as f, f.refs named by pick as r", "assert": "r.v is 1"}).later.path
	names := object.union(ergo._bound({}, "f", {"refs": {}}, "/f/0"), {"ergo/subject": {"pick": 3}})
	read := object.union(ergo._lookup_read({"pick": 3}, path), {"name": "L"}) with input as {"ergo/names": names}
	ins := ergo._later_lookup_inputs({"read": read, "names": names}, path)
	[[i.name, i.value, i.outcome] | some i in ins] == [["L", null, "unusable"], ["pick", 3, "unusable"]]
}

test_a_later_lookup_item_says_what_its_lookup_found_and_lists_its_inputs if {
	looked := _later_looked({"refs": {}}, "every findings as f, f.refs named by f.k as r", {})
	check := ergo._s_written_check({"for": "every findings as f, f.refs named by f.k as r", "assert": "r.v is 1"})
	f := {"item": "item 1 of findings", "cause": "absent", "value": {"refs": {}}, "locations": ["/f/0"], "ergo/looked": looked}
	e := ergo._for_walk_entry_of(f, {"walk": ["x"], "inner": []}, "", [], [], {"check": check})
	e.message == "f.k is missing"
	e.kind == "item"
	e.cause == "absent"
	e.value == {"refs": {}}
	e.locations == ["/f/0"]
	[i.name | some i in e.inputs] == ["L", "f.k"]
	e.failures == []
}

test_a_later_lookup_item_tags_its_lookup_with_the_part_the_row_tags_it_with if {
	e := {"inputs": [{"name": "cfg named by f.k"}, {"name": "f.k"}]}
	ins := [{"name": "cfg named by f.k", "part": {"id": null, "name": "cfg"}}]
	ergo._for_looked_parts(e, {"ergo/looked": {}}, ins).inputs == [{"name": "cfg named by f.k", "part": {"id": null, "name": "cfg"}}, {"name": "f.k"}]
	ergo._for_looked_parts(e, {}, ins) == e
}

_two_lookups := ergo._s_written_check({"for": "$params.envs named by env as e, e.hosts named by host as h", "assert": "h.up is true"})

test_a_second_lookup_that_finds_nothing_fails_the_row_as_a_first_lookup_does_and_names_that_lookup if {
	params := {"envs": {"prod": {"hosts": {"h1": {"up": true}}}}}
	row := ergo._looked_up_row({}, _two_lookups, null, {"env": "prod", "host": "h9"}, "/things/0", {}) with input as {"ergo/names": {}} with data.ergo_params as params
	row.cause == "absent"
	row.message == "e.hosts named by host is missing"
	row.failures == []
	[[i.name, i.outcome] | some i in row.inputs] == [["e.hosts named by host", "absent"], ["env", "usable"], ["host", "usable"], ["$params.envs named by env", "usable"]]
}

_later_key_row(line, subj, params) := row if {
	row := ergo._check_row({}, ergo._s_written_check({"for": line, "assert": "att is 1"}), null, subj, "/things/0", {}) with data.ergo_params as params with input as {"ergo/names": {"ergo/subject": subj}}
}

test_a_later_lookup_whose_key_reads_no_alias_fails_once_on_the_key_before_any_item_even_on_an_empty_list if {
	line := "every ss, if any, as s, s.atts named by $params.b as att"
	row := _later_key_row(line, {"ss": []}, {})
	row.cause == "absent"
	row.message == "$params.b is missing"
	row.failures == []
	row.inputs == [
		{"name": "s.atts named by $params.b", "value": null, "locations": [], "outcome": "absent"},
		{"name": "$params.b", "value": null, "locations": ["$params:"], "outcome": "absent"},
	]
	_later_key_row(line, {"ss": [{"atts": {"k": 1}}, {"atts": {"k": 1}}]}, {}) == row
	unusable := _later_key_row(line, {"ss": []}, {"b": 5})
	[unusable.cause, unusable.message] == ["unusable", "$params.b is 5, which isn't text"]
	_later_key_row(line, {"ss": []}, {"b": null}).message == "$params.b is null"
}

test_a_later_lookup_whose_key_is_a_field_of_the_subject_fails_once_on_that_field_before_any_item if {
	row := _later_key_row("every ss, if any, as s, s.atts named by b as att", {"ss": [], "b": 3}, {})
	[row.cause, row.message, row.failures] == ["unusable", "b is 3, which isn't text", []]
	row.inputs[1] == {"name": "b", "value": 3, "locations": ["/things/0/b"], "outcome": "unusable"}
}

test_a_later_lookup_whose_key_reads_the_first_alias_is_still_read_for_each_item if {
	row := _later_key_row("every ss, if any, as s, $params.m named by s.k as att", {"ss": []}, {})
	row.cause == "satisfied"
}

test_a_later_lookup_whose_key_reads_params_that_arent_an_object_fails_once_on_the_params_as_a_first_lookup_does if {
	row := _later_key_row("every ss, if any, as s, s.atts named by $params.b as att", {"ss": []}, [1]) with data.ergo_unreadable as [{"name": "$params", "value": ["not an object"]}]
	[row.cause, row.message, row.failures] == ["unusable", "$params is [1], which isn't an object", []]
	row.inputs == [
		{"name": "s.atts named by $params.b", "value": null, "locations": [], "outcome": "unusable"},
		{"name": "$params.b", "value": null, "locations": ["$params:"], "outcome": "unusable"},
	]
}

test_a_lookups_key_of_more_than_one_name_from_a_field_has_the_outcome_of_its_read if {
	path := ["$$params", "limits", {"named_by_field": "severity", "steps": ["z"]}]
	[[i.name, i.outcome] | some i in ergo._lookup_field_outcomes({"severity": {"z": 3}}, path)] == [["severity.z", "unusable"]]
	[[i.name, i.outcome] | some i in ergo._lookup_field_outcomes({"severity": {"z": "high"}}, path)] == [["severity.z", "usable"]]
	[[i.name, i.outcome] | some i in ergo._lookup_field_outcomes({"severity": {"z": null}}, path)] == [["severity.z", "null"]]
	[[i.name, i.outcome] | some i in ergo._lookup_field_outcomes({"k": 3}, ["$$params", "m", {"named_by_field": "k"}])] == [["k", "unusable"]]
}

test_a_later_lookups_key_from_a_parent_that_cant_be_read_fails_the_row_once_and_names_the_key if {
	key := {"named_by": "build", "steps": ["key"]}
	check := {"op": "for", "items": [{"as": "x", "path": ["xs"], "q": "every"}], "later": {"as": "c", "path": ["$x", "m", key], "q": "lookup"}, "checks": []}
	row := ergo._later_key_failed_row({}, check, {"step": key, "cause": "absent"}, {"xs": []}, "") with input as {"ergo/names": {"build": {}}} with data.ergo_parent as {"build": "build"}
	row.message == "build.key is missing"
	[[i.name, i.outcome] | some i in row.inputs] == [["x.m named by build.key", "absent"], ["build.key", "absent"]]
}

test_a_later_lookups_key_from_a_parent_is_read_in_the_scope_of_the_row if {
	key := {"named_by": "build", "steps": ["key"]}
	check := {"later": {"path": ["$x", "m", key]}}
	ergo._later_root_key_in({}, check, {}) == {"step": key, "cause": "absent"} with ergo._scoped as true with ergo._scope_of as {"ergo/names": {"build": {}}} with data.ergo_parent as {"build": "build"}
	not ergo._later_root_key_in({}, check, {}) with ergo._scoped as true with ergo._scope_of as {"ergo/names": {"build": {"key": "a"}}} with data.ergo_parent as {"build": "build"}
}

test_a_first_lookup_lists_its_key_from_a_parent_whether_it_finds_an_entry_or_not if {
	key := {"named_by": "build", "steps": ["k"]}
	check := {"op": "for", "items": [{"as": "l", "path": ["$$params", "lim", key], "q": "lookup"}], "checks": []}
	names := {"ergo/names": {"build": {"k": "a"}}}
	failed := ergo._lookup_failed_row({}, check, {"cause": "null", "value": null, "locations": ["$params:/lim/a"]}, {}, "") with input as names with data.ergo_parent as names["ergo/names"]
	[[i.name, i.value, i.outcome] | some i in failed.inputs] == [["$params.lim named by build.k", null, "null"], ["build.k", "a", "usable"]]
	found := ergo._lookup_found_row({}, {"passed": true, "inputs": []}, check, {"cause": "satisfied", "value": {"d": 1}, "locations": ["$params:/lim/a"]}, {}, "") with input as names with data.ergo_parent as names["ergo/names"]
	[[i.name, i.value] | some i in found.inputs] == [["build.k", "a"], ["$params.lim named by build.k", {"d": 1}]]
}

test_a_first_lookup_that_finds_an_entry_reads_its_key_from_a_parent_in_the_scope_of_the_row if {
	key := {"named_by": "build", "steps": ["k"]}
	check := {"op": "for", "items": [{"as": "l", "path": ["$$params", "lim", key], "q": "lookup"}], "checks": []}
	found := ergo._lookup_found_row({}, {"passed": true, "inputs": []}, check, {"cause": "satisfied", "value": {"d": 1}, "locations": ["$params:/lim/a"]}, {}, "") with input as {"ergo/names": {}} with ergo._scoped as true with ergo._scope_of as {"ergo/names": {"build": {"k": "a"}}} with data.ergo_parent as {"build": "build"}
	[[i.name, i.value] | some i in found.inputs] == [["build.k", "a"], ["$params.lim named by build.k", {"d": 1}]]
}

_free_line_row(line, subj, params) := row if {
	written := {"for": line, "assert": ["v is 1", "z.y is 1"]}
	check := ergo._s_written_check(written)
	row := ergo._check_row({}, check, "", subj, "/things/0", ergo._where("s", "c", check)) with data.ergo_params as params
		with input as {"ergo/names": {"ergo/subject": subj}}
		with data.ergo_written as {"s": {"checks": {"c": written}}}
}

_later_null_key := "every ss as s, s.m named by $params.k as v"

_first_null_key := "$params.m named by $params.k as v, every ss as s"

_free_line_rows := [
	[_later_null_key, {"z": "text", "ss": [{"m": {"a": 1}}]}, {"k": null}, "unusable", `z is "text", which isn't an object; $params.k is null`, "s.m named by $params.k"],
	[_later_null_key, {"z": "text", "ss": [{"m": {"a": 1}}]}, {}, "unusable", `z is "text", which isn't an object; $params.k is missing`, "s.m named by $params.k"],
	[_later_null_key, {"z": {"y": 2}, "ss": [{"m": {"a": 1}}]}, {"k": null}, "null", "z.y is 2; $params.k is null", "s.m named by $params.k"],
	["every ss, if any, as s, s.m named by $params.k as v", {"z": "text", "ss": []}, {"k": null}, "unusable", `z is "text", which isn't an object; $params.k is null`, "s.m named by $params.k"],
	[_first_null_key, {"z": "text", "ss": [{"m": {"a": 1}}]}, {"m": {"a": 1}, "k": null}, "unusable", `z is "text", which isn't an object; $params.k is null`, "$params.m named by $params.k"],
	[_first_null_key, {"z": {"y": 2}, "ss": [{"m": {"a": 1}}]}, {"m": {"a": 1}, "k": null}, "null", "z.y is 2; $params.k is null", "$params.m named by $params.k"],
]

test_a_lookup_whose_key_cant_be_read_still_says_each_sentence_that_reads_no_alias_and_takes_the_worst_cause if {
	every t in _free_line_rows {
		row := _free_line_row(t[0], t[1], t[2])
		row.cause == t[3]
		row.message == t[4]
		[i.name | some i in row.inputs] == ["$params.k", t[5], "z.y"]
		[[e.kind, e.name, e.locations] | some e in row.failures] == [["assertion", "z.y is 1", ["$policy:/requirements/s/checks/c/assert/1"]]]
	}
}

test_a_lookup_whose_key_cant_be_read_says_only_the_key_but_lists_what_a_passing_sentence_that_reads_no_alias_read if {
	every t in [[_later_null_key, {"k": null}, "s.m named by $params.k"], [_first_null_key, {"m": {"a": 1}, "k": null}, "$params.m named by $params.k"]] {
		row := _free_line_row(t[0], {"z": {"y": 1}, "ss": [{"m": {"a": 1}}]}, t[1])
		row.cause == "null"
		row.message == "$params.k is null"
		row.failures == []
		[[i.name, i.outcome] | some i in row.inputs] == [["$params.k", "null"], [t[2], "null"], ["z.y", "usable"]]
	}
}

test_a_lookup_whose_key_cant_be_read_because_the_params_arent_an_object_says_no_sentence_beside_it if {
	written := {"for": _later_null_key, "assert": ["v is 1", "z.y is 1"]}
	check := ergo._s_written_check(written)
	subj := {"z": "text", "ss": [{"m": {"a": 1}}]}
	ergo._free_rows({}, check, "unusable", subj, "/things/0", ergo._where("s", "c", check)) == [] with input as {"ergo/names": {"ergo/subject": subj}}
		with data.ergo_written as {"s": {"checks": {"c": written}}}
}

test_a_lookup_row_that_says_a_sentence_reading_no_alias_sorts_all_its_inputs_by_name if {
	row := {"passed": false, "cause": "null", "message": "$params.k is null", "failures": [], "inputs": [
		{"name": "s.m named by $params.k", "value": null, "locations": [], "outcome": "null"},
		{"name": "$params.k", "value": null, "locations": ["$params:/k"], "outcome": "null"},
	]}
	free := {"passed": false, "cause": "value", "message": "c.y is 2", "failures": [], "inputs": [{"name": "c.y", "value": 2, "locations": ["/things/0/c/y"], "outcome": "usable"}]}
	[i.name | some i in ergo._with_free_rows(row, [free]).inputs] == ["c.y", "$params.k", "s.m named by $params.k"]
}
