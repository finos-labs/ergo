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
	v := input["ergo/names"][seg.named_by]
	is_string(v)
}

_step_key(seg) := v if {
	_name_path_step(seg)
	v := object.get(input["ergo/names"], array.concat([seg.named_by], seg.steps), null)
	is_string(v)
}

_name_step(seg) if {
	is_object(seg)
	object.keys(seg) == {"named_by"}
	is_string(seg.named_by)
}

_name_path_step(seg) if {
	is_object(seg)
	object.keys(seg) == {"named_by", "steps"}
	is_string(seg.named_by)
	is_array(seg.steps)
}

_name_key_path(seg) := array.concat([concat("", ["$", seg.named_by])], seg.steps)

_name_path_text(seg) := concat("", array.concat([_s_key_text(seg.named_by)], [_name_path_step_text(k) | some k in seg.steps]))

_name_path_step_text(k) := concat("", [".", _s_key_text(k)]) if is_string(k)

_name_path_step_text(k) := concat("", ["[", format_int(k, 10), "]"]) if is_number(k)

_field_step(seg) if {
	is_object(seg)
	object.keys(seg) in {{"named_by_field"}, {"named_by_field", "root"}}
	is_string(seg.named_by_field)
}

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

_fk_text(seg) := concat("", ["item ", format_int(_fk(seg) + 1, 10), " of ", _s_key_text(_fk_base(seg))]) if {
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

_fk_get(base, seg, d) := base[_fk(seg)] if _fk_holds(base, seg)

else := d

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
