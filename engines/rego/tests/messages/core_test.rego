package ergo_test

import data.ergo
import rego.v1

test_message_of_an_object_whose_keys_are_long_counts_its_keys if {
	long := {"aaaaaaaaaaaa": 1, "bbbbbbbbbbbb": 2, "cccccccccccc": 3, "dddddddddddd": 4, "eeeeeeeeeeee": 5}
	ergo._m_object_item(long) == "an object with 5 keys"
}

test_message_prints_null_inside_a_flat_object if {
	ergo._m_flat_value(null)
	ergo._m_flat(null) == "null"
	ergo._m_object_item({"a": null}) == "{\"a\": null}"
}

test_message_names_the_kind_of_null if {
	ergo._m_kind(null) == "null"
}

test_message_a_check_whose_path_is_not_a_path_has_only_its_refs_as_sides if {
	ergo._m_found_sides({"op": "for", "path": "x"}) == []
}

test_a_null_before_an_unreadable_key_is_read_from_the_sides_a_check_already_carries if {
	check := {"$sides": [["s", {"named_by_field": "p"}]], "op": "present", "path": ["other"]}
	_piece_strings(ergo._m_null_key_parts({"s": null, "p": null}, check)) == ["p is null", "s is null"]
}

test_the_parts_said_for_a_null_before_a_key_are_clauses if {
	check := {"$sides": [["s", {"named_by_field": "p"}]], "op": "present", "path": ["other"]}
	ergo._m_null_key_parts({"s": null, "p": null}, check) == [ergo._m_clause("root", "p", "null", "p is null"), ergo._m_clause("root", "s", "null", "s is null")]
	keyed := ergo._s_written_check("m named by $params.k is 1")
	missing := ergo._m_clause("root", "$params.k", "absent", "$params.k is missing")
	ergo._m_null_key_parts({"m": 3}, keyed) == [missing, ergo._m_clause("root", "m", "unusable", "m is 3, which isn't an object")] with data.ergo_params as {}
	beside := object.union(check, {"$sides": [["s", {"named_by_field": "p"}], ["q"]]})
	fault := ergo._m_clause("root", "p", "unusable", "p is 4, which isn't text")
	ergo._m_null_key_parts({"s": null, "p": 4}, beside) == [fault, ergo._m_clause("root", "s", "null", "s is null"), ergo._m_clause("root", "q", "absent", "q is missing")]
}

test_message_of_an_unusable_check_with_nothing_to_blame_repeats_its_expression if {
	check := {"$sides": [], "op": "present", "path": ["x"], "expression": "x exists"}
	ergo._m_message(check, {"x": 1}, "unusable") == "x exists is false"
}

test_message_of_a_check_with_no_value_to_show_repeats_its_expression if {
	check := {"$sides": [], "op": "present", "path": ["x"], "expression": "x exists"}
	ergo._m_message(check, {"x": 1}, "value") == "x exists is false"
}

test_message_of_a_missing_check_that_finds_nothing_missing_repeats_its_expression if {
	check := {"$sides": [], "op": "present", "path": ["x"], "expression": "x exists"}
	ergo._m_message(check, {"x": 1}, "absent") == "x exists is false"
	ergo._m_message(check, {"x": 1}, "null") == "x exists is false"
}

test_message_of_exists_on_a_null_field_says_it_is_null_whatever_cause_the_line_has if {
	check := {"$sides": [["x"]], "op": "present", "path": ["x"], "expression": "x exists"}
	ergo._m_message(check, {"x": null}, "absent") == "x is null"
}

_said_of(sentence, subj, cause, params) := said if {
	said := ergo._message_said(ergo._s_written_check(sentence), subj, cause) with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as params
}

_message_of(sentence, subj, cause, params) := m if {
	m := ergo._message(ergo._s_written_check(sentence), subj, cause) with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as params
}

test_a_message_is_its_pieces_joined_with_and if {
	[_piece_strings(g) | some g in _said_of("v is w", {"v": 3, "w": 4}, "value", {})] == [["v is 3", "w is 4"]]
	_message_of("v is w", {"v": 3, "w": 4}, "value", {}) == "v is 3, and w is 4"
}

test_a_message_keeps_what_a_count_says_as_its_clauses if {
	subj := {"es": [{}, {}]}
	[[counted]] := _said_of("count of es whose v is at least $params.min is 0", subj, "unusable", {"min": "s"})
	[c.kind | some c in counted] == ["root", "item", "item"]
	text := `$params.min is "s", which isn't a number; item 1 of es: v is missing; item 2 of es: v is missing`
	ergo._m_clauses_text(ergo._m_clauses_shown(counted)) == text
	_message_of("count of es whose v is at least $params.min is 0", subj, "unusable", {"min": "s"}) == text
}

test_a_key_that_cant_be_read_and_the_value_before_it_are_two_groups_of_the_message if {
	[_piece_strings(g) | some g in _said_of("m named by $params.k is 1", {"m": 3}, "unusable", {})] == [["$params.k is missing"], ["m is 3, which isn't an object"]]
	_message_of("m named by $params.k is 1", {"m": 3}, "unusable", {}) == "$params.k is missing; m is 3, which isn't an object"
}

test_a_row_says_what_else_it_cant_read_beside_a_key_it_cant_read if {
	check := {"op": "compare", "cmp": "eq", "left": ["k"], "right": ["m", {"ref": ["$$params", "k"]}], "expression": "k is m named by $params.k"}
	row := object.union(check, {"ergo/row": true})
	_piece_strings(ergo._m_unkeyed_said({}, row, "absent")) == ["k is missing"] with data.ergo_params as {}
	ergo._m_message(row, {}, "absent") == "$params.k is missing, and k is missing" with data.ergo_params as {}
	ergo._m_unkeyed_said({}, check, "absent") == [] with data.ergo_params as {}
}

test_a_list_after_is_in_ignoring_case_names_each_item_that_isnt_text_in_list_order if {
	field := {"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case"}
	ergo._message(field, {"x": "a", "ys": ["A", 3]}, "unusable") == "item 2 of ys is 3, which isn't text"
	ergo._message(field, {"x": 3, "ys": ["a", null, {"a": 1}]}, "unusable") == `x is 3, which isn't text, and item 2 of ys is null; item 3 of ys is {"a": 1}, which isn't text`
	ergo._message(object.union(field, {"cmp": "not_in"}), {"x": "a", "ys": [null]}, "null") == "item 1 of ys is null"
	ergo._message(object.union(field, {"ergo/row": true}), {"ys": [null]}, "null") == "x is missing, and item 1 of ys is null"
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._message(ref, {"x": "a"}, "unusable") == "item 1 of $params.l is 1, which isn't text" with data.ergo_params as {"l": [1, "a"]}
	ergo._message(ref, {"x": "a"}, "null") == "item 1 of $params.l is null" with data.ergo_params as {"l": [null]}
	ergo._message(object.union(ref, {"ergo/row": true}), {}, "null") == "x is missing, and item 1 of $params.l is null" with data.ergo_params as {"l": [null]}
	ergo._message(ref, {"x": "a"}, "unusable") == `$params.l is "s", which isn't a list` with data.ergo_params as {"l": "s"}
}

test_a_row_with_a_value_after_contains_ignoring_case_that_cant_be_read_says_only_that_value_whatever_the_list_holds if {
	field := {"op": "compare", "left": ["labels"], "cmp": "includes", "right": ["w"], "ignoring": "case", "ergo/row": true}
	ergo._message(field, {"labels": ["a", null]}, "absent") == "w is missing"
	ergo._message(field, {"labels": ["a", null], "w": null}, "null") == "w is null"
	join := object.union(field, {"right": {"join": [{"literal": "B"}, ["rest"]], "text": `"B" followed by rest`}})
	ergo._message(join, {"labels": ["a", null], "rest": null}, "null") == "rest is null"
	ref := {"op": "excludes", "path": ["labels"], "values": {"ref": ["$$params[]", "bad"]}, "ignoring": "case", "ergo/row": true}
	ergo._message(ref, {"labels": ["a", null]}, "absent") == "$params.bad is missing" with data.ergo_params as {}
	ergo._message(ref, {"labels": ["a", null]}, "null") == "item 2 of labels is null" with data.ergo_params as {"bad": ["x"]}
	every_cmp := {"op": "compare", "left": ["labels"], "cmp": "includes_all", "right": ["wl"], "ignoring": "case", "ergo/row": true}
	ergo._message(every_cmp, {"wl": ["x", null]}, "absent") == "labels is missing, and item 2 of wl is null"
}

test_a_field_before_contains_ignoring_case_that_cant_be_read_is_said_beside_a_ref_or_a_piece_after_it_that_isnt_text if {
	ref := {"op": "includes", "path": ["labels"], "value": {"ref": ["$$params", "x"]}, "ignoring": "case"}
	[p.text | some p in ergo._m_text_side_said({"labels": null}, ref)] == ["labels is null"] with data.ergo_params as {"x": 3}
	[p.text | some p in ergo._m_text_side_said({}, ref)] == ["labels is missing"] with data.ergo_params as {"x": [3]}
	join := {"op": "compare", "left": ["labels"], "cmp": "includes", "right": {"join": [{"literal": "B"}, ["x"]], "text": `"B" followed by x`}, "ignoring": "case"}
	[p.text | some p in ergo._m_text_side_said({"labels": null, "x": 3}, join)] == ["labels is null"]
	[p.text | some p in ergo._m_text_side_said({"x": 3}, join)] == ["labels is missing"]
	ergo._m_text_side_said({"labels": null, "x": "b"}, join) == []
	ergo._m_text_side_said({"labels": null}, ref) == [] with data.ergo_params as {"x": "b"}
}

test_a_list_before_contains_ignoring_case_names_each_item_that_isnt_text_in_list_order if {
	every check in [
		{"op": "includes", "path": ["labels"], "value": "bug", "ignoring": "case"},
		{"op": "excludes", "path": ["labels"], "values": ["bug"], "ignoring": "case"},
		{"op": "not_includes_all", "path": ["labels"], "values": ["bug"], "ignoring": "case"},
	] {
		ergo._message(check, {"labels": ["bug", null]}, "null") == "item 2 of labels is null"
		ergo._message(check, {"labels": ["bug", 3]}, "unusable") == "item 2 of labels is 3, which isn't text"
		ergo._message(check, {"labels": [null, " BUG", 4]}, "unusable") == "item 1 of labels is null; item 3 of labels is 4, which isn't text"
		ergo._message(check, {"labels": "bug"}, "unusable") == `labels is "bug", which isn't a list`
	}
}

test_contains_a_field_ignoring_case_says_only_the_side_that_cant_be_used if {
	one := {"op": "compare", "left": ["labels"], "cmp": "includes", "right": ["w"], "ignoring": "case"}
	ergo._message(one, {"labels": ["Bug"], "w": 3}, "unusable") == "w is 3, which isn't text"
	ergo._message(one, {"labels": ["Bug"], "w": ["bug"]}, "unusable") == `w is ["bug"], which isn't text`
	ergo._message(one, {"labels": ["a", 3], "w": "A"}, "unusable") == "item 2 of labels is 3, which isn't text"
	ergo._message(one, {"labels": "a", "w": "A"}, "unusable") == `labels is "a", which isn't a list`
	ergo._message(one, {"labels": ["a", null], "w": "A"}, "null") == "item 2 of labels is null"
	every_cmp := {"op": "compare", "left": ["labels"], "cmp": "includes_all", "right": ["wl"], "ignoring": "case"}
	ergo._message(every_cmp, {"labels": ["X"], "wl": ["x", 3]}, "unusable") == "item 2 of wl is 3, which isn't text"
	ergo._message(every_cmp, {"labels": ["X"], "wl": ["x", null]}, "null") == "item 2 of wl is null"
	ergo._message(every_cmp, {"labels": ["X"], "wl": 5}, "unusable") == "wl is 5, which isn't a list"
	ergo._message(every_cmp, {"labels": ["X", 4], "wl": ["x", null]}, "unusable") == "item 2 of labels is 4, which isn't text, and item 2 of wl is null"
}

test_contains_a_followed_by_ignoring_case_says_only_the_side_that_cant_be_used if {
	join := {"op": "compare", "left": ["labels"], "cmp": "includes", "right": {"join": [{"literal": "B"}, ["rest"]], "text": `"B" followed by rest`}, "ignoring": "case"}
	ergo._message(join, {"labels": ["Bug"], "rest": 4}, "unusable") == "rest is 4, which isn't text"
	ergo._message(join, {"labels": ["a", 3], "rest": "ug"}, "unusable") == "item 2 of labels is 3, which isn't text"
	ergo._message(join, {"labels": "a", "rest": "ug"}, "unusable") == `labels is "a", which isn't a list`
	ergo._message(join, {"labels": ["a", null], "rest": "ug"}, "null") == "item 2 of labels is null"
}

test_contains_a_ref_ignoring_case_says_the_ref_isnt_text if {
	one := {"op": "includes", "path": ["labels"], "value": {"ref": ["$$params", "w"]}, "ignoring": "case"}
	ergo._message(one, {"labels": ["Bug"]}, "unusable") == `$params.w is ["bug"], which isn't text` with data.ergo_params as {"w": ["bug"]}
	ergo._message(one, {"labels": ["Bug", 3]}, "unusable") == "item 2 of labels is 3, which isn't text, and $params.w is 4, which isn't text" with data.ergo_params as {"w": 4}
}

test_a_list_walked_from_the_input_after_is_in_ignoring_case_names_each_item_it_cant_use_as_the_walk_names_it if {
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	ergo._message(ref, {"x": "a"}, "unusable") == "item 1 of $input.cs: name is null; item 3 of $input.cs: name is true, which isn't text" with data.ergo_document as {"cs": [{"name": null}, {"name": "a"}, {"name": true}]}
	ergo._message(ref, {"x": "a"}, "unusable") == "item 2 of $input.cs: name is 3, which isn't text" with data.ergo_document as {"cs": [{"name": "a"}, {"name": 3}]}
	ergo._message(ref, {"x": "a"}, "unusable") == "item 1 of $input.cs: name is missing; item 2 of $input.cs: name is 3, which isn't text" with data.ergo_document as {"cs": [{}, {"name": 3}]}
	ergo._message(ref, {"x": "a"}, "unusable") == "item 1 of $input.cs is 3, which isn't an object; item 2 of $input.cs: name is 5, which isn't text" with data.ergo_document as {"cs": [3, {"name": 5}]}
}

test_a_list_after_is_in_ignoring_case_that_cant_be_used_is_said_beside_a_field_that_cant_be_read_whatever_its_cause if {
	field := {"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case", "ergo/row": true}
	ergo._message(field, {"ys": ["a", null]}, "absent") == "x is missing, and item 2 of ys is null"
	ergo._message(field, {"ys": [3]}, "unusable") == "x is missing, and item 1 of ys is 3, which isn't text"
	ergo._message(field, {"x": null, "ys": [3]}, "unusable") == "x is null, and item 1 of ys is 3, which isn't text"
	ergo._message(field, {"x": 3, "ys": ["a", null]}, "unusable") == "x is 3, which isn't text, and item 2 of ys is null"
	ref := {"op": "in", "path": ["$$params", "k"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case", "ergo/row": true}
	ergo._message(ref, {}, "absent") == "$params.k is missing, and item 2 of $params.l is null" with data.ergo_params as {"l": ["a", null]}
	ergo._message(ref, {}, "unusable") == "$params.k is 3, which isn't text, and item 2 of $params.l is null" with data.ergo_params as {"k": 3, "l": ["a", null]}
	ergo._message(ref, {}, "unusable") == "$params.k is missing, and item 1 of $params.l is 3, which isn't text" with data.ergo_params as {"l": [3]}
}

test_a_list_walked_from_the_input_after_is_in_ignoring_case_is_said_beside_a_field_that_cant_be_read_whatever_its_cause if {
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case", "ergo/row": true}
	ergo._message(ref, {}, "absent") == "x is missing, and item 2 of $input.cs: name is null" with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
	ergo._message(ref, {"x": 3}, "unusable") == "x is 3, which isn't text, and item 2 of $input.cs: name is null" with data.ergo_document as {"cs": [{"name": "a"}, {"name": null}]}
	params := object.union(ref, {"path": ["$$params", "k"]})
	ergo._message(params, {}, "absent") == "$params.k is null, and item 2 of $input.cs: name is missing" with data.ergo_document as {"cs": [{"name": "a"}, {}]} with data.ergo_params as {"k": null}
}

test_a_list_after_is_in_ignoring_case_names_three_items_it_cant_use_and_counts_the_rest if {
	l := [1, 2, 3, 4, 5, 6, 7, null]
	said := "item 1 of $params.l is 1, which isn't text; item 2 of $params.l is 2, which isn't text; item 3 of $params.l is 3, which isn't text; and 5 more"
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._message(ref, {"x": "a"}, "unusable") == said with data.ergo_params as {"l": l}
	ergo._m_for_root_text({"x": "a"}, ref, ["$$params[]", "l"], "unusable") == said with data.ergo_params as {"l": l}
	field := {"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case"}
	ergo._message(field, {"x": "a", "ys": [null, null, null, 3]}, "unusable") == "item 1 of ys is null; item 2 of ys is null; item 3 of ys is null; and 1 more"
	ergo._message(field, {"x": "a", "ys": [null, 2, null]}, "unusable") == "item 1 of ys is null; item 2 of ys is 2, which isn't text; item 3 of ys is null"
}

test_a_walked_part_list_after_is_in_ignoring_case_names_each_item_as_a_walk_does_after_what_the_field_cant_give if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	leaf := {"op": "compare", "cmp": "in", "left": ["v"], "right": part, "ignoring": "case"}
	three := {"v": 3, "p": [{"name": "a"}, {}]}
	_piece_strings(ergo._m_message_pieces(ergo._m_with_sides(ergo._m_walked(leaf, three)), three, "unusable")) == ["v is 3, which isn't text", "item 2 of pl: name is missing"] with input as {"ergo/names": {"ergo/subject": three}}
	broken := {"v": "a", "p": [{"name": 3}, {}]}
	_piece_strings(ergo._m_message_pieces(ergo._m_with_sides(ergo._m_walked(leaf, broken)), broken, "unusable")) == ["item 1 of pl: name is 3, which isn't text; item 2 of pl: name is missing"] with input as {"ergo/names": {"ergo/subject": broken}}
	five := {"v": 3, "p": [{"name": "a"}, {"name": 5}]}
	_piece_strings(ergo._m_message_pieces(ergo._m_with_sides(ergo._m_walked(leaf, five)), five, "unusable")) == ["v is 3, which isn't text", "item 2 of pl: name is 5, which isn't text"] with input as {"ergo/names": {"ergo/subject": five}}
	params := {"p": [{"name": "a"}, {}]}
	row := object.union(object.union(leaf, {"left": ["$$params", "k"]}), {"ergo/row": true})
	_piece_strings(ergo._m_message_pieces(ergo._m_with_sides(ergo._m_walked(row, params)), params, "absent")) == ["$params.k is null", "item 2 of pl: name is missing"] with input as {"ergo/names": {"ergo/subject": params}} with data.ergo_params as {"k": null}
}

test_a_walked_part_list_after_is_in_ignoring_case_is_said_after_the_field_so_its_part_is_one_of_the_lists_a_message_names_last if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	leaf := {"op": "compare", "cmp": "in", "left": ["v"], "right": part, "ignoring": "case"}
	"pl" in ergo._m_list_names(leaf)
	"pl.name" in ergo._m_list_names(leaf)
	ergo._m_list_names(object.union(leaf, {"right": ["ys"]})) == {"ys"}
	ergo._m_list_names(object.remove(leaf, ["ignoring"])) == set()
}

test_a_ref_after_is_in_ignoring_case_that_walks_the_input_names_each_list_along_it if {
	c := {"op": "in", "path": ["v"], "values": {"ref": ["$$input[]", "id"]}, "ignoring": "case"}
	ergo._m_list_names(c) == {"$input", "$input[].id"} with data.ergo_document as [{"id": "a"}]
	ergo._m_list_names(c) == {"$input.id"} with data.ergo_document as {"id": ["a"]}
}

test_a_row_says_the_items_of_a_list_after_is_in_ignoring_case_read_from_each_item_of_a_subject_that_is_a_list_after_the_field_and_in_list_order if {
	c := {"op": "compare", "cmp": "in", "left": ["$$params", "v"], "right": [`${"alias":"thing","n":0,"of":null,"old":false}`, "states"], "ignoring": "case"}
	subj := [{"states": ["A"]}, {"states": [null, 4]}]
	ergo._m_row_text(c, subj, "unusable") == "$params.v is 3, which isn't text, and item 2 of thing: item 1 of states is null; item 2 of thing: item 2 of states is 4, which isn't text" with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as {"v": 3}
	ergo._m_row_text(c, subj, "unusable") == "item 2 of thing: item 1 of states is null; item 2 of thing: item 2 of states is 4, which isn't text" with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as {"v": "a"}
	ergo._m_row_text(c, [{"states": ["a", 3]}], "unusable") == "$params.v is null, and item 1 of thing: item 2 of states is 3, which isn't text" with input as {"ergo/names": {"ergo/subject": [{"states": ["a", 3]}]}} with data.ergo_params as {"v": null}
}

test_a_piece_that_is_a_clause_prints_as_its_text if {
	c := ergo._m_clause("root", "a", "absent", "a is missing")
	ergo._m_piece_text(c) == "a is missing"
	ergo._m_pieces_text([c, "x is null"]) == "a is missing, and x is null"
	ergo._m_pieces_once([c, "a is missing", "x is null"]) == [c, "x is null"]
}

test_the_parts_of_a_message_are_its_pieces_and_an_item_lead_goes_with_its_first_clause if {
	root := ergo._m_clause("root", "a", "absent", "a is missing")
	item := ergo._m_item_clause("item 1 of ys", "absent", [ergo._m_clause("root", "n", "absent", "n is missing"), ergo._m_clause("root", "k", "null", "k is null")])
	said := [["x is null", root], [[item, ergo._m_clause_more(2)]]]
	ergo._m_said_parts(said) == ["x is null", "a is missing", "item 1 of ys: n is missing", "k is null", "and 2 more"]
}

test_the_parts_of_a_message_give_each_item_under_an_item_its_own_part if {
	root := ergo._m_clause("root", "n", "absent", "n is missing")
	inner := ergo._m_item_clause("item 2 of zs", "absent", [root])
	own := object.union(ergo._m_item_clause("item 3 of zs", "null", []), {"text": "item 3 of zs is null"})
	outer := ergo._m_item_clause("item 1 of ys", "absent", [root, inner, own])
	ergo._m_said_parts([[[outer]]]) == ["item 1 of ys: n is missing", "item 1 of ys: item 2 of zs: n is missing", "item 1 of ys: item 3 of zs is null"]
	ergo._m_said_parts([[[outer]]]) == ergo._m_clause_lines(outer)
}

test_the_parts_of_a_message_keep_a_value_that_holds_a_semicolon_whole if {
	ergo._m_said_parts([[ergo._m_clause("root", "v", "unusable", `v is "a; b, and c", which isn't a number`)]]) == [`v is "a; b, and c", which isn't a number`]
}

test_a_state_piece_is_a_root_clause_with_the_state_as_its_cause if {
	ergo._m_state_piece({"name": "a", "state": "absent"}) == ergo._m_clause("root", "a", "absent", "a is missing")
	ergo._m_state_piece({"name": "a", "state": "null"}) == ergo._m_clause("root", "a", "null", "a is null")
}

test_a_state_piece_with_a_text_keeps_that_text if {
	ergo._m_state_piece({"name": "xs", "state": "absent", "text": "xs can't be read: x"}).text == "xs can't be read: x"
	ergo._m_state_piece({"name": "xs", "state": "absent", "text": "xs can't be read: x"}).cause == "absent"
}

_piece_strings(ps) := [ergo._m_piece_string(p) | some p in ps]

test_the_items_of_a_list_that_arent_text_are_one_list_clause if {
	subj := {"v": "a"}
	c := ergo._m_with_sides(ergo._s_written_check("v is in $params.l ignoring case"))
	said := ergo._m_text_list_said(subj, c, "unusable") with data.ergo_params as {"l": ["a", 3]} with input as {"ergo/names": {"ergo/subject": subj}}
	said == [ergo._m_clause("list", "$params.l", "unusable", "item 2 of $params.l is 3, which isn't text")]
}

test_the_values_a_message_shows_are_root_clauses_with_their_state if {
	ergo._m_value_clauses({"v": 3}, ["v"]) == [ergo._m_clause("root", "v", "value", "v is 3")]
	ergo._m_value_clauses({}, ["v"]) == [ergo._m_clause("root", "v", "absent", "v is missing")]
}

test_a_subject_that_isnt_an_object_is_a_clause_with_that_cause if {
	check := {"$sides": [["x"]], "op": "present", "path": ["x"], "expression": "x exists"}
	ergo._m_message_pieces(check, 3, "not_an_object") == [ergo._m_clause("root", "the subject", "not_an_object", "the subject is 3, which isn't an object")]
}

test_a_sum_that_needs_more_than_15_digits_is_a_clause if {
	subj := {"ns": [123456789012345678, 1]}
	c := ergo._m_with_sides(ergo._s_written_check("sum of ns is 3"))
	ergo._m_message_pieces(c, subj, "unusable") == [ergo._m_clause("root", "sum of ns", "unusable", "sum of ns needs more than 15 digits")] with input as {"ergo/names": {"ergo/subject": subj}}
}

test_a_key_piece_is_a_root_clause_named_by_the_key_and_its_state if {
	check := {"op": "compare", "cmp": "eq", "left": ["k"], "right": ["m", {"ref": ["$$params", "k"]}], "expression": "k is m named by $params.k"}
	ergo._m_key_pieces({}, check, "absent") == [ergo._m_clause("root", "$params.k", "absent", "$params.k is missing")] with data.ergo_params as {}
	ergo._m_key_states({}, check, "absent") == ["$params.k is missing"] with data.ergo_params as {}
}

test_a_failed_date_or_time_check_says_the_value_and_the_word_of_its_own_check if {
	_message_of("x is a date", {"x": "2026-02-30"}, "value", {}) == `x is "2026-02-30", which isn't a date`
	_message_of("x is a time", {"x": "2026-12-21"}, "value", {}) == `x is "2026-12-21", which isn't a time`
	_message_of("x is a date or time", {"x": 5}, "value", {}) == "x is 5, which isn't a date or time"
	_message_of("x is not a date", {"x": "2026-12-21"}, "value", {}) == `x is "2026-12-21"`
	_message_of("x is a number", {"x": "a"}, "value", {}) == `x is "a"`
}

test_a_value_message_says_a_field_key_of_more_than_one_name_right_after_the_path_that_reads_it if {
	subj := {"k": {"z": "a"}, "m": {"a": 1}, "n": 2, "ns": [1]}
	_message_of("m named by k.z is n", subj, "value", {}) == `m named by k.z is 1, and k.z is "a", and n is 2`
	_message_of("n is m named by k.z", subj, "value", {}) == `n is 2, and m named by k.z is 1, and k.z is "a"`
	_message_of("sum of ns is m named by k.z", subj, "value", {}) == `sum of ns is 1, and m named by k.z is 1, and k.z is "a"`
	_message_of("m named by k is n", {"k": "a", "m": {"a": 1}, "n": 2}, "value", {}) == "m named by k is 1, and n is 2"
}

test_a_value_message_says_a_key_read_through_the_subjects_own_name_after_the_path_that_reads_it if {
	subj := {"z": "y", "m": {"y": 2}}
	[ergo._m_piece_text(c) | some c in ergo._m_long_key_clauses(subj, ["m", {"named_by_field": "\u0003thing\u0003z"}])] == [`thing.z is "y"`] with input as {"ergo/names": {"ergo/subject": subj}}
}

test_a_value_message_of_exists_leaves_out_a_key_of_more_than_one_name if {
	_message_of("$params.m named by k.z exists", {"k": {"z": "x"}}, "value", {}) == "$params.m named by k.z is missing"
}

test_a_key_of_more_than_one_name_that_stops_at_a_null_says_the_name_that_is_null_beside_another_null if {
	_message_of("m named by k.z is null", {"k": null, "m": null}, "null", {}) == "k is null; m is null"
	ergo._m_key_piece({"k": null}, {"named_by_field": "k", "steps": ["z"]}).text == "k is null"
}
