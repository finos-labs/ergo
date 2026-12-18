package ergo

import rego.v1

_re2_pattern(p) if {
	is_string(p)
	regex.is_valid(p)
}
