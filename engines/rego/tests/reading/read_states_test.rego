package ergo_test

import data.ergo
import rego.v1

test_a_path_with_a_ref_step_that_cant_be_read_is_flawed if {
	path := ["x", {"ref": ["$$params", "k"]}]
	ergo._ref_step_flawed(path) with data.ergo_params as {}
	ergo._ref_step_flawed(path) with data.ergo_params as {"k": 3}
	not ergo._ref_step_flawed(path) with data.ergo_params as {"k": "a"}
}

test_listed_refs_skip_meta_and_description_but_not_an_option_named_meta if {
	ergo._listed_refs({"op": "present", "path": ["v"], "meta": {"ref": ["$$params", "a"]}, "description": ["$$params", "b"]}) == set()
	ergo._listed_refs({"any_of": {"meta": {"op": "present", "path": ["$$params", "a"]}}}) == {["$$params", "a"]}
	ergo._listed_refs(["$$params", "a"]) == {["$$params", "a"]}
}

test_listed_refs_name_a_walked_path_as_is_in_does if {
	ergo._listed_refs({"op": "every", "path": ["$$params", "o", "x"], "check": {"op": "present", "path": []}, "whose": []}) == {["$$params[]", "o", "x"]}
	ergo._listed_refs({"op": "for", "items": [{"as": "o", "path": ["$$input", "o"], "q": "some"}], "checks": []}) == {["$$input[]", "o"]}
	ergo._listed_refs({"op": "compare", "left": {"count_of": ["$$params", "o"]}, "right": ["$$params", "n"]}) == {["$$params[]", "o"], ["$$params", "n"]}
}

test_listed_refs_name_the_path_before_named_by_and_not_a_walk_of_it if {
	ergo._listed_refs({"op": "present", "path": ["$$params", "m", {"named_by_field": "k"}]}) == {["$$params", "m"]}
	ergo._listed_refs({"op": "every", "path": ["$$params", "o", {"named_by_field": "k"}], "check": {"op": "present", "path": []}, "whose": []}) == {["$$params", "o"]}
	ergo._listed_refs({"op": "compare", "left": ["v"], "right": ["$$input", "m", 0, {"named_by": "it"}, "k"]}) == {["$$input", "m", 0]}
	ergo._listed_refs({"op": "compare", "left": ["v"], "right": ["$$input", "m", {"ref": ["$$params", "a"]}]}) == {["$$input", "m"], ["$$params", "a"]}
	ergo._listed_refs({"op": "compare", "left": ["v"], "right": ["m", {"named_by_field": "k"}]}) == set()
}

test_a_null_on_the_path_stops_the_read_at_the_step_after_the_first_key if {
	ergo._null_stop_at({"c": null}, ["c", "z"]) == 1
}

test_is_in_ignoring_case_fails_on_a_list_item_that_isnt_text_whatever_the_field_holds_and_the_field_says_its_own_cause_beside_it if {
	cases := [
		[["A", 3], ["unusable", "unusable", "unusable", "unusable"]],
		[[1, "a"], ["unusable", "unusable", "unusable", "unusable"]],
		[[null], ["null", "unusable", "null", "absent"]],
		[["a", null], ["null", "unusable", "null", "absent"]],
		[["a", null, 3], ["unusable", "unusable", "unusable", "unusable"]],
		[["a", ["a"]], ["unusable", "unusable", "unusable", "unusable"]],
		[["a", {"a": 1}], ["unusable", "unusable", "unusable", "unusable"]],
		[[true], ["unusable", "unusable", "unusable", "unusable"]],
	]
	every c in cases {
		every cmp in ["in", "not_in"] {
			field := {"op": "compare", "left": ["x"], "cmp": cmp, "right": ["ys"], "ignoring": "case"}
			every i, subj in [{"x": "a", "ys": c[0]}, {"x": 3, "ys": c[0]}, {"x": null, "ys": c[0]}, {"ys": c[0]}] {
				ergo._leaf_cause(field, subj) == c[1][i]
			}
			ref := {"op": cmp, "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
			every i, subj in [{"x": "a"}, {"x": 3}, {"x": null}, {}] {
				ergo._leaf_cause(ref, subj) == c[1][i] with data.ergo_params as {"l": c[0]}
			}
		}
	}
	walked := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	every i, subj in [{"x": "a"}, {"x": 3}, {"x": null}, {}] {
		ergo._leaf_cause(walked, subj) == cases[3][1][i] with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
		ergo._leaf_cause(walked, subj) == "unusable" with data.ergo_document as {"cs": [{"name": "a"}, {"name": 3}]}
	}
}

test_is_in_ignoring_case_compares_with_a_list_from_the_input_once_both_sides_are_prepared if {
	field := {"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case and surrounding spaces"}
	ergo._leaf_cause(field, {"x": " Bug ", "ys": ["incident", "BUG"]}) == "satisfied"
	ergo._leaf_cause(object.union(field, {"cmp": "not_in"}), {"x": " Bug ", "ys": ["incident", "BUG"]}) == "value"
	ergo._leaf_cause(field, {"x": "bug", "ys": []}) == "value"
	ergo._leaf_cause(object.union(field, {"cmp": "not_in"}), {"x": "bug", "ys": []}) == "satisfied"
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._leaf_cause(ref, {"x": "BUG"}) == "satisfied" with data.ergo_params as {"l": ["bug"]}
	ergo._leaf_cause(ref, {"x": 3}) == "unusable" with data.ergo_params as {"l": ["bug"]}
}

test_is_in_ignoring_case_with_a_list_walked_from_the_input_fails_with_the_worst_cause_of_its_reads_and_its_values if {
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	ergo._leaf_cause(ref, {"x": "a"}) == "unusable" with data.ergo_document as {"cs": [{"name": null}, {"name": "a"}, {"name": true}]}
	ergo._leaf_cause(ref, {"x": "a"}) == "unusable" with data.ergo_document as {"cs": [{"name": "a"}, {"name": 3}]}
	ergo._leaf_cause(ref, {"x": "a"}) == "unusable" with data.ergo_document as {"cs": [{}, {"name": 3}]}
	ergo._leaf_cause(ref, {"x": "a"}) == "null" with data.ergo_document as {"cs": [{"name": null}]}
	ergo._leaf_cause(ref, {"x": "a"}) == "absent" with data.ergo_document as {"cs": [{"name": "a"}, {}]}
	ergo._leaf_cause(ref, {"x": "A"}) == "satisfied" with data.ergo_document as {"cs": [{"name": "a"}]}
}

test_a_list_walked_from_the_input_after_is_in_ignoring_case_is_a_ref_used_with_the_worst_cause_of_its_reads_and_its_values if {
	r := ["$$input[]", "cs", "name"]
	ref := {"op": "in", "path": ["x"], "values": {"ref": r}, "ignoring": "case"}
	ergo._used_ref_state(ref, r) == "unusable" with data.ergo_document as {"cs": [{"name": null}, {"name": "a"}, {"name": true}]}
	ergo._used_ref_state(ref, r) == "null" with data.ergo_document as {"cs": [{"name": null}, {"name": "a"}]}
	ergo._used_ref_state(object.remove(ref, ["ignoring"]), r) == "null" with data.ergo_document as {"cs": [{"name": null}, {"name": "a"}, {"name": true}]}
}

test_is_in_ignoring_case_with_an_empty_list_from_a_field_still_fails_a_field_that_isnt_text_as_unusable if {
	every cmp in ["in", "not_in"] {
		field := {"op": "compare", "left": ["x"], "cmp": cmp, "right": ["ys"], "ignoring": "case"}
		ergo._leaf_cause(field, {"x": 5, "ys": []}) == "unusable"
		ergo._leaf_cause(field, {"x": null, "ys": []}) == "null"
		ergo._leaf_cause(field, {"ys": []}) == "absent"
	}
	ergo._leaf_cause({"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case"}, {"x": "a", "ys": []}) == "value"
}

test_is_in_ignoring_case_fails_as_unusable_on_a_list_from_a_path_that_isnt_a_list if {
	every cmp in ["in", "not_in"] {
		ref := {"op": cmp, "path": ["type"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
		ergo._leaf_cause(ref, {"type": "a"}) == "unusable" with data.ergo_params as {"l": "a"}
		field := {"op": "compare", "left": ["type"], "cmp": cmp, "right": ["ys"], "ignoring": "case"}
		ergo._leaf_cause(field, {"type": "a", "ys": "a"}) == "unusable"
	}
}

test_a_list_walked_from_the_input_after_is_in_ignoring_case_that_cant_be_read_takes_the_worst_cause_beside_the_field if {
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	ergo._worst_read({}, ref) == "absent" with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
	ergo._worst_read({"x": 3}, ref) == "unusable" with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
	ergo._worst_read({"x": "a"}, ref) == "null" with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
	ergo._worst_read({}, object.remove(ref, ["ignoring"])) == "null" with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
}

test_a_walked_part_list_after_is_in_ignoring_case_is_judged_per_item_like_a_walked_list_from_the_input if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	leaf := {"op": "compare", "cmp": "in", "left": ["v"], "right": part, "ignoring": "case"}
	ergo._text_walked_ref(leaf, ergo._as_subject_part(part))
	ergo._text_walked_ref(object.union(leaf, {"right": {"walked": part}}), ergo._as_subject_part(part))
	not ergo._text_walked_ref(object.remove(leaf, ["ignoring"]), ergo._as_subject_part(part))
	not ergo._text_walked_ref(object.union(leaf, {"cmp": "includes"}), ergo._as_subject_part(part))
	not ergo._text_walked_ref(leaf, ["v"])
}

test_a_path_with_a_field_key_of_more_than_one_name_reads_as_the_key_does if {
	path := ["m", {"named_by_field": "k", "steps": ["z"]}]
	ergo._path_read_state({"k": {"z": "a"}, "m": {"a": 1}}, path) == "value"
	ergo._path_read_state({"k": {"z": 3}, "m": {}}, path) == "unusable"
	ergo._path_read_state({"k": 3, "m": {}}, path) == "unusable"
	ergo._path_read_state({"k": null, "m": {}}, path) == "null"
	ergo._path_read_state({"k": {}, "m": {}}, path) == "absent"
}

test_a_path_with_an_alias_key_of_more_than_one_name_is_absent_when_a_name_of_the_key_is if {
	path := ["m", {"named_by": "a", "steps": ["cfg", "k"]}]
	ergo._name_step_state(path) == "absent" with input as {"ergo/names": {"a": {}}}
	ergo._name_step_state(path) == "null" with input as {"ergo/names": {"a": {"cfg": null}}}
	ergo._name_step_state(path) == "unusable" with input as {"ergo/names": {"a": {"cfg": 3}}}
	ergo._name_step_state(["m", {"named_by": "a"}]) == "unusable" with input as {"ergo/names": {}}
}

test_a_path_with_a_key_read_through_an_alias_that_isnt_an_object_cant_be_read_as_that_alias_isnt_an_object if {
	into := {"named_by": "y", "steps": ["k"]}
	subj := {"m": {"a": 1}}
	every y in [5, null, "s", [1]] {
		names := {"ergo/subject": subj, "y": y, "$at": {"names": {"y": "/ys/0"}}}
		every path in [["$y", "m", into], ["m", into]] {
			ergo._any_read_state(subj, path) == "not_an_object" with input as {"ergo/names": names}
		}
	}
	every c in [
		[["$y", "m", {"named_by": "y"}], 5, "unusable"],
		[["$y", "m", into], {"m": {"a": 1}}, "absent"],
		[["m", into], {"k": 5}, "unusable"],
		[["m", into], {"k": "a"}, "value"],
	] {
		names := {"ergo/subject": subj, "y": c[1], "$at": {"names": {"y": "/ys/0"}}}
		ergo._any_read_state(subj, c[0]) == c[2] with input as {"ergo/names": names}
	}
}

test_an_item_that_isnt_an_object_read_through_a_field_key_from_the_subject_that_cant_be_read_is_not_an_object if {
	every key in [null, 3, ["a"]] {
		every item in [5, null, [1], "s"] {
			every seg in [{"named_by_field": "\u0003t\u0003which"}, {"named_by_field": "\u0003t\u0003which", "steps": []}] {
				ergo._path_read_state(item, [seg]) == "not_an_object" with input as {"ergo/names": {"ergo/subject": {"which": key}}}
			}
		}
	}
	ergo._path_read_state(5, [{"named_by_field": "\u0003t\u0003which"}]) == "not_an_object" with input as {"ergo/names": {"ergo/subject": {}}}
}

test_a_ref_through_a_key_ends_as_the_key_does_or_as_the_field_it_names if {
	ref := ["$$input", {"ref": ["$$params", "kk"]}]
	doc := {"keys": ["a"], "n": null}
	every pair in [[{"kk": "keys"}, "value"], [{"kk": "n"}, "null"], [{"kk": "nope"}, "absent"], [{}, "absent"], [{"kk": null}, "null"], [{"kk": 3}, "unusable"], [{"kk": ["keys"]}, "unusable"]] {
		ergo._ref_state(ref) == pair[1] with data.ergo_document as doc with data.ergo_params as pair[0]
	}
}

test_a_ref_through_a_key_takes_the_worse_of_the_key_and_the_value_before_it if {
	ref := ["$$input", "m", {"ref": ["$$params", "kk"]}]
	ergo._ref_state(ref) == "absent" with data.ergo_document as {} with data.ergo_params as {"kk": null}
	ergo._ref_state(ref) == "unusable" with data.ergo_document as {"m": "t"} with data.ergo_params as {"kk": null}
	ergo._ref_state(ref) == "unusable" with data.ergo_document as {"m": null} with data.ergo_params as {"kk": 3}
	ergo._ref_state(ref) == "absent" with data.ergo_document as {"m": {}} with data.ergo_params as {"kk": "a"}
	ergo._ref_state(ref) == "null" with data.ergo_document as {"m": null} with data.ergo_params as {"kk": "a"}
}

test_a_ref_through_a_key_from_params_that_are_null_ends_absent if {
	ref := ["$$input", {"ref": ["$$params", "kk"]}]
	ergo._ref_state(ref) == "absent" with data.ergo_document as {"keys": ["a"]} with data.ergo_params as null
}

test_a_ref_through_a_key_whose_own_path_cant_be_read_ends_as_that_path_does if {
	ref := ["$$input", {"ref": ["$$params", "m", "kk"]}]
	ergo._ref_state(ref) == "unusable" with data.ergo_document as {"keys": ["a"]} with data.ergo_params as {"m": 5}
	ergo._ref_state(ref) == "null" with data.ergo_document as {"keys": ["a"]} with data.ergo_params as {"m": null}
	ergo._ref_state(ref) == "absent" with data.ergo_document as {"keys": ["a"]} with data.ergo_params as {}
}
