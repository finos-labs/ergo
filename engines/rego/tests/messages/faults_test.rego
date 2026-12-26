package ergo_test

import data.ergo
import rego.v1

test_message_a_number_fits_the_kind_a_number if {
	ergo._m_fits_kind(5, "a number")
	not ergo._m_fits_kind("5", "a number")
}

test_message_kind_of_a_side_read_against_a_written_value_on_the_left if {
	check := {"op": "compare", "cmp": "eq", "left": {"literal": "a"}, "right": ["x"]}
	ergo._m_side_kind({}, check, ["x"]) == "text"
}

test_message_kind_of_a_side_is_ignoring_case_compares_is_text if {
	check := {"op": "compare", "cmp": "eq", "left": ["x"], "right": ["y"], "ignoring": "case"}
	ergo._m_side_kind({"x": 3, "y": "a"}, check, ["x"]) == "text"
	ergo._m_side_kind({"x": "a", "y": 3}, check, ["y"]) == "text"
}

test_a_key_fault_piece_is_a_clause_that_says_the_key_isnt_text if {
	check := {"op": "compare", "cmp": "eq", "left": ["k"], "right": ["m", {"ref": ["$$params", "k"]}], "expression": "k is m named by $params.k"}
	ergo._m_key_fault_pieces({}, check) == [ergo._m_clause("root", "$params.k", "unusable", "$params.k is 3, which isn't text")] with data.ergo_params as {"k": 3}
	ergo._m_key_faults({}, check) == ["$params.k is 3, which isn't text"] with data.ergo_params as {"k": 3}
	field := {"op": "present", "path": ["m", {"named_by_field": "p"}]}
	ergo._m_key_fault_pieces({"p": 4}, field) == [ergo._m_clause("root", "p", "unusable", "p is 4, which isn't text")]
	named := {"op": "present", "path": ["m", {"named_by": "e"}]}
	ergo._m_key_fault_pieces({}, named) == [ergo._m_clause("root", "e", "unusable", "e is 5, which isn't text")] with input as {"ergo/names": {"e": 5}}
}

test_the_fallback_of_a_message_is_clauses_printed_as_the_old_text if {
	written := {"op": "present", "path": ["v"], "expression": "v is present"}
	ergo._m_fallback(written) == [ergo._m_clause("root", "v is present", "value", "v is present is false")]
	ergo._m_fallback({"op": "present", "path": ["v"]}) == [ergo._m_clause("root", "the check", "value", "the check is false")]
	params := {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["$$params", "n"]}
	ergo._m_fallback(params) == [ergo._m_clause("root", "$params", "unusable", "$params is 3, which isn't an object")] with data.ergo_params as 3
	ergo._m_fallback_text(written) == "v is present is false"
	ergo._m_fallback_text(params) == "$params is 3, which isn't an object" with data.ergo_params as 3
}

test_the_faults_of_a_message_are_clauses_that_say_what_a_value_isnt if {
	c := ergo._m_with_sides(ergo._s_written_check("v is at least 3"))
	ergo._m_faults({"v": "a"}, c) == [ergo._m_clause("root", "v", "unusable", `v is "a", which isn't a number`)]
	t := ergo._m_with_sides(ergo._s_written_check("v is in xs ignoring case"))
	ergo._m_faults({"v": "a", "xs": [3]}, t) == [ergo._m_clause("list", "xs", "unusable", "item 1 of xs is 3, which isn't text")]
}

test_the_parents_a_message_blames_are_clauses_that_say_which_cant_hold_the_next_key if {
	c := ergo._m_with_sides(ergo._s_written_check("m.x is 1"))
	m := ergo._m_clause("root", "m", "unusable", "m is 3, which isn't an object")
	ergo._m_blocked({"m": 3}, c) == [m]
	ergo._m_blocked_early({"m": 3}, c) == [m]
	ergo._m_parent_clause({"m": 3}, c, "m.x") == ["m is 3, which isn't an object"]
	p := ergo._m_clause("root", "$params.p", "unusable", "$params.p is 3, which isn't an object")
	early := ergo._m_with_sides(ergo._s_written_check("v is $params.p.q"))
	ergo._m_params_faults_early({"v": 1}, early) == [p] with data.ergo_params as {"p": 3}
	late := ergo._m_with_sides(ergo._s_written_check("v is in $params.p named by k"))
	ergo._m_blocked_late({"v": 1, "k": "a"}, late) == [p] with data.ergo_params as {"p": 3}
}

test_a_ref_a_message_cant_read_is_blamed_with_a_clause if {
	c := ergo._m_with_sides(ergo._s_written_check("v is in $params.p.q"))
	ergo._m_ref_blocked(c) == [ergo._m_clause("root", "$params.p", "unusable", "$params.p is 3, which isn't an object")] with data.ergo_params as {"p": 3}
	ergo._m_ref_breaks(["$$params[]", "p", "q"]) == ["$params.p is 3, which isn't an object"] with data.ergo_params as {"p": 3}
}

test_the_items_after_ignoring_case_a_message_blames_are_list_clauses_and_a_walk_on_the_right_is_a_root if {
	rc := {"op": "in", "path": ["v"], "values": {"ref": ["$$params[]", "objs", "x"]}, "ignoring": "case"}
	text := "item 1 of $params.objs: x is 3, which isn't text; item 2 of $params.objs: x is missing"
	ergo._m_text_ref_walks(rc) == [ergo._m_clause("list", "$params.objs[].x", "unusable", text)] with data.ergo_params as {"objs": [{"x": 3}, {}]}
	plain := object.remove(rc, ["ignoring"])
	ergo._m_unusable_ref_walks(plain) == [ergo._m_clause("root", "$params.objs[].x", "unusable", "item 2 of $params.objs is 4, which isn't an object")] with data.ergo_params as {"objs": [{"x": "a"}, 4]}
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	broken := {"v": "a", "p": [{"name": 3}, {}]}
	c := ergo._m_with_sides(ergo._m_walked({"op": "compare", "cmp": "in", "left": ["v"], "right": part, "ignoring": "case"}, broken))
	ergo._m_text_side_walks(broken, c) == [ergo._m_clause("list", "pl.name", "unusable", "item 1 of pl: name is 3, which isn't text; item 2 of pl: name is missing")] with input as {"ergo/names": {"ergo/subject": broken}}
}

test_an_input_that_isnt_an_object_is_a_clause_with_that_cause if {
	c := ergo._m_with_sides(ergo._s_written_check("v is $input.k"))
	ergo._m_input_one_refs(c) == [ergo._m_clause("root", "$input", "not_an_object", "$input is [1], which isn't an object")] with data.ergo_document as [1]
}

test_the_input_and_the_params_said_beside_each_other_are_clauses if {
	c := ergo._m_with_sides(ergo._s_written_check("v is $params.m named by $input.k"))
	input_clause := ergo._m_clause("root", "$input", "unusable", "$input is [1], which isn't an object")
	params_clause := ergo._m_clause("root", "$params", "unusable", "$params is 3, which isn't an object")
	ergo._m_params_beside_input(c) == [input_clause, params_clause] with data.ergo_params as 3 with data.ergo_document as [1]
	ergo._m_params_break(["$$params", "m"]) == ["$params is 3, which isn't an object"] with data.ergo_params as 3
}

test_an_empty_list_after_contains_all_of_ignoring_case_isnt_a_list_with_at_least_one_value if {
	ergo._m_text_right_kind("excludes_all", []) == "a list with at least one value"
	ergo._message({"op": "compare", "left": ["labels"], "cmp": "includes_all", "right": ["wl"], "ignoring": "case"}, {"labels": ["a"], "wl": []}, "unusable") == "wl is [], which isn't a list with at least one value"
}

test_an_empty_list_from_a_ref_after_contains_of_ignoring_case_isnt_a_list_with_at_least_one_value if {
	every op in ["includes", "excludes", "includes_some", "not_includes_all"] {
		check := {"op": op, "path": ["labels"], "values": {"ref": ["$$params[]", "vs"]}, "ignoring": "case"}
		ergo._m_ref_list_fault(check) == [[check.values, "a list with at least one value"]] with data.ergo_params as {"vs": []}
		ergo._message(check, {"labels": ["Bug"]}, "unusable") == "$params.vs is [], which isn't a list with at least one value" with data.ergo_params as {"vs": []}
	}
	ergo._m_ref_list_fault({"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "vs"]}, "ignoring": "case"}) == [] with data.ergo_params as {"vs": []}
}

test_a_field_that_cant_be_read_is_said_beside_an_empty_list_from_a_ref_after_contains_of_ignoring_case if {
	every op in ["includes", "excludes", "includes_some", "not_includes_all"] {
		check := {"op": op, "path": ["labels"], "values": {"ref": ["$$params[]", "vs"]}, "ignoring": "case"}
		[p.text | some p in ergo._m_text_side_said({"labels": null}, check)] == ["labels is null"] with data.ergo_params as {"vs": []}
		[p.text | some p in ergo._m_text_side_said({}, check)] == ["labels is missing"] with data.ergo_params as {"vs": []}
		[p.text | some p in ergo._m_text_side_said({}, check)] == ["labels is missing"] with data.ergo_params as {"vs": 3}
		ergo._list_flaw(check, {"labels": null}) == {"unusable", "null"} with data.ergo_params as {"vs": []}
	}
	ergo._list_flaw({"op": "includes", "path": ["labels"], "values": {"ref": ["$$params[]", "vs"]}, "ignoring": "case"}, {"labels": ["a"]}) == {"null"} with data.ergo_params as {"vs": [null]}
}

test_a_key_of_several_names_says_where_it_stops if {
	key := {"ref": ["$$params", "a", "b"]}
	ergo._m_key_fault_piece(null, key).text == `$params.a is "x", which isn't an object` with data.ergo_params as {"a": "x"}
	ergo._m_key_fault_piece(null, key).text == "$params.a is [1], which isn't an object" with data.ergo_params as {"a": [1]}
	ergo._m_key_fault_piece(null, key).text == "$params.a.b is 3, which isn't text" with data.ergo_params as {"a": {"b": 3}}
	ergo._m_key_name_where_null(key) == "$params.a" with data.ergo_params as {"a": null}
	ergo._m_key_name_where_null(key) == "$params.a.b" with data.ergo_params as {"a": {"b": null}}
	ergo._m_key_name_where_null({"ref": ["$$params", "a", "b", "c"]}) == "$params.a.b" with data.ergo_params as {"a": {"b": null}}
	ergo._m_key_piece(null, key).text == "$params.a is null" with data.ergo_params as {"a": null}
	ergo._m_from_ref_text({"ref": key.ref, "kind": "text"}, "null") == "$params.a is null" with data.ergo_params as {"a": null}
}

test_a_key_read_from_an_input_that_is_a_list_is_no_key_fault_so_the_values_the_check_misses_stay_unsaid if {
	not ergo._m_key_fault_piece({}, {"ref": ["$$input", "k"]}) with data.ergo_document as [{"k": "a"}]
	not ergo._m_key_fault_piece({}, {"ref": ["$$params", "k"]}) with data.ergo_params as 3
	ergo._m_key_fault_piece({}, {"ref": ["$$params", "a", "b"]}).text == `$params.a is "x", which isn't an object` with data.ergo_params as {"a": "x"}
}

test_a_field_key_of_more_than_one_name_says_the_name_it_cant_read_past if {
	check := {"op": "present", "path": ["m", {"named_by_field": "k", "steps": ["z"]}]}
	ergo._m_key_pieces({"k": null}, check, "null") == [ergo._m_clause("root", "k.z", "null", "k is null")]
	ergo._m_key_pieces({"k": {"z": null}}, check, "null") == [ergo._m_clause("root", "k.z", "null", "k.z is null")]
	ergo._m_key_pieces({"k": {}}, check, "absent") == [ergo._m_clause("root", "k.z", "absent", "k.z is missing")]
	ergo._m_key_pieces({}, check, "absent") == [ergo._m_clause("root", "k.z", "absent", "k.z is missing")]
	ergo._m_key_fault_pieces({"k": 3}, check) == [ergo._m_clause("root", "k.z", "unusable", "k is 3, which isn't an object")]
	ergo._m_key_fault_pieces({"k": {"z": 3}}, check) == [ergo._m_clause("root", "k.z", "unusable", "k.z is 3, which isn't text")]
	ergo._m_key_fault_pieces({"k": {"z": "a"}}, check) == []
}

test_a_key_read_through_an_alias_that_is_an_object_says_the_name_it_cant_read_past_when_a_name_inside_is_null if {
	check := {"op": "present", "path": ["x", {"named_by": "m", "steps": ["k", "j"]}]}
	ergo._m_key_pieces({}, check, "null") == [ergo._m_clause("root", "m.k.j", "null", "m.k is null")] with input as {"ergo/names": {"m": {"k": null}}}
	ergo._m_key_pieces({}, check, "null") == [ergo._m_clause("root", "m.k.j", "null", "m.k.j is null")] with input as {"ergo/names": {"m": {"k": {"j": null}}}}
}

test_a_position_of_the_subjects_own_name_on_a_subject_that_isnt_a_list_says_the_subject_isnt_a_list if {
	step := {"named_by_field": "\u0003thing\u0003\u00040"}
	ergo._m_fk_problem({"id": "t1"}, step) == ["unusable", `thing is {"id": "t1"}, which isn't a list`]
	ergo._m_fk_problem({"id": "t1"}, {"named_by_field": "\u0003thing\u0003k"}) == ["absent", "thing.k is missing"]
	ergo._m_fk_problem([], step) == ["absent", "item 1 of thing is missing"]
}

test_an_elapsed_side_says_a_number_out_of_the_range_of_a_time_as_a_value_that_isnt_a_time if {
	side := {"unit": "days", "elapsed_from": ["s"], "elapsed_to": ["e"], "text": "days elapsed from s to e"}
	ergo._m_parts_fault({"s": 0, "e": 9000000001}, side) == [[["e"], "a time"]]
	ergo._m_parts_fault({"s": -10000000000, "e": "2026-01-01T00:00:00Z"}, side) == [[["s"], "a time"]]
	ergo._m_parts_fault({"s": 1e20, "e": 9000000000.5}, side) == [[["s"], "a time"], [["e"], "a time"]]
	ergo._m_parts_fault({"s": "2026-01-01", "e": 10000000000}, side) == [[["e"], "a time"]]
	not ergo._m_parts_fault({"s": -9000000000, "e": 9000000000}, side)
}
