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

_m_later_lookup_text(looked, path) := concat("; ", [p.text | some p in _m_later_lookup_pieces(looked, path)])

_m_later_lookup_pieces(looked, path) := [object.union(p, {"name": _m_aliased(p.name), "text": _m_aliased(p.text)}) | some p in ps] if {
	ps := _m_later_pieces(object.get(looked.names, "ergo/subject", null), path, looked.read) with input as {"ergo/names": looked.names}
}

_m_later_pieces(subj, path, read) := _m_worst_first(array.concat([key], _m_before_key_pieces(subj, path))) if {
	some seg in path
	kp := _alias_key_path(seg)
	key := _m_alias_key_piece(subj, kp)
} else := [_m_isnt_piece(_input_name(before), _resolved(subj, before), "an object", "unusable")] if {
	some seg in path
	_alias_key_path(seg)
	_lookup_before_unfit(subj, path) == {"unusable"}
	before := _lookup_before_key(path)
} else := [_m_clause("root", _input_name(path), read.cause, _m_lookup_text(subj, path, read))]

_m_alias_key_piece(subj, kp) := _m_isnt_piece(_input_name(kp), _resolved(subj, kp), "text", "unusable") if {
	_read_state(subj, kp) == "value"
	not is_string(_resolved(subj, kp))
} else := _m_clause("root", _input_name(kp), st, _message({"op": "present", "path": kp}, subj, st)) if {
	st := _read_state(subj, kp)
	st != "value"
}

_m_before_key_pieces(subj, path) := [_m_clause("root", _input_name(before), st, _message({"op": "present", "path": before}, subj, st))] if {
	before := _lookup_before_key(path)
	st := _read_state(subj, before)
	st in {"absent", "null"}
} else := [_m_isnt_piece(_input_name(before), _resolved(subj, before), "an object", "unusable")] if {
	_lookup_before_unfit(subj, path) == {"unusable"}
	before := _lookup_before_key(path)
} else := []

_m_later_key_text(subj, seg) := _message({"op": "present", "path": seg.ref}, subj, "unusable") if {
	seg.ref[0] == "$$params"
	_params_not_an_object
} else := _m_key_piece(subj, seg).text
