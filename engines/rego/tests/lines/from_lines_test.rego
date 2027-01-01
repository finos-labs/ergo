package ergo_test

import data.ergo
import rego.v1

test_a_check_on_an_item_that_isnt_an_object_keeps_its_words_when_the_requirement_names_no_subject if {
	ergo._named_check({"op": "exists"}, {}, 3) == {"op": "exists"}
	ergo._named_check({"op": "exists"}, {"subject": "t"}, 3) == {"op": "exists", "label": "t"}
}

test_a_requirement_that_reads_parts_only_by_name_runs_without_a_scope_because_a_scope_makes_opa_work_out_every_row_again if {
	parts := {"parts": {"s": {"cov": {}}}}
	not ergo._scoped_of({"subject": "s", "checks": {"c": {"op": "present", "path": [ergo._p_marker("cov", 1, null, false), "b", "x"]}}}) with data.ergo_subject_sentences as parts
	ergo._scoped_of({"subject": "s", "checks": {"c": {"op": "present", "path": [ergo._p_marker("cov", 1, null, true), "b", "x"]}}}) with data.ergo_subject_sentences as parts
}

test_a_check_with_a_for_key_and_no_op_is_a_for_check if {
	ergo._for_check({"for": "every xs as m", "assert": "m.v is 1"})
	ergo._for_check({"op": "for"})
	not ergo._for_check({"op": "all_of"})
}

test_a_from_line_note_about_mixed_types_says_one_clause_per_item_so_each_item_entry_gets_its_own if {
	req := {"subject": "s", "from": ["things"]}
	mixed := {"types": [["text", ["things", 0], "a"], ["a number", ["things", 1], 1]], "plain": true}
	ergo._fl_note_clauses(req, mixed) == ["item 1 of things is text", "item 2 of things is a number"]
	beside := {"list": {"c": ["things", 0, "xs"]}, "other": {"c": ["things", 1, "xs"], "v": 3}}
	ergo._fl_note_clauses(req, beside) == ["item 1 of things: xs is a list", "item 2 of things: xs is a number"]
}

_keyed_scans := {"s": {"from": ["scans", {"each_as": "subject", "keys": {"ref": ["$$params", "required"]}}]}}

test_keys_named_by_each_of_whose_values_mix_types_name_the_first_value_of_each_type if {
	resolved := ergo._resolved_subjects with data.ergo_subjects as _keyed_scans
	doc := {"scans": {"dast": null, "sast": {"x": 1}, "sbom": {"y": 2}, "sca": "done"}}
	[n] := ergo._fl_plain_types(doc, {"subject": "s"}) with data.ergo_params as {"required": ["sca", "sast", "iac", "dast", "sbom"]} with data.ergo_subjects as _keyed_scans with data.ergo_resolved as resolved
	ergo._fl_note_text({"subject": "s"}, n) == "scans.sast is an object, scans.sca is text" with data.ergo_subjects as _keyed_scans with data.ergo_resolved as resolved
}

test_keys_named_by_each_of_of_one_type_beside_missing_keys_give_no_note if {
	resolved := ergo._resolved_subjects with data.ergo_subjects as _keyed_scans
	not ergo._fl_plain_types({"scans": {"sast": "a", "sca": "b"}}, {"subject": "s"}) with data.ergo_params as {"required": ["sast", "sca", "iac"]} with data.ergo_subjects as _keyed_scans with data.ergo_resolved as resolved
}

test_a_failing_row_over_an_empty_list_is_read_again_with_a_list_after_is_in_ignoring_case_that_walks_a_subject_or_input_that_is_a_list if {
	field := {"op": "compare", "cmp": "in", "left": ["x"], "right": [`${"alias":"thing","n":0,"of":null,"old":true}`, "states"], "ignoring": "case"}
	every_field := {"op": "every", "path": [`${"alias":"thing","n":0,"of":null,"old":false}`, "xs", "v"], "check": field, "whose": [], "if_any": false, "label": "thing"}
	raw := {"passed": false, "inputs": [{"value": []}]}
	subj := [{"xs": [], "states": ["A"]}, {"xs": [], "states": ["b", 3]}]
	ergo._walk_read_again(raw, every_field) with input as {"ergo/names": {"ergo/subject": subj}}
	not ergo._walk_read_again(raw, object.union(object.remove(every_field, ["check"]), {"check": object.remove(field, ["ignoring"])})) with input as {"ergo/names": {"ergo/subject": subj}}
	not ergo._walk_read_again(object.union(raw, {"inputs": [{"value": [1]}]}), every_field) with input as {"ergo/names": {"ergo/subject": subj}}
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "ok"]}, "ignoring": "case"}
	every_ref := {"op": "every", "path": ["xs", "v"], "check": ref, "whose": [], "if_any": false}
	ergo._walk_read_again(raw, every_ref) with input as {"ergo/names": {"ergo/subject": subj[1]}} with data.ergo_document as [{"ok": ["b", 3]}]
	not ergo._walk_read_again(raw, every_ref) with input as {"ergo/names": {"ergo/subject": subj[1]}} with data.ergo_document as {"ok": ["b", 3]}
}

test_a_failing_row_whose_check_compares_ignoring_case_with_a_walked_list_is_read_again_with_its_walked_roots if {
	part := [`${"alias":"pl","n":1,"of":null,"old":true}`, "p", "name"]
	whose := {"op": "every", "path": ["xs"], "check": {"op": "present", "path": ["x"]}, "whose": [{"op": "compare", "cmp": "in", "left": ["v"], "right": part, "ignoring": "case"}], "if_any": false}
	subj := {"xs": [], "p": [{"name": 3}]}
	ergo._text_walk_rooted(whose) with input as {"ergo/names": {"ergo/subject": subj}}
	not ergo._text_walk_rooted(object.union(whose, {"whose": [object.remove(whose.whose[0], ["ignoring"])]})) with input as {"ergo/names": {"ergo/subject": subj}}
	ref := {"op": "in", "path": ["v"], "values": {"ref": ["$$input[]", "cs", "name"]}, "ignoring": "case"}
	ergo._text_walk_rooted(object.union(whose, {"whose": [ref]})) with input as {"ergo/names": {"ergo/subject": {"xs": []}}} with data.ergo_document as {"cs": [{"name": 3}]}
	params := {"op": "in", "path": ["v"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	not ergo._text_walk_rooted(object.union(whose, {"whose": [params]})) with input as {"ergo/names": {"ergo/subject": {"xs": []}}} with data.ergo_params as {"l": [3]}
}

test_a_failing_for_row_over_an_empty_list_is_read_again_with_a_part_after_is_in_ignoring_case_that_walks_a_list if {
	right := [`${"alias":"pl","n":2,"of":null,"old":false}`, "items", "allowed"]
	assertion := {"cmp": "in", "ignoring": "case", "left": ["$e", "v"], "op": "compare", "right": right}
	for_c := {"op": "for", "checks": [assertion], "items": [{"as": "e", "if_any": false, "path": ["xs"], "q": "every", "whose": []}]}
	raw := {"passed": false, "inputs": [{"value": []}]}
	subj := {"xs": [], "items": [{"allowed": ["a"]}, {"allowed": ["b", 3]}]}
	ergo._walk_read_again(raw, for_c) with input as {"ergo/names": {"ergo/subject": subj}}
	not ergo._walk_read_again(raw, object.union(object.remove(for_c, ["checks"]), {"checks": [object.remove(assertion, ["ignoring"])]})) with input as {"ergo/names": {"ergo/subject": subj}}
}

test_a_failing_for_row_is_read_again_only_when_one_of_its_own_assertions_has_the_words_to_keep_the_wasm_memory_of_for_rows_near_main if {
	right := [`${"alias":"pl","n":2,"of":null,"old":false}`, "items", "allowed"]
	assertion := {"cmp": "in", "ignoring": "case", "left": ["$e", "v"], "op": "compare", "right": right}
	for_c := {"op": "for", "checks": [assertion], "items": [{"as": "e", "if_any": false, "path": ["xs"], "q": "every", "whose": []}]}
	subj := {"xs": [{"v": "a"}], "items": [{"allowed": ["a"]}, {"allowed": ["b", 3]}]}
	ergo._walk_read_again({"passed": false, "inputs": [{"value": [{"v": "a"}]}]}, for_c) with input as {"ergo/names": {"ergo/subject": subj}}
	nested := {"op": "compare", "cmp": "eq", "left": {"count_of": ["$e", "ys"], "whose": [object.union(assertion, {"left": ["v"]})]}, "right": {"literal": 1}}
	if_any := {"op": "for", "checks": [nested], "items": [{"as": "e", "if_any": true, "path": ["xs"], "q": "every", "whose": []}]}
	not ergo._walk_read_again({"passed": false, "inputs": []}, if_any) with input as {"ergo/names": {"ergo/subject": subj}}
}

test_a_passed_row_is_read_again_only_when_its_check_reads_a_list_or_ignores_case if {
	raw := {"passed": true, "inputs": [{"value": []}]}
	before := {"op": "compare", "cmp": "lt", "left": [], "right": ["$$input[]", "limit"]}
	every_before := {"op": "every", "path": ["xs", "v"], "check": before, "whose": [], "if_any": false}
	every_ts := {"op": "every", "path": ["commits", "ts"], "check": {"op": "compare", "cmp": "lt", "left": [], "right": ["$a", "ts"]}, "whose": [], "if_any": false}
	approver := {"as": "a", "if_any": false, "path": ["approvers"], "q": "some", "whose": []}
	not ergo._walk_read_again(raw, every_before)
	not ergo._walk_read_again({"passed": true, "inputs": []}, {"op": "for", "items": [approver], "checks": [every_ts]})
	ergo._walk_read_again(raw, object.union(every_before, {"check": object.union(before, {"cmp": "eq", "ignoring": "case"})}))
	every cmp in ["in", "not_in", "includes", "excludes", "matches_any", "not_matches_any", "includes_all", "excludes_all", "includes_some", "not_includes_all"] {
		ergo._walk_read_again(raw, object.union(every_before, {"check": object.union(before, {"cmp": cmp})}))
	}
	every op in ergo._list_phrase_ops | ergo._single_contain_ops {
		ergo._walk_read_again(raw, object.union(every_before, {"check": {"op": op, "path": [], "values": {"ref": ["$$input[]", "ok"]}}}))
	}
	whose := {"op": "compare", "cmp": "in", "left": ["id"], "right": ["$$input[]", "ids"]}
	ergo._walk_read_again({"passed": true, "inputs": []}, {"op": "for", "items": [object.union(approver, {"whose": [whose]})], "checks": [every_ts]})
}

test_a_from_line_whose_reads_an_empty_input_list_on_the_right_of_an_empty_walked_list_as_a_check_does if {
	field := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}}
	every_field := {"op": "every", "path": ["xs", "v"], "check": field, "whose": [], "if_any": true}
	subj := {"id": "t1", "xs": []}
	row := ergo._filter_walk(every_field, subj) with data.ergo_document as {"cs": []} with data.ergo_params as {} with input as {"ergo/names": {"ergo/subject": subj}}
	row.cause == "value"
}

test_a_from_line_whose_reads_an_item_of_an_input_list_with_no_name_as_a_check_does if {
	field := {"op": "in", "path": ["x"], "values": {"ref": ["$$input[]", "cs", "name"]}}
	every_field := {"op": "every", "path": ["xs", "v"], "check": field, "whose": [], "if_any": true}
	subj := {"id": "t1", "xs": []}
	row := ergo._filter_walk(every_field, subj) with data.ergo_document as {"cs": [{"id": "c1"}]} with data.ergo_params as {} with input as {"ergo/names": {"ergo/subject": subj}}
	row.cause == "absent"
}

_root_step := {"named_by_field": "k", "root": true}

test_a_root_step_in_a_condition_or_a_check_is_found if {
	ergo._has_root_field([_root_step])
	ergo._has_root_field({"right": ["$$input", "m", _root_step]})
	ergo._has_root_check({"checks": {"c": {"right": ["$$input", _root_step]}}})
}

test_a_root_step_under_meta_is_never_found if {
	not ergo._has_root_field({"meta": {"x": _root_step}})
	not ergo._has_root_field({"check": {"meta": {"a": {"b": _root_step}}}})
	not ergo._has_root_check({"checks": {"c": {"assert": "id exists", "meta": {"x": _root_step}}}})
}

test_a_root_step_inside_a_literal_is_never_found if {
	not ergo._has_root_field({"right": [{"literal": _root_step}]})
	not ergo._has_root_field({"right": [{"literal": {"a": [_root_step]}}]})
}

test_only_a_step_shaped_exactly_like_a_root_step_is_found if {
	not ergo._has_root_field([{"named_by_field": "k", "root": false}])
	not ergo._has_root_field([{"named_by_field": "k", "root": true, "x": 1}])
	not ergo._has_root_field([{"root": true}])
}

test_a_check_named_meta_or_checks_is_read_like_any_other_check if {
	ergo._has_root_check({"checks": {"meta": {"right": [_root_step]}}})
	ergo._has_root_check({"checks": {"checks": {"right": [_root_step]}}})
	not ergo._has_root_check({"checks": {"meta": {"meta": {"x": _root_step}}}})
}

test_a_root_step_in_the_meta_or_the_description_of_a_requirement_names_no_subject_and_reads_no_whole_subject if {
	req := {"meta": {"x": _root_step}, "description": "\u0002k", "checks": {"c": "id exists"}}
	not ergo._names_subject_of(req)
	not ergo._reads_whole_subject(req)
}

test_a_root_step_in_a_check_named_meta_names_the_subject_and_reads_the_whole_subject if {
	req := {"checks": {"meta": {"right": [_root_step]}}}
	ergo._names_subject_of(req)
	ergo._reads_whole_subject(req)
}

_alias_marker := "${\"alias\":\"a\",\"n\":1,\"of\":null,\"old\":true}"

test_a_subject_key_marker_under_meta_or_inside_a_literal_is_never_found if {
	not ergo._has_root_field({"meta": {"x": "\u0003k"}})
	not ergo._has_root_field({"right": [{"literal": "\u0003k"}]})
	not ergo._has_root_check({"checks": {"c": {"assert": "id exists", "meta": {"x": "\u0003k"}}}})
	not ergo._has_root_check({"checks": {"meta": {"meta": {"x": "\u0003k"}}}})
}

test_only_a_step_shaped_like_a_subject_keyed_step_is_found if {
	ergo._has_root_field([{"named_by_field": "\u0003k"}])
	not ergo._has_root_field(["\u0003k"])
	not ergo._has_root_field([{"named_by_field": "\u0003k", "x": 1}])
}

test_an_alias_marker_under_meta_or_in_the_description_names_no_subject_and_reads_no_whole_subject if {
	req := {"meta": {"x": _alias_marker}, "description": _alias_marker, "checks": {"c": {"assert": "id exists", "meta": {"x": _alias_marker}}}}
	not ergo._names_subject_of(req)
	not ergo._reads_whole_subject(req)
}

test_an_alias_marker_step_in_a_check_named_meta_is_read_like_any_other_check if {
	req := {"checks": {"meta": {"left": [_alias_marker]}}}
	ergo._names_subject_in(req.checks.meta)
	ergo._has_old_marker(req.checks.meta)
}

test_a_subject_keyed_step_under_meta_or_inside_a_literal_is_never_found if {
	step := {"named_by_field": "\u0003k"}
	ergo._has_root_field([step])
	not ergo._has_root_field([{"named_by_field": "k"}, "\u0003"])
	not ergo._has_root_field({"meta": {"x": step}})
	not ergo._has_root_field({"right": [{"literal": step}]})
	not ergo._has_root_check({"checks": {"c": {"assert": "id exists", "meta": {"x": step}}}})
}

test_an_alias_marker_inside_a_literal_names_no_subject_and_reads_no_whole_subject if {
	ergo._names_subject_in([_alias_marker])
	ergo._has_old_marker([_alias_marker])
	not ergo._names_subject_in({"right": [{"literal": _alias_marker}]})
	not ergo._has_old_marker({"right": [{"literal": _alias_marker}]})
	not ergo._names_subject_in({"meta": {"x": _alias_marker}})
	not ergo._has_old_marker({"meta": {"x": _alias_marker}})
}

test_the_entry_of_the_kept_fields_takes_the_part_of_its_list_and_not_of_its_conditions if {
	check := ergo._s_model(ergo._sentence(`every status that is in pa.ok of tests whose kind is "unit" exists`).assertions[0])
	ergo._tag_source({"name": check.field.name}, check) == "tests"
	ergo._tag_source({"name": "pa.ok"}, check) == "pa.ok"
	ergo._tag_source({"name": `count of items whose w is pa.w`}, {}) == "count of items"
}

test_a_name_mentions_a_part_only_where_no_letter_digit_or_name_sign_touches_it if {
	ergo._mentions("count of d is 2", ["d"])
	ergo._mentions("d", ["d"])
	ergo._mentions("(d)", ["d"])
	ergo._mentions("d[] is 2", ["d[]"])
	ergo._mentions("count of d.x is 2", ["d"])
	ergo._mentions("count of éd", ["d"])
	not ergo._mentions("count of xd is 2", ["d"])
	not ergo._mentions("count of dx is 2", ["d"])
	not ergo._mentions("count of s.d is 2", ["d"])
	not ergo._mentions("count of d-x is 2", ["d"])
	not ergo._mentions("count of d_x is 2", ["d"])
	not ergo._mentions("count of $d is 2", ["d"])
	not ergo._mentions(`count of "d is 2`, ["d"])
}

test_a_name_mentions_a_part_by_its_exact_text_at_any_place_it_appears if {
	ergo._mentions("s.d is 2", ["s.d"])
	not ergo._mentions("sxd is 2", ["s.d"])
	ergo._mentions("count of a+b", ["a+b"])
	not ergo._mentions("count of aab", ["a+b"])
	ergo._mentions("xd d", ["d"])
	not ergo._mentions("xd yd", ["d"])
	ergo._mentions("nothing here", ["x", "here"])
	not ergo._mentions("d", ["dd"])
}

test_a_rooted_field_key_of_more_than_one_name_reads_the_root if {
	ergo._has_root_field([{"named_by_field": "k", "steps": ["z"], "root": true}])
	ergo._has_root_field([{"named_by_field": "\u0003t\u0003k", "steps": ["z"]}])
}

test_a_path_that_reads_a_part_only_in_its_key_is_not_tagged_with_the_part if {
	seg := {"named_by_field": "cfg", "steps": ["k", "x"], "root": true, "part": [ergo._p_marker("kp", 2, null, false)]}
	ergo._part_keyed_names({"op": "equals", "path": ["obj", seg], "value": 1}) == {"obj named by kp.x"}
	ergo._part_keyed_names({"op": "equals", "path": [ergo._p_marker("kp", 2, null, false), "cfg", "k", "m", seg], "value": 1}) == set()
}

test_a_path_that_reads_a_parents_part_only_in_its_key_is_not_tagged_with_the_part if {
	seg := {"named_by": "artifact", "steps": ["conf", "k"], "part": [ergo._p_marker("pc", 1, "artifact", false)]}
	ergo._part_keyed_names({"op": "equals", "path": ["xs", 0, "o", seg], "value": 1}) == {"xs[0].o named by artifact.pc.k"}
}

test_a_path_from_the_subject_that_reads_a_part_only_in_its_key_is_not_tagged_with_the_part if {
	seg := {"named_by_field": "cfg", "steps": ["k"], "root": true, "part": [ergo._p_marker("kp", 1, null, false)]}
	right := [ergo._p_marker("", -1, null, true), "m", seg]
	ergo._part_keyed_names({"op": "every", "path": ["xs", "v"], "check": {"op": "compare", "cmp": "eq", "left": ["x"], "right": right}}) == {"m named by kp.k"}
}

test_a_later_lookup_through_an_alias_that_reads_a_part_only_in_its_key_is_not_tagged_with_the_part if {
	seg := {"named_by_field": "conf", "steps": ["k"], "root": true, "part": [ergo._p_marker("pc", 1, null, false)]}
	check := {"op": "for", "items": [{"as": "x", "path": ["xs"], "q": "every", "whose": []}], "later": {"as": "v", "path": ["$x", "m", seg], "q": "lookup", "whose": []}, "checks": [{"op": "equals", "path": ["$v"], "value": 1}]}
	"x.m named by pc.k" in ergo._part_keyed_names(check)
}

test_a_count_or_a_sum_of_a_path_that_reads_a_part_only_in_its_key_is_not_tagged_with_the_part if {
	every name in ["m named by pc.k", "count of m named by pc.k", "sum of m named by pc.k", "count of distinct m named by pc.k"] {
		ergo._keyed_entry(name, {"m named by pc.k"})
	}
	not ergo._keyed_entry("count of pc.m", {"m named by pc.k"})
}

test_the_list_entry_of_a_count_of_a_path_that_reads_a_part_only_in_its_key_is_not_tagged_with_the_part if {
	ergo._keyed_entry("m named by pc.k[]", {"m named by pc.k"})
	not ergo._keyed_entry("pc.m[]", {"m named by pc.k"})
}

test_a_time_elapsed_whose_paths_read_a_part_only_in_their_keys_is_not_tagged_with_the_part if {
	seg := {"named_by_field": "meta", "steps": ["k"], "root": true, "part": [ergo._p_marker("pa", 1, null, false)]}
	keyed := {"unit": "days", "elapsed_from": [ergo._p_marker("", -1, null, true), seg], "elapsed_to": ["done"], "text": "days elapsed from field named by pa.k to done"}
	ergo._elapsed_keyed_names({"op": "compare", "left": keyed, "right": 2}) == {"days elapsed from field named by pa.k to done"}
	read := object.union(keyed, {"elapsed_to": [ergo._p_marker("pa", 1, null, false), "s"], "text": "days elapsed from field named by pa.k to pa.s"})
	ergo._elapsed_keyed_names({"op": "compare", "left": read, "right": 2}) == set()
}

parent_key_from(req) := ["tests", {"named_by": "pr", "steps": ["a", "b"]}] if is_object(req)

test_a_from_lines_key_from_a_parents_name_reads_the_parent if {
	req := {"subject": "test"}
	ergo._from_keys(req) == ["tests", "x"] with data.ergo_parent as {"pr": {"a": {"b": "x"}}} with ergo._from_of as parent_key_from
	not ergo._from_keys(req) with data.ergo_parent as {"pr": {"a": {}}} with ergo._from_of as parent_key_from
	ergo._from_cause({"tests": {}}, req) == "absent" with data.ergo_parent as {"pr": {"a": {}}} with ergo._from_of as parent_key_from
	ergo._from_cause({"tests": {}}, req) == "unusable" with data.ergo_parent as {"pr": {"a": {"b": 3}}} with ergo._from_of as parent_key_from
	ergo._from_cause({"tests": {}}, req) == "null" with data.ergo_parent as {"pr": {"a": null}} with ergo._from_of as parent_key_from
}

test_a_from_lines_key_from_a_parents_name_that_cant_be_read_makes_the_from_line_unreadable if {
	req := {"subject": "test"}
	ergo._from_unreadable(req) with data.ergo_parent as {"pr": {"a": {}}} with ergo._from_of as parent_key_from
	ergo._from_unreadable(req) with data.ergo_parent as {"pr": {"a": {"b": 3}}} with ergo._from_of as parent_key_from
	not ergo._from_unreadable(req) with data.ergo_parent as {"pr": {"a": {"b": "x"}}} with ergo._from_of as parent_key_from
}

test_a_from_lines_key_from_a_parents_name_is_a_field_key_said_with_the_parents_name if {
	f := ergo._parent_key_field({"named_by": "pr", "steps": ["a", "b"]})
	ergo._fk_text(f) == "pr.a.b"
	ergo._fk_get({"a": {"b": "x"}}, f, null) == "x"
	ergo._fk_stop_text(f, 1) == "pr.a"
}

test_a_from_lines_key_through_the_parents_part_is_said_with_the_parents_name_and_the_part if {
	f := ergo._parent_key_field({"named_by": "pr", "steps": ["conf", "k"], "part": [ergo._p_marker("pc", 1, "pr", false)]})
	ergo._fk_text(f) == "pr.pc.k"
	ergo._fk_get({"conf": {"k": "x"}}, f, null) == "x"
	ergo._fk_stop_text(f, 1) == "pr.pc"
}

keys_from_input(req) := ["m", {"each_as": "subject", "keys": {"ref": ["$$input", {"ref": ["$$params", "kk"]}]}}] if is_object(req)

test_a_list_of_keys_read_from_an_input_that_is_not_an_object_ends_not_an_object if {
	req := {"subject": "s"}
	every doc in [[1, 2], "text", null] {
		ergo._from_cause(doc, req) == "not_an_object" with data.ergo_document as doc with data.ergo_params as {"kk": "l"} with ergo._from_of as keys_from_input
	}
	ergo._from_cause([1, 2], req) == "not_an_object" with data.ergo_document as [1, 2] with data.ergo_params as {"kk": 3} with ergo._from_of as keys_from_input
	ergo._from_cause({"l": "a"}, req) == "unusable" with data.ergo_document as {"l": "a"} with data.ergo_params as {"kk": "l"} with ergo._from_of as keys_from_input
}
