package ergo_test

import data.ergo
import rego.v1

_item_key := {"named_by_field": "\u0003pr\u0003\u00040"}

test_a_position_after_the_subjects_name_reads_the_key_its_item_holds_and_names_the_item if {
	ergo._field_step_key(null, _item_key) == "a" with input as {"ergo/names": {"ergo/subject": ["a", "b"]}}
	ergo._fk(_item_key) == 0
	ergo._fk_text(_item_key) == "item 1 of pr"
	ergo._fk_text({"named_by_field": "\u0003pr\u0003k"}) == "pr.k"
}

test_a_position_after_the_subjects_name_reads_no_key_from_a_subject_that_isnt_a_list_or_an_item_that_isnt_text if {
	every subject in [{"a": 1}, {"0": "a"}, "a", [], [3], [null]] {
		not ergo._field_step_key(null, _item_key) with input as {"ergo/names": {"ergo/subject": subject}}
	}
}

test_a_key_of_the_subject_holds_a_key_only_in_a_list_for_a_position_and_an_object_for_a_name if {
	ergo._fk_holds(["a"], _item_key)
	not ergo._fk_holds({"0": "a"}, _item_key)
	ergo._fk_holds({"k": 1}, {"named_by_field": "\u0003pr\u0003k"})
	not ergo._fk_holds(["k"], {"named_by_field": "\u0003pr\u0003k"})
	ergo._fk_get(["a"], _item_key, ergo._absent) == "a"
	ergo._fk_get([], _item_key, ergo._absent) == ergo._absent
	ergo._fk_get({"k": null}, {"named_by_field": "\u0003pr\u0003k"}, ergo._absent) == null
	ergo._fk_get({}, {"named_by_field": "\u0003pr\u0003k"}, ergo._absent) == ergo._absent
	ergo._fk_get(3, {"named_by_field": "\u0003pr\u0003k"}, ergo._absent) == ergo._absent
}

_f_k_z := {"named_by": "f", "steps": ["k", "z"]}

test_a_key_that_is_a_path_of_an_alias_reads_the_text_at_that_path_in_the_alias if {
	ergo._step_key(_f_k_z) == "a" with input as {"ergo/names": {"f": {"k": {"z": "a"}}}}
	ergo._step_key({"named_by": "f", "steps": ["ks", 1]}) == "b" with input as {"ergo/names": {"f": {"ks": ["a", "b"]}}}
}

test_a_key_that_is_a_path_of_an_alias_gives_no_key_when_the_path_holds_no_text if {
	every f in [{}, {"k": null}, {"k": {"z": null}}, {"k": {"z": 3}}, {"k": {"z": ["a"]}}, {"k": "a"}, {"k": ["a"]}] {
		not ergo._step_key(_f_k_z) with input as {"ergo/names": {"f": f}}
	}
	not ergo._step_key(_f_k_z) with input as {"ergo/names": {}}
}

test_a_key_that_is_a_path_of_an_alias_is_named_as_written if {
	ergo._input_name(["$f", "refs", _f_k_z]) == "$f.refs named by f.k.z"
	ergo._input_name(["$$params", "m", {"named_by": "f", "steps": ["ks", 1]}]) == "$params.m named by item 2 of f.ks"
}

_k_z := {"named_by_field": "k", "steps": ["z"]}

test_a_field_key_of_more_than_one_name_is_a_field_step if {
	ergo._field_step(_k_z)
	ergo._field_step(object.union(_k_z, {"root": true}))
}

test_a_field_key_of_more_than_one_name_reads_each_name_in_turn if {
	ergo._fk_get({"k": {"z": "a"}}, _k_z, null) == "a"
	ergo._fk_get({"k": {"zs": ["a", "b"]}}, {"named_by_field": "k", "steps": ["zs", 1]}, null) == "b"
	every base in [{}, {"k": null}, {"k": {}}, {"k": "z"}, {"k": ["z"]}, {"k": {"0": "a"}}] {
		ergo._fk_get(base, _k_z, null) == null
	}
	ergo._fk_get({"k": {"0": "a"}}, {"named_by_field": "k", "steps": [0]}, null) == null
}

test_a_field_key_of_more_than_one_name_is_named_as_written if {
	ergo._fk_text(_k_z) == "k.z"
	ergo._fk_text({"named_by_field": "k", "steps": ["zs", 1]}) == "item 2 of k.zs"
	ergo._fk_text({"named_by_field": "\u0003thing\u0003k", "steps": ["z"]}) == "thing.k.z"
}

test_a_field_key_of_more_than_one_name_takes_the_state_of_the_first_name_it_cant_read_past if {
	ergo._fk_state({"k": {"z": "a"}}, _k_z) == "value"
	ergo._fk_state({"k": {"z": 3}}, _k_z) == "unusable"
	ergo._fk_state({"k": {"z": null}}, _k_z) == "null"
	ergo._fk_state({"k": {}}, _k_z) == "absent"
	ergo._fk_state({}, _k_z) == "absent"
	ergo._fk_state({"k": null}, _k_z) == "null"
	ergo._fk_state({"k": 3}, _k_z) == "unusable"
	ergo._fk_state({"k": ["z"]}, _k_z) == "unusable"
	ergo._fk_state({"k": "a"}, {"named_by_field": "k"}) == "value"
	ergo._fk_state({"k": 3}, {"named_by_field": "k"}) == "unusable"
}

test_a_field_key_of_more_than_one_name_names_the_name_it_cant_read_past if {
	ergo._fk_stop({"k": null}, _k_z) == {"at": 1, "value": null}
	ergo._fk_stop({"k": 3}, _k_z) == {"at": 1, "value": 3}
	ergo._fk_stop({"k": {"zs": {}}}, {"named_by_field": "k", "steps": ["zs", 0]}) == {"at": 2, "value": {}}
	not ergo._fk_stop({}, _k_z)
	not ergo._fk_stop({"k": {}}, _k_z)
	not ergo._fk_stop({"k": {"z": null}}, _k_z)
	ergo._fk_stop_text(_k_z, 1) == "k"
	ergo._fk_stop_text({"named_by_field": "\u0003thing\u0003k", "steps": ["zs", 0]}, 2) == "thing.k.zs"
}

test_an_alias_key_of_more_than_one_name_is_a_name_step_read_name_by_name if {
	f := {"named_by": "f", "steps": ["k", "z"]}
	ergo._name_step(f)
	ergo._ns_value(f) == "a" with input as {"ergo/names": {"f": {"k": {"z": "a"}}}}
	ergo._ns_state(f) == "value" with input as {"ergo/names": {"f": {"k": {"z": "a"}}}}
	ergo._ns_state(f) == "null" with input as {"ergo/names": {"f": {"k": null}}}
	ergo._ns_state(f) == "unusable" with input as {"ergo/names": {"f": {"k": 3}}}
	ergo._ns_state(f) == "absent" with input as {"ergo/names": {"f": {}}}
	ergo._ns_text(f) == "f.k.z"
	ergo._ns_state({"named_by": "f"}) == "unusable" with input as {"ergo/names": {"f": 3}}
	ergo._ns_text({"named_by": "f"}) == "f"
}

test_a_key_through_a_parents_part_is_named_by_the_part_and_read_on_the_parent if {
	seg := {"named_by": "artifact", "steps": ["conf", "k"], "part": [ergo._p_marker("pc", 1, "artifact", false)]}
	ergo._name_step(seg)
	ergo._name_path_step(seg)
	ergo._ns_text(seg) == "artifact.pc.k"
	ergo._name_key_path(seg) == [ergo._p_marker("pc", 1, "artifact", false), "conf", "k"]
	ergo._ns_value(seg) == "t" with input as {"ergo/names": {"artifact": {"conf": {"k": "t"}}}}
	ergo._ns_state(seg) == "absent" with input as {"ergo/names": {"artifact": {"conf": {}}}}
	ergo._ns_state(seg) == "unusable" with input as {"ergo/names": {"artifact": {"conf": {"k": 3}}}}
	ergo._fk_stop_text(ergo._ns_field(seg), 2) == "artifact.pc"
	ergo._fk_stop_text(ergo._ns_field(seg), 3) == "artifact.pc.k"
	ergo._step_name(1, seg) == " named by artifact.pc.k"
}

test_a_part_key_of_more_than_one_name_is_named_by_the_part_and_read_on_the_subject if {
	seg := {"named_by_field": "cfg", "steps": ["k", "x"], "root": true, "part": [ergo._p_marker("kp", 2, null, false)]}
	ergo._field_step(seg)
	ergo._fk_text(seg) == "kp.x"
	ergo._fk_said(seg) == "kp.x"
	ergo._fk_stop_text(seg, 1) == "kp"
	ergo._fk_stop_text(seg, 2) == "kp"
	ergo._fk_get({"cfg": {"k": {"x": "b"}}}, seg, null) == "b"
}

test_a_key_of_more_than_one_name_is_read_from_a_list_or_a_value_that_isnt_an_object_without_a_built_in_error if {
	seg := {"named_by_field": "\u0003pr\u0003\u00040", "steps": [0]}
	ergo._fk_get([["a"]], seg, ergo._absent) == "a"
	ergo._fk_get([[]], seg, ergo._absent) == ergo._absent
	ergo._fk_state([3], seg) == "unusable"
	ergo._fk_state([null], seg) == "null"
	ergo._fk_state([["a"]], seg) == "value"
}
