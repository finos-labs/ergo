package ergo_test

import data.ergo
import rego.v1

test_keyed_side_checks_a_path_side_is_an_object_before_reading_its_whose if {
	not ergo._keyed_side(["approvals"], {"literal": 1})
	not ergo._keyed_list({"op": "compare", "cmp": "gte", "left": ["approvals"], "right": {"literal": 1}})
}

test_an_item_under_a_root_said_once_takes_the_cause_of_its_own_missing_key_not_the_roots_null if {
	check := ergo._s_written_check({"assert": "every xs whose tags contains $input.m named by key exists"})
	subj := {"xs": [null, {"key": "a", "tags": ["x"]}, {"tags": ["x"]}]}
	o := {"passed": false, "cause": "not_an_object", "message": "", "failed_items": [{"item": "item 1 of xs", "cause": "not_an_object"}, {"item": "item 3 of xs", "cause": "null"}]}
	r := ergo._keyed_said(o, ergo._keyed_list(check), {"cause": "null", "text": "$input.m is null"}, subj)
	[[f.item, f.cause] | some f in r.failed_items] == [["item 1 of xs", "not_an_object"], ["item 3 of xs", "absent"]]
}

test_an_item_the_keyed_root_finds_nothing_wrong_with_keeps_the_cause_the_walk_gave_it_so_it_still_fails if {
	ergo._keyed_failed({"item": "item 2 of xs", "cause": "value"}, [{"text": "", "causes": set()}, {"text": "item 3 of xs: key is missing", "causes": {"absent"}}]) == {"item": "item 2 of xs", "cause": "value"}
}

test_keyed_list_takes_only_a_one_step_list if {
	whose := [{"op": "compare", "cmp": "includes", "left": ["tags"], "right": ["$$input", "m", {"named_by_field": "key"}]}]
	ergo._keyed_clause(["xs"], whose) == whose[0]
	not ergo._keyed_clause(["xs", "v"], whose)
}

test_a_keyed_root_the_walk_already_says_is_not_said_again_when_the_list_cant_be_read if {
	check := ergo._s_written_check({"assert": "some xs whose tags contains $input.m named by key exists"})
	every subj in [{}, {"xs": null}, {"xs": []}] {
		o := {"passed": false, "cause": "null", "message": "$input.m is null; xs is null"}
		ergo._keyed_rooted(o, check, subj) == o with data.ergo_document as {"m": null}
	}
}

test_an_items_field_key_of_more_than_one_name_says_the_name_it_cant_read_past if {
	step := {"named_by_field": "key", "steps": ["z"]}
	ergo._keyed_key({}, step) == ["absent", "key.z is missing"]
	ergo._keyed_key({"key": {}}, step) == ["absent", "key.z is missing"]
	ergo._keyed_key({"key": null}, step) == ["null", "key is null"]
	ergo._keyed_key({"key": {"z": null}}, step) == ["null", "key.z is null"]
	ergo._keyed_key({"key": 3}, step) == ["unusable", "key is 3, which isn't an object"]
	ergo._keyed_key({"key": {"z": 3}}, step) == ["unusable", "key.z is 3, which isn't text"]
	ergo._keyed_key_state({"key": {"z": 3}}, ["$$input", "m", step]) == "unusable"
	ergo._keyed_key_state({"key": {}}, ["$$input", "m", step]) == "absent"
	ergo._keyed_key_state({"key": {"z": "a"}}, ["$$input", "m", step]) == "satisfied"
	ergo._item_key_step(step)
}
