package ergo_test

import data.ergo
import rego.v1

test_ergos_absent_marker_is_something_only_an_input_that_fails_closed_can_hold if {
	req := lookalike_req("items", {"m": "o does not exist"})
	rep := report({"items": [{"id": 1, "o": ergo._absent}]}, req)
	[[r.check, r.passed, r.cause] | some r in rep.results; r.check in {"$min_subjects", "m"}] == [["$min_subjects", false, "unusable"], ["m", false, "unusable"]]
	from_params := report({"items": [{"id": 1}]}, req) with data.params as {"x": ergo._absent}
	[[r.check, r.passed, r.cause] | some r in from_params.results; r.check in {"$min_subjects", "m"}] == [["$min_subjects", false, "unusable"], ["m", false, "unusable"]]
}

test_a_pointer_reads_into_a_list_a_name_holds_and_stops_where_the_read_stopped if {
	ergo._pointer("/x", [10, 20], [1]) == "/x/1"
	ergo._pointer("/x", [10], [3]) == "/x"
	ergo._pointer("/x", 5, ["a"]) == "/x"
	ergo._pointer("/x", 5, []) == "/x"
	ergo._pointer("", {"a": [{"b": 1}]}, ["a", 0, "c"]) == "/a/0"
}

test_a_read_that_starts_at_a_name_nothing_holds_has_no_location_and_never_leaves_the_report if {
	ergo._path_input({}, ["$nope", "a"]) == {"name": "$nope.a", "value": null, "locations": [], "ergo/outcome": "absent"}
	ergo._locations_of({}, ["$nope", "a"]) == []
	ergo._unread_at({}, {"path": ["$nope", "a"]}, {}) == {}
	ergo._fail_locations({"path": ["$nope", "a"]}) == []
}

test_two_reads_of_the_same_value_merge_into_one_input_with_the_worst_outcome if {
	usable := {"name": "m", "value": [], "locations": []}
	unusable := {"name": "m", "value": [], "locations": [], "ergo/outcome": "unusable"}
	absent := {"name": "m", "value": [], "locations": [], "ergo/outcome": "absent"}
	ergo._merged_inputs([usable, unusable]) == [unusable]
	ergo._merged_inputs([unusable, usable]) == [unusable]
	ergo._merged_inputs([absent, unusable, usable]) == [unusable]
	ergo._merged_inputs([usable, usable]) == [usable]
	other := {"name": "m", "value": [], "locations": ["/m"], "ergo/outcome": "absent"}
	ergo._merged_inputs([other, unusable]) == [unusable, other]
	said := {"name": "m", "value": [], "locations": [], "ergo/outcome": "usable"}
	ergo._merged_inputs([said, usable]) == [said]
	ergo._merged_inputs([said, unusable]) == [unusable]
	worked := {"name": "count of m", "value": 0, "locations": [], "ergo/worked": true}
	ergo._merged_inputs([worked, worked, unusable]) == [worked, unusable]
}

test_a_field_path_on_a_subject_that_is_not_an_object_gives_no_id if {
	every v in ["a", 3, true, [1], null] {
		ergo._subject_id(v, {"subject": "d"}) == null with ergo._id_of as id_path
	}
}

test_the_input_of_a_field_key_of_more_than_one_name_is_read_at_its_whole_path if {
	key := {"named_by_field": "cfg", "steps": ["k"]}
	ergo._key_path_input({"cfg": {"k": "a"}}, ergo._key_field(key)) == {"name": "cfg.k", "value": "a", "locations": ["~~/cfg/k"]}
	ergo._key_path_input({"cfg": {"k": null}}, ergo._key_field(key)) == {"name": "cfg.k", "value": null, "locations": ["~~/cfg/k"], "ergo/outcome": "null"}
	ergo._key_path_input({"cfg": 3}, ergo._key_field(key)) == {"name": "cfg.k", "value": null, "locations": ["~~/cfg"], "ergo/outcome": "unusable"}
	ergo._key_path_input({}, ergo._key_field(key)) == {"name": "cfg.k", "value": null, "locations": ["~~"], "ergo/outcome": "absent"}
}

test_a_key_of_one_name_read_from_the_subject_in_a_check_is_an_input_named_by_its_field_as_main_names_it if {
	ergo._key_field({"named_by_field": "\u0003thing\u0003k"}) == "k"
}

test_a_key_read_through_the_subjects_own_name_is_an_input_named_with_the_subjects_name if {
	key := {"named_by_field": "\u0003thing\u0003k", "steps": []}
	ergo._key_path_input({"k": "b"}, ergo._key_field(key)) == {"name": "thing.k", "value": "b", "locations": ["~~/k"]}
	ergo._key_path_input({}, ergo._key_field(key)) == {"name": "thing.k", "value": null, "locations": ["~~"], "ergo/outcome": "absent"}
}
