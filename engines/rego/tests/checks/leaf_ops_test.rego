package ergo_test

import data.ergo
import rego.v1

test_is_null_passes_on_a_path_that_meets_null_before_its_end_because_the_path_ends_null if {
	check := {"op": "equals", "path": ["m", "n"], "value": null}
	ergo._leaf_op_passed("equals", check, {"m": null})
	ergo._leaf_op_passed("equals", {"op": "equals", "path": ["a", "m", "n"], "value": null}, {"a": {"m": null}})
	not ergo._leaf_op_passed("equals", check, {"m": {}})
	not ergo._leaf_op_passed("equals", check, {})
	not ergo._leaf_op_passed("equals", check, {"m": 3})
	not ergo._leaf_op_passed("equals", object.union(check, {"value": 1}), {"m": null})
}

test_is_null_fails_when_a_named_by_key_read_from_a_field_is_null_because_the_field_cant_be_read if {
	subj := {"o": {"a": 1}, "m": null, "k": null}
	every path in [["o", {"named_by_field": "k"}], ["m", {"named_by_field": "k"}], ["m", "n", {"named_by_field": "k"}]] {
		not ergo._leaf_op_passed("equals", {"op": "equals", "path": path, "value": null}, subj)
	}
	ergo._leaf_op_passed("equals", {"op": "equals", "path": ["m", "n", {"named_by_field": "k"}], "value": null}, {"m": null, "k": "a"})
}

test_is_null_fails_when_a_named_by_key_read_from_a_ref_is_null_because_the_key_cant_be_read if {
	subj := {"o": {"a": 1}, "m": null}
	every path in [["o", {"ref": ["$$params", "i"]}], ["m", {"ref": ["$$params", "i"]}], ["m", "n", {"ref": ["$$params", "i"]}]] {
		not ergo._leaf_op_passed("equals", {"op": "equals", "path": path, "value": null}, subj) with data.ergo_params as {"i": null}
	}
	ergo._leaf_op_passed("equals", {"op": "equals", "path": ["m", "n", {"ref": ["$$params", "i"]}], "value": null}, subj) with data.ergo_params as {"i": "a"}
}

test_is_null_fails_when_a_named_by_key_read_from_an_alias_is_null_because_the_key_cant_be_read if {
	subj := {"o": {"a": 1}, "m": null}
	every path in [["o", {"named_by": "x"}], ["m", {"named_by": "x"}], ["m", "n", {"named_by": "x"}]] {
		not ergo._leaf_op_passed("equals", {"op": "equals", "path": path, "value": null}, subj) with input as {"ergo/names": {"x": null}}
	}
	ergo._leaf_op_passed("equals", {"op": "equals", "path": ["m", "n", {"named_by": "x"}], "value": null}, subj) with input as {"ergo/names": {"x": "a"}}
}

test_rfc3339_gate_accepts_valid_timestamps if {
	every ts in [
		"2024-01-01T00:00:00Z",
		"2024-06-30T23:59:59.999999999Z",
		"2024-06-30T12:00:00+02:00",
		"2024-06-30T12:00:00-05:30",
	] {
		ergo._rfc3339_shaped(ts)
	}
}

test_rfc3339_gate_rejects_everything_else if {
	every ts in [
		"yesterday",
		"",
		"2024-01-01",
		"2024-01-01T00:00:00z",
		"2024-01-01t00:00:00Z",
		"2024-02-30T00:00:00Z",
		"1677-12-31T23:59:59Z",
		"2262-01-01T00:00:00Z",
		"2024-13-01T00:00:00Z",
		"2024-00-01T00:00:00Z",
		"2024-01-32T00:00:00Z",
		"2024-01-01T24:00:00Z",
		"2024-01-01T00:60:00Z",
		"2024-12-31T23:59:60Z",
		"2024-01-01T00:00:00",
		"2024-01-01T00:00:00+24:00",
		"24-01-01T00:00:00Z",
		1753600000,
		null,
		true,
		["2024-01-01T00:00:00Z"],
	] {
		not ergo._rfc3339_shaped(ts)
	}
}

test_starts_with_only_ever_compares_two_strings_even_through_leaf_passed if {
	not ergo._leaf_passed({"op": "compare_time", "left": ["n"], "cmp": "starts_with", "right": ["m"]}, {"n": 15, "m": 1})
	not ergo._leaf_passed({"op": "compare_time", "left": ["n"], "cmp": "ends_with", "right": ["m"]}, {"n": 15, "m": 1})
}

test_a_list_comparison_only_ever_passes_on_values_of_the_type_it_reads_even_through_leaf_passed if {
	every cmp in ["in", "not_in", "includes", "excludes", "includes_all", "excludes_all", "matches_any", "not_matches_any"] {
		not ergo._leaf_passed({"op": "compare_time", "left": ["n"], "cmp": cmp, "right": ["m"]}, {"n": 15, "m": 1})
	}
	not ergo._leaf_passed({"op": "compare", "left": ["x"], "cmp": "matches_any", "right": ["y"]}, {"x": "a", "y": ["("]})
	not ergo._leaf_passed({"op": "compare", "left": ["x"], "cmp": "not_matches_any", "right": ["y"]}, {"x": "a", "y": ["(", "^b"]})
	not ergo._leaf_passed({"op": "compare", "left": ["x"], "cmp": "includes_all", "right": ["y"]}, {"x": ["a"], "y": []})
}

test_is_ignoring_case_compares_the_prepared_texts if {
	is := {"op": "compare", "left": ["x"], "cmp": "eq", "right": {"literal": "in progress"}, "ignoring": "case and surrounding spaces"}
	ergo._leaf_passed(is, {"x": "  IN Progress "})
	not ergo._leaf_passed(is, {"x": "done"})
	is_not := object.union(is, {"cmp": "ne"})
	not ergo._leaf_passed(is_not, {"x": "In Progress"})
	ergo._leaf_passed(is_not, {"x": "done"})
	case_only := {"op": "compare", "left": ["x"], "cmp": "eq", "right": ["y"], "ignoring": "case"}
	ergo._leaf_passed(case_only, {"x": "A", "y": "a"})
	not ergo._leaf_passed(case_only, {"x": " A", "y": "a"})
}

test_is_ignoring_case_fails_as_unusable_on_a_value_that_isnt_text_on_either_side if {
	every cmp in ["eq", "ne"] {
		check := {"op": "compare", "left": ["x"], "cmp": cmp, "right": ["y"], "ignoring": "case"}
		every subj in [{"x": 3, "y": "3"}, {"x": "3", "y": 3}, {"x": ["a"], "y": "a"}, {"x": "a", "y": {"a": 1}}] {
			not ergo._leaf_passed(check, subj)
			ergo._unusable_states(check, subj) == {"unusable"}
		}
	}
}

test_starts_with_ends_with_and_is_alphabetically_ignoring_the_words_compare_the_prepared_texts if {
	every row in [
		["starts_with", "  Release/2.1", "release/", "case and surrounding spaces", true],
		["starts_with", "  Release/2.1", "release/", "case", false],
		["starts_with", "release/2.1", "release ", "surrounding spaces", true],
		["ends_with", "Release/2.1 ", "/2.1", "surrounding spaces", true],
		["not_starts_with", "Release", "rel", "case", false],
		["not_ends_with", "Release", "SE", "case", false],
		["alphabetically_before", "apple", "Banana", "case", true],
		["alphabetically_before", "apple", "APPLE", "case", false],
		["alphabetically_lte", "apple", "APPLE", "case", true],
		["alphabetically_gte", " b", "A", "surrounding spaces", true],
		["alphabetically_after", "_x", "Ab", "case", false],
	] {
		check := {"op": "compare", "left": ["x"], "cmp": row[0], "right": {"literal": row[2]}, "ignoring": row[3]}
		ergo._leaf_passed(check, {"x": row[1]}) == row[4]
	}
}

test_starts_with_and_is_alphabetically_ignoring_the_words_fail_as_unusable_on_a_value_that_isnt_text_on_either_side if {
	every cmp in ["starts_with", "not_ends_with", "alphabetically_before", "alphabetically_gte"] {
		check := {"op": "compare", "left": ["x"], "cmp": cmp, "right": ["y"], "ignoring": "case"}
		every subj in [{"x": 3, "y": "3"}, {"x": "3", "y": 3}, {"x": ["a"], "y": "a"}, {"x": "a", "y": {"a": 1}}] {
			not ergo._leaf_passed(check, subj)
			ergo._unusable_states(check, subj) == {"unusable"}
		}
	}
}

test_contains_and_the_contains_of_phrases_ignoring_the_words_compare_each_prepared_item_with_each_prepared_value if {
	labels := {"labels": ["Bug", "  WIP"]}
	every row in [
		[{"op": "includes", "value": "bug", "ignoring": "case"}, true],
		[{"op": "includes", "value": " bug ", "ignoring": "surrounding spaces"}, false],
		[{"op": "excludes", "value": "wip", "ignoring": "case and surrounding spaces"}, false],
		[{"op": "excludes", "value": "wip", "ignoring": "case"}, true],
		[{"op": "includes", "values": ["BUG", "wip"], "ignoring": "case and surrounding spaces"}, true],
		[{"op": "includes", "values": ["BUG", "wip"], "ignoring": "case"}, false],
		[{"op": "excludes", "values": ["WIP"], "ignoring": "case"}, true],
		[{"op": "includes_some", "values": ["x", "WIP "], "ignoring": "surrounding spaces"}, true],
		[{"op": "not_includes_all", "values": ["bug", "wip"], "ignoring": "case and surrounding spaces"}, false],
	] {
		ergo._leaf_passed(object.union({"path": ["labels"]}, row[0]), labels) == row[1]
	}
	every row in [
		["includes", "BUG", true],
		["excludes", "bug", false],
		["includes_all", ["bug", " wip"], true],
		["excludes_all", ["x"], true],
		["includes_some", ["x", "WIP"], true],
		["not_includes_all", ["bug", "wip"], false],
	] {
		check := {"op": "compare", "left": ["labels"], "cmp": row[0], "right": ["w"], "ignoring": "case and surrounding spaces"}
		ergo._leaf_passed(check, {"labels": ["Bug", "  WIP"], "w": row[1]}) == row[2]
	}
}

test_contains_ignoring_the_words_never_passes_on_an_item_or_a_value_that_isnt_text if {
	every check in [
		{"op": "includes", "path": ["labels"], "value": "bug", "ignoring": "case"},
		{"op": "excludes", "path": ["labels"], "value": "wip", "ignoring": "case"},
		{"op": "excludes", "path": ["labels"], "values": ["wip"], "ignoring": "case"},
		{"op": "not_includes_all", "path": ["labels"], "values": ["wip"], "ignoring": "case"},
	] {
		every labels in [["bug", null], ["bug", 3], "bug"] {
			not ergo._leaf_passed(check, {"labels": labels})
		}
	}
	every row in [["excludes", 3], ["excludes", ["x"]], ["not_includes_all", ["x", null]], ["excludes_all", []], ["excludes_all", "x"]] {
		check := {"op": "compare", "left": ["labels"], "cmp": row[0], "right": ["w"], "ignoring": "case"}
		not ergo._leaf_passed(check, {"labels": ["bug"], "w": row[1]})
	}
}

test_contains_ignoring_the_words_fails_on_the_worst_item_of_the_list_that_isnt_text if {
	every check in [
		{"op": "includes", "path": ["labels"], "value": "bug", "ignoring": "case"},
		{"op": "excludes", "path": ["labels"], "value": "wip", "ignoring": "case"},
		{"op": "includes", "path": ["labels"], "values": ["bug"], "ignoring": "case"},
		{"op": "includes_some", "path": ["labels"], "values": ["bug"], "ignoring": "case"},
	] {
		ergo._leaf_cause(check, {"labels": ["bug", null]}) == "null"
		ergo._leaf_cause(check, {"labels": ["bug", 3]}) == "unusable"
		ergo._leaf_cause(check, {"labels": [null, "bug", 4]}) == "unusable"
		ergo._leaf_cause(check, {"labels": "bug"}) == "unusable"
		ergo._leaf_cause(check, {}) == "absent"
		ergo._leaf_cause(check, {"labels": null}) == "null"
	}
	ergo._leaf_cause({"op": "includes", "path": ["labels"], "value": "bug", "ignoring": "case"}, {"labels": []}) == "value"
	ergo._leaf_cause({"op": "excludes", "path": ["labels"], "value": "bug", "ignoring": "case"}, {"labels": []}) == "satisfied"
}

test_contains_a_field_ignoring_the_words_fails_on_the_worst_of_the_list_before_it_and_the_value_after_it if {
	one := {"op": "compare", "left": ["labels"], "cmp": "includes", "right": ["w"], "ignoring": "case"}
	ergo._leaf_cause(one, {"labels": ["Bug"], "w": "bug"}) == "satisfied"
	ergo._leaf_cause(one, {"labels": ["Bug"], "w": 3}) == "unusable"
	ergo._leaf_cause(one, {"labels": ["Bug"], "w": ["bug"]}) == "unusable"
	ergo._leaf_cause(one, {"labels": ["a", 3], "w": "A"}) == "unusable"
	ergo._leaf_cause(one, {"labels": ["a", null], "w": "A"}) == "null"
	ergo._leaf_cause(one, {"w": "A"}) == "absent"
	ergo._leaf_cause(one, {"labels": ["a"]}) == "absent"
	every_cmp := {"op": "compare", "left": ["labels"], "cmp": "includes_all", "right": ["wl"], "ignoring": "case"}
	ergo._leaf_cause(every_cmp, {"labels": ["X"], "wl": ["x"]}) == "satisfied"
	ergo._leaf_cause(every_cmp, {"labels": ["X"], "wl": ["x", 3]}) == "unusable"
	ergo._leaf_cause(every_cmp, {"labels": ["X"], "wl": ["x", null]}) == "null"
	ergo._leaf_cause(every_cmp, {"labels": ["X"], "wl": 5}) == "unusable"
	ergo._leaf_cause(every_cmp, {"labels": ["X", null], "wl": ["x", 3]}) == "unusable"
	ergo._leaf_cause(object.union(every_cmp, {"cmp": "not_includes_all"}), {"labels": ["Bug"], "wl": ["x", null]}) == "null"
}

test_a_followed_by_ignoring_the_words_prepares_each_piece_on_its_own if {
	starts := {"op": "compare", "left": ["branch"], "cmp": "starts_with", "right": {"join": [{"literal": "Release"}, ["sep"]], "text": `"Release" followed by sep`}, "ignoring": "case and surrounding spaces"}
	subj := {"branch": "release/2.1 ", "sep": " /"}
	ergo._derived_eval(starts, subj).cause == "satisfied"
	ergo._derived_eval(object.union(starts, {"ignoring": "case"}), subj).cause == "value"
	has := {"op": "compare", "left": ["labels"], "cmp": "includes", "right": {"join": [{"literal": "B"}, ["rest"]], "text": `"B" followed by rest`}, "ignoring": "case"}
	ergo._derived_eval(has, {"labels": ["Bug", "wip"], "rest": "UG"}).cause == "satisfied"
	ergo._derived_eval(has, {"labels": ["Bug", "wip"], "rest": 4}).cause == "unusable"
	ergo._derived_eval(has, {"labels": ["bug", null], "rest": "ug"}).cause == "null"
	ergo._derived_eval(has, {"labels": ["bug", 3], "rest": "ug"}).cause == "unusable"
}

test_contains_of_a_params_list_ignoring_the_words_fails_on_the_worst_item_of_that_list if {
	none := {"op": "excludes", "path": ["labels"], "values": {"ref": ["$$params[]", "bad"]}, "ignoring": "case"}
	subj := {"labels": ["Bug", "wip"]}
	ergo._leaf_cause(none, subj) == "satisfied" with data.ergo_params as {"bad": ["x"]}
	ergo._leaf_cause(none, subj) == "null" with data.ergo_params as {"bad": ["x", null]}
	ergo._leaf_cause(none, subj) == "unusable" with data.ergo_params as {"bad": ["x", null, 3]}
	ergo._leaf_cause(none, subj) == "unusable" with data.ergo_params as {"bad": "x"}
	some_of := object.union(none, {"op": "includes_some"})
	ergo._leaf_cause(some_of, subj) == "null" with data.ergo_params as {"bad": ["bug", null]}
	ergo._leaf_cause(some_of, {"labels": ["a", 3]}) == "unusable" with data.ergo_params as {"bad": ["a", null]}
}

test_contains_a_ref_ignoring_the_words_fails_as_unusable_when_the_ref_isnt_text if {
	one := {"op": "includes", "path": ["labels"], "value": {"ref": ["$$params", "w"]}, "ignoring": "case"}
	ergo._leaf_cause(one, {"labels": ["Bug"]}) == "satisfied" with data.ergo_params as {"w": "bug"}
	ergo._leaf_cause(one, {"labels": ["Bug"]}) == "unusable" with data.ergo_params as {"w": {"a": 1}}
	ergo._leaf_cause(one, {"labels": ["Bug"]}) == "unusable" with data.ergo_params as {"w": ["bug"]}
	ergo._leaf_cause(object.union(one, {"op": "excludes"}), {"labels": ["Bug"]}) == "unusable" with data.ergo_params as {"w": 3}
	ergo._worst_read({"labels": ["Bug"]}, one) == "null" with data.ergo_params as {"w": null}
}

test_in_ignoring_case_compares_the_prepared_texts if {
	check := {"op": "in", "path": ["x"], "values": ["in progress", "done"], "ignoring": "case and surrounding spaces"}
	ergo._leaf_passed(check, {"x": " IN Progress "})
	ergo._leaf_passed(check, {"x": "Done"})
	not ergo._leaf_passed(check, {"x": "blocked"})
	not_in := object.union(check, {"op": "not_in"})
	not ergo._leaf_passed(not_in, {"x": "DONE"})
	ergo._leaf_passed(not_in, {"x": "blocked"})
	every op in ["in", "not_in"] {
		every values in [["a", null], [["a"]]] {
			not ergo._leaf_passed({"op": op, "path": ["x"], "values": values, "ignoring": "case"}, {"x": "b"})
		}
		not ergo._leaf_passed({"op": op, "path": ["x"], "values": ["a"], "ignoring": "case"}, {"x": 3})
	}
}

test_ignoring_case_fails_as_absent_and_null_on_a_field_that_is_missing_or_null_on_either_side if {
	checks := [
		{"op": "compare", "left": ["x"], "cmp": "eq", "right": {"literal": "a"}, "ignoring": "case"},
		{"op": "compare", "left": ["x"], "cmp": "ne", "right": {"literal": "a"}, "ignoring": "case"},
		{"op": "in", "path": ["x"], "values": ["a"], "ignoring": "case"},
		{"op": "not_in", "path": ["x"], "values": ["a"], "ignoring": "case"},
	]
	every check in checks {
		ergo._leaf_cause(check, {}) == "absent"
		ergo._leaf_cause(check, {"x": null}) == "null"
	}
	every cmp in ["eq", "ne"] {
		field := {"op": "compare", "left": ["x"], "cmp": cmp, "right": ["y"], "ignoring": "case"}
		ergo._leaf_cause(field, {"x": "a"}) == "absent"
		ergo._leaf_cause(field, {"x": "a", "y": null}) == "null"
	}
}

test_has_date_time_passes_on_a_real_day_written_yyyy_mm_dd_or_an_rfc_3339_string_as_its_kind_says if {
	every row in [
		["date", "2026-12-21"],
		["date", "2024-02-29"],
		["time", "2026-12-21T10:00:00Z"],
		["time", "2026-12-21T10:00:00.123456+01:00"],
		["date_time", "2026-12-21"],
		["date_time", "2026-12-21T10:00:00-05:30"],
	] {
		ergo._leaf_cause({"op": "has_date_time", "path": ["x"], "kind": row[0]}, {"x": row[1]}) == "satisfied"
		ergo._leaf_cause({"op": "lacks_date_time", "path": ["x"], "kind": row[0]}, {"x": row[1]}) == "value"
	}
	ergo._leaf_cause({"op": "has_date_time", "path": ["x"], "kind": "date"}, {"x": "2026-12-21T10:00:00Z"}) == "value"
	ergo._leaf_cause({"op": "has_date_time", "path": ["x"], "kind": "time"}, {"x": "2026-12-21"}) == "value"
}

test_a_number_or_a_string_that_only_looks_like_a_date_is_neither_a_date_nor_a_time if {
	every v in [
		"2026-02-30", "1900-02-29", "9999-12-31", "1677-12-31", "2026-12-21T25:00:00Z", "2026-12-21T10:00:00",
		"2026-12-21t10:00:00z", "2026-12-21T10:00:00+24:00", " 2026-12-21 ", "2026/12/21", "",
		1700000000, true, ["2026-12-21"], {"a": "2026-12-21"},
	] {
		every kind in ["date", "time", "date_time"] {
			ergo._leaf_cause({"op": "has_date_time", "path": ["x"], "kind": kind}, {"x": v}) == "value"
			ergo._leaf_cause({"op": "lacks_date_time", "path": ["x"], "kind": kind}, {"x": v}) == "satisfied"
		}
	}
}

test_a_date_or_time_check_fails_with_the_path_outcome_when_nothing_was_read_even_after_is_not if {
	every op in ["has_date_time", "lacks_date_time"] {
		every kind in ["date", "time", "date_time"] {
			ergo._leaf_cause({"op": op, "path": ["x"], "kind": kind}, {}) == "absent"
			ergo._leaf_cause({"op": op, "path": ["x"], "kind": kind}, {"x": null}) == "null"
		}
	}
}
