package ergo_test

import data.ergo
import rego.v1

test_a_ref_through_a_key_from_the_params_reads_the_field_the_key_names if {
	ref := ["$$input", {"ref": ["$$params", "kk"]}]
	doc := {"keys": ["a", "b"], "m": {"a": 1}}
	ergo._ref_read(ref) == ["a", "b"] with data.ergo_document as doc with data.ergo_params as {"kk": "keys"}
	ergo._ref_read(array.concat(ref, ["a"])) == 1 with data.ergo_document as doc with data.ergo_params as {"kk": "m"}
}

test_a_ref_through_a_key_that_cant_be_read_reads_nothing if {
	ref := ["$$input", {"ref": ["$$params", "kk"]}]
	doc := {"keys": ["a"], "3": ["b"]}
	every params in [{}, {"kk": null}, {"kk": 3}, {"kk": ["keys"]}, {"kk": "nope"}] {
		ergo._ref_read(ref) == ergo._absent with data.ergo_document as doc with data.ergo_params as params
	}
}
