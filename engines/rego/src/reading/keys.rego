package ergo

import rego.v1

_fk_state(base, seg) := "null" if {
	s := _fk_stop(base, seg)
	s.value == null
} else := "unusable" if _fk_stop(base, seg)

else := "value" if is_string(_fk_get(base, seg, null))

else := _key_state(_fk_get(base, seg, _absent))

_fk_stop(base, seg) := {"at": i, "value": v} if {
	names := _fk_names_read(seg)
	i := min({j |
		some j, k in names
		j > 0
		not _fk_takes(object.get(base, array.slice(names, 0, j), _absent), k)
	})
	v := object.get(base, array.slice(names, 0, i), _absent)
	v != _absent
}

_ns_names := object.get(input, "ergo/names", {})

_ns_value(seg) := _fk_get(_ns_names, _ns_field(seg), _absent)

_ns_state(seg) := _fk_state(_ns_names, _ns_field(seg))
