package ergo_test

import data.ergo
import rego.v1

said_of(clauses) := {"message": concat("; ", [c.text | some c in clauses]), "ergo/clauses": clauses, "ergo/joint": "; "}

test_a_for_entry_keeps_its_own_cause_when_it_has_one_and_the_rows_cause_otherwise if {
	ergo._for_entry_cause("null", "absent") == "null"
	ergo._for_entry_cause(null, "absent") == "absent"
}

test_an_item_entry_of_a_for_row_keeps_the_worst_cause_its_line_says_when_another_sentence_says_that_item if {
	kid := {"kind": "item", "name": "item 2 of zw", "cause": "unusable", "inputs": [], "failures": [], "message": "p is [1], which isn't a number"}
	e := {"kind": "item", "name": "item 1 of x.ys", "cause": "not_an_object", "inputs": [], "failures": [], "message": ""}
	ergo._with_own_cause(e, [kid]).cause == "unusable"
	held := ergo._with_own_cause(object.union(e, {"ergo/held": {"not_an_object", "unusable"}}), [kid])
	held == object.union(e, {"failures": [kid]})
	alone := ergo._with_own_cause(object.union(e, {"ergo/held": {"absent"}}), [])
	alone == e
}

test_a_sentence_that_reads_the_alias_and_fails_only_on_its_roots_has_the_entries_it_has_alone if {
	where := {"check": ergo._s_written_check({"for": "every xs, if any, as x", "assert": "x.n is at least count of zs plus 1"})}
	ergo._for_entry_alone({"failures": []}, where, 0)
	not ergo._for_entry_alone({"failures": [{"kind": "item"}]}, where, 0)
	ergo._for_tally_texts(where.check.checks[0]) == ["count of zs plus 1", "count of zs"]
}

test_a_count_that_reads_no_alias_finds_its_items_in_the_clauses_of_its_line_not_in_its_text if {
	where := {"check": ergo._s_written_check({"for": "every xs as x", "assert": ["x.n is 1", "count of zs whose k is 1 is at least 3"]})}
	text := "item 2 of zs: k is missing"
	e := {"kind": "assertion", "name": "count of zs whose k is 1 is at least 3", "cause": "absent", "inputs": [], "failures": [], "message": text, "locations": []}
	row := {"ergo/subj": {"zs": [{"k": 1}, {}]}, "ergo/req": {}}
	t := {"alone": {1: {"ergo/clauses": [ergo._m_clause("item", "item 2 of zs", "absent", text)], "ergo/joint": ", and "}}}
	entry := ergo._for_free_entry(e, row, "/things/0", where, t, 1)
	[[x.name, x.message] | some x in entry.failures] == [["item 2 of zs", "k is missing"]]
	entry.message == ""
}

test_an_item_of_a_count_that_reads_the_alias_finds_its_items_in_the_clauses_its_line_carries_not_in_its_text if {
	where := {"check": ergo._s_written_check({"for": "every xs as x", "assert": "count of x.ys whose n is at least 1 is 0"})}
	subj := {"xs": [{"ys": [{"n": null}]}]}
	row := {"ergo/subj": subj, "ergo/req": {}}
	bound := ergo._bound({"ergo/subject": subj}, "x", subj.xs[0], "/xs/0")
	text := "item 1 of x.ys: n is null"
	said := {"message": text, "ergo/clauses": [ergo._m_clause("item", "item 1 of x.ys", "null", text)], "ergo/joint": ", and "}
	e := ergo._for_sentence_part(row, where, 0, "item 1 of xs", "null", [], said, "/things/0", bound)
	[[x.name, x.message] | some x in e.failures] == [["item 1 of x.ys", "n is null"]]
	not ergo._for_sentence_part(row, where, 0, "item 1 of xs", "null", [], {"message": text}, "/things/0", bound)
}

test_an_every_whose_right_side_read_through_the_alias_fails_says_it_on_the_item_of_the_alias_and_lists_no_item_of_its_list_with_no_subject_among_the_names if {
	subj := {"nums": [2], "ks": [{"which": "zz"}], "w": {}}
	every assert in ["every nums is field named by x.which", "every nums is w named by x.which"] {
		written := ergo._s_written_check({"for": "every ks as x", "assert": assert})
		quantified := written.checks[0]
		walked := object.union(quantified, {"check": object.union(quantified.check, {"right": array.concat([ergo._root_marker], quantified.check.right)})})
		where := {"check": object.union(written, {"checks": [walked]})}
		row := {"ergo/subj": subj, "ergo/req": {}}
		bound := ergo._bound({}, "x", subj.ks[0], "/things/0/ks/0")
		e := ergo._for_sentence_part(row, where, 0, "item 1 of ks", "absent", [], {"message": ""}, "/things/0", bound)
		e.failures == []
		e.message == concat("", [trim_prefix(trim_suffix(assert, " named by x.which"), "every nums is "), " named by x.which is missing"])
		not ergo._for_sentence_part(row, where, 0, "item 1 of ks", "absent", [], {"message": "nums is [2]"}, "/things/0", bound)
	}
}

test_a_sentence_that_reads_the_alias_and_a_named_by_key_keeps_the_entry_that_says_the_key if {
	every assertion in ["count of m named by p is at least row.k", "count of $params.m named by $params.k is at least row.k"] {
		where := {"check": ergo._s_written_check({"for": "every rows as row", "assert": assertion})}
		not ergo._for_entry_alone({"failures": []}, where, 0)
	}
}

test_an_input_outcome_of_missing_is_the_cause_absent if {
	ergo._cause_of_outcome("missing") == "absent"
	ergo._cause_of_outcome("null") == "null"
}

test_a_check_without_a_checks_list_in_its_where_is_its_own_text if {
	ergo._sub_mcheck({"check": {"checks": []}}, "c", {}) == "c"
}

test_a_walked_name_that_is_not_a_path_is_empty if {
	ergo._walked_name("xs") == ""
	ergo._walked_name(["xs"]) != ""
}

test_a_tally_with_no_lists_has_no_list_entries if {
	ergo._tally_list_entries({}, [], set(), []) == []
}

test_an_intermediate_join_with_no_own_entries_takes_the_name_and_value_of_the_item if {
	ergo._ms_join2([], [{"name": "xs", "value": 1, "locations": ["/xs"]}], []).name == "xs"
}

test_an_item_input_named_like_a_parent_keeps_its_dot_and_any_other_name_stays_plain if {
	ergo._item_input_name(["cov", 0]) == ".cov[0]" with data.ergo_parent as {"cov": {"from": "covs"}}
	ergo._item_input_name(["xs", 0]) == "xs[0]" with data.ergo_parent as {"cov": {"from": "covs"}}
}

test_a_counted_field_named_by_a_key_the_subject_lacks_is_found_by_the_whole_path_rule_first if {
	c := ergo._s_written_check("count of xs named by k is 1")
	ergo._tally_unkeyed_list_names(c, {}) == {"xs named by k"}
	ergo._tally_list_paths(c, "xs named by k") == [["xs", {"named_by_field": "k"}]]
}

test_a_from_without_a_path_gives_no_key_reads if {
	ergo._ms_key_reads({}) == []
}

test_a_list_named_in_a_message_but_found_in_no_path_keeps_the_input_it_was_read_from if {
	ergo._tally_list_read("xs", "absent", {}, [{"name": "xs", "value": 1}, {"name": "ys", "value": 2}], []) == [{"name": "xs", "value": 1, "outcome": "absent"}]
}

test_an_item_two_conditions_of_a_count_cant_decide_is_one_entry_that_says_both if {
	check := {
		"op": "compare", "cmp": "eq", "expression": "count of es whose v is 1 and whose w is 1 is 0",
		"left": {"count_of": ["es"], "text": "count of es whose v is 1 and whose w is 1", "whose": [
			{"op": "compare", "cmp": "eq", "left": ["v"], "right": {"literal": 1}},
			{"op": "compare", "cmp": "eq", "left": ["w"], "right": {"literal": 1}},
		]},
		"right": {"literal": 0},
	}
	said := said_of([
		ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: v is missing"),
		ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: w is missing"),
	])
	parts := ergo._tally_item_parts(check, {"es": [{}]}, "absent", "/things/0", said)
	[[p.name, p.cause, p.message] | some p in parts] == [["item 1 of es", "absent", "v is missing; w is missing"]]
}

test_a_counted_list_named_by_a_key_is_never_an_input_of_the_assertion_even_with_no_failed_items if {
	field := ergo._s_written_check("count of m named by p is at least 3")
	ergo._tally_own_read({"name": "m named by p[]", "value": [1, 2]}, field, set(), [])
	param := ergo._s_written_check("q is sum of m named by $params.k")
	ergo._tally_own_read({"name": "m named by $params.k[]", "value": [1, 2]}, param, set(), [])
}

test_a_summed_field_of_each_item_is_never_an_input_of_the_assertion if {
	c := ergo._s_written_check("sum of xs.n is 1")
	ergo._tally_own_read({"name": "xs[].n", "value": [1, 2]}, c, set(), [])
}

test_a_counted_list_that_failed_under_an_item_is_never_an_input_of_the_assertion if {
	c := ergo._s_written_check("count of y[0].v is 1")
	ergo._tally_own_read({"name": "y[0].v", "value": 1}, c, set(), [{"kind": "item", "name": "item 1 of y"}])
}

test_a_counted_list_that_failed_with_no_entry_of_its_own_stays_on_the_assertion if {
	c := ergo._s_written_check("count of xs.n is 1")
	not ergo._tally_own_read({"name": "xs.n", "value": null}, c, set(), [])
}

test_a_root_an_option_cant_use_is_unusable_on_the_row_as_on_the_assertion if {
	z := {"name": "art.cov.z", "value": "s", "locations": ["/arts/0/c/z"]}
	x := {"name": "x", "value": null, "locations": ["/arts/0/xs/0"], "outcome": "absent"}
	assertion := {"kind": "assertion", "name": "every ys whose n is at least art.cov.z, if any, exists", "cause": "unusable", "inputs": [object.union(z, {"outcome": "unusable"})], "failures": [], "message": "art.cov.z is \"s\", which isn't a number"}
	option := {"kind": "option", "name": "a", "cause": "unusable", "inputs": [], "failures": [assertion], "message": ""}
	row := {"passed": false, "cause": "unusable", "message": "a: art.cov.z is \"s\", which isn't a number; b: x is missing", "inputs": [object.union(z, {"outcome": "usable"}), x], "failures": [option]}
	[[i.name, i.outcome] | some i in ergo._said_outcomes(row).inputs] == [["art.cov.z", "unusable"], ["x", "absent"]]
}

test_a_root_read_fine_by_every_assertion_stays_usable_on_the_row if {
	z := {"name": "z", "value": 1, "locations": ["/z"], "outcome": "usable"}
	assertion := {"kind": "assertion", "name": "z is 2", "cause": "value", "inputs": [z], "failures": [], "message": "z is 1"}
	other := {"kind": "assertion", "name": "y is at least 1", "cause": "unusable", "inputs": [{"name": "y", "value": "s", "locations": ["/y"], "outcome": "unusable"}], "failures": [], "message": "y is \"s\", which isn't a number"}
	row := {"passed": false, "cause": "unusable", "message": "z is 1; y is \"s\", which isn't a number", "inputs": [z, {"name": "y", "value": "s", "locations": ["/y"], "outcome": "usable"}], "failures": [assertion, other]}
	[[i.name, i.outcome] | some i in ergo._said_outcomes(row).inputs] == [["z", "usable"], ["y", "unusable"]]
}

_tag_each(inputs, check, req, subj) := [object.union(i, {"part": {"id": null, "name": "lock"}}) | some i in inputs] if {
	is_object(check)
	is_object(req)
	is_object(subj)
}

test_a_walk_in_an_option_or_among_several_assertions_tags_the_parts_it_reads_and_a_for_line_is_left_as_it_was if {
	c := ergo._s_written_check("every xs.k is 1")
	subj := {"id": "t1", "xs": [{"k": 5}]}
	scope := {"ergo/names": {"$at": {"names": {}}}}
	option := ergo._scoped_walk_outcome(c, {}, subj, "sentence_any_of") with ergo._scoped as true with ergo._scope_of as scope with ergo._tagged as _tag_each
	[[i.name, i.part] | some i in option.inputs] == [["xs[].k", {"id": null, "name": "lock"}]]
	line := ergo._scoped_walk_outcome(c, {}, subj, "for") with ergo._scoped as true with ergo._scope_of as scope with ergo._tagged as _tag_each
	[i.name | some i in line.inputs; not i.part] == ["xs[].k"]
}

test_a_count_item_is_said_when_a_clause_of_the_message_is_its_text_not_when_a_quoted_value_holds_it if {
	check := ergo._s_written_check("count of es whose v is 1 is 0")
	subj := {"es": [{}, {}]}
	said := {
		"message": `item 1 of es: v is missing; z is "item 2 of es: v is missing", which isn't a number`,
		"ergo/clauses": [
			ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: v is missing"),
			ergo._m_clause("root", "z", "unusable", `z is "item 2 of es: v is missing", which isn't a number`),
		],
		"ergo/joint": "; ",
	}
	ergo._tally_item_texts(check, subj, "absent", said) == {"item 1 of es: v is missing"}
	[p.name | some p in ergo._tally_item_parts(check, subj, "absent", "/things/0", said)] == ["item 1 of es"]
}

test_a_count_item_left_out_of_a_message_cut_short_is_said_by_the_clause_that_counts_the_rest if {
	check := ergo._s_written_check("count of es whose v is 1 is 0")
	subj := {"es": [{}, {}]}
	said := {
		"message": "item 1 of es: v is missing; and 1 more",
		"ergo/clauses": [ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: v is missing"), ergo._m_clause_more(1)],
		"ergo/joint": "; ",
	}
	ergo._tally_item_texts(check, subj, "absent", said) == {"item 1 of es: v is missing", "item 2 of es: v is missing"}
}

test_a_counted_list_written_with_a_dot_is_never_an_input_of_an_assertion_in_an_option_or_among_several if {
	c := {"cmp": "eq", "left": {"count_of": [{"literal": "lock"}, "pkgs"], "text": "count of .lock.pkgs", "whose": []}, "op": "compare", "right": {"literal": 1}}
	e := {"kind": "assertion", "name": "count of .lock.pkgs is 1", "cause": "value", "inputs": [{"name": "count of .lock.pkgs", "value": 2}, {"name": ".lock.pkgs[]", "outcome": "usable", "value": [{"n": 1}, {"n": 2}]}], "failures": [], "message": "count of .lock.pkgs is 2"}
	row := {"ergo/subj": {"id": "t1", "lock": {"pkgs": [{"n": 1}, {"n": 2}]}}, "ergo/req": {}}
	[i.name | some i in ergo._tallied_entry(e, {"message": e.message}, c, {"cause": "value"}, "/repos/0", {"check": {"op": "sentence_any_of"}}, row).inputs] == ["count of .lock.pkgs"]
}

test_a_count_gives_an_item_entry_for_each_item_beside_a_key_it_cant_read if {
	check := ergo._s_written_check("count of es whose zz is m named by $params.k is 0")
	said := said_of(array.concat(
		[ergo._m_clause("root", "$params.k", "absent", "$params.k is missing")],
		array.concat([ergo._m_clause("item", concat("", ["item ", n, " of es"]), "absent", concat("", ["item ", n, " of es: m is missing"])) | some n in ["1", "2", "3"]], [ergo._m_clause_more(1)]),
	))
	parts := ergo._tally_item_parts(check, {"es": [{"zz": 1}, {"zz": 1}, {"zz": 1}, {"zz": 1}]}, "absent", "/things/0", said) with data.ergo_params as {}
	[[p.name, p.cause, p.message] | some p in parts] == [["item 1 of es", "absent", "m is missing"], ["item 2 of es", "absent", "m is missing"], ["item 3 of es", "absent", "m is missing"], ["item 4 of es", "absent", "m is missing"]]
	ergo._tally_rest_of(said, set(), ergo._tally_item_texts(check, {"es": [{"zz": 1}, {"zz": 1}, {"zz": 1}, {"zz": 1}]}, "absent", said)) == "$params.k is missing" with data.ergo_params as {}
}

test_a_count_item_beside_a_key_it_cant_read_reads_the_value_before_the_key_as_an_every_item_does if {
	check := ergo._s_written_check("count of es whose zz is m named by $params.k is 0")
	said := said_of([
		ergo._m_clause("root", "$params.k", "absent", "$params.k is missing"),
		ergo._m_clause("item", "item 1 of es", "absent", "item 1 of es: m is missing"),
		ergo._m_clause("item", "item 2 of es", "null", "item 2 of es: m is null"),
		ergo._m_clause("item", "item 3 of es", "unusable", "item 3 of es: m is 3, which isn't an object"),
	])
	parts := ergo._tally_item_parts(check, {"es": [{"zz": 1}, {"zz": 1, "m": null}, {"zz": 1, "m": 3}]}, "unusable", "/things/0", said) with data.ergo_params as {}
	[[p.name, p.cause, p.inputs] | some p in parts] == [
		["item 1 of es", "absent", [{"name": "es[0].m", "value": null, "locations": ["/things/0/es/0"], "outcome": "absent"}]],
		["item 2 of es", "null", [{"name": "es[1].m", "value": null, "locations": ["/things/0/es/1/m"], "outcome": "absent"}]],
		["item 3 of es", "unusable", [{"name": "es[2].m", "value": 3, "locations": ["/things/0/es/2/m"], "outcome": "unusable"}]],
	]
}

test_a_member_nests_under_the_items_of_the_lists_before_it_like_an_item if {
	ergo._level_names("member b of rs[0].statuses", 1) == ["item 1 of rs", "member b of statuses"]
	ergo._level_names(`member "a; b" of rs[1].statuses`, 1) == ["item 2 of rs", `member "a; b" of statuses`]
	ergo._level_names("item 2 of rs[0].statuses", 1) == ["item 1 of rs", "item 2 of statuses"]
}

test_a_tally_entry_keeps_a_member_name_whole_when_its_key_holds_a_colon if {
	e := {"kind": "item", "name": `member "a: b" of statuses`, "cause": "unusable", "inputs": [], "locations": ["~~/statuses/a: b"], "message": `member "a: b" of statuses is "x", which isn't a number`}
	x := ergo._tally_leveled(e, ["statuses", {"member": "a: b"}], set(), {"trail": []}, "/things/0")
	[x.name, x.message] == [`member "a: b" of statuses`, `member "a: b" of statuses is "x", which isn't a number`]
	not x["ergo/levels"]
	y := ergo._tally_leveled(object.union(e, {"name": `member "a; b: c" of statuses`, "message": "kind is missing"}), ["statuses", {"member": "a; b: c"}], set(), {"trail": []}, "/things/0")
	[y.name, y.message] == [`member "a; b: c" of statuses`, "kind is missing"]
}

test_the_list_of_a_member_is_what_follows_its_key if {
	ergo._list_base("member b of statuses") == "statuses"
	ergo._list_base(`member "x of y" of r.evidence`) == "r.evidence"
	ergo._list_base("item 2 of xs[0].ys") == "xs"
	ergo._list_base("xs") == "xs"
}

test_a_text_beside_a_member_that_names_no_item_is_a_root_text if {
	row := {"failed_items": [{"item": "member b of xs"}, {"item": "member c of xs"}, {"item": "member d of xs"}]}
	clauses := [
		ergo._m_clause("root", "$params.k", "absent", "$params.k is missing"),
		ergo._m_clause("item", ["xs", "c"], "value", "member c of xs is 1"),
		ergo._m_clause("root", "", "value", ""),
	]
	ergo._walk_root_texts(row, clauses) == ["$params.k is missing"]
	ergo._walk_owned_texts(row, clauses) == ["", "member c of xs is 1", ""]
}

test_a_list_entry_of_a_walk_with_no_items_takes_its_name_and_cause_from_its_clause if {
	row := {"ergo/subj": {"xs": "s", "ys": null}, "ergo/heads": [
		ergo._m_clause("list", "xs", "absent", "xs is gone"),
		ergo._m_clause("root", "$params.k", "unusable", "$params.k is 3, which isn't text"),
	]}
	[[e.kind, e.name, e.cause, e.message] | some e in ergo._walk_flaw_lists(row, "s", {"path": ["xs"]}, [])] == [["list", "xs", "absent", "xs is gone"]]
	ergo._walk_flaw_lists(row, "s", {"path": ["xs"]}, [{"kind": "item"}]) == []
}

test_an_item_clause_is_the_items_own_text_whatever_its_words_say if {
	row := {"failed_items": [{"item": "item 1 of xs"}, {"item": "xs"}]}
	clauses := [ergo._m_clause("item", ["xs", 0], "absent", "cov.z is missing"), ergo._m_clause("list", "xs", "absent", "xs is missing")]
	ergo._walk_root_texts(row, clauses) == []
	ergo._walk_owned_texts(row, clauses) == ["cov.z is missing", "xs is missing"]
}

test_a_member_read_by_its_key_is_its_list_and_its_key if {
	ergo._failed_read_name(["xs", {"member": "b"}], set()) == "xs.b"
	ergo._failed_read_name(["r", "evidence", {"member": "a b"}], set()) == `r.evidence."a b"`
	ergo._failed_read_name(["xs", 1], set()) == "xs[1]"
	ergo._whose_read_name([], {"item": "member b of xs", "ergo/steps": ["xs", {"member": "b"}]}, {"items": [{"path": ["xs"]}]}) == "xs.b"
}

test_the_object_a_count_of_member_of_reads_is_its_own_read_as_a_walked_list_is if {
	members := ergo._s_written_check("sum of member of costs is at most 3")
	ergo._tally_own_read({"name": "costs", "value": [1, 5]}, members, set(), [{"kind": "item"}])
	ergo._tally_own_read({"name": "costs", "value": []}, members, set(), [])
	not ergo._tally_own_read({"name": "costs", "value": 5}, members, set(), [])
	not ergo._tally_own_read({"name": "costs.x", "value": [1]}, members, set(), [])
	ergo._tally_own_read({"name": "costs[]", "value": [1]}, members, set(), [{"kind": "item"}])
	items := ergo._s_written_check("sum of costs is at most 3")
	ergo._tally_own_read({"name": "costs[]"}, items, set(), [{"kind": "item"}])
	ergo._tally_own_read({"name": "costs"}, items, set(), [{"kind": "item"}])
}

test_a_list_after_is_in_ignoring_case_that_holds_an_item_that_isnt_text_is_an_unusable_input_even_when_the_row_fails_as_null if {
	ergo._with_outcome({"name": "ys", "value": ["a", null]}) == {"name": "ys", "value": ["a", null], "outcome": "unusable"} with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "ys", "value": [3]}).outcome == "unusable" with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "ys", "value": ["a"]}).outcome == "usable" with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "zs", "value": [null]}).outcome == "usable" with data.ergo_text_lists as {"ys"}
	ergo._with_outcome({"name": "ys", "value": null}) == {"name": "ys", "value": null} with data.ergo_text_lists as {"ys"}
}

test_a_list_before_contains_ignoring_case_read_on_an_item_of_a_count_is_an_unusable_input_when_an_item_isnt_text if {
	side := {"count_of": ["prs"], "whose": [{"op": "includes", "path": ["labels"], "value": "bug", "ignoring": "case"}]}
	ergo._tally_path_outcome(side, {"labels": ["x", null]}, ["labels"], "null") == "unusable"
	ergo._tally_path_outcome(side, {"labels": ["x"]}, ["labels"], "value") == "usable"
	ergo._tally_path_outcome(side, {"labels": "x"}, ["labels"], "unusable") == "unusable"
	ergo._tally_path_outcome(side, {"title": [null]}, ["title"], "null") == "usable"
	ergo._tally_path_outcome(object.union(side, {"whose": [{"op": "includes", "path": ["labels"], "value": "bug"}]}), {"labels": ["x", null]}, ["labels"], "null") == "usable"
	"pr.labels" in ergo._text_list_names({"op": "includes", "path": ["$pr", "labels"], "value": "bug", "ignoring": "case"})
}

test_a_walked_part_list_after_is_in_ignoring_case_is_named_with_its_walked_steps_and_is_an_unusable_input_when_an_item_isnt_text if {
	ergo._with_outcome({"name": "pl[].name", "value": [3]}).outcome == "unusable" with data.ergo_text_lists as {"pl.name"}
	ergo._with_outcome({"name": "pl[].name", "value": ["a", null]}).outcome == "unusable" with data.ergo_text_lists as {"pl.name"}
	ergo._with_outcome({"name": "pl[].name", "value": ["a"]}).outcome == "usable" with data.ergo_text_lists as {"pl.name"}
	ergo._with_outcome({"name": "pl[].name", "value": [3]}).outcome == "usable" with data.ergo_text_lists as {"pl.id"}
	ergo._with_outcome({"name": "$input.cs[].name", "value": [3]}).outcome == "unusable" with data.ergo_text_lists as {"$input.cs[].name"}
}

test_the_lists_a_check_compares_ignoring_case_are_named_as_its_inputs_name_them if {
	field := {"op": "compare", "left": ["x"], "cmp": "in", "right": ["ys"], "ignoring": "case"}
	ergo._text_list_names(field) == {"ys"}
	ergo._text_list_names(object.remove(field, ["ignoring"])) == set()
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}
	ergo._text_list_names({"op": "every", "path": ["xs"], "check": {"op": "present", "path": ["x"]}, "whose": [ref]}) == {"$params.l"}
	parent := {"op": "compare", "left": ["v"], "cmp": "in", "right": [`${"alias":"thing","n":0,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	ergo._text_list_names({"op": "compare", "cmp": "eq", "left": {"count_of": ["xs"], "whose": [parent]}, "right": {"literal": 0}}) == {"thing.ys"}
	root := {"op": "compare", "left": ["x"], "cmp": "not_in", "right": [`${"alias":"","n":-1,"of":null,"old":true}`, "ys"], "ignoring": "case"}
	ergo._text_list_names({"op": "every", "path": ["xs", "v"], "check": root}) == {"ys"}
}

test_the_lists_on_either_side_of_contains_ignoring_case_are_named_as_its_inputs_name_them if {
	ergo._text_list_names({"op": "includes", "path": ["labels"], "value": "a", "ignoring": "case"}) == {"labels"}
	ergo._text_list_names({"op": "includes_some", "path": ["meta", "labels"], "values": {"ref": ["$$params[]", "l"]}, "ignoring": "case"}) == {"meta.labels", "$params.l"}
	ergo._text_list_names({"op": "compare", "left": ["labels"], "cmp": "includes_all", "right": ["wl"], "ignoring": "case"}) == {"labels", "wl"}
	ergo._text_list_names({"op": "compare", "left": ["labels"], "cmp": "includes", "right": ["w"], "ignoring": "case"}) == {"labels"}
	ergo._text_list_names({"op": "includes", "path": ["labels"], "value": "a"}) == set()
}

test_an_item_record_that_only_repeats_what_the_row_already_says_gives_no_entry if {
	item := {"item": {"i": ["xs", 0]}}
	ergo._tally_unrooted(["null", "item 1 of xs: $input.m is null", item], {"$input.m is null"}, set()) == null
	ergo._tally_unrooted(["null", "item 1 of xs: $input.m is null", item], {"$input.n is null"}, set()) == ["null", "item 1 of xs: $input.m is null", item]
	led := object.union(item, {"ergo/lead": "item 1 of xs", "ergo/pieces": ["$input.m is null", "key is missing"]})
	ergo._tally_unrooted(["focus absent", "item 1 of xs: $input.m is null; key is missing", led], {"$input.m is null"}, set()) == ["focus absent", "item 1 of xs: key is missing", led]
	ergo._tally_unrooted(["focus absent", "item 1 of xs: $input.m is null; key is missing", led], {"$input.m is null", "key is missing"}, set()) == null
}

test_an_item_record_keeps_a_piece_whole_though_it_holds_a_semicolon if {
	led := {"item": {"i": ["xs", 0]}, "ergo/lead": "item 1 of xs", "ergo/pieces": ["$input.m is null", `k is "a; b", which isn't a number`]}
	ergo._tally_unrooted(["absent", `item 1 of xs: $input.m is null; k is "a; b", which isn't a number`, led], {"$input.m is null", "b\", which isn't a number"}, set()) == ["absent", `item 1 of xs: k is "a; b", which isn't a number`, led]
}

test_an_undecided_item_keeps_the_pieces_its_condition_says_apart if {
	c := ergo._s_written_check("count of xs whose v is $params.m named by key is 0").left.whose[0]
	led := ergo._m_undecided_led({}, c, {"i": ["xs", 1], "iv": {"v": 1}, "v": {"v": 1}, "r": []}, "absent", set()) with data.ergo_params as {"m": null}
	led == {"text": "item 2 of xs: $params.m is null; key is missing", "lead": "item 2 of xs", "pieces": ["$params.m is null", "key is missing"]}
	ergo._m_cond_pieces(c, {"v": 1}, "absent") == ["$params.m is null", "key is missing"] with data.ergo_params as {"m": null}
}

test_an_item_keeps_what_its_own_clause_says_after_a_semicolon_though_the_row_text_cut_there_says_it_too if {
	check := ergo._s_written_check("count of xs whose v is $input.m named by key plus 1 is 0")
	subj := {"id": "a", "xs": [{"key": "a", "v": 1}, {"v": 1}]}
	said := said_of([
		ergo._m_clause("item", "item 1 of xs", "null", "item 1 of xs: $input.m is null"),
		ergo._m_clause("item", "item 2 of xs", "absent", "item 2 of xs: $input.m is null; key is missing"),
	])
	parts := ergo._tally_item_parts(check, subj, "absent", "/things/0", said) with data.ergo_document as {"m": null}
	[[p.name, p.cause, p.message] | some p in parts] == [["item 1 of xs", "null", "$input.m is null"], ["item 2 of xs", "absent", "$input.m is null; key is missing"]]
}

test_a_list_after_is_in_ignoring_case_that_walks_a_subject_that_is_a_list_or_a_part_is_unusable_when_an_item_isnt_text if {
	walked := {"name": "thing[].states[]", "value": ["A", null], "locations": []}
	ergo._with_outcome(walked).outcome == "unusable" with data.ergo_text_lists as {"states"} with data.ergo_unfit as set()
	ergo._with_outcome(object.union(walked, {"value": ["A"]})).outcome == "usable" with data.ergo_text_lists as {"states"} with data.ergo_unfit as set()
	part := {"op": "compare", "cmp": "in", "left": ["$e", "v"], "right": [`${"alias":"pl","n":2,"of":null,"old":false}`, "items", "allowed"], "ignoring": "case"}
	"items.allowed" in ergo._text_list_names(part)
}

test_the_text_lists_of_a_check_name_a_list_from_a_part_and_one_from_the_params_together if {
	part := {"op": "compare", "cmp": "in", "left": ["$e", "v"], "right": [`${"alias":"pl","n":2,"of":null,"old":false}`, "items", "allowed"], "ignoring": "case"}
	ref := {"op": "in", "path": ["x"], "values": {"ref": ["$$params", "l"]}, "ignoring": "case"}
	{"items.allowed", "$params.l"} - ergo._text_list_names({"op": "for", "checks": [part, ref]}) == set()
}

test_a_list_read_through_an_alias_after_is_in_ignoring_case_is_named_as_the_item_entry_names_it if {
	alias := {"op": "compare", "cmp": "in", "left": ["$e", "v"], "right": ["$g"], "ignoring": "case"}
	"g" in ergo._text_list_names(alias)
	"g.ls" in ergo._text_list_names(object.union(alias, {"right": ["$g", "ls"]}))
	ergo._with_outcome({"name": "g", "value": ["a", null]}).outcome == "unusable" with data.ergo_text_lists as ergo._text_list_names(alias)
}

test_a_message_clause_whose_quoted_key_holds_is_is_dropped_by_its_whole_name if {
	said := {
		"message": "", "ergo/clauses": [
			ergo._m_clause("root", `$input."a is b"`, "absent", `$input."a is b" is missing`),
			ergo._m_clause("root", "v", "unusable", `v is "x; y, and item 1", which isn't a number`),
			ergo._m_clause("list", "xs", "absent", "xs is missing"),
		],
		"ergo/joint": "; ",
	}
	ergo._tally_rest_of(said, {`$input."a is b"`, "xs"}, set()) == `v is "x; y, and item 1", which isn't a number`
	ergo._tally_rest_of(said, set(), set()) == ""
}

test_a_count_says_what_its_items_and_lists_leave_clause_by_clause_even_when_an_item_clause_holds_a_semicolon if {
	said := {
		"message": "v is missing, and item 1 of xs: w is null; key is missing, and ys is null",
		"ergo/clauses": [
			ergo._m_clause("root", "v", "absent", "v is missing"),
			ergo._m_clause("item", "item 1 of xs", "null", "item 1 of xs: w is null; key is missing"),
			ergo._m_clause("list", "ys", "null", "ys is null"),
		],
		"ergo/joint": ", and ",
	}
	ergo._tally_rest_of(said, {"ys"}, {"item 1 of xs: w is null; key is missing"}) == "v is missing"
	cut := said_of([ergo._m_clause("root", "v", "absent", "v is missing"), ergo._m_clause("item", "item 1 of xs", "null", "item 1 of xs: w is null"), ergo._m_clause_more(2)])
	ergo._tally_rest_of(cut, set(), {"item 1 of xs: w is null"}) == "v is missing"
}

test_a_for_line_says_each_item_of_a_second_sum_joined_after_the_items_of_the_first if {
	check := ergo._s_written_check("sum of xs.v plus sum of ys.v is 0")
	subj := {"xs": [{"v": "s"}, null], "ys": [{"v": null}]}
	said := _line_said(check, subj, "unusable")
	texts := ergo._tally_item_texts(check, subj, "unusable", said)
	texts == {`item 1 of xs: v is "s", which isn't a number`, "item 2 of xs is null, which isn't an object", "item 1 of ys: v is null"}
	[p.name | some p in ergo._tally_item_parts(check, subj, "unusable", "/things/0", said)] == ["item 1 of xs", "item 2 of xs", "item 1 of ys"]
	ergo._tally_rest_of(said, set(), texts) == ""
}

test_a_for_line_cut_short_before_a_second_sum_says_every_item_it_leaves_out if {
	check := ergo._s_written_check("sum of xs.v plus sum of ys.v is 0")
	subj := {"xs": [{"v": "s"}, null, {"v": "t"}, {"v": "u"}, {}], "ys": [{"v": null}]}
	said := _line_said(check, subj, "unusable")
	texts := ergo._tally_item_texts(check, subj, "unusable", said)
	[p.name | some p in ergo._tally_item_parts(check, subj, "unusable", "/things/0", said)] == ["item 1 of xs", "item 2 of xs", "item 3 of xs", "item 4 of xs", "item 5 of xs", "item 1 of ys"]
	ergo._tally_rest_of(said, set(), texts) == ""
}

test_a_count_finds_an_item_whose_key_names_a_field_outside_it_from_the_item_clauses_of_its_message if {
	pr := `${"alias":"pr","n":0,"of":null,"old":true}`
	check := {"op": "compare", "cmp": "eq", "expression": "count of xs whose v equals pr named by k is 1", "left": {"count_of": ["xs"], "text": "count of xs whose v equals pr named by k", "whose": [{"op": "compare", "cmp": "eq", "left": ["v"], "right": [pr, {"named_by_field": "k"}]}]}, "right": {"literal": 1}}
	null_key := {"id": "p", "a": 5, "xs": [{"v": 5, "k": "a"}, {"v": 5, "k": null}]}
	said := {
		"message": "$params.z is missing, and item 2 of xs: k is null",
		"ergo/clauses": [
			ergo._m_clause("root", "$params.z", "absent", "$params.z is missing"),
			ergo._m_clause("item", "item 2 of xs", "null", "item 2 of xs: k is null"),
		],
		"ergo/joint": ", and ",
	}
	[[p.name, p.cause, p.message] | some p in ergo._tally_item_parts(check, null_key, "null", "/things/0", said)] == [["item 2 of xs", "null", "k is null"]]
	ergo._tally_item_texts(check, null_key, "null", said) == {"item 2 of xs: k is null"}
	number_key := {"id": "p", "a": 5, "xs": [{"v": 5, "k": "a"}, {"v": 5, "k": 3}]}
	text := said_of([ergo._m_clause("item", "item 2 of xs", "not_an_object", "item 2 of xs: k is 3, which isn't text")])
	[[p.name, p.cause] | some p in ergo._tally_item_parts(check, number_key, "unusable", "/things/0", text)] == [["item 2 of xs", "unusable"]]
}

test_a_count_reads_its_list_entries_from_the_clauses_of_its_message_not_from_its_text if {
	said := {
		"message": "", "ergo/clauses": [
			ergo._m_clause("list", "xs", "null", "xs is null"),
			ergo._m_clause("item", "ys", "not_an_object", `ys is "a; b, and item 1 of ys", which isn't a list`),
			ergo._m_clause("root", "z", "absent", "z is missing"),
		],
		"ergo/joint": "; ",
	}
	es := ergo._tally_list_entries(said, "/things/0", {"xs", "ys"}, [{"name": "xs", "value": null}, {"name": "ys", "value": "a"}])
	[[e.name, e.cause, e.message] | some e in es] == [["xs", "null", "xs is null"], ["ys", "unusable", `ys is "a; b, and item 1 of ys", which isn't a list`]]
}

test_a_counted_list_takes_the_outcome_of_its_clause if {
	check := ergo._s_written_check("count of xs is 1")
	row := {"message": "", "ergo/clauses": [ergo._m_clause("list", "xs", "null", "xs is null")], "ergo/joint": "; "}
	ergo._tally_outcomes([{"name": "xs", "outcome": "usable"}, {"name": "ys", "outcome": "usable"}], row, check) == [{"name": "xs", "outcome": "null"}, {"name": "ys", "outcome": "usable"}]
}

test_a_filter_with_one_condition_reads_the_clauses_of_that_condition if {
	row := {"message": "xs is null", "passed": false}
	e := {"message": "xs is null", "ergo/clauses": [ergo._m_clause("list", "xs", "null", "xs is null")], "ergo/joint": ", and "}
	ergo._applies_said(row, {"c": e}) == {"message": "xs is null", "passed": false, "ergo/clauses": e["ergo/clauses"], "ergo/joint": ", and "}
	ergo._applies_said(row, {"c": e, "d": e}) == row
}

test_a_walk_says_its_own_texts_without_the_lists_it_gives_entries_of if {
	ergo._walk_rest(["xs is missing", `item 1 of ys: v is "a; b, and zs is null"`, "zs is null"], {"xs", "zs"}) == `item 1 of ys: v is "a; b, and zs is null"`
}

test_no_row_of_a_report_its_violations_or_a_compiled_policy_holds_the_clauses_of_a_message if {
	doc := {"things": [{"id": "t1", "xs": [{"v": 1}, {"v": "a"}], "prs": [{"es": [{"v": 1}]}], "n": null}]}
	every check in [
		{"checks": {"c": "count of xs whose v is at least 2 is 0"}},
		{"checks": {"c": "sum of xs.v is 9"}},
		{"checks": {"c": {"for": "every prs as p", "assert": ["count of p.es.v that is at least 2 is 3"]}}},
		{"checks": {"c": "n is at least $params.m"}},
		{"checks": {"c": "id is 3"}},
		{"checks": {"c": ["count of ys is 1", "n is 3"]}},
		{"checks": {"c": {"any_of": {"one": "count of ys is 1", "two": "n is 3"}}}},
		{"from": "every things whose count of ys is 1", "checks": {"c": "id is 3"}},
	] {
		policy := lifted({"r": object.union({"from": "every things", "identified_by": "id"}, check)})
		compiled := ergo.compile(policy)
		rep := ergo.report(doc, compiled, {})
		count(rep.results) > 0
		some row in rep.results
		row.passed == false
		every out in [rep, ergo.violations(rep), compiled, ergo.report(doc, policy, {})] {
			count([1 | walk(out, [_, y]); is_object(y); some k in ["ergo/clauses", "ergo/joint", "ergo/text_said"]; k in object.keys(y)]) == 0
		}
	}
}

test_the_entry_of_the_kept_fields_belongs_to_the_walk_and_not_to_its_assertion if {
	check := ergo._s_model(ergo._sentence(`every status of tests whose kind is "unit" is "passed"`).assertions[0])
	ergo._kept_field_input({"name": `status of tests whose kind is "unit"`}, check)
	not ergo._kept_field_input({"name": "tests[]"}, check)
	not ergo._kept_field_input({"name": `status of tests whose kind is "unit"`}, object.remove(check, ["field"]))
}

test_the_entry_of_the_kept_values_of_a_tally_is_read_by_the_tally_and_not_an_input_of_its_assertion if {
	c := ergo._s_written_check(`count of status of tests whose kind is "unit" is 2`)
	ergo._tally_own_read({"name": `status of tests whose kind is "unit"`, "value": ["a"]}, c, set(), [])
	not ergo._tally_own_read({"name": `count of status of tests whose kind is "unit"`, "value": 1}, c, set(), [])
}

test_an_item_of_a_for_line_that_isnt_an_object_is_bound_to_its_alias_when_the_sentence_walks_any_list if {
	c := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of runs whose name is suite is "success"`}).checks[0]
	every v in ["e2e", 3, true, null, {"n": "e2e"}] {
		ergo._for_bindable(v, c, "suite")
	}
	p := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of $params.runs whose name is suite is "success"`}).checks[0]
	ergo._for_bindable("e2e", p, "suite")
}

test_an_item_of_a_for_line_that_is_a_list_is_not_bound_for_a_walk_it_doesnt_start_as_its_items_are_read_one_by_one_as_a_root if {
	c := ergo._s_written_check({"for": "every groups as g", "assert": "every rows whose n is at most sum of g is a list"}).checks[0]
	not ergo._for_bindable([1, 1], c, "g")
}

test_an_item_of_a_for_line_that_isnt_an_object_is_not_bound_for_a_walk_that_starts_at_its_alias_as_the_walk_fails_on_the_item_itself if {
	c := ergo._s_written_check({"for": "every ws as w", "assert": "every w.items.lo is 1"}).checks[0]
	every v in [3, null, "s"] {
		not ergo._for_bindable(v, c, "w")
	}
}

test_an_item_of_a_for_line_that_isnt_an_object_is_not_bound_when_the_sentence_walks_no_list if {
	c := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `suite is "e2e"`}).checks[0]
	every v in ["e2e", 3, null, ["e2e"]] {
		not ergo._for_bindable(v, c, "suite")
	}
	ergo._for_bindable({"n": "e2e"}, c, "suite")
}

test_a_value_a_failed_assertion_says_isnt_a_date_stays_usable_because_the_check_read_it if {
	date := {"kind": "assertion", "cause": "value", "message": `x is "a", which isn't a date`, "inputs": [{"name": "x", "outcome": "usable", "value": "a"}], "failures": []}
	ergo._said_assertion(date).inputs[0].outcome == "usable"
	number := object.union(date, {"cause": "unusable", "message": `x is "a", which isn't a number`})
	ergo._said_assertion(number).inputs[0].outcome == "unusable"
	row := {"passed": false, "cause": "value", "message": date.message, "inputs": date.inputs, "failures": [date]}
	ergo._said_outcomes(row).inputs[0].outcome == "usable"
	ergo._said_outcomes(object.union(row, {"cause": "unusable", "message": number.message, "failures": [number]})).inputs[0].outcome == "unusable"
}

test_a_value_a_failed_assertion_says_isnt_a_date_stays_usable_when_another_line_makes_the_row_worse if {
	date := {"kind": "assertion", "cause": "value", "message": `due is "nope", which isn't a date`, "inputs": [{"name": "due", "outcome": "usable", "value": "nope"}], "failures": []}
	number := {"kind": "assertion", "cause": "unusable", "message": `n is "a", which isn't a number`, "inputs": [{"name": "n", "outcome": "usable", "value": "a"}], "failures": []}
	row := {"passed": false, "cause": "unusable", "message": concat("; ", [date.message, number.message]), "inputs": array.concat(date.inputs, number.inputs), "failures": [date, number]}
	[[i.name, i.outcome] | some i in ergo._said_outcomes(row).inputs] == [["due", "usable"], ["n", "unusable"]]
	missing := object.union(row, {"cause": "absent", "message": concat("; ", [date.message, "n is missing"]), "inputs": array.concat(date.inputs, [{"name": "n", "outcome": "absent", "value": null}])})
	[[i.name, i.outcome] | some i in ergo._said_outcomes(missing).inputs] == [["due", "usable"], ["n", "absent"]]
}

test_a_value_that_a_time_comparison_cant_use_is_unusable_though_a_time_check_says_the_same_clause if {
	kind := {"kind": "assertion", "cause": "value", "message": `due is "soon", which isn't a time`, "inputs": [{"name": "due", "outcome": "usable", "value": "soon", "locations": ["/things/0/due"]}], "failures": []}
	compare := object.union(kind, {"cause": "unusable"})
	row := {"passed": false, "cause": "unusable", "message": kind.message, "inputs": kind.inputs, "failures": [kind, compare]}
	[[i.name, i.outcome] | some i in ergo._said_outcomes(row).inputs] == [["due", "unusable"]]
}

test_a_for_lines_key_from_the_subject_that_cant_be_read_is_the_keys_own_problem if {
	check := {"items": [{"path": ["values", {"named_by_field": "cfg", "steps": ["key"]}]}]}
	ergo._for_field_key_texts({"ergo/subj": {"cfg": {}, "values": {"k1": [5]}}}, check) == ["cfg.key is missing"]
	ergo._for_field_key_texts({"ergo/subj": {"cfg": {"key": 3}, "values": {"k1": [5]}}}, check) == ["cfg.key is 3, which isn't text"]
	ergo._for_field_key_texts({"ergo/subj": {"cfg": {"key": "k1"}, "values": {"k1": [5]}}}, check) == []
	ergo._for_field_key_texts({"ergo/subj": {"values": {}}}, {"items": [{"path": ["values", {"named_by_field": "key"}]}]}) == ["key is missing"]
}

test_a_for_lines_key_from_the_subject_after_a_walked_list_keeps_its_list_entry if {
	check := {"items": [{"path": ["rows", "w", {"named_by_field": "p"}]}]}
	ergo._for_field_key_texts({"ergo/subj": {"rows": [{"w": {"k": "xy"}}]}}, check) == []
	alias := {"items": [{"path": ["rows"]}, {"path": ["r", "xs", {"named_by_field": "p"}]}]}
	ergo._for_field_key_texts({"ergo/subj": {"rows": [{"xs": {"k": [1]}}]}}, alias) == []
}

test_a_whose_read_of_a_for_item_starts_at_the_items_own_read if {
	check := {"items": [{"as": "x", "path": ["xs"]}]}
	f := {"item": "item 3 of xs", "ergo/steps": ["xs", 2], "value": {"v": null}, "locations": ["/xs/2"]}
	ergo._whose_read_name(["v"], f, check) == "xs[2].v"
	ergo._whose_read_name(["v"], {"item": "item 1 of x.ys", "ergo/steps": ["$x", "ys", 0]}, check) == "x.ys[0].v"
}

test_a_whose_read_of_a_for_item_that_starts_with_a_lookup_names_the_key_after_the_item if {
	check := {"items": [{"as": "x", "path": ["xs"]}]}
	f := {"item": "item 3 of xs", "ergo/steps": ["xs", 2]}
	ergo._whose_read_name([{"ref": ["$$params", "f"]}], f, check) == "xs[2] named by $params.f"
}

test_a_list_entry_of_a_for_row_is_said_under_its_sentences_when_each_line_it_says_is_said_there if {
	asserted := [{"failures": [{"name": "item 1 of xs", "message": "v is 1"}, {"name": "item 2 of xs", "message": "v is 2"}]}]
	ergo._for_said_under(["list", "xs", "", null, ["item 1 of xs: v is 1", "item 2 of xs: v is 2"]], asserted)
	not ergo._for_said_under(["list", "xs", "", null, ["item 1 of xs: v is 1", "item 3 of xs: v is 3"]], asserted)
	not ergo._for_said_under(["item", "xs", "", null, ["item 1 of xs: v is 1"]], asserted)
	not ergo._for_said_under(["list", "xs", "", null, []], asserted)
}

test_a_whose_read_of_a_for_item_stops_at_a_key_it_cant_read if {
	f := {"item": "item 1 of xs", "ergo/steps": ["xs", 0]}
	ergo._whose_read_name(["m", {"ref": ["$params", "k"]}, "b"], f, {"items": [{"path": ["xs"]}]}) == "xs[0].m"
}

_line_said(check, subj, cause) := object.union(line["ergo/said"], {"message": line.msg[0]}) if line := ergo._m_line(check, subj, cause, {})

test_an_item_of_a_sentence_whose_line_carries_no_clauses_takes_no_clauses if {
	ergo._for_pair_said({"xs": ["k is missing"]}, 0) == {}
}

test_the_reads_a_count_item_cant_use_come_from_its_values_and_not_from_its_message if {
	side := ergo._m_tally_parts(ergo._s_written_check("count of es whose v is at least w is 0"))[0]
	ergo._tally_unfit_paths(side, {"v": "a, which isn't a number", "w": 1}) == {["v"]}
	ergo._tally_unfit_paths(side, {"v": 1, "w": 2}) == set()
	keyed := ergo._m_tally_parts(ergo._s_written_check("count of es whose v is m named by k is 0"))[0]
	ergo._tally_unfit_paths(keyed, {"v": 1, "k": 3, "m": {}}) == {["k"]}
	ergo._tally_unfit_paths(keyed, {"v": 1, "k": "a", "m": {}}) == set()
	nested := ergo._m_tally_parts(ergo._s_written_check("count of es whose count of ys is 1 is 0"))[0]
	ergo._tally_unfit_paths(nested, {"ys": 3}) == {["ys"]}
	ergo._tally_unfit_paths(nested, {"ys": [1]}) == set()
}

test_a_count_item_marks_unusable_only_the_read_it_cant_use if {
	ergo._tally_said_cause("unusable", [["v"], ["w"]], ["v"], {["v"]}) == "unusable"
	ergo._tally_said_cause("unusable", [["v"], ["w"]], ["w"], {["v"]}) == "usable"
	ergo._tally_said_cause("absent", [["v"], ["w"]], ["v"], {["v"]}) == "usable"
	ergo._tally_said_cause("null", [["v"]], ["v"], set()) == "null"
}

test_an_item_that_only_repeats_a_root_the_row_says_leaves_the_assertion_message_to_the_root if {
	check := ergo._s_written_check("count of xs whose f does not end with $params.r is 1")
	subj := {"xs": [{}, {"f": "a"}]}
	said := said_of([
		ergo._m_clause("root", "$params.r", "null", "$params.r is null"),
		ergo._m_clause("item", "item 1 of xs", "absent", "item 1 of xs: f is missing"),
		ergo._m_clause("item", "item 2 of xs", "null", "item 2 of xs: $params.r is null"),
	])
	texts := ergo._tally_item_texts(check, subj, "absent", said) with data.ergo_params as {"r": null}
	texts == {"item 1 of xs: f is missing", "item 2 of xs: $params.r is null"}
	ergo._tally_rest_of(said, set(), texts) == "$params.r is null"
}

test_an_item_whose_entry_leaves_out_a_root_is_not_said_again_in_the_assertion_message if {
	check := ergo._s_written_check("count of xs whose v is $params.m named by key is 0")
	subj := {"xs": [{"v": 1}, {"v": 1}, {"v": 1}, {"v": 1}, {"v": 1}]}
	said := said_of(array.concat(
		[ergo._m_clause("root", "$params.m", "null", "$params.m is null")],
		array.concat([ergo._m_clause("item", concat("", ["item ", n, " of xs"]), "absent", concat("", ["item ", n, " of xs: key is missing"])) | some n in ["1", "2", "3"]], [ergo._m_clause_more(2)]),
	))
	texts := ergo._tally_item_texts(check, subj, "absent", said) with data.ergo_params as {"m": null}
	ergo._tally_rest_of(said, set(), texts) == "$params.m is null"
}

test_a_key_from_the_params_is_listed_on_the_assertion_whether_its_lookup_ends_or_starts_the_path if {
	ergo._path_key_refs(["obj", {"ref": ["$$params", "f"]}]) == [{"ref": ["$$params", "f"]}]
	ergo._path_key_refs([{"ref": ["$$params", "f"]}]) == [{"ref": ["$$params", "f"]}]
	ergo._path_key_refs(["$$params", "f"]) == []
	ergo._check_key_refs(ergo._s_written_check("field named by $params.f is 1"), []) == ergo._check_key_refs(ergo._s_written_check("obj named by $params.f is 1"), []) with data.ergo_params as {}
}

test_a_count_of_a_list_that_field_named_by_reads_names_its_list_entry_as_written if {
	"field named by $params.l" in ergo._tally_list_names(ergo._s_written_check("count of field named by $params.l is 2"))
	"field named by k" in ergo._tally_list_names(ergo._s_written_check("sum of field named by k is 2"))
}

test_a_key_from_the_params_is_listed_on_the_assertion_when_a_position_picks_from_the_list_field_named_by_reads if {
	ergo._path_key_refs([{"ref": ["$$params", "f"]}, 0]) == [{"ref": ["$$params", "f"]}]
	[x.name | some x in ergo._check_key_refs(ergo._s_written_check("first of field named by $params.f is 1"), [])] == ["$params.f"] with data.ergo_params as {"f": ["xs"]}
}

test_a_key_from_outside_the_items_in_the_path_of_a_whose_is_read_for_the_assertion_whatever_the_phrase if {
	ergo._walk_cond_refs(ergo._s_written_check(`some es whose field named by $params.k is "z" exists`)) == {["$$params", "k"]}
	ergo._walk_cond_refs(ergo._s_written_check(`every es whose field named by $input.k is "z", if any, exists`)) == {["$$input", "k"]}
	ergo._walk_cond_refs(ergo._s_written_check(`every es whose v is "z" exists`)) == set()
}

test_a_key_from_outside_the_items_that_only_the_path_of_a_whose_reads_is_not_listed_on_a_sentence_under_a_for_line if {
	c := ergo._s_written_check("every es whose m named by $params.k is 1 exists")
	e := {"name": "every es whose m named by $params.k is 1 exists", "locations": [""]}
	ergo._where_cond_refs(ergo._tallied_where({"check": {"op": "for"}}, c, e)) == set()
	ergo._where_cond_refs(ergo._tallied_where({"check": {"op": "all_of"}}, c, e)) == {["$$params", "k"]}
	ergo._where_cond_refs({"check": c}) == {["$$params", "k"]}
	r := ergo._s_written_check("every es whose m named by $params.k is $params.v exists")
	ergo._where_cond_refs(ergo._tallied_where({"check": {"op": "for"}}, r, e)) == ergo._where_cond_refs({"check": r})
}

test_a_sort_key_read_through_a_part_that_cant_be_read_is_an_input_of_the_row if {
	key := {"named_by_field": "conf", "steps": ["k"], "root": true, "part": [ergo._p_marker("pc", 1, null, false)]}
	check := {"op": "for", "items": [{"pick": {"by": [key]}}]}
	ergo._for_sort_root_reads({"conf": {"k": 3}}, check) == [{"locations": ["~~/conf/k"], "name": "pc.k", "outcome": "unusable", "value": 3}]
	ergo._for_sort_root_reads({"conf": {"k": null}}, check) == [{"locations": ["~~/conf/k"], "name": "pc.k", "outcome": "null", "value": null}]
	ergo._for_sort_root_reads({"conf": {}}, check)[0].outcome == "absent"
	ergo._for_sort_root_reads({"conf": {"k": "t"}}, check) == []
}

test_a_field_named_by_an_alias_key_on_a_for_row_takes_the_worst_outcome_its_entries_read_it_with if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": ["field named by x.k is \"q\"", "every field named by x.j is 1", "field named by x.m exists"]})
	read := {"name": "field named by x.k", "value": [1, "q"], "locations": ["~~/a", "~~/b"], "outcome": "usable"}
	walked := {"name": "field named by x.j", "value": [], "locations": [], "outcome": "usable"}
	failed := {"name": "field named by x.m", "value": null, "locations": ["~~"], "outcome": "absent"}
	other := {"name": "xs[]", "value": [{"k": "a"}], "locations": ["~~/xs/0"], "outcome": "usable"}
	entry := {"kind": "item", "inputs": [{"name": "field named by x.k", "value": 1, "locations": ["~~/a"], "outcome": "unusable"}, {"name": "field named by x.m", "value": null, "locations": ["~~"], "outcome": "absent"}], "failures": [{"kind": "list", "inputs": [{"name": "field named by x.j", "value": null, "locations": ["~~/c"], "outcome": "null"}], "failures": []}]}
	fs := [{"kind": "assertion", "inputs": [], "failures": [entry, {"kind": "item", "inputs": [{"name": "xs[]", "value": 7, "locations": ["~~/xs/0"], "outcome": "unusable"}], "failures": []}]}]
	ergo._for_alias_lifted([read, walked, failed, other], fs, check) == [
		object.union(read, {"outcome": "unusable"}),
		object.union(walked, {"outcome": "null"}),
		failed,
		other,
	]
}

test_a_for_items_path_that_a_sentence_reads_with_an_alias_key_takes_the_worst_outcome_its_entries_read_it_with if {
	check := ergo._s_written_check({"for": "every xs as x, field named by x.k as y", "assert": ["y is 1", "count of field named by x.k is 1"]})
	item := {"name": "field named by x.k", "value": [1], "locations": ["~~/a"], "outcome": "usable"}
	entry := {"kind": "item", "inputs": [], "failures": [{"kind": "list", "inputs": [{"name": "field named by x.k", "value": 1, "locations": ["~~/a"], "outcome": "unusable"}], "failures": []}]}
	ergo._for_alias_lifted([item], [{"kind": "assertion", "inputs": [], "failures": [entry]}], check) == [object.union(item, {"outcome": "unusable"})]
}

test_a_for_items_path_that_no_sentence_reads_keeps_its_outcome if {
	check := ergo._s_written_check({"for": "every xs as x, field named by x.k as y", "assert": "y is 1"})
	item := {"name": "field named by x.k", "value": [1], "locations": ["~~/a"], "outcome": "usable"}
	entry := {"kind": "item", "inputs": [{"name": "field named by x.k", "value": 1, "locations": ["~~/a"], "outcome": "unusable"}], "failures": []}
	ergo._for_alias_lifted([item], [{"kind": "assertion", "inputs": [], "failures": [entry]}], check) == [item]
}
