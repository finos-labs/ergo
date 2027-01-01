package ergo_test

import data.ergo
import rego.v1

test_a_for_row_with_no_failed_item_says_what_the_empty_list_found if {
	ergo._for_item_parts({"items": [{"path": ["xs"]}]}, {"xs": []}, {"cause": "value", "failed": []}, []) == ["xs is []"]
}

test_a_root_message_said_inside_another_is_not_said_again if {
	ergo._with_roots(["x is 1"], ["y is missing"]) == ["y is missing", "x is 1"]
	ergo._with_roots(["y is missing", "x is 1"], ["y is missing"]) == ["y is missing", "x is 1"]
	ergo._with_roots(["item 1 of xs: y is missing"], ["y is missing"]) == ["item 1 of xs: y is missing"]
}

test_a_for_row_that_only_names_roots_has_no_item_text if {
	ergo._for_item_parts({}, {}, {"root_msgs": ["a"], "failed": []}, ["a"]) == []
}

test_a_second_for_roots_problem_is_added_to_the_row_in_every_state_the_row_can_be_in if {
	xs := [{"fl": "absent", "ms": ["m"]}]
	ergo._for_second_rooted({"cause": "value", "failed": [{}]}, xs) == {"cause": "absent", "failed": [{}], "other_roots": ["m"]}
	ergo._for_second_rooted({"cause": "value", "failed": [{"failed_assertions": [1]}]}, xs) == {"cause": "absent", "failed": [], "root_msgs": ["m"]}
	ergo._for_second_rooted({"cause": "unusable", "failed": [{"failed_assertions": [1]}]}, xs) == {"cause": "unusable", "failed": [{"failed_assertions": [1]}], "other_roots": ["m"]}
}

test_a_root_said_once_is_not_said_again_under_an_item_and_its_count_of_more_goes_with_it if {
	ergo._for_deduped("item 2 of pos: name is missing; item 1 of ms: item 2 of pos: name is missing; item 1 of ms: and 2 more") == "item 2 of pos: name is missing"
	ergo._for_deduped("item 1 of ms: v is missing; item 1 of ms: and 2 more") == "item 1 of ms: v is missing; item 1 of ms: and 2 more"
}

test_a_for_line_keeps_that_a_member_walk_wanted_an_object if {
	ergo._for_failed_flags({"msg": "an object"}).wants == "an object"
	not ergo._for_failed_flags({"msg": "a list"}).wants
	not ergo._for_failed_flags({}).wants
}

test_a_for_line_drops_a_member_clause_that_only_repeats_a_text_or_says_how_many_more if {
	not ergo._for_led_once("member a of xs: $params.k is missing", ["member b of ys: $params.k is missing"])
	ergo._for_led_once("member a of xs: member b of ys is 1", ["member b of ys is 1"])
	ergo._for_led_more("member a of xs: and 2 more")
	not ergo._for_led_more("member a of xs: v is 1")
}

test_an_item_of_the_second_list_keeps_that_a_member_walk_wanted_an_object if {
	check := {"items": [{"as": "r", "path": ["rs"]}, {"as": "y", "path": ["$r", "s"]}]}
	f := {"path": ["$r", "s"], "item": ["$r", "s"], "cause": "unusable", "value": [1], "msg": "an object"}
	ergo._for_unchecked_item(check, f).wants == "an object"
	not ergo._for_unchecked_item(check, object.union(f, {"msg": "a list"})).wants
}

test_a_failed_item_of_a_for_line_is_read_from_its_path_or_its_alias if {
	check := {"items": [{"as": "r", "path": ["rs"]}, {"as": "y", "path": ["$r", "s"]}]}
	ergo._for_read_name(check, ["rs", 2]) == "rs[2]"
	ergo._for_read_name(check, ["$r", "s", 0]) == "r.s[0]"
}

test_a_failed_item_of_a_for_line_keeps_its_steps_since_its_path_becomes_a_name if {
	check := {"items": [{"as": "r", "path": ["rs"]}, {"as": "y", "path": ["$r", "s"]}]}
	base := ergo._for_failed_base(check, {"path": ["rs", 2], "item": ["rs", 2], "cause": "value", "value": {}, "lines": [], "at": "/rs/2"})
	base.path == "item 3 of rs"
	object.get(base, "ergo/steps", null) == ["rs", 2]
	object.get(ergo._for_unchecked_item(check, {"path": ["$r", "s", 0], "item": ["$r", "s", 0], "cause": "value", "value": {}, "at": "/rs/0/s/0"}), "ergo/steps", null) == ["$r", "s", 0]
}

_second_list_outcome(line, subj) := object.get([i | some i in ergo._for_inputs(check, subj, {}, check.items[0], ergo._for_walk(check.items[0], subj, {})); startswith(i.name, "x.ys")][0], "ergo/outcome", "usable") if {
	check := ergo._s_written_check({"for": line, "assert": "y is 1"})
}

test_a_second_member_walk_that_finds_no_object_at_any_end_says_its_worst_stop_in_any_order if {
	member := "every xs as x, every member of x.ys as y"
	_second_list_outcome(member, {"xs": [{"ys": [1]}]}) == "unusable"
	_second_list_outcome(member, {"xs": [{"ys": 3}, {"ys": null}]}) == "unusable"
	_second_list_outcome(member, {"xs": [{"ys": null}, {"ys": 3}]}) == "unusable"
	_second_list_outcome(member, {"xs": [{"ys": null}, {}]}) == "absent"
	_second_list_outcome(member, {"xs": [{"ys": {"a": 1}}, {"ys": 3}]}) == "usable"
	_second_list_outcome(member, {"xs": [{"ys": {}}, {"ys": 3}]}) == "usable"
	_second_list_outcome(member, {"xs": [null, {"ys": 3}]}) == "usable"
}

_root_clauses_of(line, sentences, subj, params) := cs if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	cs := ergo._for_root_clauses(check, subj) with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as params
}

test_for_root_clauses_give_each_sentence_its_own_group if {
	_root_clauses_of("every xs as x", ["x.v is at least $params.b", "x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}) == [
		ergo._m_root_in("$params.b", "absent", "$params.b is missing", 3),
		ergo._m_root_in("$params.a", "unusable", `$params.a is "s", which isn't a number`, 4),
	]
}

test_for_root_clauses_put_the_lines_whose_roots_first if {
	_root_clauses_of("every xs whose v is at least $params.min as x", ["x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}) == [
		ergo._m_root_in("$params.min", "absent", "$params.min is missing", 1),
		ergo._m_root_in("$params.a", "unusable", `$params.a is "s", which isn't a number`, 2),
	]
}

test_for_root_clauses_put_the_sentences_that_read_no_alias_before_the_lines_whose if {
	_root_clauses_of("every xs whose v is at least $params.min as x", ["x.w is at least $params.a", "$params.b is 1"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}) == [
		ergo._m_root_in("$params.min", "absent", "$params.min is missing", 2),
		ergo._m_root_in("$params.a", "unusable", `$params.a is "s", which isn't a number`, 3),
		ergo._m_root_in("$params.b", "absent", "$params.b is missing", 1),
	]
}

test_for_root_clauses_say_a_root_the_whose_and_a_sentence_without_an_alias_read_in_the_sentences_group if {
	_root_clauses_of("every xs whose v is at least $params.min as x", ["$params.min is at least 1", "x.w is 1"], {"xs": [{"v": 1, "w": 1}]}, {}) == [ergo._m_root_in("$params.min", "absent", "$params.min is missing", 0)]
}

test_for_root_clauses_keep_a_value_that_holds_a_semicolon_whole if {
	_root_clauses_of("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": "a; b"}]}, {"min": "s; t"}) == [ergo._m_root_in("$params.min", "unusable", `$params.min is "s; t", which isn't a number`, 2)]
}

_roots_said_today(line, sentences, subj, params) := {x[1] | some x in said} if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	said := ergo._walk_root_said(check, subj) with input as {"ergo/names": {"ergo/subject": subj}} with data.ergo_params as params
}

_said_parts_match(line, sentences, subj, params) if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	parts := ergo._for_said_parts(check, subj) with input as names with data.ergo_params as params
	parts.all == ergo._walk_root_said(check, subj) with input as names with data.ergo_params as params
	parts.said == [ergo._walk_root_said(ergo._for_one_sentence(check, c), subj) | some c in check.checks] with input as names with data.ergo_params as params
	parts.all != []
}

test_a_for_line_reads_its_roots_once_for_the_line_and_for_each_sentence if {
	_said_parts_match("every xs as x", ["x.v is $params.a", "x.v is $params.b"], {"xs": [{"v": 1}]}, {"a": null})
	_said_parts_match("every xs whose v is at least $params.min as x", ["x.w is 1", "z is 1", "approved_by is a non-empty string"], {"xs": [{"v": 1, "w": 2}]}, {"min": "s"})
	_said_parts_match("every xs as x", ["count of x.ys whose k is $params.k is 1", "every x.ys whose n is $params.n exists"], {"xs": [{"ys": [{"k": 1}]}]}, {})
}

test_a_for_line_says_a_subject_key_of_its_second_whose_that_isnt_text_among_the_roots_it_read if {
	every row in [
		["every xs as x, every tests whose v equals x.m named by k, if any, as t", [{"v": 1}]],
		["every xs as x, first of tests whose v equals x.m named by k as t", [{"v": 1}]],
		["every xs as x, first of tests whose v equals x.m named by k as t", []],
	] {
		every pair in [[3, "pr.key is 3, which isn't text"], [true, "pr.key is true, which isn't text"], [{"o": 1}, `pr.key is {"o": 1}, which isn't text`]] {
			subj := {"key": pair[0], "xs": [{}], "tests": row[1]}
			names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
			check := _subject_written({"for": row[0], "assert": "t exists"})
			parts := ergo._for_said_parts(check, subj) with input as names
			["unusable", pair[1]] in parts.all
			parts.all == ergo._walk_root_said(check, subj) with input as names
		}
	}
}

test_a_for_row_hands_the_roots_it_read_to_its_message if {
	check := ergo._s_written_check({"for": "every tests as t", "assert": ["t.ok is true", "approved_by is a non-empty string"]})
	subj := {"tests": [{"ok": false}]}
	names := {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as names
	r["ergo/root_said"] == [[], [["absent", "approved_by is missing"]]]
	ergo._for_row_said(check, subj, object.union(r, {"ergo/root_said": [[["absent", "a is missing"]], []]})) == {0: [["absent", "a is missing"]], 1: []} with input as names
	approved := {"tests": [{"ok": false}], "approved_by": "a"}
	approved_names := {"ergo/names": {"ergo/subject": approved, "$at": {"names": {}}}}
	plain := ergo._for_freed(check, approved, ergo._for_row_raw(check, approved)) with input as approved_names
	ergo._for_row_said(check, approved, object.union(plain, {"ergo/root_said": [[["absent", "a is missing"]], []]})) == {0: [["absent", "a is missing"]]} with input as approved_names
}

_on_tree(line, sentences, subj, params) if {
	check := ergo._s_written_check({"for": line, "assert": sentences})
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as {"ergo/names": names} with data.ergo_params as params
	ergo._for_on_tree(check, r) with input as {"ergo/names": names} with data.ergo_params as params
}

test_a_one_list_for_row_with_nothing_read_outside_it_that_fails_takes_its_message_from_the_tree if {
	_on_tree("every xs as x", ["x.v is 1", "z is 1"], {"xs": [{"v": 2}], "z": 2}, {})
	_on_tree("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": 0}]}, {"min": 1})
	_on_tree("first of xs sorted by t as x", ["x.v is 1"], {"xs": [{"t": 1, "v": 2}]}, {})
	_on_tree("every xs[0].ys as y", ["y.v is 1"], {"xs": [{"ys": [{"v": 2}]}]}, {})
}

test_a_for_row_keeps_its_message_off_the_tree_while_the_tree_cant_say_its_roots_keys_or_second_list if {
	not _on_tree("every xs as x, every x.ys as y", ["y.v is 1"], {"xs": [{"ys": [{"v": 2}]}]}, {})
	not _on_tree("every xs as x", ["every x.ys.n is 1", "every x.ys.m is 1"], {"xs": [{"ys": [{"n": 2, "m": 2}]}]}, {})
	not _on_tree("every xs as x", ["every x.ys exists", "sum of x.ys.n is 3"], {"xs": [{"ys": [{"n": 1}, null]}]}, {})
}

test_a_one_list_for_row_with_a_root_that_fails_takes_its_message_from_the_tree if {
	_on_tree("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": 0}]}, {"min": "s"})
	_on_tree("every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": 0}]}, {})
	_on_tree("every xs whose v is at least $params.min as x", ["x.w is 1"], {"xs": [{"v": 1, "w": 2}, {"w": 1}]}, {"min": "s"})
	_on_tree("every xs as x", ["x.v is $params.a", "x.v is $params.b"], {"xs": [{"v": 1}]}, {"a": null})
}

test_a_for_row_run_again_to_read_its_walked_roots_takes_its_message_from_the_tree_when_a_root_fails if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "x.v is at least $params.min"})
	subj := {"xs": [{"v": 0}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as {"ergo/names": names} with ergo._walk_roots_on as true
	ergo._for_on_tree(check, r) with input as {"ergo/names": names} with ergo._walk_roots_on as true
	_on_tree("every xs as x", ["x.v is 1"], {"xs": [{"v": 0}]}, {}) with ergo._walk_roots_on as true
}

test_a_for_row_whose_named_by_key_is_its_alias_keeps_its_message_off_the_tree_while_its_whose_reads_a_list_outside_the_item if {
	not _on_tree("every xs whose v is in $params.os.name, if any, as x", ["x.v named by x is 1"], {"xs": [null]}, {})
	not _on_tree("every xs whose v is in $params.os.name as x", ["count of x.v named by x is 1"], {"xs": ["s", {"v": 1}]}, {})
	_on_tree("every xs whose v is in $params.os.name as x", ["x.w is 1"], {"xs": [null]}, {})
	_on_tree("every xs whose v is at least $params.min as x", ["x.v named by x is 1"], {"xs": [null]}, {})
}

test_a_whose_that_compares_with_a_list_read_from_a_parent_subject_reads_a_list_outside_the_item if {
	whose := {"cmp": "in", "left": ["v"], "op": "compare", "right": ["$commit", "ys"]}
	ergo._for_reads_a_list_outside(whose)
	not ergo._for_reads_a_list_outside(object.union(whose, {"right": ["ys"]}))
	check := {"items": [{"as": "x", "if_any": false, "path": ["xs"], "q": "every", "whose": [whose]}], "checks": [{"op": "equals", "path": ["$x", "v", {"named_by": "x"}, "k"], "value": 1}]}
	ergo._for_alias_key_beside_a_list_outside(check)
}

test_a_for_row_whose_list_or_sort_key_has_a_step_from_params_takes_its_message_from_the_tree if {
	_on_tree("every o named by $params.k as x", ["x is 1"], {"o": {"a": [2]}}, {"k": "a"})
	_on_tree("first of xs sorted by m named by $params.k as x", ["x.v is 1"], {"xs": [{"m": {"a": 1}, "v": 2}]}, {"k": "a"})
}

test_a_for_row_whose_whose_key_from_params_cant_be_read_takes_its_message_from_the_tree if {
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v exists", "z is 1"], {"z": 2, "es": [{"zz": 2, "m": {"a": 1}, "v": 1}]}, {})
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v exists", "z is 1"], {"z": 2, "es": [{"zz": 2, "m": {"a": 1}, "v": 1}]}, {"k": null})
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v is 1"], {"es": [{"zz": 1}]}, {"k": 3})
	_on_tree("every es whose zz is m named by $params.k as e", ["e.v is 2"], {"es": [{"zz": 2, "m": {"a": 2}, "v": 1}]}, {"k": "a"})
}

test_a_for_row_on_the_tree_leaves_its_message_to_the_tree if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "x.v is 1"})
	subj := {"xs": [{"v": 2}]}
	row := ergo._for_row(check, subj) with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	row.message == ""
	row["ergo/for_raw"].tree == true
	not "once" in object.keys(row["ergo/for_raw"])
}

test_a_for_row_whose_line_reads_its_item_whole_keeps_its_message_off_the_tree if {
	not _on_tree(`every ws that starts with "b" as w`, ["w is not empty"], {"ws": ["b", 3]}, {})
	not _on_tree("every xs that is at least c as x", ["x.n is 1"], {"c": 0, "xs": [1, {"c": 0, "n": 1}]}, {})
	_on_tree("every xs whose n is at least c as x", ["x.n is 1"], {"c": 0, "xs": [1, {"c": 0, "n": 2}]}, {})
}

test_a_for_row_whose_named_by_key_is_its_alias_read_whole_takes_its_message_from_the_tree if {
	_on_tree("every xs as m", ["m.k named by m is 1"], {"xs": [{"k": null}, {}, {"k": 1}]}, {})
	_on_tree("every xs as m", ["m is $params.l", "m.v named by m is 1"], {"xs": [null]}, {"l": 1})
	_on_tree("every xs as m", ["m.k is 2", "m.v named by m is 1"], {"xs": [{"k": null}]}, {})
	_on_tree("every xs as m", ["m.v named by z is 1"], {"z": "a", "xs": [{"v": {"a": 2}}]}, {})
}

test_a_compiled_for_row_whose_item_leaves_whose_out_says_what_the_written_row_says_on_the_tree if {
	written := ergo._s_written_check({"for": "every xs as x", "assert": ["x.v is 1", "z is 1"]})
	compiled := object.union(written, {"items": [object.remove(written.items[0], ["whose"])]})
	subj := {"xs": [{"v": 2}, {"v": 1}], "z": 3}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	said := [ergo._for_said(row) |
		some check in [written, compiled]
		row := ergo._for_row(check, subj) with input as {"ergo/names": names}
		row["ergo/for_raw"].tree == true
	] with input as {"ergo/names": names}
	[s.message | some s in said] == ["z is 3; item 1 of xs: x.v is 2", "z is 3; item 1 of xs: x.v is 2"]
}

test_a_for_row_whose_item_walks_one_list_takes_its_message_from_the_tree if {
	_on_tree("every xs as x", ["every x.ys.n is 1", "x.v is 1"], {"xs": [{"v": 2, "ys": [{"n": 2}]}]}, {})
	_on_tree("every xs as x", ["count of x.ys is 1", "every es.n is 1"], {"xs": [{"ys": []}], "es": [{"n": 2}]}, {})
}

test_for_root_clauses_name_the_roots_the_row_names_today if {
	rows := [
		["every xs as x", ["x.v is at least $params.b", "x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}],
		["every xs whose v is at least $params.min as x", ["x.w is at least $params.a"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}],
		["every xs as x", ["x.v is at least $params.min"], {"xs": [{"v": "a; b"}]}, {"min": "s; t"}],
		["every xs as x", ["x.v is in $params.l", "count of x.ys whose n is at least $params.m is 0"], {"xs": [{"v": 1, "ys": [{"n": 1}]}]}, {"l": 3}],
		["every xs as x, every x.ys as y", ["y.n is at least $params.m", "x.v is $params.a"], {"xs": [{"v": 1, "ys": [{"n": 1}]}]}, {"a": null}],
		["every xs whose v is at least $params.min as x", ["every x.ys whose n is at least $params.k exists", "x.w is at least $params.min"], {"xs": [{"v": 1, "w": 1, "ys": [{"n": 1, "m": 1}]}]}, {"min": [1]}],
		["every xs whose v is at least $params.min as x", ["x.w is at least $params.a", "$params.b is 1", "$params.min is at least 1"], {"xs": [{"v": 1, "w": 1}]}, {"a": "s"}],
	]
	every row in rows {
		texts := {c.text | some c in _root_clauses_of(row[0], row[1], row[2], row[3])}
		count(texts) > 0
		texts == _roots_said_today(row[0], row[1], row[2], row[3])
	}
}

test_for_root_clauses_say_a_root_two_sentences_read_once_in_the_first_of_their_groups if {
	_root_clauses_of("every xs as x", ["x.v is at least $params.b", "x.w is at least $params.a", "x.u is at least $params.b"], {"xs": [{"v": 1, "w": 1, "u": 1}]}, {"a": null}) == [
		ergo._m_root_in("$params.b", "absent", "$params.b is missing", 4),
		ergo._m_root_in("$params.a", "null", "$params.a is null", 5),
	]
}

test_an_empty_list_read_through_an_earlier_alias_fails_the_second_line_when_the_walked_roots_are_read_again if {
	subj := {"rows": [], "vs": [{"v": 1}], "ms": [{"v": 1, "ys": [], "ws": []}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	lines := [
		["every ms as m, every rows, if any, as r", "r.v is in m.ys.name"],
		["some ms as m, every rows, if any, as r", "r.v is in m.ys.name"],
		["every ms as m, every m.ws, if any, as w", "w.v is in m.ys.name"],
		["every ms as m, every vs whose v is 9, if any, as r", "r.v is in m.ys.name"],
		["every ms as m, every rows, if any, as r", "r.tags contains all of m.ys.name"],
	]
	every l in lines {
		check := ergo._s_written_check({"for": l[0], "assert": l[1]})
		ergo._for_row(check, subj).cause == "satisfied" with input as {"ergo/names": names}
		ergo._for_row(check, subj).cause == "value" with input as {"ergo/names": names} with ergo._walk_roots_on as true
	}
}

test_a_list_the_whose_leaves_nothing_of_is_said_after_a_sentence_that_reads_no_alias_beside_two_that_walk_the_item if {
	check := ergo._s_written_check({"for": "every xs whose v is 1 as x", "assert": ["every x.ys.n is 1", "every x.zs.ok is true", "z is 1"]})
	subj := {"xs": [{"v": 2}], "z": 2}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_freed(check, subj, ergo._for_row_raw(check, subj)) with input as {"ergo/names": names}
	"unfreed" in object.keys(r)
	ergo._for_item_parts(check, subj, r, ["z is 2"]) == [`xs is [{"v": 2}]`] with input as {"ergo/names": names}
	ergo._for_row(check, subj).message == `z is 2; xs is [{"v": 2}]` with input as {"ergo/names": names}
}

test_a_named_by_key_that_is_the_first_alias_in_the_second_lines_whose_is_read_for_each_first_item_even_when_the_second_is_empty if {
	check := ergo._s_written_check({"for": "every xs as x, every es whose zz is m named by x, if any, as e", "assert": "e.v is 1"})
	every c in [
		[["q", 3], [["unusable", ["item 2 of xs: x is 3, which isn't text"]]]],
		[[{"k": 3}], [["unusable", [`item 1 of xs: x is {"k": 3}, which isn't text`]]]],
		[[null], [["null", ["item 1 of xs: x is null"]]]],
		[["q"], []],
	] {
		subj := {"xs": c[0], "es": []}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names}
	}
}

test_a_first_alias_key_is_said_under_the_second_lines_item_when_its_whose_filters_it_out_but_cant_decide_on_the_key if {
	check := ergo._s_written_check({"for": "every xs as x, every es whose zz is 2 and whose zz is m named by x, if any, as e", "assert": "e.v is 1"})
	subj := {"xs": [3], "es": [{"zz": 1}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_second_roots(check, subj) == [] with input as {"ergo/names": names}
	ergo._for_said(ergo._for_row(check, subj)).message == "item 1 of xs: item 1 of es: x is 3, which isn't text" with input as {"ergo/names": names}
}

test_a_tally_root_a_key_names_in_the_lines_own_whose_is_said_once_and_under_no_item if {
	check := ergo._s_written_check({"for": "every xs whose n is at least count of member of $params.m named by $params.k, if any, as x", "assert": "x.n exists"})
	every xs in [[], [{"n": 5}, {"n": 1}]] {
		subj := {"xs": xs}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_said(ergo._for_row(check, subj)).message == `$params.m named by $params.k is "s", which isn't an object` with input as {"ergo/names": names} with data.ergo_params as {"m": {"a": "s"}, "k": "a"}
	}
}

test_a_tally_of_the_first_alias_in_the_second_lines_whose_is_said_once_for_the_item_of_the_first_list if {
	check := ergo._s_written_check({"for": "every ws as w, every w.ys whose n is at least count of w.v, if any, as y", "assert": "y.n exists"})
	subj := {"ws": [{"v": "s", "ys": [{"n": 5}, {"n": 1}]}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_said(ergo._for_row(check, subj)).message == `item 1 of ws: w.v is "s", which isn't a list or an object` with input as {"ergo/names": names}
}

test_a_count_under_a_second_for_line_says_the_items_it_cant_decide_after_the_roots_of_its_sentence if {
	check := ergo._s_written_check({"for": "every xs as x, every x.ys as y", "assert": "count of zw whose k is at least $params.v is at most y.n"})
	subj := {"xs": [{"n": 5, "ys": [{"n": 5}]}], "zw": [{"k": "y"}, {"k": 2}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	zw := `item 1 of zw: k is "y", which isn't a number`
	ergo._for_row(check, subj).message == concat("; ", ["$params.v is missing", zw]) with input as {"ergo/names": names} with data.ergo_params as {}
	ergo._for_row(check, subj).message == concat("; ", ["$params.v is null", zw]) with input as {"ergo/names": names} with data.ergo_params as {"v": null}
}

test_a_tally_of_the_first_alias_in_the_second_lines_whose_is_read_for_each_first_item_even_when_the_second_is_empty if {
	every c in [
		["count of", "s", [["unusable", [`item 1 of ws: w.z is "s", which isn't a list or an object`]]]],
		["count of", {"a": 1}, [["unusable", [`item 1 of ws: w.z is {"a": 1}, which isn't a list`]]]],
		["count of member of", [1], [["unusable", ["item 1 of ws: w.z is [1], which isn't an object"]]]],
		["sum of", [1, "x"], [["unusable", [`item 1 of ws: item 2 of w.z is "x", which isn't a number`]]]],
		["sum of member of", {"a": 1}, []],
		["count of", [1], []],
	] {
		check := ergo._s_written_check({"for": concat("", ["every ws as w, every w.ys whose n is at least ", c[0], " w.z, if any, as y"]), "assert": "y.n exists"})
		subj := {"ws": [{"z": c[1], "ys": []}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[2] with input as {"ergo/names": names}
	}
}

test_an_item_a_count_whose_cant_decide_over_the_first_alias_is_said_for_each_first_item_even_when_the_second_is_empty if {
	check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": "count of y.zw whose k is 1 is at most x.n"})
	every c in [
		[{"k": "z"}, [["unusable", [`item 1 of ys: item 2 of y.zw: k is "z", which isn't a number`]]]],
		[{"k": null}, [["null", ["item 1 of ys: item 2 of y.zw: k is null"]]]],
		[{}, [["absent", ["item 1 of ys: item 2 of y.zw: k is missing"]]]],
		[3, [["not_an_object", ["item 1 of ys: item 2 of y.zw is 3, which isn't an object"]]]],
		[{"k": 2}, []],
	] {
		subj := {"ys": [{"zw": [{"k": 1}, c[0]]}], "xs": []}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names}
	}
}

test_the_first_alias_of_the_wrong_type_on_the_right_of_a_count_whose_is_said_for_each_first_item_even_when_the_second_is_empty if {
	every c in [
		["count of zw whose k is at most y.rv is at most x.n", {"o": 1}, [["unusable", [`item 1 of ys: y.rv is {"o": 1}, which isn't a number`]]]],
		["count of zw whose k is at most y.rv is at most x.n", "s", [["unusable", [`item 1 of ys: y.rv is "s", which isn't a number`]]]],
		["sum of zw.k that is at most y.rv is at most x.n", {"o": 1}, [["unusable", [`item 1 of ys: y.rv is {"o": 1}, which isn't a number`]]]],
		["count of zw whose k starts with y.rv is at most x.n", {"o": 1}, [["unusable", [`item 1 of ys: y.rv is {"o": 1}, which isn't text`]]]],
		["count of zw whose k is in y.rv is at most x.n", "s", [["unusable", [`item 1 of ys: y.rv is "s", which isn't a list`]]]],
		["count of zw whose k is at most y.rv is at most x.n", null, [["null", ["item 1 of ys: y.rv is null"]]]],
		["count of zw whose k is at most y.rv is at most x.n", 1, []],
	] {
		check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": c[0]})
		subj := {"ys": [{"rv": c[1]}], "xs": [], "zw": [{"k": 1}, {"k": 2}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[2] with input as {"ergo/names": names}
	}
	check := ergo._s_written_check({"for": "every ys as y, every xs, if any, as x", "assert": "count of zw whose k is at most y.rv is at most x.n"})
	subj := {"ys": [{}], "xs": [], "zw": [{"k": 1}, {"k": 2}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == [["absent", ["item 1 of ys: y.rv is missing"]]] with input as {"ergo/names": names}
}

test_the_first_alias_read_with_the_items_own_key_in_a_whose_is_read_for_each_first_item_even_when_the_second_is_empty if {
	every a in ["count of x.tests whose v equals y.m named by key is 0", "every x.tests whose v equals y.m named by key, if any, exists"] {
		check := ergo._s_written_check({"for": "every ys as y, every y.xs, if any, as x", "assert": a})
		every c in [
			[{"xs": []}, [["absent", ["item 1 of ys: y.m is missing"]]]],
			[{"xs": [], "m": null}, [["null", ["item 1 of ys: y.m is null"]]]],
			[{"xs": [], "m": "s"}, [["unusable", [`item 1 of ys: y.m is "s", which isn't an object`]]]],
			[{"xs": [], "m": {"a": 1}}, []],
		] {
			subj := {"ys": [c[0]]}
			names := {"ergo/subject": subj, "$at": {"names": {}}}
			[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names}
		}
	}
}

test_the_first_alias_read_with_a_key_read_through_it_is_not_read_for_a_first_item_that_isnt_an_object_when_the_second_is_empty if {
	every line in ["every ys as y, every xs, if any, as x", "every ys as y, every xs whose v equals y.m named by key, if any, as x"] {
		check := ergo._s_written_check({"for": line, "assert": "count of x.tests whose v equals y.m named by y.k is 0"})
		every y in [5, null, "s", [1]] {
			subj := {"ys": [y], "xs": []}
			names := {"ergo/subject": subj, "$at": {"names": {}}}
			ergo._for_second_roots(check, subj) == [] with input as {"ergo/names": names}
		}
	}
}

test_a_key_read_through_the_first_alias_is_read_for_a_first_item_that_is_an_object_when_the_second_is_empty if {
	line := "every ys as y, every xs, if any, as x"
	every c in [
		["count of x.tests whose v equals m named by y.k is 0", {"m": {"a": 1}}, [["absent", ["item 1 of ys: y.k is missing"]]]],
		["count of x.tests whose v equals m named by y.k.j is 0", {"m": {"a": 1}}, [["absent", ["item 1 of ys: y.k.j is missing"]]]],
		["every x.tests whose v equals m named by y.k, if any, exists", {"m": {"a": 1}}, [["absent", ["item 1 of ys: y.k is missing"]]]],
		["count of x.tests whose v equals m named by y.k is 0", {"k": 5}, [["unusable", ["item 1 of ys: y.k is 5, which isn't text"]]]],
		["count of x.tests whose v equals m named by y.k is 0", {"k": null}, [["null", ["item 1 of ys: y.k is null"]]]],
		["count of x.tests whose v equals m named by y.k is 0", {"k": "a"}, []],
		["count of x.tests whose v equals m named by y.k.j is 0", {"k": 5}, [["unusable", ["item 1 of ys: y.k is 5, which isn't an object"]]]],
		["count of x.tests whose v equals m named by y.k.j is 0", {"k": "zz"}, [["unusable", [`item 1 of ys: y.k is "zz", which isn't an object`]]]],
		["count of x.tests whose v equals m named by y.k.j is 0", {"k": {}}, [["absent", ["item 1 of ys: y.k.j is missing"]]]],
		["count of x.tests whose v equals m named by y.k.j is 0", {"k": null}, [["null", ["item 1 of ys: y.k is null"]]]],
		["count of x.tests whose v equals m named by y.k[0].j is 0", {"k": 5}, [["unusable", ["item 1 of ys: y.k is 5, which isn't a list"]]]],
		["count of x.tests whose v equals m named by y.k[0].j is 0", {"k": {"j": "a"}}, [["unusable", [`item 1 of ys: y.k is {"j": "a"}, which isn't a list`]]]],
	] {
		check := ergo._s_written_check({"for": line, "assert": c[0]})
		subj := {"m": {"a": 1}, "xs": [], "ys": [c[1]]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[2] with input as {"ergo/names": names}
	}
}

test_a_key_read_through_the_first_alias_in_a_path_that_starts_at_that_alias_is_said_once_with_the_path if {
	line := "every ys as y, every xs, if any, as x"
	every c in [
		["count of x.tests whose v equals y.m named by y.k.j is 0", {"k": "a", "m": null}, [["unusable", [`item 1 of ys: y.k is "a", which isn't an object; y.m is null`]]]],
		["count of x.tests whose v equals y.m named by y.k.j is 0", {"k": 5, "m": {"a": 1}}, [["unusable", ["item 1 of ys: y.k is 5, which isn't an object"]]]],
		["count of x.tests whose v equals y.m named by y.k is 0", {"k": 5, "m": {"a": 1}}, [["unusable", ["item 1 of ys: y.k is 5, which isn't text"]]]],
	] {
		check := ergo._s_written_check({"for": line, "assert": c[0]})
		subj := {"m": {"a": 1}, "xs": [], "ys": [c[1]]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[2] with input as {"ergo/names": names}
	}
}

test_a_key_read_through_the_first_alias_in_a_path_that_starts_at_that_alias_in_the_whose_of_the_second_line_is_said_once_with_the_path if {
	line := "every ys as y, every xs whose v equals y.m named by y.k, if any, as x"
	every c in [
		[{"k": {"j": "a"}, "m": null}, [["unusable", [`item 1 of ys: y.k is {"j": "a"}, which isn't text; y.m is null`]]]],
		[{"k": 5}, [["unusable", ["item 1 of ys: y.k is 5, which isn't text"]]]],
		[{}, [["absent", ["item 1 of ys: y.k is missing"]]]],
	] {
		check := ergo._s_written_check({"for": line, "assert": "x.v exists"})
		subj := {"xs": [], "ys": [object.union({"m": {"a": 1}}, c[0])]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == c[1] with input as {"ergo/names": names}
	}
}

test_a_key_of_the_wrong_type_read_through_the_first_alias_in_a_path_that_starts_at_that_alias_fails_an_every_or_a_some if {
	every c in [
		["every ys as y, every xs, if any, as x", "every x.tests whose v equals y.m named by y.k, if any, exists", {"k": 5}, "y.k is 5, which isn't text"],
		["every ys as y, every xs, if any, as x", "some x.tests whose v equals y.m named by y.k exists", {"k": ["a"]}, `y.k is ["a"], which isn't text`],
		["some ys as y, every xs, if any, as x", "every x.tests whose v equals y.m named by y.k.j, if any, exists", {"k": "zz"}, `y.k is "zz", which isn't an object`],
		["every ys as y, every xs, if any, as x", "every x.tests whose v equals y.m named by y.k.j, if any, exists", {"k": 5}, "y.k is 5, which isn't an object"],
		["every ys as y, every xs, if any, as x", "every x.tests whose v equals y.m named by y.k[0].j, if any, exists", {"k": 5}, "y.k is 5, which isn't a list"],
		["every ys as y, every xs, if any, as x", "every x.tests whose v equals y.m named by y.k[0].j, if any, exists", {"k": {"j": "a"}}, `y.k is {"j": "a"}, which isn't a list`],
		["every ys as y, every xs, if any, as x", "every x.tests whose v equals y.m named by y.k[0].j, if any, exists", {"k": ["a"]}, `item 1 of y.k is "a", which isn't an object`],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": c[1]})
		subj := {"xs": [], "ys": [object.union({"m": {"a": 1}}, c[2])]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == [["unusable", [concat("", ["item 1 of ys: ", c[3]])]]] with input as {"ergo/names": names}
	}
}

test_a_key_read_through_the_first_alias_is_not_one_of_its_keys_and_the_alias_read_whole_is if {
	c := {"op": "compare", "cmp": "eq", "left": ["v"], "right": ["m", {"named_by": "y", "steps": ["k"]}, {"named_by": "y"}]}
	every x in [[5, [["unusable", "y is 5, which isn't text"]]], [null, [["null", "y is null"]]]] {
		names := {"y": x[0], "$at": {"names": {"y": "/ys/0"}}}
		ergo._alias_keys_said({}, [c], 0, "y") == x[1] with input as {"ergo/names": names}
	}
}

test_the_second_alias_read_with_the_items_own_key_in_a_whose_is_not_read_for_a_first_item_whose_second_list_is_empty if {
	check := ergo._s_written_check({"for": "every ys as y, every y.xs, if any, as x", "assert": "count of x.tests whose v equals x.m named by key is 0"})
	subj := {"ys": [{"xs": [], "m": {"a": 1}}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_second_roots(check, subj) == [] with input as {"ergo/names": names}
}

test_a_sentence_that_reads_the_first_alias_still_says_the_missing_second_list_for_each_item_beside_the_key_of_the_second_lines_whose if {
	line := "every xs as x, every es whose zz is m named by x as e"
	every c in [
		["every es whose zz is m named by x, if any, exists", {"xs": [3, "s"]}, "es is missing; item 1 of xs: x is 3, which isn't text; item 1 of xs: es is missing; item 2 of xs: es is missing"],
		["every es whose zz is m named by x, if any, exists", {"xs": [3, "s"], "es": null}, "es is null; item 1 of xs: x is 3, which isn't text; item 1 of xs: es is null; item 2 of xs: es is null"],
		["every es, if any, exists", {"xs": [3, "s"]}, "es is missing; item 1 of xs: x is 3, which isn't text"],
	] {
		check := ergo._s_written_check({"for": line, "assert": c[0]})
		names := {"ergo/subject": c[1], "$at": {"names": {}}}
		ergo._for_row(check, c[1]).message == c[2] with input as {"ergo/names": names}
	}
}

test_a_count_that_reads_the_first_alias_says_the_missing_list_once_beside_a_root_of_the_second_line if {
	every c in [
		["every xs as x, every es as e", {"xs": [3, "q"], "es": null}, "es is null; item 1 of xs: x is 3, which isn't text"],
		["some xs as x, every es whose zz is m named by x, if any, as e", {"xs": ["q"], "es": null}, "es is null"],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": "count of es whose zz is m named by x is 0"})
		names := {"ergo/subject": c[1], "$at": {"names": {}}}
		ergo._for_row(check, c[1]).message == c[2] with input as {"ergo/names": names}
	}
}

test_a_named_by_key_that_is_the_first_alias_in_the_second_lines_whose_is_left_to_the_items_of_the_second_list_when_it_has_some if {
	every c in [
		["every xs as x, every es whose zz is m named by x as e", {"xs": ["q", 3], "es": [{"zz": 1, "v": 1, "m": {"q": 1}}]}],
		["every xs as x, some es whose zz is m named by x as e", {"xs": ["q", 3], "es": [{"zz": 1, "v": 1, "m": {"q": 1}}]}],
		["every xs, if any, as x, first of es whose zz is m named by x sorted by v as e", {"xs": [3], "es": [3]}],
		["every xs as x, every es whose zz is m named by x, if any, as e", {"xs": [null], "es": [{"zz": 1, "v": 1}]}],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": "e.v is 1"})
		names := {"ergo/subject": c[1], "$at": {"names": {}}}
		ergo._for_second_roots(check, c[1]) == [] with input as {"ergo/names": names}
	}
}

test_a_sort_key_on_the_second_for_line_named_by_the_first_alias_reads_the_key_that_alias_holds_for_each_first_item if {
	every c in [
		["every xs as x, first of es sorted by m named by x as e", ["q"]],
		["some xs as x, first of es sorted by m named by x as e", ["q"]],
		["some xs as x, first of es sorted by m named by x as e", [3, "q"]],
		["every xs as x, last of es sorted by m named by x as e", ["q"]],
	] {
		check := ergo._s_written_check({"for": c[0], "assert": "e.v is 1"})
		subj := {"xs": c[1], "es": [{"v": 1, "m": {"q": 1}}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_row(check, subj).cause == "satisfied" with input as {"ergo/names": names}
	}
}

test_a_sort_key_named_by_the_first_alias_is_picked_for_each_first_item_as_a_whose_that_reads_it_is if {
	every c in [
		["every xs as x", [], "value", "xs is []"],
		["some xs as x", [], "value", "xs is []"],
		["every xs as x", null, "null", "xs is null"],
		["some xs as x", null, "null", "xs is null"],
		["every xs, if any, as x", [], "satisfied", null],
	] {
		every pick in ["first of", "last of"] {
			check := ergo._s_written_check({"for": concat("", [c[0], ", ", pick, " es sorted by m named by x as e"]), "assert": "e.v is 1"})
			subj := {"xs": c[1], "es": [{"v": 1, "m": {"q": 1}}]}
			names := {"ergo/subject": subj, "$at": {"names": {}}}
			r := ergo._for_row(check, subj) with input as {"ergo/names": names}
			[r.cause, object.get(r, "message", null)] == [c[2], c[3]]
		}
	}
}

test_a_sort_key_named_by_the_first_alias_that_cannot_be_read_is_said_under_its_item_of_the_first_list if {
	every c in [
		[[3], "unusable", "item 1 of xs: item 1 of es: x is 3, which isn't text"],
		[[null], "null", "item 1 of xs: item 1 of es: x is null"],
	] {
		check := ergo._s_written_check({"for": "every xs as x, first of es sorted by m named by x as e", "assert": "e.v is 1"})
		subj := {"xs": c[0], "es": [{"v": 1, "m": {"q": 1}}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		r := ergo._for_row(check, subj) with input as {"ergo/names": names}
		[r.cause, r.message] == [c[1], c[2]]
	}
}

test_a_tie_on_a_sort_key_named_by_the_first_alias_is_said_under_its_item_of_the_first_list if {
	check := ergo._s_written_check({"for": "every xs as x, first of es sorted by m named by x as e", "assert": "e.v is 1"})
	subj := {"xs": ["q", "r"], "es": [{"v": 1, "m": {"q": 1, "r": 1}}, {"v": 2, "m": {"q": 1, "r": 2}}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	r := ergo._for_row(check, subj) with input as {"ergo/names": names}
	[r.cause, r.message] == ["ambiguous", "item 1 of xs: item 1 and item 2 of es tie on m named by x"]
}

test_an_exists_condition_on_a_for_line_that_finds_its_field_missing_leaves_the_item_out_whatever_the_other_conditions_give if {
	every line in ["every xs whose v exists and whose v is 1 as x", "every xs whose v is 1 and whose v exists as x"] {
		check := ergo._s_written_check({"for": line, "assert": "x.v is 1"})
		subj := {"xs": [{"v": 1}, {"v": null}, {"w": 2}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		w := ergo._for_walk(check.items[0], subj, names) with input as {"ergo/names": names}
		[ergo._for_whose(check.items[0], e, names) | some e in w.items] == [{"undecided": [], "kept": true}, {"undecided": [], "kept": false}, {"undecided": [], "kept": false}]
	}
}

test_a_path_a_plus_adds_is_a_path_a_for_line_sentence_reads if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": "x.n is at least zs plus 1"})
	["zs"] in ergo._for_read_paths(check.checks[0])
}

test_a_path_a_plus_adds_is_left_to_the_params_when_they_arent_an_object if {
	check := ergo._s_written_check({"for": "every rs as r", "assert": "count of xs is r.n plus $params.q"})
	not ["$$params", "q"] in ergo._for_read_paths(check.checks[0]) with data.ergo_unreadable as [{"name": "$params", "value": ["not an object"]}]
	ergo._for_tally_texts(check.checks[0]) == [] with data.ergo_unreadable as [{"name": "$params", "value": ["not an object"]}]
}

test_a_sentence_key_from_the_first_alias_is_said_on_the_row_and_not_under_an_item_when_the_second_list_is_empty if {
	check := ergo._s_written_check({"for": "every ks as k, every xs, if any, as m", "assert": "m.t named by k is 1"})
	subj := {"ks": [3], "xs": []}
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "k", 3, "/ks/0")
	ergo._for_inner_result(check, ergo._for_first_known(check, subj, names, {"free": {}}), [], [], "satisfied").passed
	[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == [["unusable", ["item 1 of ks: k is 3, which isn't text"]]] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
}

test_a_tally_of_a_field_named_like_a_for_alias_shows_no_number_or_list_of_its_own_on_the_for_row if {
	check := ergo._s_written_check({"for": "every envs as d", "assert": `count of d of tests whose kind is "unit" is 2`})
	side := check.checks[0].left
	subj := {"envs": ["passed"], "tests": [{"kind": "unit"}, {"kind": "unit"}]}
	ergo._tally_named(check, side)
	[i.name | some i in ergo._tally_kept_inputs(check, subj, side)] == ["tests[]"] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
}

test_a_for_row_leaves_out_the_kept_fields_of_a_walk_whose_whose_reads_the_alias_as_they_change_with_each_item if {
	check := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of runs whose name is suite is "success"`})
	subj := {"runs": [{"name": "unit", "conclusion": "success"}, {"name": "e2e", "conclusion": "failure"}]}
	names := {i.name | some i in ergo._for_inputs(check, subj, {}, check.items[0], ergo._for_walk(check.items[0], subj, {}))} with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}} with data.ergo_params as {"suites": ["unit", "e2e"]}
	"runs[]" in names
	every n in names {
		not startswith(n, "conclusion of")
	}
}

test_a_for_row_keeps_the_kept_fields_of_a_walk_whose_whose_reads_no_alias if {
	check := ergo._s_written_check({"for": "every $params.suites as suite", "assert": `every conclusion of runs whose name is "e2e" is suite`})
	subj := {"runs": [{"name": "unit", "conclusion": "success"}, {"name": "e2e", "conclusion": "failure"}]}
	names := {i.name | some i in ergo._for_inputs(check, subj, {}, check.items[0], ergo._for_walk(check.items[0], subj, {}))} with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}} with data.ergo_params as {"suites": ["unit", "e2e"]}
	`conclusion of runs whose name is "e2e"` in names
}

test_a_sum_of_a_field_named_like_a_for_alias_shows_no_number_or_list_of_its_own_on_the_for_row if {
	check := ergo._s_written_check({"for": "every envs as d", "assert": `sum of d of tests whose kind is "unit" is 2`})
	side := check.checks[0].left
	subj := {"envs": [5], "tests": [{"kind": "unit", "d": 1}, {"kind": "unit", "d": 1}]}
	ergo._tally_named(check, side)
	[i.name | some i in ergo._tally_kept_inputs(check, subj, side)] == ["tests[]"] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
}

test_a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_shows_only_the_whole_list_on_the_for_row if {
	tests := [{"kind": "unit", "n": 1}, {"kind": "e2e", "n": 3}]
	subj := {"envs": [{"k": "unit"}], "tests": tests}
	every sentence in [
		"count of n of tests whose kind is d.k is 1",
		"count of distinct n of tests whose kind is d.k is 1",
		"sum of n of tests whose kind is d.k is 1",
		"sum of distinct n of tests whose kind is d.k is 1",
	] {
		check := ergo._s_written_check({"for": "every envs as d", "assert": sentence})
		side := check.checks[0].left
		ergo._tally_named(check, side)
		[[i.name, i.value] | some i in ergo._tally_kept_inputs(check, subj, side)] == [["tests[]", tests]] with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	}
}

test_a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_shows_the_input_its_whose_reads_too if {
	subj := {"envs": [{"k": "unit"}], "tests": [{"kind": "unit", "n": 1, "v": 3}]}
	every sentence in [
		"count of n of tests whose kind is d.k and whose v is at least $input.min is 1",
		"sum of n of tests whose kind is d.k and whose v is at least $input.min is 1",
	] {
		check := ergo._s_written_check({"for": "every envs as d", "assert": sentence})
		side := check.checks[0].left
		{i.name | some i in ergo._tally_kept_inputs(check, subj, side)} == {"$input.min", "tests[]"} with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}, "min": 2}
	}
}

test_an_alias_root_a_count_whose_cant_use_is_unusable_on_the_item_and_one_it_can_use_is_usable if {
	every row in [
		["count of tests whose n is at least d.min is 1", {"min": "s"}, "unusable"],
		["count of tests whose n is at least d.min is 1", {"min": 0}, "usable"],
	] {
		subj := {"envs": [row[1]], "tests": [{"n": 1}]}
		check := ergo._s_written_check({"for": "every envs as d", "assert": row[0]})
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "d", row[1], "/envs/0")
		w := ergo._for_walked(check.checks[0], subj) with input as {"ergo/names": names}
		read := ergo._for_read(check.checks[0], subj, w) with input as {"ergo/names": names}
		[ergo._with_outcome(i).outcome | some i in read; endswith(i.name, "d.min")] == [row[2]]
	}
}

test_a_test_a_that_cant_decide_beside_an_earlier_alias_it_cant_use_is_said_once_in_the_row if {
	every row in [
		["every envs as d, every xs, if any, as x", [5], [], "item 1 of tests: e is missing; item 1 of envs: d is 5, which isn't text"],
		["every envs as d, every xs, if any, as x", [5], [1], "item 1 of tests: e is missing; item 1 of envs: d is 5, which isn't text"],
		["every envs as d, every xs, if any, as x", [null], [1], "item 1 of tests: e is missing; item 1 of envs: d is null"],
		["some envs as d, every xs, if any, as x", [5], [], "item 1 of tests: e is missing; item 1 of envs: d is 5, which isn't text"],
		["some envs as d, every xs, if any, as x", [null], [1], "item 1 of tests: e is missing; item 1 of envs: d is null"],
	] {
		[line, envs, xs, message] := row
		check := ergo._s_written_check({"for": line, "assert": "count of e that starts with d of tests whose kind is \"unit\" is x"})
		subj := {"envs": envs, "xs": xs, "tests": [{"kind": "unit"}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_said(ergo._for_row(check, subj)).message == message with input as {"ergo/names": names}
	}
}

test_a_test_whose_field_cant_be_read_beside_a_that_that_reads_an_earlier_alias_is_said_once_in_the_row if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e.n that is at least d of tests whose kind is \"unit\" is x"})
	tests := [{"kind": "unit", "e": "x"}, {"kind": "unit", "e": null}, {"kind": "unit", "e": 7}]
	said := "item 1 of tests: e is \"x\", which isn't an object; item 3 of tests: e is 7, which isn't an object"
	every row in [[[], said], [[1], concat("; ", [said, "item 1 of envs: item 2 of tests: e is null"])]] {
		[xs, message] := row
		subj := {"envs": [5], "xs": xs, "tests": tests}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		ergo._for_said(ergo._for_row(check, subj)).message == message with input as {"ergo/names": names}
	}
}

test_the_second_roots_of_an_item_of_the_first_list_come_worst_cause_first_and_then_by_name if {
	check := ergo._s_written_check({"for": "every envs as d, every xs, if any, as x", "assert": "count of e that is at least d of tests whose kind is \"unit\" is x"})
	d := "item 1 of envs: d is \"x\", which isn't a number"
	every row in [
		[[], null, [["unusable", [d]], ["null", ["item 1 of envs: item 1 of tests: e is null"]]]],
		[[1], null, [["unusable", [d]], ["null", ["item 1 of envs: item 1 of tests: e is null"]]]],
		[[], "x", [["unusable", [d]], ["unusable", ["item 1 of envs: item 1 of tests: e is \"x\", which isn't a number"]]]],
		[[1], "x", [["unusable", [d]], ["unusable", ["item 1 of envs: item 1 of tests: e is \"x\", which isn't a number"]]]],
	] {
		[xs, e, roots] := row
		subj := {"envs": ["x"], "xs": xs, "tests": [{"kind": "unit", "e": e}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		[[x.fl, x.ms] | some x in ergo._for_second_roots(check, subj)] == roots with input as {"ergo/names": names}
		ergo._for_said(ergo._for_row(check, subj)).message == concat("; ", [m | some r in roots; some m in r[1]]) with input as {"ergo/names": names}
	}
}

test_a_pair_takes_a_sentence_already_worked_out_instead_of_working_it_out_again if {
	check := ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["x.a equals y.a", "y.b is 1"]})
	subj := {"xs": [{"a": 1}], "ys": [{"a": 1, "b": 1}]}
	names := ergo._bound(ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", {"a": 1}, "/xs/0"), "y", {"a": 1, "b": 1}, "/ys/0")
	known := {"assertion": "y.b is 1", "cause": "value", "inputs": [], "msg": ["worked out before"]}
	ergo._for_lines_known(check, subj, names, {1: [known]}).lines == [known]
}

test_each_pair_of_a_for_line_with_two_items_takes_the_sentences_already_worked_out_for_its_items if {
	check := ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["x.a equals y.a", "y.b is 1", "z is 1"]})
	subj := {"xs": [{"a": 1}], "ys": [{"a": 1, "b": 1}, {"a": 1, "b": 1}], "z": 1}
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", {"a": 1}, "/xs/0")
	w := ergo._for_walk(check.items[1], subj, names) with input as {"ergo/names": names}
	second := {"assertion": "y.b is 1", "cause": "value", "inputs": [], "msg": ["worked out before"]}
	free := {"assertion": "z is 1", "cause": "value", "inputs": [], "msg": ["worked out before"]}
	res := ergo._for_inner(check, subj, names, w, {"free": {2: [free]}, "second": [{}, {1: [second]}]})
	[[l.assertion, [i.item | some i in object.get(l, "items", [])]] | some l in res.lines] == [["y.b is 1", ["item 2 of ys"]], ["z is 1", []]]
}

test_a_sentence_that_reads_no_alias_or_only_the_second_is_worked_out_once_for_every_item_of_the_first_list if {
	check := ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["x.a equals y.a", "y.b is 1", "x.c is 1", "z is 1"]})
	subj := {"xs": [{"a": 1, "c": 2}], "ys": [{"a": 1, "b": 2}, {"a": 1, "b": 1}], "z": 2}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	pre := ergo._for_pre(check, subj, names) with input as {"ergo/names": names}
	known := ergo._for_known(check, subj, names, pre, [{"undecided": [], "kept": true}]) with input as {"ergo/names": names}
	{k: [l.assertion | some l in ls] | some k, ls in known.free} == {3: ["z is 1"]}
	[{k: [l.assertion | some l in ls] | some k, ls in s} | some s in known.second] == [{1: ["y.b is 1"]}, {1: []}]
}

test_a_sentence_that_reads_only_the_first_alias_is_worked_out_once_for_its_item if {
	check := ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["x.a equals y.a", "y.b is 1", "x.c is 1", "z is 1"]})
	subj := {"xs": [{"a": 1, "c": 2}], "ys": [{"a": 1, "b": 1}], "z": 1}
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "x", {"a": 1, "c": 2}, "/xs/0")
	own := ergo._for_first_known(check, subj, names, {"free": {3: []}, "second": []})
	{k: [l.assertion | some l in ls] | some k, ls in own} == {2: ["x.c is 1"], 3: []}
}

test_a_sentence_that_reads_only_the_second_alias_is_worked_out_for_each_pair_when_the_second_list_reads_the_first_alias if {
	every line in ["every xs as x, every x.ys as y", "every xs as x, every ys whose k is x.k as y"] {
		check := ergo._s_written_check({"for": line, "assert": ["y.b is 1"]})
		subj := {"xs": [{"k": 1, "ys": [{"k": 1, "b": 2}]}], "ys": [{"k": 1, "b": 2}]}
		names := {"ergo/subject": subj, "$at": {"names": {}}}
		pre := ergo._for_pre(check, subj, names) with input as {"ergo/names": names}
		ergo._for_known(check, subj, names, pre, [{"undecided": [], "kept": true}]).second == [] with input as {"ergo/names": names}
	}
}

test_nothing_is_worked_out_ahead_when_no_item_of_the_first_list_is_kept if {
	check := ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["x.a equals y.a", "y.b is 1", "z is 1"]})
	subj := {"xs": [], "ys": [{"a": 1, "b": 2}, {"a": 1, "b": 2}], "z": 2}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	pre := ergo._for_pre(check, subj, names) with input as {"ergo/names": names}
	every whs in [[], [{"undecided": [], "kept": false}], [{"undecided": ["absent"], "kept": true}]] {
		ergo._for_known(check, subj, names, pre, whs) == {"free": {}, "second": []} with input as {"ergo/names": names}
	}
}

test_the_second_list_is_worked_out_ahead_only_for_a_check_with_a_sentence_that_reads_only_the_second_alias if {
	ergo._for_some_second_only(ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["x.a equals y.a", "y.b is 1"]}))
	every sentences in [["x.a equals y.a"], ["x.a equals y.a", "x.c is 1", "z is 1"]] {
		not ergo._for_some_second_only(ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": sentences}))
	}
}

test_a_sort_key_alphabetically_ignoring_the_words_is_the_prepared_text_so_names_the_same_once_prepared_tie if {
	item := {"pick": {"at": 1, "from_last": false, "by": ["name"], "alphabetically": true, "ignoring": "case and surrounding spaces"}}
	ergo._for_sort_key(item, {"i": [0], "iv": {"name": " Adam "}, "r": []}, {}) == ["text", "adam"]
	items := [{"i": [0], "iv": {"name": "bob"}, "r": []}, {"i": [1], "iv": {"name": " Adam"}, "r": []}, {"i": [2], "iv": {"name": "adam "}, "r": []}]
	ergo._for_order(item, items, {}) == [1, 2, 0]
	ergo._for_sort_key({"pick": object.remove(item.pick, ["ignoring"])}, {"i": [0], "iv": {"name": " Adam "}, "r": []}, {}) == ["text", " Adam "]
	not ergo._for_sort_key(item, {"i": [0], "iv": {"name": 3}, "r": []}, {})
}

test_a_for_sentence_takes_the_lines_worked_out_for_the_parent_instead_of_working_them_out_again_for_each_subject if {
	check := _shared_check
	names := ergo._bound({"pull request": _shared_pr, "$at": {"names": {"pull request": "/pull_requests/0"}}}, "approver", {"timestamp": 1}, "/pull_requests/0/approvers/0")
	shared := {"assertion": check.assertions[0], "cause": "value", "inputs": [], "msg": ["worked out for the parent"]}
	key := [false, [["approver", {"timestamp": 1}, "/pull_requests/0/approvers/0"]]]
	ergo._for_check_lines(check, {"author": "dev0"}, names, {}, 0, check.checks[0]) == [shared] with data.ergo_for_parent as {check: {"lines": {0: {key: [shared]}}, "inputs": {}}}
}

test_the_parent_works_out_once_for_each_item_of_its_alias_a_for_sentence_that_reads_no_field_of_the_subject if {
	check := _shared_check
	pr := {"commits": [{"timestamp": 2}], "approvers": [{"username": "a", "timestamp": 1}, {"username": "b", "timestamp": 3}]}
	names := {"pull request": pr, "$at": {"names": {"pull request": "/pull_requests/0"}}}
	subj := {"author": "dev0", "timestamp": 2}
	shared := ergo._for_parent_known(check, subj, names, 3) with input as {"ergo/names": names} with data.ergo_parent as {"pull request": pr}
	{[i, k[0], [b[1].username | some b in k[1]]] | some i, ks in shared.lines; some k, _ in ks} == {[0, false, ["a"]], [0, false, ["b"]]}
	{[c, k] | some c, ks in shared.inputs; some k, _ in ks} == {[check.checks[0], [false, [["approver", ergo._absent, null]]]]}
	bound := ergo._bound(names, "approver", pr.approvers[0], "/pull_requests/0/approvers/0")
	shared.lines[0][[false, [["approver", pr.approvers[0], "/pull_requests/0/approvers/0"]]]] == ergo._for_check_lines(check, subj, bound, {}, 0, check.checks[0]) with data.ergo_parent as {"pull request": pr}
	shared.lines[0][[false, [["approver", pr.approvers[0], "/pull_requests/0/approvers/0"]]]] != []
}

test_only_a_for_sentence_that_reads_the_parent_and_one_alias_of_an_item_of_the_parent_is_worked_out_for_the_parent if {
	pr := {"commits": [], "approvers": []}
	two := object.union(_shared_check, {"items": array.concat(_shared_check.items, [{"as": "c", "if_any": false, "path": ["$pull request", "commits"], "q": "every", "whose": []}])})
	ergo._for_parent_sentence(_shared_check, _shared_check.checks[0]) with data.ergo_parent as {"pull request": pr}
	ergo._for_parent_sentence(_shared_check, {"op": "compare", "cmp": "ne", "left": ["$approver", "username"], "right": ["$pull request", "author"], "$once": false}) with data.ergo_parent as {"pull request": pr}
	every c in [
		_shared_check.checks[1],
		object.union(_shared_check.checks[0], {"check": object.union(_shared_check.checks[0].check, {"right": ["deadline"]})}),
		object.union(_shared_check.checks[0], {"whose": [{"op": "compare", "cmp": "eq", "left": ["author"], "right": ["$approver", "username"]}]}),
		object.union(_shared_check.checks[0], {"path": ["$pull request", {"named_by": "approver"}, "timestamp"]}),
		{"op": "compare", "cmp": "ne", "left": ["$approver", "username"], "right": {"literal": "x"}},
	] {
		not ergo._for_parent_sentence(_shared_check, c) with data.ergo_parent as {"pull request": pr}
	}
	not ergo._for_parent_sentence(two, {"op": "compare", "cmp": "ne", "left": ["$approver", "username"], "right": ["$c", "author"]}) with data.ergo_parent as {"pull request": pr}
	every item in [
		object.union(_shared_check.items[0], {"path": ["approvers"]}),
		object.union(_shared_check.items[0], {"whose": [{"op": "present", "path": ["username"]}]}),
		object.union(_shared_check.items[0], {"distinct": true}),
	] {
		not ergo._for_parent_sentence(object.union(_shared_check, {"items": [item]}), _shared_check.checks[0]) with data.ergo_parent as {"pull request": pr}
	}
}

test_the_inputs_of_a_for_line_take_a_walk_read_for_the_parent_instead_of_walking_it_again_for_each_subject if {
	check := _shared_check
	names := {"pull request": _shared_pr, "$at": {"names": {"pull request": "/pull_requests/0"}}}
	shared := {"name": "worked out for the parent", "value": [], "locations": []}
	known := {check: {"lines": {}, "inputs": {check.checks[0]: {[false, [["approver", ergo._absent, null]]]: [shared]}}}}
	ins := ergo._for_inputs(check, {"author": "dev0"}, names, check.items[0], {"items": [], "fails": [], "walked": set()}) with input as {"ergo/names": names} with data.ergo_parent as {"pull request": _shared_pr} with data.ergo_for_parent as known
	shared in ins
}

test_a_parent_works_out_its_for_sentences_once_for_all_its_subjects_unless_a_subject_is_judged_alone if {
	pr := {"commits": [{"timestamp": 2}], "approvers": [{"username": "a", "timestamp": 1}, {"username": "b", "timestamp": 3}]}
	req := {"subject": "branch commit"}
	prepared := {"approved": _shared_check, "plain": {"op": "compare", "cmp": "ne", "left": ["author"], "right": ["$pull request", "author"]}}
	entries := [{"subject": {"author": "dev0"}}, {"subject": {"author": "dev1"}}, {"subject": {"author": "dev2"}}]
	at := {"ergo/names": {"$at": {"names": {"pull request": "/pull_requests/0"}}}}
	known := ergo._for_parent_of(req, prepared, entries, set()) with data.ergo_parent as {"pull request": pr} with input as at
	object.keys(known) == {_shared_check}
	{i: count(ks) | some i, ks in known[_shared_check].lines} == {0: 2}
	[count(ks) | some ks in known[_shared_check].inputs] == [1]
	ergo._for_parent_of(req, prepared, entries, {1}) == {} with data.ergo_parent as {"pull request": pr} with input as at
	ergo._for_parent_of(req, prepared, [], set()) == {} with data.ergo_parent as {"pull request": pr} with input as at
	ergo._for_parent_of(req, prepared, [{"subject": "dev0"}, {"subject": "dev1"}], set()) == {} with data.ergo_parent as {"pull request": pr} with input as at
	ergo._for_parent_of(req, prepared, entries, set()) == {} with input as at
}

test_a_parent_works_out_nothing_ahead_for_a_single_subject_because_the_subject_would_work_out_less if {
	pr := {"commits": [{"timestamp": 2}], "approvers": [{"username": "a", "timestamp": 1}, {"username": "b", "timestamp": 3}]}
	at := {"ergo/names": {"$at": {"names": {"pull request": "/pull_requests/0"}}}}
	ergo._for_parent_of({"subject": "branch commit"}, {"approved": _shared_check}, [{"subject": {"author": "dev0"}}], set()) == {} with data.ergo_parent as {"pull request": pr} with input as at
}

test_a_parent_reads_the_roots_again_only_for_three_subjects_or_more_when_its_check_reads_a_list_or_ignores_case if {
	held := {"commits": [{"timestamp": 2}], "approvers": [{"username": "a", "timestamp": 1}, {"username": "b", "timestamp": 3}]}
	failed := {"commits": [{"timestamp": 2}], "approvers": [{"username": "a", "timestamp": 1}, {"username": "b", "timestamp": 2}]}
	ignoring := object.union(_shared_check, {"checks": [_shared_check.checks[0], object.union(_shared_check.checks[1], {"ignoring": "case"})]})
	at := {"ergo/names": {"$at": {"names": {"pull request": "/pull_requests/0"}}}}
	every x in [[_shared_check, held, 3, {false}], [ignoring, held, 3, {false, true}], [_shared_check, held, 2, {false}], [_shared_check, failed, 3, {false}], [ignoring, failed, 3, {false, true}], [ignoring, failed, 2, {false}]] {
		entries := [{"subject": {"author": a}} | some a in array.slice(["dev0", "dev1", "dev2"], 0, x[2])]
		known := ergo._for_parent_of({"subject": "branch commit"}, {"approved": x[0]}, entries, set()) with data.ergo_parent as {"pull request": x[1]} with input as at
		{k[0] | some ls in known[x[0]].lines; some k, _ in ls} == x[3]
		{k[0] | some ks in known[x[0]].inputs; some k, _ in ks} == x[3]
	}
}

test_a_for_sentence_the_parent_left_out_is_worked_out_by_the_subject_so_the_parent_may_work_out_only_a_part if {
	check := _shared_check
	names := ergo._bound({"pull request": _shared_pr, "$at": {"names": {"pull request": "/pull_requests/0"}}}, "approver", {"timestamp": 1}, "/pull_requests/0/approvers/0")
	shared := {"assertion": check.assertions[0], "cause": "value", "inputs": [], "msg": ["worked out for the parent"]}
	known := {check: {"lines": {0: {[false, [["approver", {"timestamp": 1}, "/pull_requests/0/approvers/0"]]]: [shared]}}, "inputs": {}}}
	alone := ergo._for_check_lines(check, {"author": "dev0"}, names, {}, 0, check.checks[0]) with ergo._walk_roots_on as true with data.ergo_parent as {"pull request": _shared_pr}
	alone != [shared]
	ergo._for_check_lines(check, {"author": "dev0"}, names, {}, 0, check.checks[0]) == alone with ergo._walk_roots_on as true with data.ergo_parent as {"pull request": _shared_pr} with data.ergo_for_parent as known
}

test_the_parent_works_out_once_a_for_sentence_that_reads_neither_the_subject_nor_an_alias if {
	plain := {"op": "compare", "cmp": "lt", "left": ["$pull request", "opened"], "right": ["$pull request", "merged"]}
	check := object.union(_shared_check, {"checks": [_shared_check.checks[1], plain], "assertions": [_shared_check.assertions[1], "\"pull request\".opened is less than \"pull request\".merged"]})
	pr := {"opened": 2, "merged": 1, "approvers": [{"username": "a", "timestamp": 1}, {"username": "b", "timestamp": 3}]}
	names := {"pull request": pr, "$at": {"names": {"pull request": "/pull_requests/0"}}}
	subj := {"author": "dev0"}
	shared := ergo._for_parent_known(check, subj, names, 3) with input as {"ergo/names": names} with data.ergo_parent as {"pull request": pr}
	object.keys(shared.lines) == {1}
	object.keys(shared.lines[1]) == {[false, []]}
	shared.lines[1][[false, []]] == ergo._for_check_lines(check, subj, names, {}, 1, plain) with input as {"ergo/names": names} with data.ergo_parent as {"pull request": pr}
	shared.lines[1][[false, []]] != []
}

test_a_for_sentence_that_walks_takes_its_cause_inputs_and_message_from_the_one_walk_it_is_given if {
	check := ergo._s_written_check({"for": "every ys as y", "assert": ["every xs.v is at most y.n"]})
	c := check.checks[0]
	failed := {"xs": [{"v": 1}, {"v": 5}], "ys": [{"n": 2}]}
	held := {"xs": [{"v": 1}], "ys": [{"n": 2}]}
	at_failed := ergo._bound({"ergo/subject": failed, "$at": {"names": {}}}, "y", {"n": 2}, "/ys/0")
	at_held := ergo._bound({"ergo/subject": held, "$at": {"names": {}}}, "y", {"n": 2}, "/ys/0")
	r := ergo._walk_row(c, failed) with input as {"ergo/names": at_failed}
	ergo._for_check_lines(check, held, at_held, {}, 0, c) == []
	ergo._for_cause(c, held, r) == "value" with input as {"ergo/names": at_held}
	ergo._for_read(c, held, r) == [{"locations": ["/ys/0/n"], "name": "\u0002y.n", "value": 2}, {"locations": ["~~/xs/0/v", "~~/xs/1/v"], "name": "xs[].v", "value": [1, 5]}] with input as {"ergo/names": at_held}
	said := ergo._m_line(c, held, "value", r) with input as {"ergo/names": at_held}
	said.msg == ["item 2 of xs: v is 5, and \u0002y.n is 2"]
	said["ergo/clauses"] == ergo._m_walk_clauses(c, held, "value", r) with input as {"ergo/names": at_held}
}

test_a_for_sentence_that_walks_keeps_the_clauses_of_its_one_walk_in_its_line if {
	check := ergo._s_written_check({"for": "every ys as y", "assert": ["every xs.v is at most y.n"]})
	c := check.checks[0]
	every subj in [{"xs": [{"v": 1}, {"v": 5}], "ys": [{"n": 2}]}, {"xs": [{"v": "s"}], "ys": [{"n": 2}]}, {"xs": [], "ys": [{"n": 2}]}, {"ys": [{"n": 2}]}] {
		names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "y", {"n": 2}, "/ys/0")
		r := ergo._walk_row(c, subj) with input as {"ergo/names": names}
		[line] := ergo._for_check_lines(check, subj, names, {}, 0, c)
		line.cause == r.cause
		line["ergo/clauses"] == ergo._m_walk_clauses(c, subj, r.cause, r) with input as {"ergo/names": names}
		line.msg == [ergo._m_aliased(t) | some t in ergo._m_clause_texts(line["ergo/clauses"])]
	}
	not "ergo/clauses" in object.keys(ergo._for_check_lines(_shared_check, {"author": "dev0"}, ergo._bound({"$at": {"names": {}}}, "approver", {"username": "dev0"}, "/a/0"), {}, 1, _shared_check.checks[1])[0])
}

test_a_walking_for_sentence_marked_once_still_builds_its_line_from_its_walk if {
	check := ergo._s_written_check({"for": "every ys as y", "assert": ["every xs.v is at most y.n"]})
	c := object.union(check.checks[0], {"$once": true})
	once_check := object.union(check, {"checks": [c]})
	subj := {"xs": [{"v": 1}, {"v": 5}], "ys": [{"n": 2}]}
	names := ergo._bound({"ergo/subject": subj, "$at": {"names": {}}}, "y", {"n": 2}, "/ys/0")
	r := ergo._walk_row(c, subj) with input as {"ergo/names": names}
	r.cause != "satisfied"
	got := ergo._for_check_lines(once_check, subj, names, {}, 0, c)
	got != []
	got[0].cause == r.cause
	got == ergo._for_check_lines(check, subj, names, {}, 0, check.checks[0])
}

_shared_pr := {"commits": [{"timestamp": 2}], "approvers": [{"timestamp": 1}]}

_shared_check := {
	"op": "for",
	"expression": "for some \"pull request\".approvers as approver: every \"pull request\".commits.timestamp is before approver.timestamp and approver.username does not equal author",
	"assertions": ["every \"pull request\".commits.timestamp is before approver.timestamp", "approver.username does not equal author"],
	"items": [{"as": "approver", "if_any": false, "path": ["$pull request", "approvers"], "q": "some", "whose": []}],
	"checks": [
		{"op": "every", "path": ["$pull request", "commits", "timestamp"], "if_any": false, "whose": [], "check": {"op": "compare_time", "cmp": "lt", "left": ["x"], "right": ["$approver", "timestamp"]}},
		{"op": "compare", "cmp": "ne", "left": ["$approver", "username"], "right": ["author"]},
	],
}

_positioned_cause(item, subj, document) := r.cause if {
	check := {"op": "for", "items": [item], "checks": [{"op": "present", "path": ["$n"]}], "assertions": ["n exists"]}
	r := ergo._for_row_raw(check, subj) with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
		with data.ergo_document as document
}

test_a_for_item_with_a_position_does_not_walk_an_input_or_a_part_that_holds_a_list if {
	part := "${\"alias\":\"pl\",\"n\":1,\"of\":null,\"old\":false}"
	subj := {"id": "t", "c": [{"v": 1}]}
	every pick in [{"at": 1, "from_last": true}, {"at": 1, "from_last": false}] {
		_positioned_cause({"as": "n", "if_any": false, "path": [part, "c", "v"], "pick": pick, "q": "every", "whose": []}, subj, {}) == "unusable"
		_positioned_cause({"as": "n", "if_any": false, "path": ["$$input", "xs"], "pick": pick, "q": "every", "whose": []}, {"xs": [1]}, [{"xs": [1]}]) == "not_an_object"
	}
	_positioned_cause({"as": "n", "if_any": false, "path": [part, "c", "v"], "q": "every", "whose": []}, subj, {}) == "satisfied"
	_positioned_cause({"as": "n", "if_any": false, "path": ["$$input", "xs"], "q": "every", "whose": []}, {"xs": [1]}, [{"xs": [1]}]) == "satisfied"
}

test_a_later_for_item_with_a_position_does_not_walk_an_input_that_is_a_list if {
	item := {"as": "n", "if_any": false, "path": ["$$input", "ys"], "pick": {"at": 1, "from_last": true}, "q": "every", "whose": []}
	subj := {"id": "a", "ys": [1]}
	w := ergo._for_walk(item, subj, {"ergo/subject": subj}) with input as {"ergo/names": {"ergo/subject": subj}}
		with data.ergo_document as [subj]
	w.items == []
	[[f.cause, f.msg, f.value] | some f in w.fails] == [["not_an_object", "an object", [subj]]]
}

test_a_for_line_key_of_more_than_one_name_is_one_input_read_through_each_name if {
	seg := {"named_by_field": "k", "steps": ["z"], "root": true}
	ergo._for_key_pair({"k": {"z": 3}}, seg) == ["k.z", 3, ["~~/k/z"], "unusable"]
	ergo._for_key_pair({"k": {"z": "a"}}, seg) == ["k.z", "a", ["~~/k/z"]]
	ergo._for_key_pair({"k": {}}, seg) == ["k.z", null, ["~~/k"], "absent"]
}

test_a_for_line_key_held_as_text_is_not_a_key_of_more_than_one_name_and_a_key_from_a_name_with_steps_is if {
	not ergo._long_key_field("p")
	ergo._long_key_field({"named_by": "build", "steps": ["k"]})
	ergo._long_key_field({"named_by_field": "k", "steps": ["z"], "root": true})
}

test_a_for_line_key_from_a_field_that_isnt_text_is_an_unusable_input if {
	t := ergo._for_key_pair({"p": 3}, "p")
	[t[0], t[1], t[3]] == ["p", 3, "unusable"]
	count(ergo._for_key_pair({"p": "k"}, "p")) == 3
}

test_a_for_line_lists_a_key_from_the_subject_on_the_right_of_every_in_its_sentence_as_a_key_field if {
	check := ergo._s_written_check({"for": "every ys as y", "assert": "every xs.v equals y named by k"})
	"k" in ergo._for_key_fields(check)
}

test_a_key_from_the_subject_that_isnt_text_is_an_unusable_input_of_a_for_line_sentence_that_walks if {
	check := ergo._s_written_check({"for": "every ys as y", "assert": "every xs.v equals y named by k"})
	ins := ergo._for_line_inputs(check, check.checks[0], [{"name": "k", "value": 3, "locations": ["/k"]}])
	[i["ergo/outcome"] | some i in ins] == ["unusable"]
}

_later_check := {"op": "for", "items": [{"q": "every", "as": "f", "path": ["findings"], "whose": [], "if_any": false}], "later": {"q": "lookup", "as": "r", "path": ["$f", "refs", {"named_by": "f", "steps": ["k"]}], "whose": [], "if_any": false}, "checks": [{"op": "equals", "path": ["$r", "v"], "value": 1}], "assertions": ["r.v is 1"]}

test_a_later_lookup_is_read_for_a_kept_item_with_the_first_alias_bound_and_named_as_written if {
	bound := ergo._bound({}, "f", {"k": "a", "refs": {"a": {"v": 1}}}, "/f/0")
	ergo._for_later_read(_later_check, {}, bound, {"undecided": [], "kept": true}) == {"cause": "satisfied", "value": {"v": 1}, "locations": ["/f/0/refs/a"], "name": "f.refs named by f.k"}
}

test_a_later_lookup_is_never_read_for_an_item_the_whose_drops_or_cant_decide_or_on_a_line_without_one if {
	bound := ergo._bound({}, "f", {"k": "a"}, "/f/0")
	ergo._for_later_read(_later_check, {}, bound, {"undecided": [], "kept": false}) == null
	ergo._for_later_read(_later_check, {}, bound, {"undecided": ["absent"], "kept": true}) == null
	ergo._for_later_read(object.remove(_later_check, ["later"]), {}, bound, {"undecided": [], "kept": true}) == null
}

test_the_later_alias_is_bound_to_what_the_lookup_found if {
	ergo._for_later_bound(_later_check, {}, {"value": 7, "locations": ["/x"]}) == ergo._bound({}, "r", 7, "/x")
	ergo._for_later_bound(_later_check, {"a": 1}, null) == {"a": 1}
}

test_the_row_lists_what_a_later_lookup_found_for_each_item_in_list_order if {
	raw := [{"then": {"name": "n", "cause": "satisfied", "value": 1, "locations": ["/a"]}}, {"then": null}, {"then": {"name": "n", "cause": "satisfied", "value": 2, "locations": ["/b"]}}]
	ergo._for_later_input(_later_check, raw) == [{"name": "n", "value": [1, 2], "locations": ["/a", "/b"]}]
}

test_the_row_lists_a_later_lookup_that_failed_with_no_value_the_worst_cause_and_where_each_failed if {
	raw := [{"then": {"name": "n", "cause": "satisfied", "value": 1, "locations": ["/a"]}}, {"then": {"name": "n", "cause": "null", "value": null, "locations": ["/b"]}}, {"then": {"name": "n", "cause": "absent", "value": null, "locations": ["/c"]}}]
	ergo._for_later_input(_later_check, raw) == [{"name": "n", "value": null, "locations": ["/b", "/c"], "ergo/outcome": "absent"}]
	ergo._for_later_input(_later_check, [{"then": null}]) == []
	ergo._for_later_input(object.remove(_later_check, ["later"]), raw) == []
}

test_a_later_lookup_that_fails_for_one_item_fails_a_some_line_even_when_another_item_passes if {
	judged := [{"passed": false, "kept": true, "failure": {"cause": "absent", "looked": {}}}, {"passed": true, "kept": true, "failure": null}]
	ergo._for_verdict({"q": "some", "if_any": false}, {"walked": {0}}, judged, [{"cause": "absent"}]) == "absent"
	ergo._for_verdict({"q": "some", "if_any": false}, {"walked": {0}}, [judged[1]], []) == "satisfied"
}

test_the_later_alias_is_an_alias_of_the_line if {
	ergo._for_aliases(_later_check) == {"f", "r"}
	ergo._for_alias_marks(_later_check) == {"$f", "$r"}
	ergo._for_reads_an_alias(_later_check, {"op": "equals", "path": ["$r", "v"], "value": 1})
}

test_a_later_lookup_on_a_distinct_item_is_listed_for_the_first_copy_only if {
	check := ergo._s_written_check({"for": "every distinct xs as x, $params.m named by x as v", "assert": "v is 1"})
	ins := ergo._for_outer_of(check, {"xs": ["a", "a"]}, {}).inputs with data.ergo_params as {"m": {"a": 1}}
	[[i.value, i.locations] | some i in ins; i.name == "$params.m named by x"] == [[[1], ["$params:/m/a"]]]
}

test_a_for_line_reads_a_root_key_of_more_than_one_name_through_each_name if {
	ergo._for_root_key({"named_by_field": "key", "steps": ["z"], "root": true}) == [ergo._root_marker, "key", "z"]
	ergo._for_root_key({"named_by_field": "key", "root": true}) == [ergo._root_marker, "key"]
	check := ergo._s_written_check({"for": "every ys as y", "assert": "every xs.v equals y named by k.z"})
	{"named_by_field": "k", "steps": ["z"]} in ergo._for_key_fields(check)
	ergo._subject_key_names({"path": ["m", {"named_by_field": "key", "steps": ["z"], "root": true}]}) == {"key.z"}
}

test_a_sentence_that_reads_no_alias_of_the_second_line_keeps_the_clauses_of_its_first_line if {
	check := ergo._s_written_check({"for": "every xs as x, every ys as y", "assert": ["sum of zw.k is at most 1", "y.n is 1"]})
	said := {"ergo/clauses": [ergo._m_clause("item", "item 1 of zw", "unusable", `item 1 of zw: k is "s", which isn't a number`)], "ergo/joint": "; "}
	line := {"assertion": check.assertions[0], "cause": "unusable", "inputs": [], "msg": [`item 1 of zw: k is "s", which isn't a number`], "ergo/said": said}
	merged := ergo._for_line_items(check, 0, check.assertions[0], [{"path": ["xs", 0], "lines": [line]}, {"path": ["xs", 1], "lines": [object.remove(line, ["ergo/said"])]}])
	merged["ergo/said"] == said
	merged.msg == line.msg
}

test_a_for_row_fails_on_a_named_by_key_of_an_every_or_a_some_whose_list_is_read_through_an_alias_before_any_item_of_one_for_line if {
	_alias_key_causes_hold("every xs, if any, as x")
}

test_a_for_row_fails_on_a_named_by_key_of_an_every_or_a_some_whose_list_is_read_through_an_alias_before_any_item_of_two_for_lines if {
	_alias_key_causes_hold("every ys, if any, as y, every xs, if any, as x")
}

_alias_key_causes_hold(line) if {
	full := [{"tests": [{"v": 1, "m": {"a": 1}}]}]
	every c in [
		[{}, [], "absent"],
		[{"k": null}, [], "null"],
		[{"k": 5}, [], "unusable"],
		[{"k": ["a"]}, [], "unusable"],
		[{"k": "a"}, [], "satisfied"],
		[{"k": 5}, full, "unusable"],
		[{"k": "a"}, full, "satisfied"],
	] {
		[root, xs, cause] := c
		subj := {"xs": xs, "ys": [1]}
		every sentence in ["every x.tests whose v equals m named by $params.k, if any, exists", "some x.tests whose v equals m named by $input.k exists"] {
			check := ergo._s_written_check({"for": line, "assert": sentence})
			ergo._for_row(check, subj).cause == cause with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}} with data.ergo_params as root with data.ergo_document as root
		}
	}
}

test_a_for_row_fails_on_a_named_by_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_before_any_item_of_one_for_line if {
	_alias_path_key_causes_hold("every xs, if any, as x")
}

test_a_for_row_fails_on_a_named_by_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_before_any_item_of_two_for_lines if {
	_alias_path_key_causes_hold("every ys, if any, as y, every xs, if any, as x")
}

_alias_path_key_causes_hold(line) if {
	full := [{"g": {"a": [1]}, "o": {"a": [1]}}]
	every c in [
		[{}, [], "absent"],
		[{"k": null}, [], "null"],
		[{"k": 5}, [], "unusable"],
		[{"k": ["a"]}, [], "unusable"],
		[{"k": {"a": 1}}, [], "unusable"],
		[{"k": true}, [], "unusable"],
		[{"k": "a"}, [], "satisfied"],
		[{"k": 5}, full, "unusable"],
		[{}, full, "absent"],
		[{"k": "a"}, full, "satisfied"],
	] {
		[root, xs, cause] := c
		subj := object.union({"xs": xs, "ys": [1]}, root)
		every sentence in [
			"every x.g named by $params.k, if any, exists",
			"every x.o named by $params.k is 1",
			"some x.g named by $input.k exists",
			"every x.g named by k, if any, exists",
		] {
			check := ergo._s_written_check({"for": line, "assert": sentence})
			ergo._for_row(check, subj).cause == cause with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}} with data.ergo_params as root with data.ergo_document as root
		}
	}
}

test_a_for_lines_read_through_a_parents_key_is_listed_whole_and_one_through_an_alias_stops_before_the_alias if {
	field := [ergo._root_marker, {"named_by": "pr", "steps": ["k"]}]
	twin := [ergo._root_marker, "w", {"named_by": "pr", "steps": ["k"]}]
	ergo._before_names(field) == field with data.ergo_parent as {"pr": {"k": "t"}}
	ergo._before_names(twin) == twin with data.ergo_parent as {"pr": {"k": "t"}}
	ergo._before_names([ergo._root_marker, "w", {"named_by": "x"}]) == [ergo._root_marker, "w"] with data.ergo_parent as {"pr": {"k": "t"}}
}

test_a_list_that_field_named_by_reads_on_a_for_line_of_two_items_is_named_as_written_when_it_fails if {
	first := ergo._s_written_check({"for": "every field named by cfg.which as x, every x.ys as y", "assert": "y is 1"})
	ergo._for_item_name(first, ["nope"]) == "field named by cfg.which" with input as {"ergo/names": {"ergo/subject": {"cfg": {"which": "nope"}}}}
	ergo._for_item_name(first, [""]) == "field named by cfg.which" with input as {"ergo/names": {"ergo/subject": {"cfg": {"which": ""}}}}
	second := ergo._s_written_check({"for": "every ks as k, every field named by $params.which as x", "assert": "x is 1"})
	ergo._for_item_name(second, ["nope"]) == "field named by $params.which" with input as {"ergo/names": {"ergo/subject": {}}} with data.ergo_params as {"which": "nope"}
	ergo._for_item_name(second, ["ks"]) == "ks" with input as {"ergo/names": {"ergo/subject": {}}} with data.ergo_params as {"which": "nope"}
	ergo._for_item_name(second, ["nope", 0]) == "item 1 of nope" with input as {"ergo/names": {"ergo/subject": {}}} with data.ergo_params as {"which": "nope"}
}

test_a_second_list_that_field_named_by_an_alias_key_reads_is_named_as_written_when_it_cant_be_walked if {
	check := ergo._s_written_check({"for": "every xs as x, every field named by x.which as y", "assert": "y is 1"})
	subj := {"xs": [{"which": "a"}], "a": 5}
	row := ergo._for_row(check, subj) with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
	[f] := row.failed[0].failed_items
	f.path == "field named by x.which"
	f.item == "field named by x.which"
}

_pc_key := {"named_by_field": "conf", "steps": ["k"], "root": true, "part": [ergo._p_marker("pc", 1, null, false)]}

test_a_sort_key_read_through_a_part_that_isnt_text_is_said_once_before_the_items if {
	subj := {"conf": {"k": 3}}
	item := {"pick": {"by": [_pc_key]}}
	e := {"i": ["xs", 0], "iv": {"t": 1}}
	ergo._m_sort_why(item, e, {"ergo/subject": subj}) == {"why": ["pc.k is 3, which isn't text"], "why_roots": [["unusable", "pc.k is 3, which isn't text"]]}
}

test_an_items_own_field_that_a_part_key_names_is_said_for_the_item if {
	subj := {"conf": {"k": "t"}}
	item := {"pick": {"by": [_pc_key]}}
	e := {"i": ["xs", 0], "iv": {"n": 1}}
	not "why_roots" in object.keys(ergo._m_sort_why(item, e, {"ergo/subject": subj}))
}

_alias_field_inputs(assert, subj) := inputs if {
	check := ergo._s_written_check({"for": "every xs as x", "assert": assert})
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	inputs := ergo._for_alias_field_inputs(check, subj, names) with input as {"ergo/names": names}
}

test_the_row_lists_a_field_named_by_an_alias_key_as_a_whole_with_each_items_read if {
	subj := {"xs": [{"k": "a"}, {"k": "b"}, {"k": "a"}], "a": 1, "b": 2}
	_alias_field_inputs("field named by x.k is 1", subj) == [{"name": "field named by x.k", "value": [1, 2, 1], "locations": ["~~/a", "~~/b", "~~/a"]}]
}

test_the_row_lists_a_field_named_by_an_alias_key_that_failed_with_no_value_the_worst_cause_and_where_each_failed if {
	subj := {"xs": [{"k": "a"}, {"k": "zz"}, {"k": 3}], "a": 1}
	[i | some i in _alias_field_inputs("field named by x.k is 1", subj)] == [{"name": "field named by x.k", "value": null, "locations": ["~~", "~~"], "ergo/outcome": "unusable"}]
}

test_the_row_lists_the_items_of_each_list_a_count_of_or_an_every_reads_through_field_named_by_an_alias_key if {
	subj := {"xs": [{"k": "a"}, {"k": "b"}], "a": [7], "b": [8, 9]}
	every assert in ["count of field named by x.k is 2", "every field named by x.k is 1"] {
		_alias_field_inputs(assert, subj) == [{"name": "field named by x.k[]", "value": [7, 8, 9], "locations": ["~~/a/0", "~~/b/0", "~~/b/1"]}]
	}
}

test_the_row_lists_a_field_named_by_a_later_lookups_alias_with_the_read_of_each_item_whose_lookup_is_read if {
	check := ergo._s_written_check({"for": "every xs as x, cfg named by x.k as k", "assert": "field named by k is 1"})
	subj := {"xs": [{"k": "p"}, {"k": "zz"}, {"k": "q"}], "cfg": {"p": "a", "q": "b"}, "a": 1, "b": 2}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_alias_field_inputs(check, subj, names) == [{"name": "field named by k", "value": [1, 2], "locations": ["~~/a", "~~/b"]}] with input as {"ergo/names": names}
}

test_a_sentence_of_field_named_by_an_alias_key_adds_no_entry_when_a_for_item_reads_the_same_path if {
	subj := {"xs": [{"k": "a"}, {"k": "zz"}], "a": [1]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	every line in ["every xs as x, field named by x.k as y", "every xs as x, every field named by x.k as y"] {
		check := ergo._s_written_check({"for": line, "assert": ["y is 1", "field named by x.k is 1", "count of field named by x.k is 1"]})
		ergo._for_alias_field_inputs(check, subj, names) == [] with input as {"ergo/names": names}
	}
}

test_the_row_lists_a_field_named_by_an_alias_key_that_no_item_reads_with_no_value if {
	every assert in ["field named by x.k is 1", "count of field named by x.k is 1"] {
		_alias_field_inputs(assert, {"xs": [], "a": 1}) == [{"name": "field named by x.k", "value": [], "locations": []}]
	}
	check := ergo._s_written_check({"for": "every xs as x, every x.ys as y", "assert": "field named by y.k is 1"})
	subj := {"xs": [{"ys": []}]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	ergo._for_alias_field_inputs(check, subj, names) == [{"name": "field named by y.k", "value": [], "locations": []}] with input as {"ergo/names": names}
}

test_the_row_lists_a_field_named_by_an_alias_key_on_the_right_of_an_every_or_a_some_as_a_whole_with_each_items_read if {
	subj := {"xs": [{"k": "a"}, {"k": "b"}], "a": 1, "b": 2, "zs": [1]}
	names := {"ergo/subject": subj, "$at": {"names": {}}}
	every assert in ["every zs is field named by x.k", "some zs is at most field named by x.k", "every n of zs is field named by x.k"] {
		written := ergo._s_written_check({"for": "every xs as x", "assert": assert})
		quantified := written.checks[0]
		right := array.concat([ergo._root_marker], quantified.check.right)
		check := object.union(written, {"checks": [object.union(quantified, {"check": object.union(quantified.check, {"right": right})})]})
		ergo._for_alias_field_inputs(check, subj, names) == [{"name": "field named by x.k", "value": [1, 2], "locations": ["~~/a", "~~/b"]}] with input as {"ergo/names": names}
	}
}

test_the_row_lists_a_field_named_by_an_alias_key_in_a_time_elapsed_as_a_whole_with_each_items_read if {
	subj := {"xs": [{"k": "a", "e": "2026-01-03"}, {"k": "b", "e": "2026-01-03"}], "a": "2026-01-01", "b": "2026-01-02"}
	every assert in ["days elapsed from field named by x.k to x.e is at most 2", "days elapsed from x.e to field named by x.k is at most 2"] {
		_alias_field_inputs(assert, subj) == [{"name": "field named by x.k", "value": ["2026-01-01", "2026-01-02"], "locations": ["~~/a", "~~/b"]}]
	}
}

test_the_row_lists_no_field_named_by_an_alias_key_for_a_sentence_without_one if {
	_alias_field_inputs("x.k is 1", {"xs": [{"k": "a"}], "a": 1}) == []
}

test_a_list_that_field_named_by_an_alias_key_cant_walk_adds_no_value_to_the_rows_entry if {
	subj := {"xs": [{"k": "a"}, {"k": "b"}, 7], "a": "abc", "b": null}
	every assert in ["count of field named by x.k is 2", "every field named by x.k is 1"] {
		_alias_field_inputs(assert, subj) == [{"name": "field named by x.k", "value": [], "locations": []}]
	}
}

test_the_row_lists_a_field_named_by_an_alias_key_with_no_value_when_no_item_is_picked if {
	every line in ["first of xs as x", "last of xs as x", "first of xs whose k is 1 as x"] {
		every assert in ["field named by x.which is 1", "count of field named by x.which is 1", ["field named by x.which is 1", "count of field named by x.which is 1"]] {
			check := ergo._s_written_check({"for": line, "assert": assert})
			subj := {"xs": [{"which": "a", "k": 2} | startswith(line, "first of xs whose")], "a": 1}
			row := ergo._for_row(check, subj) with input as {"ergo/names": {"ergo/subject": subj, "$at": {"names": {}}}}
			[i | some i in row.inputs; i.name == "field named by x.which"] == [{"name": "field named by x.which", "value": [], "locations": []}]
		}
	}
}
