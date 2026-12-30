package ergo

import rego.v1

_keys_of(path) := ks if {
	is_array(path)
	not _named(path)
	ks := [_step_key(seg) | some seg in path]
	count(ks) == count(path)
}

_keys_of(path) := ks if {
	_named(path)
	rest := array.slice(path, 1, count(path))
	ks := [_step_key(seg) | some seg in rest]
	count(ks) == count(rest)
}

_step_key(seg) := _key(seg.literal) if _is_literal(seg)

_step_key(seg) := _key(v) if {
	_is_ref(seg)
	v := _ref_read(seg.ref)
	is_string(v)
}

_step_key(seg) := _key(seg) if {
	not _is_literal(seg)
	not _is_ref(seg)
	not _name_step(seg)
	not _field_step(seg)
	not _name_path_step(seg)
}

_step_key(seg) := v if {
	_name_step(seg)
	v := _fk_get(object.get(input, "ergo/names", {}), _ns_field(seg), null)
	is_string(v)
}

_name_step(seg) if {
	is_object(seg)
	object.keys(seg) == {"named_by"}
	is_string(seg.named_by)
}

_name_step(seg) if _name_path_step(seg)

_ns_field(seg) := {"named_by_field": seg.named_by, "steps": seg.steps, "part": seg.part} if _name_part_step(seg)

else := {"named_by_field": seg.named_by, "steps": seg.steps} if _name_path_step(seg)

else := {"named_by_field": seg.named_by}

_ns_text(seg) := _worded_name(_ns_words(seg))

_ns_words(seg) := array.concat([seg.named_by, m.alias], array.slice(seg.steps, m.n, count(seg.steps))) if {
	_name_part_step(seg)
	m := json.unmarshal(substring(seg.part[0], 1, -1))
} else := array.concat([seg.named_by], object.get(seg, "steps", []))

_name_path_step(seg) if {
	is_object(seg)
	object.keys(seg) == {"named_by", "steps"}
	is_string(seg.named_by)
	is_array(seg.steps)
}

_name_path_step(seg) if _name_part_step(seg)

_name_part_step(seg) if {
	is_object(seg)
	object.keys(seg) == {"named_by", "steps", "part"}
	is_string(seg.named_by)
	is_array(seg.steps)
	is_array(seg.part)
	count(seg.part) == 1
	is_string(seg.part[0])
}

_name_key_path(seg) := array.concat(seg.part, seg.steps) if _name_part_step(seg)

else := array.concat([concat("", ["$", seg.named_by])], seg.steps)

_field_step(seg) if {
	is_object(seg)
	object.keys(seg) in {{"named_by_field"}, {"named_by_field", "root"}}
	is_string(seg.named_by_field)
}

_field_step(seg) if {
	is_object(seg)
	object.keys(seg) in {{"named_by_field", "steps"}, {"named_by_field", "steps", "root"}}
	is_string(seg.named_by_field)
	is_array(seg.steps)
}

_field_step(seg) if {
	is_object(seg)
	object.keys(seg) == {"named_by_field", "steps", "root", "part"}
	is_string(seg.named_by_field)
	is_array(seg.steps)
	is_array(seg.part)
}

_fk_steps(seg) := object.get(seg, "steps", [])

_fk_said(seg) := _fk_text(seg) if _fk_steps(seg) != []

else := _fk(seg)

_fk_names(seg) := array.concat([_fk_base(seg), _fk(seg)], _fk_steps(seg)) if startswith(seg.named_by_field, _subject_key)

else := array.concat([_fk(seg)], _fk_steps(seg))

_has_field_step(path) if {
	is_array(path)
	some seg in path
	_field_step(seg)
}

_keys_in(_, path) := _keys_of(path) if not _has_field_step(path)

_keys_in(subj, path) := ks if {
	_has_field_step(path)
	steps := _path_steps(path)
	ks := [k | some seg in steps; k := _field_step_key(subj, seg)]
	count(ks) == count(steps)
}

_subject_key := "\u0003"

_subject_index := "\u0004"

_subject_key_written(k) := concat("", [_subject_index, format_int(k, 10)]) if is_number(k)

else := k

_subject_key_read(k) := to_number(substring(k, 1, -1)) if startswith(k, _subject_index)

else := k

_fk(seg) := seg.named_by_field if seg.root == true

else := _subject_key_read(split(seg.named_by_field, _subject_key)[2]) if startswith(seg.named_by_field, _subject_key)

else := seg.named_by_field

_fk_base(seg) := split(seg.named_by_field, _subject_key)[1]

_fk_text(seg) := _fk_part_text(seg, count(_fk_names_read(seg))) if is_array(object.get(seg, "part", null))

else := _worded_name(_fk_names(seg)) if _fk_steps(seg) != []

else := concat("", ["item ", format_int(_fk(seg) + 1, 10), " of ", _s_key_text(_fk_base(seg))]) if {
	startswith(seg.named_by_field, _subject_key)
	is_number(_fk(seg))
} else := concat(".", [_s_key_text(_fk_base(seg)), _s_key_text(_fk(seg))]) if startswith(seg.named_by_field, _subject_key)

else := _s_key_text(_fk(seg))

_fk_holds(base, seg) if {
	is_object(base)
	is_string(_fk(seg))
}

_fk_holds(base, seg) if {
	is_array(base)
	is_number(_fk(seg))
}

_fk_get(base, seg, d) := base[_fk(seg)] if {
	_fk_holds(base, seg)
	_fk_steps(seg) == []
} else := v if {
	_fk_holds(base, seg)
	v := _fk_walked(base, _fk_names_read(seg))
} else := d

_fk_names_read(seg) := array.concat([_fk(seg)], _fk_steps(seg))

_fk_walked(base, names) := _fk_at(base, names, null) if {
	every i, k in names {
		_fk_takes(_fk_at(base, array.slice(names, 0, i), null), k)
	}
	_fk_has(_fk_at(base, array.slice(names, 0, count(names) - 1), null), names[count(names) - 1])
}

_fk_at(base, names, d) := object.get({"v": base}, array.concat(["v"], names), d)

_fk_has(x, k) if {
	is_object(x)
	k in object.keys(x)
}

_fk_has(x, k) if {
	is_array(x)
	k < count(x)
}

_fk_stop_text(seg, at) := _fk_part_text(seg, at) if is_array(object.get(seg, "part", null))

else := _worded_name(array.slice(_fk_names(seg), 0, (count(_fk_names(seg)) - count(_fk_names_read(seg))) + at))

_fk_part_text(seg, at) := _worded_name(array.concat([m.alias], array.slice(_fk_names_read(seg), m.n, at))) if {
	m := json.unmarshal(substring(seg.part[0], 1, -1))
	m.of == null
} else := _worded_name(array.concat([m.of, m.alias], array.slice(_fk_names_read(seg), m.n + 1, at))) if {
	m := json.unmarshal(substring(seg.part[0], 1, -1))
	at > 1
} else := _worded_name([seg.named_by_field])

_fk_takes(x, k) if {
	is_object(x)
	is_string(k)
}

_fk_takes(x, k) if {
	is_array(x)
	is_number(k)
}

_from_root(seg) if seg.root == true

_from_root(seg) if startswith(seg.named_by_field, _subject_key)

_fb(_, seg) := input["ergo/names"]["ergo/subject"] if _from_root(seg)

_fb(subj, seg) := subj if not _from_root(seg)

_path_steps(path) := array.slice(path, 1, count(path)) if _named(path)

_path_steps(path) := path if not _named(path)

_field_step_key(subj, seg) := v if {
	_field_step(seg)
	v := _fk_get(_fb(subj, seg), seg, null)
	is_string(v)
}

_field_step_key(_, seg) := _step_key(seg) if not _field_step(seg)

_is_key(v) if is_string(v)

_is_key(v) if {
	is_number(v)
	not _out_of_range(v)
	v >= 0
	v <= 9007199254740991
	v == floor(v)
}

_key(v) := floor(v) if {
	is_number(v)
	_is_key(v)
} else := v

default _is_ref(_) := false

_is_ref(x) if {
	is_object(x)
	object.keys(x) == {"ref"}
}

default _is_literal(_) := false

_is_literal(x) if {
	is_object(x)
	object.keys(x) == {"literal"}
}

_arg(x) := v if {
	_is_ref(x)
	v := _ref_read(x.ref)
	v != _absent
	v != null
}

_arg(x) := x if {
	not _is_ref(x)
	not _is_literal(x)
}

_member_step(p) if {
	is_object(p)
	object.keys(p) == {"member"}
	is_string(p.member)
}

_item_step(p) if is_number(p)

_item_step(p) if _member_step(p)
