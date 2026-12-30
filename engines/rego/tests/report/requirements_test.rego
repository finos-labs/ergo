package ergo_test

import data.ergo
import rego.v1

test_the_id_check_says_every_subject_has_a_unique_id if {
	ergo._unique_ancestor_description(0, "repo") == "Every repo has a unique id"
	ergo._unique_ancestor_description(1, "pull request") == "every pull request has a unique id"
}

test_the_id_expression_counts_missing_and_repeated_ids if {
	ergo._ids_expression("repos") == "count(missing(ids(repos))) + count(repeated(ids(repos))) == 0"
}

test_a_null_id_is_not_an_id_so_it_never_repeats if {
	refs := {0: {"id": null}, 1: {"id": null}, 2: {"id": "a"}, 3: {"id": "a"}}
	[p[1] | some p in ergo._repeated_ids(refs)] == ["a"]
}

ds_keys(req) := ["ds"] if is_object(req)

place_at(entry, req, doc) := {"c": entry.c} if {
	is_object(req)
	is_object(doc)
}

id_path(req) := ["id"] if is_object(req)

meta_first(req) := ["meta", 0] if is_object(req)

test_a_subject_in_a_field_of_each_item_without_an_id_is_named_by_its_item if {
	entry := {"subject": {}, "at": "/xs/0/meta", "c": ["xs", 0, "meta"], "ats": ["/xs/0/meta", "/xs/2/meta"]}
	p := ergo._id_fault_place(entry, {"subject": "d"}, {"xs": [{"meta": {}}]}) with ergo._id_of as id_path
	p.listed == true
	p.text == "item 1 of xs: meta.id is missing"
	p.name == "xs[0].meta.id"
	p.item_at == "/xs/0"
	p.ats == ["/xs/0", "/xs/2"]
}

by_value(req) := {"form": "value"} if is_object(req)

test_an_object_or_a_list_under_its_value_has_no_id_and_is_unusable_and_not_absent if {
	every pair in [[{"a": 1}, `{"a": 1}`], [["GPL"], `["GPL"]`]] {
		p := ergo._id_fault_place({"subject": pair[0], "at": "/licenses/1", "c": ["licenses", 1]}, {"subject": "d"}, {"licenses": ["MIT", pair[0]]}) with ergo._id_of as by_value
		p.cause == "unusable"
		p.listed == true
		p.text == concat("", ["item 2 of licenses is ", pair[1], ", which isn't text, a number or true or false"])
		p.at == "/licenses/1"
		p.value == pair[0]
	}
}

test_the_read_of_an_id_by_its_value_holds_the_value_it_read_when_it_cannot_be_used if {
	every v in [{"a": 1}, ["GPL"]] {
		p := ergo._id_fault_place({"subject": v, "at": "/licenses/1", "c": ["licenses", 1]}, {"subject": "d"}, {"licenses": ["MIT", v]}) with ergo._id_of as by_value
		ergo._ms_item_read({"subject": "d"}, p, ["licenses"]) == {"name": "licenses[1]", "value": v, "locations": ["/licenses/1"], "outcome": "unusable"} with ergo._id_of as by_value
	}
}

test_a_field_path_on_an_item_that_is_not_an_object_fails_as_not_an_object if {
	every pair in [["a", `"a"`], [[2], "[2]"], [3, "3"]] {
		p := ergo._id_fault_place({"subject": pair[0], "at": "/ds/1", "c": ["ds", 1]}, {"subject": "d"}, {"ds": [{"id": 1}, pair[0]]}) with ergo._id_of as id_path
		p.cause == "not_an_object"
		p.listed == true
		p.text == concat("", ["item 2 of ds is ", pair[1], ", which isn't an object"])
		p.name == "ds[1].id"
		p.at == "/ds/1"
	}
}

test_a_field_path_on_a_subject_in_a_field_of_an_item_that_is_not_an_object_names_the_field if {
	p := ergo._id_fault_place({"subject": "a", "at": "/xs/0/meta", "c": ["xs", 0, "meta"]}, {"subject": "d"}, {"xs": [{"meta": "a"}]}) with ergo._id_of as id_path
	p.cause == "not_an_object"
	p.text == `item 1 of xs: meta is "a", which isn't an object`
	p.name == "xs[0].meta.id"
}

meta_named_by_input_k(req) := ["meta", {"ref": ["$$input", "k"]}] if is_object(req)

test_an_id_whose_key_cannot_be_read_fails_with_the_cause_of_the_key_and_not_as_absent if {
	every pair in [[["a"], "unusable"], [3, "unusable"], [{"a": 1}, "unusable"], [null, "null"]] {
		doc := {"k": pair[0], "ds": [{"meta": {"a": "x"}}]}
		p := ergo._id_fault_place({"subject": {"meta": {"a": "x"}}, "at": "/ds/0", "c": ["ds", 0]}, {"subject": "d"}, doc) with ergo._id_of as meta_named_by_input_k with data.ergo_document as doc
		p.cause == pair[1]
	}
}

test_an_id_whose_key_is_missing_fails_as_absent if {
	doc := {"ds": [{"meta": {"a": "x"}}]}
	p := ergo._id_fault_place({"subject": {"meta": {"a": "x"}}, "at": "/ds/0", "c": ["ds", 0]}, {"subject": "d"}, doc) with ergo._id_of as meta_named_by_input_k with data.ergo_document as doc
	p.cause == "absent"
}

test_a_null_under_its_value_stays_null if {
	p := ergo._id_fault_place({"subject": null, "at": "/licenses/2", "c": ["licenses", 2]}, {"subject": "d"}, {"licenses": ["MIT", 1, null]}) with ergo._id_of as by_value
	p.cause == "null"
	p.text == "item 3 of licenses is null"
}

test_a_whole_input_under_its_value_is_named_from_the_input if {
	p := ergo._id_fault_place({"subject": {"ok": true}, "at": "", "c": []}, {"subject": "d"}, {"ok": true}) with ergo._id_of as by_value
	p.cause == "unusable"
	p.listed == false
	p.text == `$input is {"ok": true}, which isn't text, a number or true or false`
}

test_a_subject_that_is_the_whole_input_without_an_id_is_named_from_the_input if {
	p := ergo._id_fault_place({"subject": {"x": 1}, "at": "", "c": []}, {"subject": "d"}, {"x": 1}) with ergo._id_of as id_path
	p.listed == false
	p.text == "$input.id is missing"
	p.name == "$input.id"
}

test_an_id_that_ends_at_a_position_is_named_as_a_check_names_it if {
	p := ergo._id_fault_place({"subject": {}, "at": "/ds/0", "c": ["ds", 0]}, {"subject": "d"}, {"ds": [{}]}) with ergo._id_of as meta_first
	p.text == "item 1 of ds: item 1 of meta is missing"
	p.name == "item 1 of ds[0].meta"
}

test_an_id_that_ends_at_a_position_on_a_subject_outside_a_list_is_named_from_where_the_subject_was_read if {
	art := {"ok": true}
	missing := ergo._id_said_on({"subject": "d"}, ["art"], art, art, ["meta", 0], {"art": art})
	ergo._id_said({"subject": "d"}, ["art"], missing) == "item 1 of art.meta is missing"
	sub := {"meta": [null]}
	stopped := ergo._id_said_on({"subject": "d"}, ["art", "sub"], sub, sub, ["meta", 0], {"art": {"sub": sub}})
	ergo._id_said({"subject": "d"}, ["art", "sub"], stopped) == "item 1 of art.sub.meta is null"
}

test_subjects_without_an_id_are_named_in_the_order_of_the_subjects_whatever_order_their_ids_are_kept_in if {
	raw := [{"subject": {}, "at": concat("", ["/ds/", format_int(i, 10)]), "c": ["ds", i]} | some i in numbers.range(0, 11)]
	refs := {i: {"id": id} | some i, _ in raw; id := _id_or_null(i)}
	places := ergo._id_fault_places({}, raw, refs, {"subject": "d"}) with ergo._id_fault_place as place_at
	[p.c[1] | some p in places] == [1, 9, 10, 11]
}

_id_or_null(i) := null if i in {1, 9, 10, 11}

else := i

id_fault_place(c, at, cause, text) := {"c": c, "at": at, "cause": cause, "value": null, "text": text, "note": false, "plain": false, "listed": true}

test_ids_that_are_missing_or_null_fail_the_row_after_the_repeated_ids_with_the_worst_cause if {
	row := {"check": "$unique_ids", "inputs": [{"name": "repeated d ids", "value": ["a"], "locations": []}], "passed": false, "cause": "value"}
	places := [
		id_fault_place(["ds", 1, "id"], "/ds/1", "absent", "item 2 of ds: id is missing"),
		id_fault_place(["ds", 2, "id"], "/ds/2/id", "null", "item 3 of ds: id is null"),
	]
	doc := {"ds": [{"id": "a"}, {"ok": true}, {"id": null}, {"id": "a"}]}
	r := ergo._with_id_faults(row, places, doc, {"subject": "d"}) with ergo._id_keys as ds_keys
	r.cause == "absent"
	r.message == "repeated d ids is [\"a\"]; item 2 of ds: id is missing; item 3 of ds: id is null"
	r.failures == [
		{"kind": "item", "name": "item 2 of ds", "cause": "absent", "message": "id is missing", "failures": [], "inputs": [{"name": "ds[1].id", "value": null, "locations": ["/ds/1"], "outcome": "absent"}], "value": {"ok": true}, "locations": ["/ds/1"]},
		{"kind": "item", "name": "item 3 of ds", "cause": "null", "message": "id is null", "failures": [], "inputs": [{"name": "ds[2].id", "value": null, "locations": ["/ds/2/id"], "outcome": "null"}], "value": {"id": null}, "locations": ["/ds/2"]},
	]
}

test_distinct_copies_of_a_subject_without_an_id_inside_an_outer_item_keep_every_copy_location if {
	place := object.union(id_fault_place(["ws", 0, "xs", 0, "meta", "id"], "/ws/0/xs/0/meta", "absent", "item 1 of ws: item 1 of xs: meta.id is missing"), {"item_at": "/ws/0/xs/0", "ats": ["/ws/0/xs/0", "/ws/0/xs/1"], "name": "ws[0].xs[0].meta.id"})
	doc := {"ws": [{"xs": [{"meta": {"ok": true}}, {"meta": {"ok": true}}]}]}
	failures := ergo._id_failures({"subject": "d"}, doc, [place], ["ws", "xs", "meta"])
	failures[0].name == "item 1 of ws"
	failures[0].locations == ["/ws/0"]
	failures[0].failures[0].name == "item 1 of xs"
	failures[0].failures[0].locations == ["/ws/0/xs/0", "/ws/0/xs/1"]
}

test_a_unique_ids_row_that_fails_on_a_repeated_id_alone_has_no_failures_to_list if {
	row := {"check": "$unique_ids", "inputs": [{"name": "repeated d ids", "value": ["a"], "locations": []}], "passed": false, "cause": "value"}
	ergo._with_id_faults(row, [], {}, {"subject": "d"}) == object.union(row, {"failures": []})
	passed := object.union(row, {"passed": true, "cause": "satisfied"})
	ergo._with_id_faults(passed, [], {}, {"subject": "d"}) == passed
}

test_a_subject_outside_any_list_puts_its_id_read_on_the_row_and_has_no_entry if {
	row := {"check": "$unique_ids", "inputs": [{"name": "repeated d ids", "value": [], "locations": []}], "passed": true, "cause": "satisfied"}
	place := object.union(id_fault_place(["thing", "id"], "/thing", "absent", "thing.id is missing"), {"listed": false})
	r := ergo._with_id_faults(row, [place], {"thing": {}}, {"subject": "d"})
	r.cause == "absent"
	r.message == "thing.id is missing"
	r.failures == []
	r.inputs[1] == {"name": "thing.id", "value": null, "locations": ["/thing"], "outcome": "absent"}
}

test_a_subject_outside_any_list_by_its_value_keeps_the_value_it_read_in_its_id_read_on_the_row if {
	row := {"check": "$unique_ids", "inputs": [{"name": "repeated d ids", "value": [], "locations": []}], "passed": true, "cause": "satisfied"}
	place := object.union(id_fault_place(["thing"], "/thing", "unusable", "thing is {\"ok\": true}, which isn't text, a number or true or false"), {"listed": false, "value": {"ok": true}})
	r := ergo._with_id_faults(row, [place], {"thing": {"ok": true}}, {"subject": "d"})
	r.inputs[1] == {"name": "thing", "value": {"ok": true}, "locations": ["/thing"], "outcome": "unusable"}
}

test_the_message_names_three_subjects_without_an_id_and_counts_the_rest if {
	row := {"check": "$unique_ids", "inputs": [{"name": "repeated d ids", "value": [], "locations": []}], "passed": true, "cause": "satisfied"}
	places := [id_fault_place(["ds", i, "id"], concat("", ["/ds/", format_int(i, 10)]), "absent", concat("", ["item ", format_int(i + 1, 10), " of ds: id is missing"])) | some i in numbers.range(0, 4)]
	r := ergo._with_id_faults(row, places, {"ds": [{}, {}, {}, {}, {}]}, {"subject": "d"})
	r.message == "item 1 of ds: id is missing; item 2 of ds: id is missing; item 3 of ds: id is missing; and 2 more"
	count(r.failures) == 5
}

test_the_ids_message_keeps_each_text_once_in_the_order_it_first_comes_like_the_other_messages if {
	texts := ["repeated d ids is [\"a\"]", "item 2 of ds: id is missing", "b.id is missing", "item 2 of ds: id is missing", "item 1 of ds: id is null", "item 4 of ds is null", "item 9 of ds: id is missing"]
	ergo._id_joined(texts) == ergo._m_joined(texts)
	ergo._id_joined(texts) == "repeated d ids is [\"a\"]; item 2 of ds: id is missing; b.id is missing; item 1 of ds: id is null; item 4 of ds is null; and 1 more"
	ergo._id_joined(array.slice(texts, 0, 3)) == ergo._m_joined(array.slice(texts, 0, 3))
}

test_two_clauses_about_one_item_of_a_min_subjects_row_join_as_any_two_problems_do if {
	own := [{"kind": "item", "name": "item 1 of records", "cause": "unusable", "inputs": [], "failures": [], "message": "evidence.a is an object"}, {"kind": "item", "name": "item 1 of records", "cause": "unusable", "inputs": [], "failures": [], "message": "evidence.b is text"}]
	ergo._ms_join(own, [], []).message == "evidence.a is an object; evidence.b is text"
	ergo._ms_join2(own, [], []).message == "evidence.a is an object; evidence.b is text"
}

test_two_clauses_about_one_item_of_a_plain_every_row_join_with_a_semicolon_as_in_the_row if {
	own := [{"kind": "item", "name": "item 2 of p0", "cause": "unusable", "inputs": [], "failures": [], "message": "p1 is 3, which isn't an object"}, {"kind": "item", "name": "item 2 of p0", "cause": "unusable", "inputs": [], "failures": [], "message": "p1 is a number"}]
	ergo._ms_join(own, [], []).message == "p1 is 3, which isn't an object; p1 is a number"
	ergo._ms_join2(own, [], []).message == "p1 is 3, which isn't an object; p1 is a number"
}

test_the_from_text_of_every_member_of_says_member_of_as_written if {
	ergo._every_word({"subject": "e"}) == "every member of " with data.ergo_subject_sentences as {"every": {"e"}, "member": {"e"}, "narrowing": {}} with data.ergo_resolved as {"e": {}}
	ergo._every_word({"subject": "n"}) == "every member of " with data.ergo_subject_sentences as {"every": {"e"}, "member": {"e"}, "narrowing": {"n": ["e"]}} with data.ergo_resolved as {"e": {}, "n": {}}
	ergo._every_word({"subject": "e"}) == "every " with data.ergo_subject_sentences as {"every": {"e"}, "member": set(), "narrowing": {}} with data.ergo_resolved as {"e": {}}
}

test_a_note_about_a_value_not_in_a_list_item_reads_that_value_as_usable if {
	ergo._ms_list_outcome({"note": true, "cause": "unusable"}) == "usable"
	ergo._ms_list_outcome({"note": false, "cause": "absent"}) == ergo._key_list_outcome("absent")
}

test_a_null_member_outside_a_list_has_no_id_and_is_named_by_its_path if {
	req := {"subject": "m"}
	place := ergo._id_fault_place({"subject": null, "at": "/evidence/a", "c": ["evidence", "a"]}, req, {"evidence": {"a": null}}) with data.ergo_resolved as {"m": {"def": {"from": ["evidence"], "identified_by": ["id"]}}} with data.ergo_subject_sentences as {"every": {"m"}, "member": {"m"}, "narrowing": {}, "chains": {}}
	place.text == "evidence.a is null"
	place.cause == "null"
	place.listed == false
	place.at == "/evidence/a"
}

test_the_read_of_the_input_named_by_a_key_is_named_with_the_input_in_front if {
	ergo._ms_rooted({"subject": "s"}, "", [{"ref": ["$$params", "k", 0]}]) == "$input named by item 1 of $params.k" with data.ergo_subject_sentences as {"chains": {}, "rooted": {"s": true}}
	ergo._ms_rooted({"subject": "s"}, "", [{"ref": ["$$params", "j"]}]) == "$input named by $params.j" with data.ergo_subject_sentences as {"chains": {}, "rooted": {"s": true}}
}

test_the_read_of_a_from_line_named_by_a_key_is_named_after_the_input_or_the_parent_and_not_as_a_field_of_the_subject if {
	ergo._ms_rooted({"subject": "s"}, "field named by $params.j", [{"ref": ["$$params", "j"]}]) == "$input named by $params.j" with data.ergo_subject_sentences as {"chains": {}, "rooted": {"s": true}}
	ergo._ms_rooted({"subject": "s"}, "field named by item 1 of $params.k", [{"ref": ["$$params", "k", 0]}]) == "$input named by item 1 of $params.k" with data.ergo_subject_sentences as {"chains": {}, "rooted": {"s": true}}
	ergo._ms_rooted({"subject": "kid"}, "field named by $params.k", [{"ref": ["$$params", "k"]}]) == "parent named by $params.k" with data.ergo_subject_sentences as {"chains": {"kid": "parent"}}
}

test_a_min_subjects_row_lists_a_from_lines_key_from_a_parents_name_that_cant_be_read if {
	req := {"subject": "test"}
	ergo._ms_parent_key_reads({"a": {}}, req) == [{"name": "pr.a.b", "value": null, "locations": ["/prs/0/a"], "outcome": "absent"}] with data.ergo_parent as {"pr": {"a": {}}} with ergo._from_of as parent_key_from with ergo._doc_at as "/prs/0"
	ergo._ms_parent_key_reads({"a": {"b": 3}}, req) == [{"name": "pr.a.b", "value": 3, "locations": ["/prs/0/a/b"], "outcome": "unusable"}] with data.ergo_parent as {"pr": {"a": {"b": 3}}} with ergo._from_of as parent_key_from with ergo._doc_at as "/prs/0"
	ergo._ms_parent_key_reads({"a": {"b": "x"}}, req) == [] with data.ergo_parent as {"pr": {"a": {"b": "x"}}} with ergo._from_of as parent_key_from with ergo._doc_at as "/prs/0"
}

test_a_childs_read_of_a_word_field_is_named_after_its_parent_with_one_dot if {
	chains := {"chains": {"kid": "parent"}}
	ergo._ms_rooted({"subject": "kid"}, ".field", ["field"]) == "parent.field" with data.ergo_subject_sentences as chains
	ergo._ms_rooted({"subject": "kid"}, ".empty.y", ["empty", "y"]) == "parent.empty.y" with data.ergo_subject_sentences as chains
	ergo._ms_rooted({"subject": "kid"}, "item 2 of .of", ["of", 1]) == "item 2 of parent.of" with data.ergo_subject_sentences as chains
}

cond_keyed := {
	"        0 pr whose 0": {"op": "equals", "path": ["w", {"ref": ["$$params", "k"]}], "value": "x"},
	"        1 pr whose 1": {"cmp": "eq", "op": "compare", "left": ["k"], "right": ["m", {"ref": ["$$input", "j"]}, {"ref": ["$$params", "a"]}]},
}

test_a_from_lines_condition_says_each_key_from_the_params_or_the_input_it_cant_read_worst_first if {
	said := ergo._ms_cond_key_said({"subject": "pr"}) with ergo._applies_to_of as cond_keyed with data.ergo_params as {"a": null, "k": 3} with data.ergo_document as {}
	[x[1] | some x in said] == ["$params.k is 3, which isn't text", "$input.j is missing", "$params.a is null"]
	[x[0].outcome | some x in said] == ["unusable", "absent", "null"]
	[x[0].name | some x in said] == ["$params.k", "$input.j", "$params.a"]
}

test_a_from_lines_condition_says_nothing_of_a_key_it_reads_as_text_or_a_value_that_isnt_a_key if {
	conds := {"        0 pr whose 0": {"cmp": "eq", "op": "compare", "left": ["w", {"ref": ["$$params", "k"]}], "right": ["$$params", "v"]}}
	ergo._ms_cond_key_said({"subject": "pr"}) == [] with ergo._applies_to_of as conds with data.ergo_params as {"k": "a"} with data.ergo_document as {}
}

ms_count := {"name": "in-scope pr count", "value": 0, "locations": []}

test_a_min_subjects_row_with_no_candidate_fails_with_the_outcome_of_a_key_its_from_lines_condition_cant_read if {
	row := {"check": "$min_subjects", "inputs": [ms_count], "passed": true, "cause": "satisfied"}
	r := ergo._ms_with_cond_keys(row, {"subject": "pr"}, 0) with ergo._applies_to_of as {"        0 pr whose 0": cond_keyed["        0 pr whose 0"]} with data.ergo_params as {} with data.ergo_document as {}
	r.passed == false
	r.cause == "absent"
	r.message == "$params.k is missing"
	r.failures == []
	r.inputs == [ms_count, {"name": "$params.k", "value": null, "locations": ["$params:"], "outcome": "absent"}]
}

test_a_min_subjects_row_with_too_few_subjects_and_no_candidate_says_the_key_and_not_the_count if {
	row := {"check": "$min_subjects", "inputs": [ms_count], "passed": false, "cause": "value", "message": "in-scope pr count is 0", "failures": []}
	r := ergo._ms_with_cond_keys(row, {"subject": "pr"}, 0) with ergo._applies_to_of as {"        0 pr whose 0": cond_keyed["        0 pr whose 0"]} with data.ergo_params as {"k": 3} with data.ergo_document as {}
	r.cause == "unusable"
	r.message == "$params.k is 3, which isn't text"
	r.inputs == [ms_count, {"name": "$params.k", "value": 3, "locations": ["$params:/k"], "outcome": "unusable"}]
}

test_a_min_subjects_row_whose_list_cant_be_read_says_the_conditions_key_first_and_takes_the_worst_cause if {
	list := {"name": "prs", "value": null, "locations": [""], "outcome": "null"}
	row := {"check": "$min_subjects", "inputs": [ms_count, list], "passed": false, "cause": "null", "message": "prs is null", "failures": []}
	r := ergo._ms_with_cond_keys(row, {"subject": "pr"}, 0) with ergo._applies_to_of as {"        0 pr whose 0": cond_keyed["        0 pr whose 0"]} with data.ergo_params as {"k": 3} with data.ergo_document as {}
	r.cause == "unusable"
	r.message == "$params.k is 3, which isn't text; prs is null"
	r.inputs == [ms_count, {"name": "$params.k", "value": 3, "locations": ["$params:/k"], "outcome": "unusable"}, list]
}

test_a_min_subjects_row_with_a_candidate_leaves_a_conditions_key_to_the_applies_rows if {
	row := {"check": "$min_subjects", "inputs": [ms_count], "passed": true, "cause": "satisfied"}
	ergo._ms_with_cond_keys(row, {"subject": "pr"}, 1) == row with ergo._applies_to_of as cond_keyed with data.ergo_params as {} with data.ergo_document as {}
}

test_a_min_subjects_row_with_no_candidate_and_keys_that_read_fine_stays_as_it_is if {
	row := {"check": "$min_subjects", "inputs": [ms_count], "passed": true, "cause": "satisfied"}
	ergo._ms_with_cond_keys(row, {"subject": "pr"}, 0) == row with ergo._applies_to_of as cond_keyed with data.ergo_params as {"k": "b", "a": "c"} with data.ergo_document as {"j": "d"}
}

test_a_from_lines_condition_says_a_key_from_an_input_that_isnt_an_object_as_a_check_does if {
	conds := {"        0 pr whose 0": {"op": "equals", "path": ["w", {"ref": ["$$input", "k"]}], "value": 1}}
	said := ergo._ms_cond_key_said({"subject": "pr"}) with ergo._applies_to_of as conds with data.ergo_params as {} with data.ergo_document as []
	said == [[{"name": "$input.k", "value": null, "locations": [""], "outcome": "not_an_object"}, "$input is [], which isn't an object"]]
}

test_a_from_lines_condition_says_its_keys_worst_cause_first_and_then_by_name_whatever_condition_reads_them if {
	conds := {
		"        0 pr whose 0": {"op": "equals", "path": ["w", {"ref": ["$$params", "b"]}], "value": "x"},
		"        1 pr whose 1": {"op": "equals", "path": ["v", {"ref": ["$$params", "a"]}], "value": "x"},
		"        2 pr whose 2": {"op": "equals", "path": ["u", {"ref": ["$$params", "c"]}], "value": "x"},
	}
	said := ergo._ms_cond_key_said({"subject": "pr"}) with ergo._applies_to_of as conds with data.ergo_params as {"c": 3} with data.ergo_document as {}
	[x[1] | some x in said] == ["$params.c is 3, which isn't text", "$params.a is missing", "$params.b is missing"]
}

test_a_min_subjects_row_lists_each_key_of_its_from_lines_condition_that_says_the_same_as_another_and_says_it_once if {
	conds := {"        0 pr whose 0": {"cmp": "eq", "op": "compare", "left": ["w", {"ref": ["$$params", "a", "c"]}], "right": ["v", {"ref": ["$$params", "a", "b"]}]}}
	row := {"check": "$min_subjects", "inputs": [ms_count], "passed": true, "cause": "satisfied"}
	r := ergo._ms_with_cond_keys(row, {"subject": "pr"}, 0) with ergo._applies_to_of as conds with data.ergo_params as {"a": 3} with data.ergo_document as {}
	r.cause == "unusable"
	r.message == "$params.a is 3, which isn't an object"
	[x.name | some x in r.inputs] == ["in-scope pr count", "$params.a.b", "$params.a.c"]
}

test_a_from_lines_condition_says_a_key_from_an_input_that_is_text_a_number_true_or_null_isnt_an_object if {
	conds := {"        0 pr whose 0": {"op": "equals", "path": ["w", {"ref": ["$$input", "k"]}], "value": 1}}
	every x in [["s", `$input is "s", which isn't an object`], [3, "$input is 3, which isn't an object"], [true, "$input is true, which isn't an object"], [null, "$input is null, which isn't an object"]] {
		said := ergo._ms_cond_key_said({"subject": "pr"}) with ergo._applies_to_of as conds with data.ergo_params as {} with data.ergo_document as x[0]
		said == [[{"name": "$input.k", "value": null, "locations": [""], "outcome": "not_an_object"}, x[1]]]
	}
}

test_a_min_subjects_row_whose_list_cant_be_read_says_the_conditions_key_and_then_the_count_it_says_on_its_own if {
	list := {"name": "prs", "value": null, "locations": [""], "outcome": "not_an_object"}
	row := {"check": "$min_subjects", "inputs": [ms_count, list], "passed": false, "cause": "unusable"}
	r := ergo._ms_with_cond_keys(row, {"subject": "pr"}, 0) with ergo._applies_to_of as {"        0 pr whose 0": cond_keyed["        0 pr whose 0"]} with data.ergo_params as {} with data.ergo_document as []
	r.cause == "unusable"
	r.message == "$params.k is missing; in-scope pr count is 0"
}

test_the_applies_refs_say_a_from_lines_condition_key_from_an_input_that_isnt_an_object_as_not_an_object_and_leave_checks_alone if {
	conds := {"        0 pr whose 0": {"op": "equals", "path": ["w", {"ref": ["$$input", "k"]}], "value": "x"}}
	check := {"op": "equals", "path": ["w", {"ref": ["$$input", "k"]}], "value": "x"}
	parts := {"defs": {"$applies": {"$refs_of": {"$applies": conds}}, "c": {"$refs_of": check}}}
	every x in [["s", "unusable"], [3, "unusable"], [true, "unusable"], [null, "absent"]] {
		defs := ergo._ahead_check_defs({"subject": "pr"}, parts) with ergo._applies_to_of as conds with data.ergo_params as {} with data.ergo_document as x[0]
		[e.outcome | some e in defs["$applies"]["$refs"]] == ["not_an_object"]
		[e.outcome | some e in defs.c["$refs"]] == [x[1]]
	}
}

test_only_the_refs_of_a_from_lines_condition_keys_from_the_input_take_not_an_object_from_an_input_that_isnt_one if {
	conds := {"        0 pr whose 0": {"op": "equals", "path": ["w", {"ref": ["$$input", "k"]}], "value": 1}}
	defs := {"$applies": {"$refs": [{"name": "$input.k", "outcome": "unusable"}, {"name": "$params.j", "outcome": "absent"}]}}
	r := ergo._with_cond_key_outcomes(defs, {"subject": "pr"}) with ergo._applies_to_of as conds with data.ergo_params as {} with data.ergo_document as "s"
	r["$applies"]["$refs"] == [{"name": "$input.k", "outcome": "not_an_object"}, {"name": "$params.j", "outcome": "absent"}]
}

test_the_read_of_a_from_line_that_is_field_named_by_a_key_is_named_as_written if {
	p := [{"ref": ["$$params", "f"]}]
	ergo._ms_rooted({"subject": "s"}, "x", p) == "field named by $params.f" with data.ergo_subject_sentences as {"chains": {}, "rooted": {}}
	ergo._ms_rooted({"subject": "s"}, "x", p) == "$input named by $params.f" with data.ergo_subject_sentences as {"chains": {}, "rooted": {"s": true}}
}

test_the_from_text_of_a_from_line_that_is_field_named_by_a_key_is_written_as_the_policy_writes_it if {
	p := [{"ref": ["$$params", "f"]}]
	ergo._from_written({"subject": "s"}, p) == "field named by $params.f" with data.ergo_subject_sentences as {"chains": {}, "rooted": {}}
	ergo._from_written({"subject": "s"}, array.concat(p, [0])) == "item 1 of field named by $params.f" with data.ergo_subject_sentences as {"chains": {}, "rooted": {}}
	ergo._from_written({"subject": "s"}, p) == "$input named by $params.f" with data.ergo_subject_sentences as {"chains": {}, "rooted": {"s": true}}
	ergo._from_written({"subject": "s"}, ["prs"]) == "prs" with data.ergo_subject_sentences as {"chains": {}, "rooted": {}}
}
