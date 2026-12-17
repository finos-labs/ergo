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
