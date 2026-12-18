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
