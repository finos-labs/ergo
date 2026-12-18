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
