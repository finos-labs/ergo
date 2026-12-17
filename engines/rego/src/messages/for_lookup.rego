package ergo

import rego.v1

_m_lookup_text(subj, path, read) := concat("", [_input_name(path), " is missing"]) if {
	read.cause == "absent"
	read.locations != []
} else := _message({"op": "present", "path": path}, subj, read.cause)
