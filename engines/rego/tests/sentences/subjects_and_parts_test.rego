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

test_a_key_of_more_than_one_name_from_a_field_an_alias_or_the_subject_is_written_right_in_a_check if {
	ergo._p_named_by_problems(["values named by cfg.key is 6", "m named by cfg.k.z is 1", "m[cfg.key] is 1"], "", set(), {"subject": "thing"}) == set()
	ergo._p_named_by_problems(["count of tests whose v equals $params.m named by pr.a.b is 1"], "", set(), {"subject": "pr"}) == set()
	ergo._p_named_by_problems(["x is 1"], "every findings as f, every m named by f.key as x", set(), {"subject": "thing"}) == set()
	ergo._p_named_by_problems(["r is 1"], "every findings as f, refs named by cfg.k as r", set(), {"subject": "thing"}) == set()
	ergo._p_named_by_problems(["r.v named by f.k is 1"], "every findings as f, f.refs named by f.k as r", set(), {"subject": "thing"}) == set()
}

test_named_by_a_parts_alias_and_keys_is_written_wrong_when_the_parts_path_has_a_key if {
	pc := {"subject": "thing", "own": {"pc": ["conf", {"ref": ["$$params", "s"]}], "kp": ["cfg"], "ip": ["cs", 1]}}
	refused := {`"named by pc.k" reads a part, which isn't supported yet`}
	ergo._p_named_by_problems(["m named by pc.k is 1"], "", {"pc", "kp", "ip"}, pc) == refused
	ergo._p_named_by_problems(["v is 1"], "m named by pc.k as v", {"pc", "kp", "ip"}, pc) == refused
	ergo._p_named_by_problems(["v is 1"], "every xs as x, x.m named by pc.k as v", {"pc", "kp", "ip"}, pc) == refused
	ergo._p_named_by_problems(["count of xs whose v equals m named by pc.k is 0"], "", {"pc", "kp", "ip"}, pc) == refused
	ergo._p_named_by_problems(["m named by kp.k is 1", "m named by ip.k is 1"], "", {"pc", "kp", "ip"}, pc) == set()
}

test_a_key_of_more_than_one_name_on_a_from_line_or_in_its_condition_is_written_right if {
	every line in [
		"every pr.tests named by pr.a.b",
		"things whose v is m named by cfg.key",
		"things whose v is m named by cfg.key.z",
		"every artifact.ts whose id is m named by artifact.k",
		"every artifact.ts whose id is m named by grand.k",
		"things whose v is m[cfg.key]",
		"things whose v is m named by $params.a.b",
	] {
		ergo._s_from_condition_keys(ergo._from_line(line), "t") == set()
	}
}

test_a_key_that_starts_at_the_subjects_own_name_with_a_name_after_it_in_its_own_from_lines_condition_reads_the_candidate if {
	every line in [
		"things whose v is m named by thing.z",
		"things whose v is m named by thing.z.w",
		"things whose v is m named by thing[0]",
		"things whose v is m named by item 1 of thing",
		"things whose v is m named by first of thing",
		"things whose v is m[thing.z]",
		"things whose m named by thing.z is 1",
		"things whose v is 1 plus m named by thing.z",
		"things whose count of ts.m named by thing.z is 1",
		"things whose every ts.m named by thing.z is 1",
		"things whose v is sum of ts.m named by thing.z",
	] {
		ergo._s_from_condition_keys(ergo._from_line(line), "thing") == set()
	}
	ergo._s_from_condition_keys(ergo._from_line("every artifact.ts whose id is m named by t.k"), "t") == set()
}

test_a_key_that_is_the_subjects_own_name_alone_in_its_own_from_lines_condition_is_the_whole_subject if {
	every line in ["things whose v is m named by thing", "things whose v is m[thing]"] {
		ergo._s_from_condition_keys(ergo._from_line(line), "thing") == {"named by thing: thing is the whole subject, so it can't name a key"}
	}
	ergo._s_from_condition_keys(ergo._from_line("every artifact.ts whose id is m named by t"), "t") == {"named by t: t is the whole subject, so it can't name a key"}
}

test_a_key_that_holds_another_named_by_in_a_from_lines_condition_gives_one_problem_for_the_path if {
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by m named by $params.k").parsed, "thing") == set()
	ergo._s_from_condition_keys(ergo._from_line("things whose v is m named by thing named by $params.k").parsed, "thing") == set()
	own := {"thing": {"from": "things whose v is m named by m named by $params.k", "identified_by": "id"}}
	ergo._s_from_reads(own, ergo._p_parts(own)).thing.problems == [`named by m named by $params.k: a key can't hold another "named by": name the first lookup as a subject, and start this line at its name`]
	child := {"artifact": {"from": "artifacts", "identified_by": "id"}, "t": {"from": "every artifact.ts whose id is m named by m named by $params.k", "identified_by": "id"}}
	ergo._s_from_reads(child, ergo._p_parts(child)).t.problems == [`named by m named by $params.k: a key can't hold another "named by": name the first lookup as a subject, and start this line at its name`]
}

test_a_key_of_the_subjects_name_in_a_check_outside_a_relative_clause_is_left_as_written if {
	ergo._p_leaf({"op": "compare", "cmp": "eq", "left": ["v"], "right": ["m", {"named_by_field": "pr", "steps": ["k"]}]}, {"subject": "pr", "own": {}}, "s").right == ["m", {"named_by_field": "pr", "steps": ["k"]}]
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

test_a_part_whose_key_is_a_name_with_more_than_one_key_after_it_is_an_unknown_alias_as_on_a_from_line if {
	ergo._p_path_read("obj named by cfg.k.z") == {"problems": ["unknown alias cfg"]}
	ergo._p_path_read("obj named by thing.k.z.w") == {"problems": ["unknown alias thing"]}
	ergo._p_path_read("field named by cfg.k.z") == {"problems": ["unknown alias cfg"]}
}

test_a_from_line_whose_key_holds_another_named_by_still_says_an_id_is_not_allowed_with_named_by_each_of if {
	ergo._s_keyed_id_problem(ergo._from_line("m named by $params.env named by each of $params.ks")) == {"not allowed with \"named by each of\": the key is the id"}
}

test_a_from_line_with_a_root_on_the_left_of_its_whose_still_says_an_id_is_not_allowed_with_named_by_each_of if {
	ergo._s_keyed_id_problem(ergo._from_line("xs named by each of $params.l whose v is 1 and whose $input.q is 1")) == {"not allowed with \"named by each of\": the key is the id"}
	ergo._s_keyed_id_problem(ergo._from_line("xs named by each of $params.l whose $params.m named by k is 1")) == {"not allowed with \"named by each of\": the key is the id"}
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

test_a_first_lookup_that_reads_a_parent_subject_and_a_later_lookup_that_reads_a_field_are_written_right if {
	pc := {"own": {}, "subject": "art", "ancestors": {"build": {}}, "subjects": ["art", "build"], "part_owners": {}}
	ergo._p_for_check_problems({"for": "build.cfg named by $params.k as c", "assert": "c is 1"}, set(), pc) == set()
	ergo._p_for_check_problems({"for": "every xs as x, .build.cfg named by x.k as c", "assert": "c is 1"}, set(), pc) == set()
	ergo._p_for_check_problems({"for": "every xs as x, x.m named by $params.k as c", "assert": "c is 1"}, set(), pc) == set()
}

test_a_key_of_more_than_one_name_from_a_part_reads_the_part_path_on_the_subject if {
	pc := {"subject": "thing", "own": {"kp": ["cfg", "k"], "kf": ["xs", 0]}, "ancestors": {}, "part_owners": {}, "subjects": {"thing"}}
	ergo._p_path(["obj", {"named_by_field": "kp", "steps": ["x"]}], pc, "s") == ["obj", {"named_by_field": "cfg", "steps": ["k", "x"], "root": true, "part": [ergo._p_marker("kp", 2, null, false)]}]
	ergo._p_path(["obj", {"named_by_field": "kf", "steps": ["x"]}], pc, "s") == ["obj", {"named_by_field": "xs", "steps": [0, "x"], "root": true, "part": [ergo._p_marker("kf", 2, null, false)]}]
	ergo._p_path(["obj", {"named_by_field": "cfg", "steps": ["x"]}], pc, "s") == ["obj", {"named_by_field": "cfg", "steps": ["x"]}]
}

test_a_key_that_starts_at_the_subjects_own_name_in_its_from_lines_condition_reads_the_candidate if {
	pc := {"own": {"thing": []}, "ancestors": {}}
	ergo._p_path(["m", {"named_by_field": "thing", "steps": ["k"]}], pc, "s") == ["m", {"named_by_field": "\u0003thing\u0003k", "steps": []}]
	ergo._p_path(["m", {"named_by_field": "thing", "steps": ["k", "z"]}], pc, "s") == ["m", {"named_by_field": "\u0003thing\u0003k", "steps": ["z"]}]
	ergo._p_path(["m", {"named_by_field": "thing", "steps": [0]}], pc, "s") == ["m", {"named_by_field": "\u0003thing\u0003\u00040", "steps": []}]
	ergo._p_leaf({"op": "compare", "cmp": "eq", "left": ["v"], "right": ["m", {"named_by_field": "thing", "steps": ["z"]}]}, pc, "i").right == ["m", {"named_by_field": "\u0003thing\u0003z", "steps": []}]
	ergo._p_leaf({"op": "compare", "cmp": "eq", "left": ["m", {"named_by_field": "thing", "steps": ["z"]}], "right": 1}, pc, "i").left == ["m", {"named_by_field": "\u0003thing\u0003z", "steps": []}]
}

test_a_key_of_more_than_one_name_from_the_parents_name_in_a_from_line_reads_the_parent if {
	subjects := {"pr": {"from": "prs", "identified_by": "id"}, "test": {"from": "every pr.tests named by pr.a.b", "identified_by": "id"}}
	ergo._s_source("test", ergo._from_line("every pr.tests named by pr.a.b"), subjects, {}).from == ["tests", {"named_by": "pr", "steps": ["a", "b"]}]
	ergo._s_source("test", ergo._from_line("every pr.tests named by k.z"), subjects, {}).from == ["tests", {"named_by_field": "k", "steps": ["z"]}]
}

test_a_key_through_the_parents_part_in_a_from_line_reads_the_part_on_the_parent if {
	subjects := {"pr": {"from": "prs", "identified_by": "id", "has": {"pc": "conf"}}, "test": {"from": "every pr.tests named by pr.pc.k", "identified_by": "id"}}
	eff := ergo._p_parts(subjects).effective
	ergo._s_source("test", ergo._from_line("every pr.tests named by pr.pc.k"), subjects, eff).from == ["tests", {"named_by": "pr", "steps": ["conf", "k"], "part": [ergo._p_marker("pc", 1, "pr", false)]}]
	ergo._s_source("test", ergo._from_line("every pr.tests named by pr.a.b"), subjects, eff).from == ["tests", {"named_by": "pr", "steps": ["a", "b"]}]
}

test_a_part_alias_with_a_key_after_it_on_the_item_side_of_a_walk_reads_the_part if {
	pc := {"own": {"kp": ["cfg"]}, "ancestors": {}}
	part := {"named_by_field": "cfg", "steps": ["k"], "root": true, "part": [ergo._p_marker("kp", 1, null, false)]}
	ergo._p_subject_key(["m", {"named_by_field": "kp", "steps": ["k"], "root": true}], pc) == ["m", part]
	ergo._p_subject_key(["m", {"named_by_field": "kp", "steps": ["k"]}], pc) == ["m", part]
	ergo._p_subject_key(["m", {"named_by_field": "k", "steps": ["z"], "root": true}], pc) == ["m", {"named_by_field": "k", "steps": ["z"], "root": true}]
}

test_a_from_line_reads_field_named_by_on_the_right_of_a_whose_whatever_its_left_side_is if {
	every line in [
		"runs whose count of tags is field named by $params.k",
		"runs whose sum of ns is at least field named by k",
		`runs whose id is "a" and whose count of tags is field named by $params.k`,
		"runs whose v is field named by $params.k",
	] {
		own := {"run": {"from": line, "identified_by": "id"}}
		read := ergo._s_from_reads(own, ergo._p_parts(own)).run
		read.problems == []
		every f in read.fields.applies_to {
			not "$sentence" in object.keys(f)
		}
	}
	child := {"art": {"from": "arts", "identified_by": "id"}, "t": {"from": "every art.ts whose count of tags is field named by $params.k", "identified_by": "id"}}
	ergo._s_from_reads(child, ergo._p_parts(child)).t.problems == []
	narrow := {"run": {"from": "runs", "identified_by": "id"}, "big": {"from": "run whose count of tags is field named by $params.k"}}
	ergo._s_from_reads(narrow, ergo._p_parts(narrow)).big.problems == []
}

test_a_from_line_keeps_field_named_by_written_wrong_beside_plus_and_after_that if {
	every line in [
		"runs whose count of tags is field named by $params.k plus 1",
		"runs that is field named by $params.k",
	] {
		own := {"run": {"from": line, "identified_by": "id"}}
		ergo._s_from_reads(own, ergo._p_parts(own)).run.problems == [`"field named by" isn't supported yet here`]
	}
}

test_a_sort_key_named_by_a_key_through_a_part_reads_the_part_on_the_subject if {
	pc := {"own": {"pc": ["conf"]}, "ancestors": {}}
	twin := ergo._p_smodel(ergo._s_written_check({"for": "first of xs sorted by o named by pc.k as y", "assert": "y.n is 2"}), pc)
	twin.items[0].pick.by == ["o", {"named_by_field": "conf", "steps": ["k"], "root": true, "part": [ergo._p_marker("pc", 1, null, false)]}]
	field := ergo._p_smodel(ergo._s_written_check({"for": "first of xs sorted by field named by pc.k as y", "assert": "y.n is 2"}), pc)
	field.items[0].pick.by == [{"named_by_field": "conf", "steps": ["k"], "root": true, "part": [ergo._p_marker("pc", 1, null, false)]}]
}

test_a_key_that_starts_at_a_parents_part_reads_the_part_on_the_parent if {
	pc := {"subject": "thing", "own": {}, "ancestors": {"artifact": {"pc": ["conf"]}, "group": {"gc": ["g", "c"]}}, "part_owners": {}, "subjects": {"thing", "artifact", "group"}}
	ergo._p_path(["o", {"named_by": "artifact", "steps": ["pc", "k"]}], pc, "s") == ["o", {"named_by": "artifact", "steps": ["conf", "k"], "part": [ergo._p_marker("pc", 1, "artifact", false)]}]
	ergo._p_path(["o", {"named_by": "group", "steps": ["gc", "k"]}], pc, "s") == ["o", {"named_by": "group", "steps": ["g", "c", "k"], "part": [ergo._p_marker("gc", 2, "group", false)]}]
	ergo._p_path(["o", {"named_by": "artifact", "steps": ["k"]}], pc, "s") == ["o", {"named_by": "artifact", "steps": ["k"]}]
	ergo._p_subject_key(["o", {"named_by": "artifact", "steps": ["pc"]}], pc) == ["o", {"named_by": "artifact", "steps": ["conf"], "part": [ergo._p_marker("pc", 1, "artifact", false)]}]
}

test_field_named_by_in_a_part_reads_the_subject_through_one_ref_step if {
	ergo._p_path_read("field named by $params.h") == {"path": [{"ref": ["$$params", "h"]}], "text": "field named by $params.h"}
	ergo._p_path_read("field named by $input.h") == {"path": [{"ref": ["$$input", "h"]}], "text": "field named by $input.h"}
}

test_field_named_by_in_a_part_with_any_other_first_name_in_its_key_is_an_unknown_alias if {
	ergo._p_path_read("field named by h") == {"problems": ["unknown alias h"]}
	ergo._p_path_read("field named by art.k") == {"problems": ["unknown alias art"]}
}

_field_from_read(from, subjects) := ergo._s_from_read("s", ergo._from_line(from), object.union(subjects, {"s": {"from": from}}), {"parts": {}, "descend": {}, "narrow": {}})

test_field_named_by_on_a_from_line_reads_the_input_field_as_one_name if {
	read := _field_from_read("field named by $params.f", {})
	read.problems == []
	read.fields.from == [{"ref": ["$$params", "f"]}]
	read.every == false
	ergo._s_from_names(ergo._from_line("field named by $params.f").path) == 1
	every_read := _field_from_read("every field named by $input.f", {})
	every_read.problems == []
	every_read.fields.from == [{"ref": ["$$input", "f"]}]
	every_read.every == true
}

test_field_named_by_on_a_from_line_with_any_other_first_name_in_its_key_is_an_unknown_alias if {
	_field_from_read("field named by kind", {}).problems == ["unknown alias kind"]
	_field_from_read("field named by art.k", {"art": {"from": "arts"}}).problems == ["unknown alias art"]
}

test_field_named_by_after_named_by_each_of_reads_the_list_from_the_input_field_the_key_names if {
	every from, start in {"m named by each of field named by $params.kk": "$$params", "m named by each of field named by $input.kk": "$$input"} {
		read := _field_from_read(from, {})
		read.problems == []
		read.fields.from == ["m", {"each_as": "subject", "field_named_by": true, "keys": {"ref": ["$$input", {"ref": [start, "kk"]}]}}]
	}
}

test_field_named_by_after_named_by_each_of_with_any_other_first_name_in_its_key_is_an_unknown_alias if {
	_field_from_read("m named by each of field named by kk", {}).problems == ["unknown alias kk"]
	_field_from_read("m named by each of field named by art.k", {"art": {"from": "arts"}}).problems == ["unknown alias art"]
	_field_from_read("m named by each of field named by cfg.k.z", {}).problems == ["unknown alias cfg"]
}

test_a_key_in_the_list_of_named_by_each_of_that_starts_at_a_bare_name_is_an_unknown_alias if {
	_field_from_read("m named by each of $input named by kk", {}).problems == ["unknown alias kk"]
	_field_from_read("m named by each of $params.m named by k", {}).problems == ["unknown alias k"]
	_field_from_read("m named by each of $input.m named by art.k", {"art": {"from": "arts"}}).problems == ["unknown alias art"]
	_field_from_read("m named by each of $params.m named by cfg.k.z", {}).problems == ["unknown alias cfg"]
	_field_from_read("m named by each of $params.m named by $input.k", {}).problems == []
	_child_from_read("art.m named by each of $input named by art.k").problems == []
	_child_from_read("art.m named by each of field named by art.k").problems == ["unknown alias art"]
}

_child_from_read(from) := ergo._s_from_read("s", ergo._from_line(from), {"art": {"from": "arts"}, "s": {"from": from}}, {"parts": {}, "descend": {"s": "art"}, "narrow": {}})

test_a_from_line_key_of_three_names_or_more_whose_first_name_is_no_ancestor_is_an_unknown_alias if {
	every from in ["prs named by cfg.k.z", "every prs named by cfg.k.z", "first of prs named by cfg.k.z", "every prs named by cfg.k.z.w", "field named by cfg.k.z", "every field named by cfg.k.z", "first of field named by cfg.k.z", "every field named by cfg.k.z.w"] {
		_field_from_read(from, {}).problems == ["unknown alias cfg"]
	}
}

test_a_from_line_key_of_three_names_that_starts_at_params_input_or_the_parents_name_is_still_read if {
	_field_from_read("prs named by $params.a.b", {}).problems == []
	_field_from_read("every field named by $input.a.b", {}).problems == []
	_child_from_read("every art.tests named by art.ac.k").problems == []
}

test_field_named_by_on_a_child_from_line_with_a_key_of_three_names_from_the_parents_name_is_an_unknown_alias if {
	_child_from_read("every field named by art.ac.k").problems == ["unknown alias art"]
}
