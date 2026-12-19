package ergo_test

import data.ergo
import rego.v1

_obj_by_k := ["obj", {"ref": ["$$params", "k"]}]

test_a_lookup_read_gives_the_one_value_and_its_location_when_the_key_names_an_entry if {
	ergo._lookup_read({"obj": {"b": {"v": 1}}}, _obj_by_k) == {"cause": "satisfied", "value": {"v": 1}, "locations": ["~~/obj/b"]} with data.ergo_params as {"k": "b"}
}

test_a_lookup_read_fails_as_absent_at_the_object_when_the_key_names_no_entry if {
	ergo._lookup_read({"obj": {}}, _obj_by_k) == {"cause": "absent", "value": null, "locations": ["~~/obj"]} with data.ergo_params as {"k": "b"}
}

test_a_lookup_read_fails_as_its_key_does_at_the_place_before_the_key_when_the_key_is_missing_or_not_text if {
	ergo._lookup_read({"obj": {"b": 1}}, _obj_by_k) == {"cause": "absent", "value": null, "locations": ["~~/obj"]} with data.ergo_params as {}
	ergo._lookup_read({"obj": {"b": 1}}, _obj_by_k) == {"cause": "unusable", "value": null, "locations": ["~~/obj"]} with data.ergo_params as {"k": 3}
	ergo._lookup_read({"obj": [1], "z": 3}, ["obj", {"named_by_field": "z"}]).locations == ["~~/obj"]
}

test_a_lookup_read_whose_key_is_null_fails_as_absent_when_the_path_before_the_key_is_missing if {
	read := ergo._lookup_read({}, _obj_by_k) with data.ergo_params as {"k": null}
	read.cause == "absent"
	read.locations == ergo._path_input({}, ["obj"]).locations
}

test_a_lookup_read_whose_key_is_a_field_of_the_subject_fails_as_that_field_does if {
	path := ["$$params", "limits", {"named_by_field": "severity"}]
	ergo._lookup_read({"severity": 3}, path).cause == "unusable" with data.ergo_params as {"limits": {"high": 1}}
	ergo._lookup_read({}, path).cause == "absent" with data.ergo_params as {"limits": {"high": 1}}
	ergo._lookup_read({"severity": "high"}, path).value == 1 with data.ergo_params as {"limits": {"high": 1}}
}

test_a_lookup_read_fails_as_an_assert_line_does_reference_key_first_then_the_path_before_the_key_then_a_field_key if {
	path := ["$$params", "m", {"named_by_field": "k"}]
	ergo._lookup_read({"k": 3}, path) == {"cause": "absent", "value": null, "locations": ["$params:"]} with data.ergo_params as {}
	ergo._lookup_read({"k": 3}, _obj_by_k).cause == "unusable" with data.ergo_params as {"k": 3}
	ergo._lookup_read({"obj": null}, _obj_by_k).cause == "absent" with data.ergo_params as {}
}

test_a_lookup_read_fails_as_null_when_the_entry_is_null if {
	ergo._lookup_read({"obj": {"b": null}}, _obj_by_k).cause == "null" with data.ergo_params as {"k": "b"}
}

test_a_lookup_read_whose_key_cant_be_read_fails_as_unusable_when_the_path_before_the_key_isnt_an_object if {
	ergo._lookup_read({"obj": [1]}, _obj_by_k).cause == "unusable" with data.ergo_params as {}
	ergo._lookup_read({"obj": "s"}, _obj_by_k).cause == "unusable" with data.ergo_params as {"k": null}
	ergo._lookup_read({"obj": {}}, _obj_by_k).cause == "absent" with data.ergo_params as {}
}

test_a_lookup_read_into_params_that_arent_an_object_fails_as_unusable_as_an_assert_line_does if {
	read := ergo._lookup_read({"k": "b"}, ["$$params", "m", {"named_by_field": "k"}]) with data.ergo_params as 3 with data.ergo_unreadable as [{"name": "$params", "value": ["not an object"]}]
	read.cause == "unusable"
	read.locations == ["$params:"]
}

test_the_rest_of_a_line_after_a_first_lookup_is_the_later_items_or_else_the_sentences_alone if {
	one := {"op": "for", "expression": "for e: x", "items": [{"q": "lookup", "as": "o"}], "checks": [{"op": "equals", "path": ["$o", "v"], "value": 1}], "assertions": ["o.v is 1"]}
	ergo._lookup_rest(one) == {"op": "equals", "path": ["$o", "v"], "value": 1, "expression": "o.v is 1"}
	two := object.union(one, {"checks": [{"op": "exists", "path": ["$o"]}, {"op": "equals", "path": ["$o", "v"], "value": 1}], "assertions": ["o exists", "o.v is 1"]})
	ergo._lookup_rest(two) == {"op": "all_of", "checks": two.checks, "assertions": two.assertions, "expression": "o exists and o.v is 1"}
	later := object.union(one, {"items": [{"q": "lookup", "as": "o"}, {"q": "every", "as": "h", "path": ["$o", "hosts"]}]})
	ergo._lookup_rest(later).items == [{"q": "every", "as": "h", "path": ["$o", "hosts"]}]
}

_refs_by_f_k := ["$f", "refs", {"named_by": "f", "steps": ["k"]}]

_with_f(f) := {"ergo/names": ergo._bound({}, "f", f, "/f/0")}

test_a_later_lookup_read_finds_the_entry_the_key_of_the_alias_names_in_the_alias if {
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "satisfied", "value": {"v": 1}, "locations": ["/f/0/refs/a"]} with input as _with_f({"k": "a", "refs": {"a": {"v": 1}}})
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "absent", "value": null, "locations": ["/f/0/refs"]} with input as _with_f({"k": "a", "refs": {"b": {"v": 1}}})
}

test_a_later_lookup_read_fails_as_its_key_in_the_alias_does_at_the_place_before_the_key if {
	every t in [[{}, "absent"], [{"k": null}, "null"], [{"k": 3}, "unusable"], [{"k": ["a"]}, "unusable"]] {
		ergo._lookup_read({}, _refs_by_f_k) == {"cause": t[1], "value": null, "locations": ["/f/0/refs"]} with input as _with_f(object.union(t[0], {"refs": {"a": {"v": 1}}}))
	}
}

test_a_later_lookup_read_fails_as_the_path_before_the_key_does_when_the_key_is_text if {
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "absent", "value": null, "locations": ["/f/0"]} with input as _with_f({"k": "a"})
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "null", "value": null, "locations": ["/f/0/refs"]} with input as _with_f({"k": "a", "refs": null})
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "unusable", "value": null, "locations": ["/f/0/refs"]} with input as _with_f({"k": "a", "refs": "s"})
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "unusable", "value": null, "locations": ["/f/0/refs"]} with input as _with_f({"k": "a", "refs": [1]})
}

test_a_later_lookup_read_whose_key_in_the_alias_and_the_path_before_it_both_fail_takes_the_worse_cause if {
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "unusable", "value": null, "locations": ["/f/0"]} with input as _with_f({"k": 3})
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "absent", "value": null, "locations": ["/f/0"]} with input as _with_f({"k": null})
	ergo._lookup_read({}, _refs_by_f_k) == {"cause": "absent", "value": null, "locations": ["/f/0"]} with input as _with_f({})
	ergo._lookup_read({}, _refs_by_f_k).cause == "unusable" with input as _with_f({"refs": "s"})
}

test_a_later_lookup_read_whose_root_key_fails_through_an_alias_that_isnt_an_object_fails_as_the_key_does_as_an_assert_line_does if {
	path := ergo._s_written_check({"for": "every findings as f, f.refs named by $input.which as r", "assert": "r.v is 1"}).later.path
	ergo._lookup_read({}, path).cause == "unusable" with input as _with_f("s") with data.ergo_document as {"which": {}}
	ergo._lookup_read({}, path).cause == "absent" with input as _with_f("s") with data.ergo_document as {}
	ergo._lookup_read({}, path).cause == "not_an_object" with input as _with_f("s") with data.ergo_document as {"which": "a"}
}

test_a_later_lookup_read_whose_key_is_a_longer_path_of_the_alias_fails_as_that_path_does if {
	path := ["$$params", "limits", {"named_by": "f", "steps": ["s", "z"]}]
	ergo._lookup_read({}, path).cause == "null" with input as _with_f({"s": null}) with data.ergo_params as {"limits": {"a": 1}}
	ergo._lookup_read({}, path).cause == "unusable" with input as _with_f({"s": 3}) with data.ergo_params as {"limits": {"a": 1}}
	ergo._lookup_read({}, path).cause == "absent" with input as _with_f({"s": {}}) with data.ergo_params as {"limits": {"a": 1}}
	ergo._lookup_read({}, path) == {"cause": "satisfied", "value": 1, "locations": ["$params:/limits/a"]} with input as _with_f({"s": {"z": "a"}}) with data.ergo_params as {"limits": {"a": 1}}
}

test_a_lookups_key_of_more_than_one_name_from_a_field_is_read_through_each_name if {
	seg := {"named_by_field": "severity", "steps": ["z"]}
	not ergo._lookup_step_flaw({"severity": {"z": "high"}}, seg)
	ergo._lookup_step_flaw({"severity": {}}, seg) == "absent"
	ergo._lookup_step_flaw({"severity": 3}, seg) == "unusable"
	ergo._lookup_step_flaw({"severity": {"z": 3}}, seg) == "unusable"
	ergo._lookup_step_flaw({"severity": {"z": null}}, seg) == "null"
	ergo._lookup_step_flaw({"severity": null}, seg) == "null"
	[i.name | some i in ergo._lookup_field_inputs({"severity": {"z": "high"}}, ["$$params", "limits", seg])] == ["severity.z"]
}

test_a_later_lookups_key_from_a_parent_is_a_root_and_a_key_from_the_first_items_alias_is_not if {
	parent_key := {"named_by": "build", "steps": ["key"]}
	check := {"later": {"path": ["$x", "m", parent_key]}}
	ergo._later_root_key(check, {}) == {"step": parent_key, "cause": "absent"} with input as {"ergo/names": {"build": {}}} with data.ergo_parent as {"build": "build"}
	ergo._later_root_key(check, {}) == {"step": parent_key, "cause": "unusable"} with input as {"ergo/names": {"build": {"key": 3}}} with data.ergo_parent as {"build": "build"}
	not ergo._later_root_key(check, {}) with input as {"ergo/names": {"build": {"key": "a"}}} with data.ergo_parent as {"build": "build"}
	not ergo._later_root_key({"later": {"path": ["$x", "m", {"named_by": "x", "steps": ["k"]}]}}, {}) with input as {"ergo/names": {"x": {}}} with data.ergo_parent as {}
}
