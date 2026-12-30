package ergo_test

import data.ergo
import rego.v1

test_requirements_and_checks_that_are_not_objects_are_left_to_the_other_rules if {
	ergo._s_requirements(null, {}) == null
	ergo._s_requirements({"r": 1}, {}) == {"r": 1}
	ergo._s_requirements({"r": {"checks": []}}, {}) == {"r": {"checks": []}}
	ergo._s_requirements({"r": {"checks": {"d": 1}}}, {}) == {"r": {"checks": {"d": 1}}}
}

test_a_check_is_read_as_a_sentence_only_where_the_policy_wrote_one if {
	not ergo._s_read({"op": "present", "path": ["x"], "expression": "x exists"}, false)
	ergo._s_read({"op": "present", "path": ["x"], "expression": "x exists"}, true)
	ergo._s_sentences({"r": {"checks": ["x exists"]}, "q": 1}, {"r": {"checks": ["x exists"]}, "q": 1}) == set()
	ergo._s_sentences(null, null) == set()
	ergo._s_written_here({}, "applies_to", "f") == false
}

test_a_sentence_that_reads_into_no_check_is_written_wrong_rather_than_run if {
	ergo._s_or_unrunnable(set()) == {"can't be run"}
	ergo._s_or_unrunnable({"x"}) == {"x"}
}

test_every_and_some_read_into_a_walk_with_its_conditions if {
	c := ergo._s_written_check(`every approvers.username whose state is "APPROVED", if any, is in $params.staff`)
	c.op == "every"
	c.path == ["approvers", "username"]
	c.whose == [{"op": "equals", "path": ["state"], "value": "APPROVED"}]
	c.check.op == "in"
	c.if_any == true
}

test_member_of_reads_into_a_walk_a_tally_and_a_for_item_that_say_member if {
	c := ergo._s_written_check(`every member of statuses whose k is 1 is "DONE"`)
	c.op == "every"
	c.path == ["statuses"]
	c.member == true
	t := ergo._s_written_check(`count of member of evidence is 1`)
	t.left == {"count_of": ["evidence"], "whose": [], "text": "count of member of evidence", "member": true}
	ergo._basic_form(t.left) == "count_of"
	f := ergo._s_written_check({"for": "every records as r, every member of r.evidence as e", "assert": "e.status is 1"})
	f.items[1].member == true
	not f.items[0].member
}

test_a_check_without_assert_says_to_write_a_sentence if {
	ergo._s_assert_problems({"for": "every xs as x"}) == {"missing assert: write a sentence"}
}

test_an_empty_assert_says_to_write_at_least_one_sentence if {
	ergo._s_assert_problem([]) == {"empty assert: write at least one sentence"}
}

test_an_empty_any_of_says_to_write_at_least_one_option if {
	ergo._s_options_shape({}) == {"empty any_of: write at least one option, a name and then its sentences"}
}

test_a_requirement_with_nothing_at_all_is_read_as_one_with_no_fields if {
	ergo._p_requirements({"r": null}, {}, {}) == {"r": {}}
}

test_an_empty_option_says_to_write_at_least_one_sentence if {
	ergo._s_option_shape("o", []) == "empty option o: write at least one sentence"
}

test_a_name_as_the_named_by_key_of_a_count_on_the_left_of_a_count_whose_reads_that_name if {
	c := {"cmp": "eq", "left": {"count_of": ["u", {"named_by_field": "artifact"}], "text": "count of u named by artifact", "whose": []}, "op": "compare", "right": {"literal": 1}}
	named := ergo._s_named_cond(c, {"artifact"})
	named.left.count_of == ["u", {"named_by": "artifact"}]
	named.right == {"literal": 1}
}

test_the_date_and_time_phrases_read_into_has_date_time_and_lacks_date_time_with_their_kind if {
	every pair in [
		[{"op": "is a", "type": "date"}, {"op": "has_date_time", "path": ["x"], "kind": "date"}],
		[{"op": "is a", "type": "time"}, {"op": "has_date_time", "path": ["x"], "kind": "time"}],
		[{"op": "is a", "type": "date or time"}, {"op": "has_date_time", "path": ["x"], "kind": "date_time"}],
		[{"op": "is not a", "type": "date"}, {"op": "lacks_date_time", "path": ["x"], "kind": "date"}],
		[{"op": "is not a", "type": "date or time"}, {"op": "lacks_date_time", "path": ["x"], "kind": "date_time"}],
		[{"op": "is a", "type": "list"}, {"op": "has_type", "path": ["x"], "type": "list"}],
	] {
		ergo._s_plain_model({"path": {"steps": ["x"]}, "phrase": pair[0]}) == pair[1]
	}
}

test_each_phrase_that_compares_or_orders_text_keeps_the_ignoring_words_in_its_model if {
	_written_model(`x starts with "a" ignoring case`) == {"op": "compare", "left": ["x"], "cmp": "starts_with", "right": {"literal": "a"}, "ignoring": "case"}
	_written_model(`x is alphabetically after y ignoring surrounding spaces`) == {"op": "compare", "left": ["x"], "cmp": "alphabetically_after", "right": ["y"], "ignoring": "surrounding spaces"}
	_written_model(`x contains "a" ignoring case`) == {"op": "includes", "path": ["x"], "value": "a", "ignoring": "case"}
	_written_model(`x does not contain "a" followed by y ignoring case`).ignoring == "case"
	_written_model(`x contains y ignoring case`) == {"op": "compare", "left": ["x"], "cmp": "includes", "right": ["y"], "ignoring": "case"}
	_written_model(`x contains all of "a", "b" ignoring case`) == {"op": "includes", "path": ["x"], "values": ["a", "b"], "ignoring": "case"}
	_written_model(`x contains some of $params.l ignoring case`).ignoring == "case"
	_written_model(`x contains none of ys ignoring case`) == {"op": "compare", "left": ["x"], "cmp": "excludes_all", "right": ["ys"], "ignoring": "case"}
	not "ignoring" in object.keys(_written_model(`x starts with "a"`))
	not "ignoring" in object.keys(_written_model(`x contains "a"`))
}

_written_model(text) := object.remove(ergo._s_written_check(text), ["expression"])

test_model_key_step_keeps_a_name_and_reads_an_index if {
	ergo._s_model_key_step("name") == "name"
	ergo._s_model_key_step({"index": 2}) == 2
}

test_a_for_item_with_no_position_and_a_lookup_reads_into_a_lookup_of_one_value if {
	check := ergo._s_written_check({"for": "obj named by $params.k as o", "assert": "o.v is 1"})
	check.items[0].q == "lookup"
	check.items[0].as == "o"
	check.items[0].whose == []
	not "pick" in object.keys(check.items[0])
}

test_a_lookup_after_the_first_item_of_a_for_line_is_written_right if {
	ergo._s_for_unsupported(ergo._for_line("every findings as f, $params.limits named by f as limit"), []) == set()
	ergo._s_for_unsupported(ergo._for_line("some findings as f, $params.limits named by f.severity as limit"), []) == set()
	ergo._s_for_unsupported(ergo._for_line("statuses named by $params.a as s, s.attestations named by $params.b as att"), []) == set()
	ergo._s_for_problems([], "every findings as f, f.refs named by f.k as r") == set()
}

test_a_lookup_after_the_first_item_with_an_alias_given_twice_says_only_that if {
	ergo._s_for_problems([], "every xs as x, obj named by $params.k as x") == {"for: x is given twice"}
}

test_a_lookup_after_a_walked_first_item_goes_in_later_and_reads_its_key_from_the_whole_path_of_the_alias if {
	check := ergo._s_written_check({"for": "every findings as f, f.refs named by f.k.z as r", "assert": "r.v is 1"})
	[item.as | some item in check.items] == ["f"]
	check.later == {"q": "lookup", "as": "r", "path": ["$f", "refs", {"named_by": "f", "steps": ["k", "z"]}], "whose": [], "if_any": false}
	check.expression == "for every findings as f, f.refs named by f.k.z as r: r.v is 1"
}

test_a_lookup_after_the_first_item_whose_key_is_the_alias_alone_reads_the_alias if {
	check := ergo._s_written_check({"for": "every findings as f, $params.limits named by f as l", "assert": "l is 1"})
	check.later.path == ["$$params", "limits", {"named_by": "f"}]
}

test_a_lookup_after_a_first_lookup_stays_an_item_of_the_line if {
	check := ergo._s_written_check({"for": "$params.envs named by env as e, e.hosts named by host as h", "assert": "h.up is true"})
	[item.q | some item in check.items] == ["lookup", "lookup"]
	not "later" in object.keys(check)
}

test_a_later_lookup_written_wrong_says_only_its_own_problem_as_the_rust_engine_does if {
	ergo._s_for_problems([], "every xs as x, obj named by x whose v is 1 as o") == {`for: a lookup names one value, so it takes no "whose"`}
	ergo._s_for_problems([], "every xs as x, obj named by x, if any, as o") == {`for: a lookup names one value, so it takes no "if any"`}
}

test_a_for_line_with_a_root_on_the_left_of_its_whose_still_says_what_isnt_supported_yet if {
	ergo._s_for_problems([], "every xs whose last of $params.l is 1 as x") == {
		`for: last of $params.l can't follow "whose", which reads a field of each item: put it on the right of the phrase`,
		`for: "last of" isn't supported yet here: pick the item on a for line, like "for: last of commits as commit"`,
	}
}

test_a_pick_sorted_by_alphabetically_ignoring_the_words_keeps_the_words_in_its_model if {
	check := ergo._s_written_check({"for": "first of owners sorted by name alphabetically ignoring case as owner", "assert": "owner exists"})
	check.items[0].pick == {"at": 1, "from_last": false, "by": ["name"], "alphabetically": true, "ignoring": "case"}
}

test_a_lookup_after_the_first_item_that_reads_no_alias_of_it_is_read_first_as_a_root if {
	check := ergo._s_written_check({"for": "every xs, if any, as x, $params.m named by $params.k as v", "assert": "v is 6"})
	[item.as | some item in check.items] == ["v", "x"]
	[item.q | some item in check.items] == ["lookup", "every"]
	check.items[1].if_any == true
	not "later" in object.keys(check)
	check.expression == "for every xs, if any, as x, $params.m named by $params.k as v: v is 6"
}

test_a_lookup_after_the_first_item_that_reads_its_alias_in_the_path_or_the_key_stays_later if {
	ergo._s_written_check({"for": "every xs as x, x.m named by $params.k as v", "assert": "v is 6"}).later.as == "v"
	ergo._s_written_check({"for": "every xs as x, cfg named by x.k as v", "assert": "v is 6"}).later.as == "v"
}

test_a_field_key_of_more_than_one_name_whose_first_name_is_an_alias_reads_the_alias if {
	ergo._s_named_path(["m", {"named_by_field": "f", "steps": ["k", 0]}], {"f"}) == ["m", {"named_by": "f", "steps": ["k", 0]}]
	ergo._s_named_path(["m", {"named_by_field": "g", "steps": ["k"]}], {"f"}) == ["m", {"named_by_field": "g", "steps": ["k"]}]
	ergo._s_written_check({"for": "every kinds as k", "assert": "$params.need named by k.z exists"}).checks[0].path == ["$$params", "need", {"named_by": "k", "steps": ["z"]}]
}

test_a_rooted_field_key_of_more_than_one_name_keeps_its_names if {
	ergo._root_keyed_step({"named_by_field": "k", "steps": ["z"]}) == {"named_by_field": "k", "steps": ["z"], "root": true}
}

test_a_key_read_through_the_subjects_own_name_is_already_rooted if {
	ergo._root_keyed_step({"named_by_field": "\u0003thing\u0003k"}) == {"named_by_field": "\u0003thing\u0003k"}
	ergo._root_keyed_step({"named_by_field": "\u0003thing\u0003k", "steps": ["z"]}) == {"named_by_field": "\u0003thing\u0003k", "steps": ["z"]}
}

test_a_later_lookup_reads_a_parents_name_as_the_parent if {
	m := {"op": "for", "checks": [], "items": [], "later": {"path": ["build", "cfg", {"named_by": "x", "steps": ["k"]}]}}
	ergo._s_named_model(m, {"build"}).later.path == ["$build", "cfg", {"named_by": "x", "steps": ["k"]}]
	k := {"op": "for", "checks": [], "items": [], "later": {"path": ["x", "m", {"named_by_field": "build", "steps": ["key"]}]}}
	ergo._s_named_model(k, {"build"}).later.path == ["x", "m", {"named_by": "build", "steps": ["key"]}]
}

test_a_sort_key_reads_a_parents_name_as_the_parent if {
	item := {"q": "every", "path": ["xs"], "whose": [], "as": "y", "pick": {"at": 1, "from_last": false, "by": [{"named_by_field": "build", "steps": ["k"]}]}}
	m := {"op": "for", "checks": [], "items": [item]}
	ergo._s_named_model(m, {"build"}).items[0].pick.by == [{"named_by": "build", "steps": ["k"]}]
	o := {"op": "for", "checks": [], "items": [object.union(item, {"pick": {"at": 1, "from_last": false, "by": ["o", {"named_by_field": "build"}]}})]}
	ergo._s_named_model(o, {"build"}).items[0].pick.by == ["o", {"named_by": "build"}]
	k := {"op": "for", "checks": [], "items": [object.union(item, {"pick": {"at": 1, "from_last": false, "by": [{"named_by_field": "k"}]}})]}
	ergo._s_named_model(k, {"build"}).items[0].pick.by == [{"named_by_field": "k"}]
}

test_a_later_lookup_that_reads_a_parent_subject_is_written_right if {
	pc := {"own": {}, "ancestors": {"build": {}}, "part_owners": {}, "subjects": {"build", "art"}, "subject": "art"}
	ergo._p_for_form_problems({"for": "every xs as x, build.cfg named by x.k as c", "assert": "c is 1"}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x, x.m named by build.key as c", "assert": "c is 1"}, set(), pc) == set()
}

test_a_plus_or_a_sum_of_in_the_whose_or_the_that_of_a_count_or_a_sum_is_not_refused if {
	every sentence in [
		"count of xs whose n is m plus k is 1",
		"count of xs whose n is $params.m plus $params.k is 1",
		"count of xs whose n is 1 plus count of $params.l is 1",
		"count of xs whose n is sum of $params.l is 1",
		"count of xs whose sum of ys is 3 is 1",
		"sum of v of xs whose n is m plus k is 1",
		"sum of xs.n that is $params.m plus $params.k is 2",
	] {
		ergo._s_unsupported(ergo._sentence(sentence)) == set()
	}
}

test_field_named_by_reads_the_subject_through_its_key_as_the_first_step if {
	ergo._s_written_check("field named by $params.f is 1").path == [{"ref": ["$$params", "f"]}]
	ergo._s_written_check("field named by $input.f is 1").path == [{"ref": ["$$input", "f"]}]
	ergo._s_written_check("field named by which is 1").path == [{"named_by_field": "which"}]
	ergo._s_written_check("field named by cfg.k is 1").path == [{"named_by_field": "cfg", "steps": ["k"]}]
	ergo._s_written_check("x is field named by $params.f").right == [{"ref": ["$$params", "f"]}]
}

test_field_named_by_a_key_that_reads_an_alias_of_the_for_line_stays_written_wrong_for_now if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}, "subject": "thing"}
	not_yet := {`"field named by" isn't supported yet here`}
	ergo._p_for_form_problems({"for": "every ks as x", "assert": "field named by x.which exists"}, set(), pc) == not_yet
	ergo._p_for_form_problems({"for": "every ks as x", "assert": "y is 1 and field named by x is 1"}, set(), pc) == not_yet
	ergo._p_for_form_problems({"for": "every ks as x", "assert": "field named by $params.which exists"}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every ks as x", "assert": "w named by x.which exists"}, set(), pc) == set()
}

test_field_named_by_in_a_for_item_whose_key_reads_an_earlier_alias_stays_written_wrong_for_now if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}, "subject": "thing"}
	not_yet := {`for: "field named by" isn't supported yet here`}
	ergo._p_for_form_problems({"for": "every ks as x, field named by x.which as y", "assert": "y is 1"}, set(), pc) == not_yet
	ergo._p_for_form_problems({"for": "every ks as x, every field named by x as y", "assert": "y is 1"}, set(), pc) == not_yet
	ergo._p_for_form_problems({"for": "every ks as x, every field named by which as y", "assert": "y is 1"}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every ks as x, field named by $params.k as y", "assert": "y is 1"}, set(), pc) == set()
}

test_a_for_line_that_isnt_text_finds_no_field_named_by_from_an_alias_and_keeps_its_check if {
	ergo._p_for_alias_field_lookups({"for": 3, "assert": "x is 1"}) == set()
}

test_field_named_by_a_key_from_a_for_alias_on_one_line_of_several_names_the_line if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}, "subject": "thing"}
	ergo._p_for_form_problems({"for": "every ks as x", "assert": ["y is 1", "field named by x.which exists"]}, set(), pc) == {`line 2: "field named by" isn't supported yet here`}
	ergo._p_for_form_problems({"for": "every ks as x", "assert": ["field named by x exists", "y is 1"]}, set(), pc) == {`line 1: "field named by" isn't supported yet here`}
}

test_field_named_by_with_a_key_from_a_for_alias_reads_on_the_left_of_the_whose_of_a_count_of_or_a_sum_of if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}, "subject": "thing"}
	ergo._p_for_form_problems({"for": "every xs as x", "assert": `count of es whose field named by x is "z" is 0`}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x", "assert": `sum of n of es whose field named by x.k is "z" is 0`}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x", "assert": `count of es whose field named by x is "z" is 0 and field named by x exists`}, set(), pc) == {`"field named by" isn't supported yet here`}
}

test_field_named_by_with_a_key_from_a_for_alias_reads_on_the_left_of_the_whose_of_an_every_or_a_some if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}, "subject": "thing"}
	ergo._p_for_form_problems({"for": "every xs as x", "assert": `every es whose field named by x is "z", if any, exists`}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x", "assert": `some es whose field named by x.k is "z" exists`}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x", "assert": `every es whose field named by x is "z" exists and field named by x exists`}, set(), pc) == {`"field named by" isn't supported yet here`}
}

test_field_named_by_with_a_key_from_an_earlier_for_alias_reads_on_the_left_of_the_whose_of_a_later_item if {
	ergo._p_item_alias_lookups({"for": `every xs as x, every es whose field named by x is "z", if any, as e`, "assert": "e.v is 1"}) == set()
	ergo._p_item_alias_lookups({"for": `every xs as x, field named by x as e`, "assert": "e.v is 1"}) == {`for: "field named by" isn't supported yet here`}
}

test_field_named_by_with_a_key_from_a_for_alias_reads_on_the_right_of_a_whose if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}, "subject": "thing"}
	ergo._p_for_form_problems({"for": "every xs as x", "assert": "count of es whose zz is field named by x is 0"}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x", "assert": "every es whose zz is field named by x.k, if any, exists"}, set(), pc) == set()
	ergo._p_for_form_problems({"for": "every xs as x", "assert": "count of es whose zz is field named by x is 0 and zz is field named by x"}, set(), pc) == {`"field named by" isn't supported yet here`}
	ergo._p_item_alias_lookups({"for": "every xs as x, every es whose zz is field named by x, if any, as e", "assert": "e.v is 1"}) == set()
}

test_a_for_line_whose_key_is_the_whole_subject_says_its_problem_after_for if {
	pc := {"own": {}, "ancestors": {}, "part_owners": {}, "subjects": {"pr"}, "subject": "pr"}
	whole := "named by pr: pr is the whole subject, so it can't name a key"
	every line in ["every xs named by pr as y", "first of xs sorted by o named by pr.sk as y", "first of xs sorted by o named by pr as y"] {
		ergo._p_for_form_problems({"for": line, "assert": "y is 1"}, {"pr"}, pc) == {concat("", ["for: ", whole])}
	}
	ergo._p_for_form_problems({"for": "every xs as y", "assert": "m named by pr is 1"}, {"pr"}, pc) == {whole}
}

test_a_sort_key_field_named_by_an_earlier_items_alias_is_read_for_each_item if {
	ergo._p_item_alias_lookups({"for": "every ws as w, first of ys sorted by field named by w.k as y", "assert": "y.n is 1"}) == set()
	ergo._p_item_alias_lookups({"for": "every ws as w, first of ys sorted by field named by w.k alphabetically as y", "assert": "y.n is 1"}) == set()
}
