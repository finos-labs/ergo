package ergo_test

import data.ergo
import rego.v1

test_a_from_condition_that_cannot_be_turned_back_into_text_is_written_wrong_and_never_dropped if {
	read := ergo._s_from_read("x", {"path": {"steps": ["xs"]}, "where": [{"nonsense": true, "phrase": {"op": "is", "value": 1}}]}, {"x": {"from": "xs"}}, {"parts": {}, "descend": {}, "narrow": {}})
	"whose: a condition can't be read" in read.problems
}

test_a_subject_that_narrows_a_child_descends_from_the_childs_parent if {
	parts := ergo._p_parts({
		"art": {"from": "arts"},
		"b": {"from": "art.bs"},
		"nb": {"from": "b whose x exists"},
		"nnb": {"from": "nb whose y exists"},
		"c": {"from": "nnb.cs"},
		"na": {"from": "art whose z exists"},
	})
	parts.descend == {"b": "art", "nb": "art", "nnb": "art", "c": "nnb"}
}

test_every_member_of_a_subjects_name_is_a_child_and_never_narrows_it if {
	fl := {"every": true, "member": true, "path": {"steps": ["rec"]}}
	subjects := {"rec": {"from": "records"}, "m": {"from": "every member of rec"}}
	ergo._s_descends("m", fl, subjects)
	not ergo._s_narrows("m", fl, subjects)
	ergo._s_every_unsupported("m", fl, subjects) == set()
}

test_member_of_goes_after_every_and_never_with_distinct if {
	ergo._s_every_unsupported("a", {"member": true, "path": {"steps": ["x"]}}, {}) == {`on a from line, "member of" goes after "every", like "every member of record.evidence"`}
	ergo._s_every_unsupported("b", {"every": true, "distinct": true, "member": true, "path": {"steps": ["x"]}}, {}) == {"\"distinct\" can't go with \"every member of\""}
}

test_distinct_member_of_without_every_says_each_of_its_three_problems if {
	ergo._s_every_unsupported("a", {"distinct": true, "member": true, "path": {"steps": ["x"]}}, {}) == {
		"\"distinct\" can't go with \"every member of\"",
		`on a from line, "distinct" goes after "every", like "every distinct sbom.components"`,
		`on a from line, "member of" goes after "every", like "every member of record.evidence"`,
	}
}

_id_problems(from, id) := ergo._s_field_problems("d", {"from": from, "identified_by": id}, "identified_by", {"d": {"identified_by": ergo._s_id_read(id)}}, {"d": ergo._from_line(from)})

test_its_position_on_a_from_line_that_can_never_read_a_list_is_written_wrong if {
	every from in ["builds.tests", "$input.ds", "art.pulls", "builds[0].tests", "art named by $params.k"] {
		_id_problems(from, "its position") == [`"its position" needs a from line that reads a list: write "its location"`]
	}
}

test_its_position_on_a_from_line_that_can_read_a_list_has_no_problem if {
	every from in ["ds", "$input", "builds[0]", "$input[0]", "first of builds", "every builds.tests", "every member of records.evidence", "every distinct sbom.components whose x exists"] {
		_id_problems(from, "its position") == []
	}
}

test_its_location_and_its_value_need_no_list if {
	every id in ["its location", "its value"] {
		_id_problems("builds.tests", id) == []
	}
}

test_a_form_on_a_keyed_subject_has_only_the_keyed_problem if {
	every id in ["its location", "its position", "its value"] {
		_id_problems("art.suites named by each of $params.names", id) == ["not allowed with \"named by each of\": the key is the id"]
	}
}

_missing_id := `missing: write a path, like "id" or "build.number", or "its location", "its position" or "its value"`

_missing_id_of(subjects, name) := ergo._s_missing_id_problem(name, subjects[name], subjects, ergo._p_lines(subjects))

test_a_subject_that_reads_its_own_items_without_identified_by_is_written_wrong if {
	every def in [{"from": "deployments"}, null, {}, {"from": "$input"}, {"from": "every records.jobs whose x exists"}] {
		_missing_id_of({"d": def}, "d") == {_missing_id}
	}
}

test_a_definition_that_is_not_an_object_or_null_gets_no_missing_id_problem if {
	every def in ["ds", ["ds"], 3, true] {
		_missing_id_of({"d": def}, "d") == set()
	}
}

test_a_child_subject_without_identified_by_is_written_wrong if {
	_missing_id_of({"art": {"from": "arts", "identified_by": "id"}, "pr": {"from": "every art.pull_requests"}}, "pr") == {_missing_id}
}

test_a_subject_whose_from_line_gives_its_id_or_that_has_one_needs_no_identified_by if {
	subjects := {
		"art": {"from": "arts", "identified_by": "id"},
		"keyed": {"from": "suites named by each of $params.names"},
		"member": {"from": "every member of records.evidence"},
		"narrow": {"from": "art whose x exists"},
		"kid": {"from": "art named by each of $params.k"},
		"broken": {"from": "things whose"},
		"odd": {"from": 3},
	}
	every name, _ in subjects {
		_missing_id_of(subjects, name) == set()
	}
}

test_a_form_is_carried_into_the_compiled_subject if {
	every form in ["location", "position", "value"] {
		ergo._s_id_field({"identified_by": {"form": form}}) == {"identified_by": {"form": form}}
	}
	ergo._s_id_field({"identified_by": {"path": ["id"]}}) == {"identified_by": ["id"]}
}

_p_build := {"subject": "build", "own": {"build": []}, "ancestors": {}, "part_owners": {}, "subjects": {"build"}}

_p_tally_side(text) := ergo._m_tally_parts(ergo._s_written_check(text))[0]

test_a_named_by_key_from_the_subject_on_the_left_of_a_whose_reads_the_subject if {
	keyed := ["m", {"named_by_field": "\u0003build\u0003key"}]
	ergo._p_leaf({"op": "equals", "path": ["m", {"named_by_field": "build", "steps": ["key"]}], "value": 1}, _p_build, "i").path == keyed
	ergo._p_cond({"op": "compare", "cmp": "eq", "left": ["m", {"named_by_field": "build", "steps": ["key"]}], "right": ["v"]}, _p_build, "i").left == keyed
	ergo._p_cond({"op": "present", "path": ["m", {"named_by_field": "build", "steps": ["key", "z"]}]}, _p_build, "i").path == ["m", {"named_by_field": "\u0003build\u0003key", "steps": ["z"]}]
}

test_every_named_by_key_from_the_subject_in_a_chain_reads_the_subject_and_never_the_item if {
	chain := ["m", {"named_by_field": "build", "steps": ["key"]}, {"named_by_field": "build", "steps": ["j"]}, "z"]
	keyed := ["m", {"named_by_field": "\u0003build\u0003key"}, {"named_by_field": "\u0003build\u0003j"}, "z"]
	ergo._p_cond({"op": "compare", "cmp": "eq", "left": ["v"], "right": chain}, _p_build, "i").right == keyed
	ergo._p_cond({"op": "present", "path": chain}, _p_build, "i").path == keyed
}

test_a_named_by_key_that_is_the_items_own_field_on_the_left_of_a_whose_stays_the_items if {
	own := ["m", {"named_by_field": "key"}]
	ergo._p_leaf({"op": "equals", "path": own, "value": 1}, _p_build, "i").path == own
	ergo._p_cond({"op": "present", "path": ["build", "x", {"named_by_field": "key"}]}, _p_build, "i").path == ["build", "x", {"named_by_field": "key"}]
}

test_the_whose_of_the_items_a_tally_keeps_a_field_from_reads_the_subjects_name_as_the_whose_of_a_tally_of_the_items_does if {
	items := ergo._p_side_one(_p_tally_side("count of tests whose kind is build.kind is 1"), _p_build, "s")
	every text in ["count of m of tests whose kind is build.kind is 1", "sum of m of tests whose kind is build.kind is 2", "count of distinct m of tests whose kind is build.kind is 1"] {
		kept := ergo._p_side_one(_p_tally_side(text), _p_build, "s")
		kept.kept.whose == items.whose
		kept.kept.path == items.count_of
	}
}

test_has_that_is_not_an_object_says_what_to_write if {
	every has in ["x", [], null, 1] {
		ergo._p_has_not_object({"from": "t", "has": has}) == {[["has"], "not an object: write each part's name, with its path after it"]}
	}
}

test_a_part_without_from_says_to_write_a_path if {
	ergo._p_shape_problems({"identified_by": "id"}) == {`missing "from": write a path, like "build.number"`}
}

test_every_and_named_by_and_whose_problems_of_a_from_line_quote_the_words_of_the_grammar if {
	ergo._s_every_unsupported("n", ergo._from_line("every deployment"), {"deployment": {}}) == {`deployment is a subject: write "deployment whose …" to narrow it, without "every"`}
	ergo._s_every_unsupported("n", ergo._from_line("every x named by each of $params.p"), {}) == {`"every" can't go with "named by each of": start the from line at a subject to read its names one subject at a time`}
	ergo._s_every_unsupported("n", ergo._from_line("every p1.p2.p3.p4.p5.p6.p7.p8.p9.p10.p11"), {}) == {`"every" over more than ten steps isn't supported yet`}
	ergo._s_from_start_problems(ergo._from_line("x.a named by each of y.keys")) == {`"named by each of" takes a list from $params or $input, so it can't start at a field or a subject`}
	ergo._p_path_extras(ergo._from_line("x whose y is 1")) == {`a part is a path: "whose" and "named by each of" can't go in it`}
}

test_named_by_a_part_quotes_the_words_as_written if {
	ergo._p_named_by_message("cov", "pr") == `"named by cov" reads a part, which isn't supported yet`
}

test_a_subject_written_as_a_subject_quotes_it_in_what_to_write if {
	ergo._s_every_unsupported("n", ergo._from_line(`every "my dep"`), {"my dep": {}}) == {`"my dep" is a subject: write "\"my dep\" whose …" to narrow it, without "every"`}
}

test_a_field_after_the_subjects_name_quotes_what_to_write if {
	ergo._p_follow_text({"steps": ["region", "name"]}, {"subject": "region"}) == `region.name: nothing can follow region, which means the subject: for a field called region, write ".region.name"`
	ergo._p_follow_text({"steps": ["region", "x y"]}, {"subject": "region"}) == `region."x y": nothing can follow region, which means the subject: for a field called region, write ".region.\"x y\""`
}

test_the_subjects_name_at_the_start_of_a_named_by_key_is_never_a_path_that_follows_the_subject if {
	text := "v equals pr named by pr.k"
	ergo._p_subject_follow_problems({"assert": text}, [text], "", {"subject": "pr"}) == {`pr named by pr.k: nothing can follow pr, which means the subject: for a field called pr, write ".pr named by pr.k"`}
}

test_a_key_of_more_than_one_name_from_a_field_an_alias_or_the_subject_with_two_keys_is_written_wrong if {
	ergo._p_long_key_problems(["values named by cfg.key is 6"], "", "thing") == {"named by cfg.key: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._p_long_key_problems(["count of tests whose v equals $params.m named by pr.a.b is 1"], "", "pr") == {"named by pr.a.b: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._p_long_key_problems(["x is 1"], "every findings as f, every m named by f.key as x", "thing") == {"for: named by f.key: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
}

test_a_key_of_more_than_one_name_from_the_first_alias_is_written_right_only_in_a_lookup_after_the_first_item if {
	ergo._p_long_key_problems(["r is 1"], "every findings as f, f.refs named by f.k.z as r", "thing") == set()
	ergo._p_long_key_problems(["r is 1"], "every findings as f, refs named by cfg.k as r", "thing") == {"for: named by cfg.k: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._p_long_key_problems(["r.v is 1"], "every findings as f, f.refs named by f.k as r", "thing") == set()
	ergo._p_long_key_problems(["r.v named by f.k is 1"], "every findings as f, f.refs named by f.k as r", "thing") == {"named by f.k: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
}

test_a_for_key_that_starts_at_the_alias_of_its_own_or_a_later_item_is_an_unknown_alias_and_not_a_long_key if {
	ergo._p_long_key_problems(["l is 1"], "$params.m named by g.k as l, every gs as g", "thing") == set()
	ergo._p_long_key_problems(["l is 1"], "every gs as g, $params.m named by l.k as l", "thing") == set()
}

test_a_key_of_more_than_one_name_on_a_from_lines_path_is_written_wrong_from_three_names if {
	ergo._s_from_long_keys(ergo._from_line("every pr.tests named by pr.a.b")) == {"named by pr.a.b: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._s_from_long_keys(ergo._from_line("every pr.tests named by pr.a")) == set()
	ergo._s_from_long_keys(ergo._from_line("every pr.tests named by $params.a.b")) == set()
}

test_a_key_of_more_than_one_name_in_a_from_lines_condition_is_written_wrong_unless_it_starts_at_the_subjects_own_name if {
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by cfg.key"), "thing") == {"named by cfg.key: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by cfg.key.z"), "thing") == {"named by cfg.key.z: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._s_from_condition_keys(ergo._from_line("every artifact.ts whose id is m named by artifact.k"), "t") == {"named by artifact.k: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._s_from_condition_keys(ergo._from_line("every artifact.ts whose id is m named by grand.k"), "t") == {"named by grand.k: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m[cfg.key]"), "thing") == {"named by cfg.key: a key of more than one name isn't supported yet, unless it starts at $params or $input"}
	ergo._s_from_condition_keys(ergo._from_line("every artifact.ts whose id is m named by artifact"), "t") == set()
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by cfg"), "thing") == set()
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by $params.a.b"), "thing") == set()
}

test_a_key_that_starts_at_the_subjects_own_name_in_its_own_from_lines_condition_is_the_whole_subject_wherever_it_stands if {
	every line in [
		"things whose v is m named by thing",
		"things whose v is m[thing]",
		"things whose v is m named by thing.z",
		"things whose v is m named by thing.z.w",
		"things whose v is m named by thing[0]",
		"things whose v is m named by item 1 of thing",
		"things whose v is m named by first of thing",
		"things whose v is m[thing.z]",
		"things whose m named by thing.z is 1",
		"things whose v is 1 plus m named by thing.z",
		"things whose count of ts.m named by thing.z is 1",
		"things whose sum of ts.m named by thing.z is 1",
		"things whose every ts.m named by thing.z is 1",
		"things whose some ts.m named by thing.z is 1",
		"things whose every tvs is m named by thing.z",
		"things whose v is sum of ts.m named by thing.z",
	] {
		ergo._s_from_condition_keys(ergo._from_line(line), "thing") == {"named by thing: thing is the whole subject, so it can't name a key"}
	}
	ergo._s_from_condition_keys(ergo._from_line("every artifact.ts whose id is m named by t.k"), "t") == {"named by t: t is the whole subject, so it can't name a key"}
}

test_a_key_that_holds_another_named_by_in_a_from_lines_condition_gives_one_problem_for_the_path if {
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by m named by $params.k").parsed, "thing") == set()
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by thing named by $params.k").parsed, "thing") == set()
	own := {"thing": {"from": "things whose v is m named by m named by $params.k", "identified_by": "id"}}
	ergo._s_from_reads(own, ergo._p_parts(own)).thing.problems == [`named by m named by $params.k: a key can't hold another "named by": name the first lookup as a subject, and start this line at its name`]
	child := {"artifact": {"from": "artifacts", "identified_by": "id"}, "t": {"from": "every artifact.ts whose id is m named by m named by $params.k", "identified_by": "id"}}
	ergo._s_from_reads(child, ergo._p_parts(child)).t.problems == [`named by m named by $params.k: a key can't hold another "named by": name the first lookup as a subject, and start this line at its name`]
}

test_a_key_of_the_subjects_own_name_in_its_own_from_lines_condition_is_left_as_written_and_never_reads_the_candidate if {
	pc := ergo._s_whose_context("thing", ergo._from_line("things whose v is m named by thing.z").where[0], {"own": {}, "ancestors": {}})
	ergo._p_leaf({"op": "compare", "cmp": "eq", "left": ["v"], "right": ["m", {"named_by_field": "thing", "steps": ["z"]}]}, pc, "s").right == ["m", {"named_by_field": "thing", "steps": ["z"]}]
	ergo._p_leaf({"op": "compare", "cmp": "eq", "left": ["m", {"named_by_field": "thing", "steps": ["z"]}], "right": 1}, pc, "s").left == ["m", {"named_by_field": "thing", "steps": ["z"]}]
}

test_a_key_of_the_subjects_name_in_a_check_outside_a_relative_clause_is_left_as_written if {
	ergo._p_leaf({"op": "compare", "cmp": "eq", "left": ["v"], "right": ["m", {"named_by_field": "pr", "steps": ["k"]}]}, {"subject": "pr", "own": {}}, "s").right == ["m", {"named_by_field": "pr", "steps": ["k"]}]
}

test_the_subjects_name_with_two_keys_outside_a_relative_clause_is_not_a_key_of_more_than_one_name if {
	ergo._p_long_key_problems(["m named by thing.key.z is 1", "m[thing.key.z] is 1"], "", "thing") == set()
	ergo._p_long_key_problems(["x is 1"], "every m named by thing.key.z as x", "thing") == set()
}

test_a_key_of_more_than_one_name_says_only_that_it_isnt_supported_and_not_that_it_reads_the_whole_subject if {
	ergo._p_part_key_problems(["count of tests whose v equals $params.m named by pr.a.b is 1"], "", {"pr"}, "pr") == set()
}

test_the_subjects_name_and_a_position_as_a_key_inside_a_relative_clause_reads_the_subject_and_is_not_the_whole_subject if {
	every key in ["pr[0]", "item 1 of pr", "first of pr"] {
		ergo._p_part_key_problems([concat("", ["count of $input.tests whose v equals $params.m named by ", key, " is 1"])], "", {"pr"}, "pr") == set()
	}
	ergo._s_model_steps({"named_by": {"steps": ["pr", {"index": 0}]}}) == [{"named_by_field": "pr", "steps": [0]}]
	ergo._p_cond({"op": "compare", "cmp": "eq", "left": ["v"], "right": ["m", {"named_by_field": "pr", "steps": [0]}]}, {"subject": "pr", "own": {}}, "i").right == ["m", {"named_by_field": "\u0003pr\u0003\u00040"}]
}

test_the_subjects_name_and_one_key_in_the_path_of_a_count_or_a_sum_on_the_left_of_a_whose_reads_the_subject if {
	pc := {"subject": "thing", "own": {}}
	every f in ["count_of", "sum_of"] {
		side := {f: ["ws", "m", {"named_by_field": "thing", "steps": ["k"]}], "text": "", "whose": []}
		ergo._p_leaf({"op": "compare", "cmp": "eq", "left": side, "right": {"literal": 1}}, pc, "i").left[f] == ["ws", "m", {"named_by_field": "\u0003thing\u0003k"}]
		ergo._p_leaf({"op": "compare", "cmp": "eq", "left": side, "right": {"literal": 1}}, pc, "s").left[f] == ["ws", "m", {"named_by_field": "thing", "steps": ["k"]}]
	}
}

test_the_subjects_name_and_one_key_in_a_counts_path_on_the_left_of_the_whose_of_a_count_reads_the_subject if {
	pc := {"subject": "thing", "own": {}}
	every f in ["count_of", "sum_of"] {
		side := {f: ["ws", "m", {"named_by_field": "thing", "steps": ["k"]}], "text": "", "whose": []}
		ergo._p_cond({"op": "compare", "cmp": "eq", "left": side, "right": {"literal": 1}}, pc, "i").left[f] == ["ws", "m", {"named_by_field": "\u0003thing\u0003k"}]
		ergo._p_cond({"op": "compare", "cmp": "eq", "left": side, "right": {"literal": 1}}, pc, "s").left[f] == ["ws", "m", {"named_by_field": "thing", "steps": ["k"]}]
	}
}

test_a_key_of_one_name_the_subject_with_one_key_or_a_key_from_params_stays if {
	ergo._p_long_key_problems(["values named by k is 6", "count of tests whose v equals $params.m named by pr.a is 1", "m named by $params.a.b is 1"], "", "pr") == set()
}

test_a_part_whose_key_is_a_name_with_more_than_one_key_after_it_is_written_wrong_as_a_from_line_is if {
	ergo._p_path_read("obj named by cfg.k.z") == {"problems": ["named by cfg.k.z: a key of more than one name isn't supported yet, unless it starts at $params or $input"]}
	ergo._p_path_read("obj named by thing.k.z") == {"problems": ["named by thing.k.z: a key of more than one name isn't supported yet, unless it starts at $params or $input"]}
}

test_a_from_line_whose_key_holds_another_named_by_still_says_an_id_is_not_allowed_with_named_by_each_of if {
	ergo._s_keyed_id_problem(ergo._from_line("m named by $params.env named by each of $params.ks")) == {"not allowed with \"named by each of\": the key is the id"}
}

test_a_from_line_whose_key_holds_another_named_by_still_says_its_id_is_missing if {
	ergo._s_missing_id_problem("x", {"from": "m named by $params.a named by $params.b"}, {}, {"x": ergo._from_line("m named by $params.a named by $params.b")}) == {ergo._s_missing_id}
}

test_a_later_lookup_that_starts_at_a_part_reads_the_part_as_the_first_item_does if {
	pc := {"own": {"cfg": ["cfg"]}, "ancestors": {}}
	m := ergo._s_written_check({"for": "every findings as f, cfg named by f.k as r", "assert": "r.v is 1"})
	marked := ergo._p_smodel(m, pc)
	marked.later.path == [ergo._p_marker("cfg", 1, null, false), "cfg", {"named_by": "f", "steps": ["k"]}]
	marked.items[0].path == ["findings"]
}

test_a_lookup_after_the_first_item_that_reads_a_parent_subject_is_written_wrong_for_now if {
	pc := {"own": {}, "subject": "art", "ancestors": {"build": {}}, "subjects": ["art", "build"], "part_owners": {}}
	refused := "for: a lookup after the first item that reads the parent subject build isn't supported yet"
	refused in ergo._p_for_check_problems({"for": "every xs as x, build.cfg named by x.k as c", "assert": "c is 1"}, set(), pc)
	refused in ergo._p_for_check_problems({"for": "every xs as x, x.m named by build as c", "assert": "c is 1"}, set(), pc)
	refused in ergo._p_for_check_problems({"for": "$params.m named by $params.k as e, build.cfg named by $params.j as c", "assert": "c is 1"}, set(), pc)
}

test_a_first_lookup_that_reads_a_parent_subject_and_a_later_lookup_that_reads_a_field_are_written_right if {
	pc := {"own": {}, "subject": "art", "ancestors": {"build": {}}, "subjects": ["art", "build"], "part_owners": {}}
	ergo._p_for_check_problems({"for": "build.cfg named by $params.k as c", "assert": "c is 1"}, set(), pc) == set()
	ergo._p_for_check_problems({"for": "every xs as x, .build.cfg named by x.k as c", "assert": "c is 1"}, set(), pc) == set()
	ergo._p_for_check_problems({"for": "every xs as x, x.m named by $params.k as c", "assert": "c is 1"}, set(), pc) == set()
}
