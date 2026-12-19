package ergo_test

import data.ergo
import rego.v1

_lookup_path(line) := ergo._s_written_check({"for": line, "assert": "o.v is 1"}).items[0].path

_lookup_said(subj, line, params) := said if {
	path := _lookup_path(line)
	read := ergo._lookup_read(subj, path) with data.ergo_params as params
	said := ergo._m_lookup_text(subj, path, read) with data.ergo_params as params
}

test_a_first_lookup_whose_key_cant_be_read_says_the_worse_problem_first_and_the_key_first_on_a_tie if {
	_lookup_said({}, "obj named by $params.k as o", {"k": null}) == "obj is missing; $params.k is null"
	_lookup_said({"obj": [1]}, "obj named by $params.k as o", {}) == "obj is [1], which isn't an object; $params.k is missing"
	_lookup_said({"obj": [1]}, "obj named by $params.k as o", {"k": 3}) == "$params.k is 3, which isn't text; obj is [1], which isn't an object"
	_lookup_said({}, "obj named by $params.k as o", {}) == "$params.k is missing; obj is missing"
	_lookup_said({"obj": {"b": 1}}, "obj named by $params.k as o", {}) == "$params.k is missing"
}

test_a_first_lookup_whose_key_from_a_field_is_missing_says_the_path_before_the_key_isnt_an_object if {
	_lookup_said({"obj": [1]}, "obj named by z as o", {}) == "obj is [1], which isn't an object; z is missing"
}

test_a_first_lookup_whose_key_from_a_field_is_missing_says_the_key_and_not_the_lookup_is_missing if {
	_lookup_said({"obj": {"b": 1}}, "obj named by z as o", {}) == "z is missing"
}

_later_said(f, line) := said if {
	path := ergo._s_written_check({"for": line, "assert": "r.v is 1"}).later.path
	names := ergo._bound({}, "f", f, "/f/0")
	read := ergo._lookup_read({}, path) with input as {"ergo/names": names}
	said := ergo._m_later_lookup_text({"read": read, "names": names}, path)
}

test_a_later_lookup_whose_key_in_the_alias_cant_be_read_says_the_key_as_an_assert_line_does if {
	line := "every findings as f, f.refs named by f.k as r"
	_later_said({"refs": {"a": 1}}, line) == "f.k is missing"
	_later_said({"k": null, "refs": {"a": 1}}, line) == "f.k is null"
	_later_said({"k": 3, "refs": {"a": 1}}, line) == "f.k is 3, which isn't text"
	_later_said({"k": ["a"], "refs": {"a": 1}}, line) == `f.k is ["a"], which isn't text`
}

test_a_later_lookup_whose_key_is_a_longer_path_of_the_alias_says_where_that_path_stops if {
	line := "every findings as f, $params.l named by f.s.z as r"
	_later_said({"s": null}, line) == "f.s is null" with data.ergo_params as {"l": {"a": 1}}
	_later_said({"s": 3}, line) == "f.s is 3, which isn't an object" with data.ergo_params as {"l": {"a": 1}}
	_later_said({"s": {"z": 3}}, line) == "f.s.z is 3, which isn't text" with data.ergo_params as {"l": {"a": 1}}
}

test_a_later_lookup_whose_key_is_text_says_the_lookup_or_the_path_before_its_key if {
	line := "every findings as f, f.refs named by f.k as r"
	_later_said({"k": "a", "refs": {"b": 1}}, line) == "f.refs named by f.k is missing"
	_later_said({"k": "a"}, line) == "f.refs named by f.k is missing"
	_later_said({"k": "a", "refs": null}, line) == "f.refs is null"
	_later_said({"k": "a", "refs": "s"}, line) == `f.refs is "s", which isn't an object`
	_later_said({"k": "a", "refs": [1]}, line) == "f.refs is [1], which isn't an object"
}

test_a_later_lookup_whose_key_and_the_path_before_it_both_fail_says_both_the_worse_first_and_the_key_first_on_a_tie if {
	line := "every findings as f, f.refs named by f.k as r"
	_later_said({"refs": "s"}, line) == `f.refs is "s", which isn't an object; f.k is missing`
	_later_said({"k": 3, "refs": "s"}, line) == `f.k is 3, which isn't text; f.refs is "s", which isn't an object`
	_later_said({}, line) == "f.k is missing; f.refs is missing"
	_later_said({"k": {}, "refs": null}, line) == "f.k is {}, which isn't text; f.refs is null"
}

test_a_later_lookup_that_fails_on_two_counts_says_them_as_one_clause_under_its_item if {
	line := "every findings as f, f.refs named by f.k as r"
	check := ergo._s_written_check({"for": line, "assert": "r.v is 1"})
	names := ergo._bound({}, "f", {"k": 3}, "/f/0")
	read := ergo._lookup_read({}, check.later.path) with input as {"ergo/names": names}
	c := ergo._for_item_kept(check, {"said": "item 1 of findings", "cause": "unusable", "ergo/looked": {"read": read, "names": names}}, {})
	[x.text | some x in c.said] == ["f.k is 3, which isn't text; f.refs is missing"]
}
