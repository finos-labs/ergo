package ergo

import rego.v1

_m_lookup_text(subj, path, read) := concat("; ", [p.text | some p in _m_worst_first(ps)]) if {
	ps := _m_lookup_pieces(subj, path)
	count(ps) > 1
} else := concat("", [_input_name(path), " is missing"]) if {
	read.cause == "absent"
	not _lookup_key_unread(subj, path)
} else := _message({"op": "present", "path": path}, subj, read.cause)

_m_lookup_pieces(subj, path) := ps if {
	ps := _m_null_key_parts(subj, {"op": "present", "path": path})
	ps != []
} else := [_m_key_piece(subj, seg), _m_isnt_piece(_input_name(before), _resolved(subj, before), "an object", "unusable")] if {
	_lookup_before_unfit(subj, path) == {"unusable"}
	before := _lookup_before_key(path)
	some seg in path
	is_string(seg.named_by_field)
}

_m_worst_first(ps) := [p | some c in _cause_precedence; some p in ps; p.cause == c]
