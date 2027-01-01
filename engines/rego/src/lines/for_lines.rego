package ergo

import rego.v1

_for_names := object.get(input, "ergo/names", {})

_bound(names, name, v, at) := object.union(names, {name: v, "$at": object.union(object.get(names, "$at", {}), {"names": object.union(object.get(object.get(names, "$at", {}), "names", {}), {name: at})})})

_for_row(check, subj) := _for_key_cause(check, _key_listed(_for_row_of(check, subj, _for_freed(check, subj, _for_row_raw(check, subj))), subj, check.items[0].path, object.get(check.items[0], "if_any", false) == true))

_for_key_cause(check, r) := object.union(r, {"cause": _worst_of({r.cause, "unusable"})}) if {
	r.cause != "satisfied"
	_for_key_not_text(check)
} else := r

_for_key_not_text(check) if {
	some item in check.items
	some c in object.get(item, "whose", [])
	some [p, _] in _key_base_reads(c)
	some seg in p
	_ref_step_flaw(seg) == "unusable"
}

_for_freed(check, subj, r) := object.union(r, {"cause": _worst_or_value({r.cause, free.cause}), "free_lines": array.concat(object.get(r, "free_lines", []), lines), "unfreed": r}) if {
	r.cause != "satisfied"
	free := _for_lines(_for_unaliased(check), subj, _for_names)
	ran := {l.assertion | some f in r.failed; some l in object.get(f, "failed_assertions", [])} | {l.assertion | some l in object.get(r, "free_lines", [])}
	lines := [l | some l in free.lines; not l.assertion in ran]
	lines != []
} else := r

_for_row_of(check, subj, r) := r if {
	r.cause == "satisfied"
} else := object.union(object.remove(r, _row_extra_keys), {"failed": [], "message": m, "ergo/for_raw": {"check": check, "subj": subj, "r": object.union(r, {"failed": []}), "once": [], "line": [m]}}) if {
	not r.cause in {"satisfied", "ambiguous"}
	_m_params_unread(check)
	m := _m_fallback_text(check)
} else := object.union(object.remove(r, _row_extra_keys), {"failed": [_m_strip(f) | some f in r.failed], "message": "", "ergo/for_raw": {"check": check, "subj": subj, "r": r, "tree": true}}) if {
	r.cause != "satisfied"
	_for_on_tree(check, r)
} else := object.union(object.remove(r, _row_extra_keys), {"failed": [_m_strip(f) | some f in r.failed], "message": said.message, "ergo/for_raw": {"check": check, "subj": subj, "r": r, "once": said.once, "line": object.get(said, "line", [])}}) if {
	r.cause != "satisfied"
	said := _for_row_text(check, subj, r)
}

_for_on_tree(check, r) if {
	count(check.items) == 1
	object.get(r, "natural", null) != "satisfied"
	not _walk_flawed(check)
	not _for_alias_key_beside_a_list_outside(check)
	count([c | some c in check.checks; _for_reads_an_alias(check, c); _for_reads_a_list(c)]) < 2
	every c in object.get(check.items[0], "whose", []) {
		every p in _condition_paths(c) {
			p != []
		}
	}
}

_for_alias_key_beside_a_list_outside(check) if {
	walk(check.checks, [_, y])
	is_object(y)
	some item in check.items
	object.get(y, "named_by", null) == item.as
	some c in object.get(item, "whose", [])
	walk(c, [_, x])
	is_object(x)
	_for_reads_a_list_outside(x)
}

_for_reads_a_list_outside(x) if {
	_list_cmp(x)
	_walk_outside(x.right)
}

_for_reads_a_list_outside(x) if {
	x.op in (_list_phrase_ops | _single_contain_ops)
	some f in ["values", "value", "patterns"]
	_is_ref(object.get(x, f, null))
	_walk_outside(x[f].ref)
}

_for_key_unread(check) if {
	some item in check.items
	some c in object.get(item, "whose", [])
	some [p, _] in _key_base_reads(c)
	some seg in p
	_ref_step_flaw(seg) in {"absent", "null"}
}

_for_reads_a_list(c) if _walks(c)

_for_reads_a_list(c) if _for_reads_a_tally(c)

_for_reads_a_tally(c) if {
	walk(c, [_, y])
	is_object(y)
	some f in _tally_forms
	is_array(object.get(y, f, null))
}

_for_row_raw(check, subj) := object.union(r, {"cause": _for_shape_cause(r), "natural": r.cause}) if {
	_params_shape_only_unreadable(check)
	not _param_broken(check, set())
	r := _for_rooted(check, subj, _for_outer(check, subj, _for_names))
} else := object.union(r, {"cause": _for_flawed_cause(r), "failed": _for_unreadable_failed(check, r)}) if {
	_walk_flawed(check)
	_walk_root_flaw(check, subj) != ""
	r := _for_rooted(check, subj, _for_outer(check, subj, _for_names))
} else := object.union(r, {"root_msgs": ms | ms := array.concat(_flawed_root_msgs(check, subj), [m | some x in _for_second_roots(check, subj); some m in x.ms]); ms != []}) if {
	_walk_flawed(check)
	r := object.union(_for_outer(check, subj, _for_names), {"cause": "unusable", "failed": []})
} else := {"cause": "not_an_object", "inputs": [], "failed": []} if {
	some item in check.items
	not _off_subject(item.path)
	not _for_list_item(item, subj)
	not is_object(subj)
} else := {"cause": "not_an_object", "inputs": [], "failed": []} if {
	_for_input_held(check.items[0])
} else := _for_rooted(check, subj, _for_outer(check, subj, _for_names))

_for_input_held(item) if {
	"pick" in object.keys(item)
	item.path[0] == "$$input"
	count(item.path) > 1
	not is_number(item.path[1])
	is_array(data.ergo_document)
}

_for_flawed_cause(r) := "ambiguous" if {
	_params_not_an_object
	r.cause == "ambiguous"
}

_for_flawed_cause(r) := "unusable" if {
	_params_not_an_object
	r.cause != "ambiguous"
}

_for_flawed_cause(r) := _worst_of({"unusable", r.cause}) if not _params_not_an_object

_for_shape_cause(r) := "ambiguous" if r.cause == "ambiguous"

_for_shape_cause(r) := "unusable" if r.cause != "ambiguous"

_params_not_an_object if {
	some p in data.ergo_unreadable
	p.name == "$params"
	"not an object" in p.value
}

_for_row_text(check, _, r) := {"message": m, "once": [], "line": [m]} if {
	object.get(r, "natural", null) == "satisfied"
	m := _m_fallback_text(check)
}

_for_row_text(check, subj, r) := _for_row_message(check, subj, r) if object.get(r, "natural", null) != "satisfied"

_for_unreadable_failed(check, r) := [] if {
	_unreadable_input
	r.cause == "unusable"
	not "other_roots" in object.keys(r)
	not _params_shape_only_unreadable(check)
}

else := r.failed

_params_shape_only_unreadable(check) if {
	[{"name": "$params", "value": ["not an object"], "locations": []}] == data.ergo_unreadable
	not _m_reads_params(check)
}

_flawed_root_msgs(check, subj) := roots if {
	roots := _once(array.concat(_walk_root_msgs(check, subj), sort(_m_for_said(check))))
	roots != []
} else := []

_with_roots(said, roots) := roots if {
	texts := {_clause_text(m) | some m in roots}
	every part in said {
		_clause_text(part) in texts
	}
} else := array.concat([m | some m in roots; not _m_said_in(_clause_text(m), [_clause_text(p) | some p in said])], [_root_or_part(p, roots) | some p in said])

_root_or_part(p, roots) := ms[0] if {
	ms := [m | some m in roots; _clause_text(m) == _clause_text(p)]
	ms != []
} else := p

_for_alias_list(item, v) if {
	is_array(v)
	not "pick" in object.keys(item)
	is_string(item.path[1])
}

_for_list_item(item, subj) if {
	not "pick" in object.keys(item)
	_list_start(item.path, subj)
}

_for_rooted(check, subj, r) := _for_rooted_second(check, _for_rooted_row(check, subj, r), _for_second_roots(check, subj))

_for_rooted_second(check, rr, xs) := _for_second_rooted(rr, xs) if {
	xs != []
	not _for_some_passed(check, rr, xs)
} else := rr

_for_some_passed(check, rr, xs) if {
	check.items[0].q == "some"
	rr.cause == "satisfied"
	unread := {x.i | some x in xs}
	some i in object.get(rr, "passed_items", set())
	not i in unread
}

_for_second_rooted(rr, xs) := object.union(rr, {"cause": _worst_or_value({rr.cause} | {x.fl | some x in xs}), "root_msgs": array.concat(rr.root_msgs, [m | some x in xs; some m in x.ms])}) if {
	"root_msgs" in object.keys(rr)
} else := object.union(rr, {"cause": _worst_or_value({rr.cause} | {x.fl | some x in xs}), "other_roots": array.concat(rr.other_roots, [m | some x in xs; some m in x.ms])}) if {
	"other_roots" in object.keys(rr)
} else := object.union(rr, {"cause": _worst_or_value({x.fl | some x in xs}), "failed": [], "root_msgs": [m | some x in xs; some m in x.ms]}) if {
	rr.cause == "satisfied"
} else := object.union(rr, {"cause": _worst_or_value({rr.cause} | {x.fl | some x in xs}), "other_roots": [m | some x in xs; some m in x.ms]}) if {
	_for_list_failures(rr)
} else := object.union(rr, {"cause": _worst_or_value({x.fl | some x in xs}), "failed": [], "root_msgs": [m | some x in xs; some m in x.ms]}) if {
	rr.cause == "value"
} else := object.union(rr, {"root_msgs": [m | some x in xs; some m in x.ms]}) if {
	rr.cause == _worst_or_value({x.fl | some x in xs})
} else := object.union(rr, {"cause": _worst_or_value({rr.cause} | {x.fl | some x in xs}), "other_roots": [m | some x in xs; some m in x.ms]})

_for_list_failures(r) if {
	r.cause != "satisfied"
	r.failed != []
	every f in r.failed {
		object.get(f, "failed_assertions", []) == []
		object.get(f, "failed_items", []) == []
	}
}

_for_rooted_row(check, subj, r) := object.union(r, {"cause": "unusable", "other_roots": _walk_key_msgs(check, subj, r)}) if {
	_for_list_failures(r)
	r.cause == "value"
	_walk_key_texts(check, r) != []
	_key_beats_roots(check, subj)
} else := object.union(r, {"cause": _worst_or_value({flaw, r.cause}), "other_roots": ms}) if {
	_for_list_failures(r)
	flaw := _walk_root_flaw(check, subj)
	flaw != ""
	ms := _walk_root_msgs(check, subj)
	ms != []
} else := _m_row_texts(_worse_root(check, subj, _rooted_row(check, subj, r)))

_worse_root(check, subj, rr) := object.union(rr, {"cause": _worst_or_value({rr.cause, flaw})}) if {
	"other_roots" in object.keys(rr)
	flaw := _walk_root_flaw(check, subj)
	flaw != ""
} else := rr

_for_root_clauses(check, subj) := _for_roots_of(check, subj, [_for_sentence_said(check, c, subj) | some c in check.checks])

_for_roots_of(check, subj, said) := [_m_root_in(c.name, c.cause, c.text, min({d.group | some d in cs; d.text == c.text})) | some i, c in cs; not c.text in {d.text | some d in array.slice(cs, 0, i)}] if {
	cs := array.concat(
		[_m_root_in(_m_clause_name(x[1]), x[0], x[1], count(check.checks)) | some x in _walk_root_said(object.union(check, {"checks": [], "assertions": []}), subj)],
		[_m_root_in(_m_clause_name(x[1]), x[0], x[1], _for_sentence_group(check, i)) | some i, xs in said; some x in xs],
	)
}

_for_sentence_group(check, i) := (count(check.checks) + 1) + i if _for_reads_an_alias(check, check.checks[i])

else := i

_for_one_sentence(check, c) := object.union(check, {"items": [object.remove(it, ["whose"]) | some it in check.items], "checks": [c]})

_for_sentence_roots(check, c, subj) := {x[1] | some x in _for_sentence_said(check, c, subj)}

_for_sentence_said(check, c, subj) := said if {
	said := _walk_root_said(_for_one_sentence(check, c), subj) with input as {"ergo/names": _for_unbound(check, _for_names)}
}

_for_said_parts(check, subj) := {"all": line, "said": said} if {
	top := _for_conds_said(subj, object.get(check, "whose", []))
	own := _for_conds_said(subj, _for_line_whose_conds(check))
	ps := [_for_sentence_parts(subj, {"op": "for", "checks": [c]}) | some c in check.checks]
	line := _once(array.concat(array.concat(array.concat(_for_line_keys_said(check), _for_keyed_roots_said(check, subj)), _said_by_text([x | some p in ps; some x in p.count])), array.concat(array.concat(array.concat(top, own), [x | some p in ps; some x in p.nested]), [x | some p in ps; some x in p.conds])))
	said := [_once(array.concat(_said_by_text(p.count), array.concat(array.concat(top, p.nested), p.conds))) | some p in ps]
}

_for_line_keys_said(check) := _once([_name_key_said(x) | some c in _for_line_whose_conds(check); some x in _subject_keys_unread(c)])

_for_sentence_parts(subj, one) := {
	"count": array.concat(_for_root_keys_said(one), [x | some c in _walk_count_conds(one); some x in array.concat(_m_root_said_all(subj, c), _m_cond_walked_said(c)); x[0] in _no_value_states; startswith(x[1], "$")]),
	"nested": _for_conds_said(subj, _for_nested_conds(one)),
	"conds": [x | some c in _for_sentence_conds(one); some x in array.concat(_m_cond_root_said(subj, c), _m_walked_root_said(c))],
}

_for_conds_said(subj, cs) := [x | some c in cs; some x in array.concat(_m_cond_root_said(subj, c), _m_cond_walked_said(c))]

_said_by_text(xs) := [[y[1], y[0]] | some y in sort([[x[1], x[0]] | some x in xs])]

_for_unbound(check, names) := object.union(object.remove(names, aliases), {"$at": object.union(at, {"names": object.remove(object.get(at, "names", {}), aliases)})}) if {
	aliases := [a | some a in _for_aliases(check)]
	at := object.get(names, "$at", {})
}

_for_second_roots(check, subj) := [ys[k[2]] |
	some i in _once([y.i | some y in ys])
	some k in sort([[object.get(_m_clause_ranks, y.fl, 6), y.raw, j] | some j, y in ys; y.i == i])
] if ys := _once([{"i": e.i, "fl": fl, "ms": ms, "raw": [_m_aliased(m) | some m in said]} |
	count(check.items) == 2
	item := check.items[0]
	w := _for_walk(item, subj, _for_names)
	outer := _walk_root_msgs(check, subj)
	whose := _marked_whose(object.get(check.items[1], "whose", []))
	sentence := _for_sentence_conds(check)
	conds := array.concat(whose, array.concat(sentence, _for_nested_conds(check)))
	some e in w.items
	wh := _for_whose(item, e, _for_names)
	wh.undecided == []
	wh.kept
	names := _bound(_for_names, item.as, e.v, _walk_at(w, e))
	some j, c in conds
	keys := _for_second_keys_said(check, subj, conds, j, _for_second_keyed(j, count(whose), count(whose) + count(sentence))) with input as {"ergo/names": names}
	root := _second_root(subj, c) with input as {"ergo/names": names}
	fl := _second_flaw(root, keys)
	fl != ""
	_second_root_counts(fl)
	said := array.concat([k[1] | some k in keys], _second_root_texts(subj, c, root)) with input as {"ergo/names": names}
	ms := [_m_under(_m_for_item_name(check, e.i), _m_aliased(m)) | some m in said; not m in outer]
	ms != []
])

_for_second_keys_said(check, subj, conds, j, true) := array.concat(
	_alias_keys_said(subj, conds, j, check.items[0].as),
	_for_second_bases_said(subj, conds[j]),
) if {
	not _for_second_has_items(check, subj)
} else := []

_alias_keys_said(subj, conds, j, a) := array.concat(
	[_alias_key_said(subj, step) |
		some step in sort({x | walk(conds[j], [_, x]); _name_step(x)})
		step.named_by == a
		not _key_into_non_object(step)
		_ns_state(step) != "value"
		not _alias_key_said_by_root(subj, conds, j, a, step)
	],
	[_name_key_said(k) | some k in _subject_keys_unread(conds[j]); k[0] == a],
)

_alias_key_said_by_root(subj, conds, j, a, step) if {
	step in _alias_root_keys(conds[j], a)
	some c in conds
	step in _alias_root_keys(c, a)
	_second_root_texts(subj, c, _second_root(subj, c)) != []
}

_alias_root_keys(c, a) := {step |
	walk(c, [_, p])
	is_array(p)
	p[0] == concat("", ["$", a])
	some step in p
	_name_path_step(step)
}

_alias_key_said(subj, step) := [f.cause, f.text] if {
	s := _fk_stop(_ns_names, _ns_field(step))
	p := _name_key_path(step)
	f := _keyed_prefix_fault(subj, p, s.at, count(p))
} else := _name_key_said(_name_key_unread(step))

_for_second_bases_said(subj, c) := [[f.cause, f.text] |
	some p in _keyed_cond_paths(c)
	_keyed_root_path(p)
	not _unbound_alias(p)
	f := _keyed_root_fault(subj, p)
]

_for_second_keys_said(_, _, _, _, false) := []

_for_second_keyed(j, nw, ns) := j < nw if j < ns

else := true

_for_second_has_items(check, subj) if {
	item := object.remove(check.items[1], ["pick"])
	some e in _for_walk(object.remove(item, ["whose"]), subj, _for_names).items
	_for_second_whose_keeps(_for_whose(object.union({"whose": []}, item), e, _for_names))
}

_for_second_whose_keeps(wh) if wh.kept

_for_second_whose_keeps(wh) if wh.undecided != []

_second_root(subj, c) := root if {
	root := _root_read_flaw(subj, c)
	not root in _tolerated_root_flaws
} else := "not_an_object" if {
	some y in _undecided_tallies(subj, c)
	"not_an_object" in _undecided_states(subj, y)
} else := ""

_second_flaw(root, keys) := _worst_of({k[0] | some k in keys} | ({root} - {""})) if keys != []

else := root

_second_root_texts(subj, c, root) := [] if root == ""

else := array.concat(_m_cond_root_texts(subj, c), _m_walked_root_texts(c))

_second_root_counts(fl) if fl != "value"

_second_root_counts("value") if _walk_roots_on

_for_row_message(check, subj, r) := {"message": _m_joined(array.concat(_m_tally_grouped(check, once), parts)), "once": once, "line": [t | r.failed == []; some t in parts]} if {
	rs := _for_roots_before_items(object.get(r, "root_msgs", object.get(r, "other_roots", [])))
	second := {m | some x in _for_second_roots(check, subj); some m in x.ms}
	once := _once(array.concat(array.concat(array.concat(array.concat(_for_key_once(check, r), [m | some m in rs; not m in second]), [t | some p in _for_free_texts(check, r); t := _m_unskipped(p, _m_root_skip(rs)); t != ""]), _for_hoisted_texts(check, r)), [m | some m in rs; m in second]))
	once != []
	parts := [t | some t in _for_item_parts(check, subj, r, once); t != ""; not t in once; not _for_led_more(t); not _for_led_once(t, once)]
} else := {"message": m, "once": [], "line": [m | r.failed == []]} if m := _for_message(check, subj, r)

_for_roots_before_items(rs) := array.concat([m | some m in rs; _walk_kind(m) != "item"], [m | some m in rs; _walk_kind(m) == "item"])

_for_deduped(m) := concat("; ", [c | some c in cs; not _for_led_more(c); not _for_led_once(c, cs)]) if {
	cs := _m_top_split(m, "; ")
	some c in cs
	_for_led_once(c, cs)
} else := m

_for_led_once(t, once) if {
	_walk_kind(t) == "item"
	some o in once
	_walk_kind(o) == "item"
	endswith(t, concat("", [": ", o]))
}

_for_led_more(t) if {
	_walk_kind(t) == "item"
	regex.match(`: and [0-9]+ more$`, t)
	not contains(t, ";")
}

_m_root_skip(rs) := [x | some m in rs; some x in split(m, "; ")] if _walk_roots_on

else := rs

_for_hoisted_texts(check, r) := [p |
	rs := object.get(r, "root_msgs", object.get(r, "other_roots", []))
	rs != []
	some i, f in r.failed
	object.get(f, "hoisted", false) == true
	some p in _m_for_part(check, r.failed, i, f)
]

_for_item_parts(check, subj, r, once) := [] if {
	"root_msgs" in object.keys(r)
	r.failed == []
} else := _for_message_parts(check, subj, r.unfreed) if {
	"unfreed" in object.keys(r)
	r.failed == []
} else := [] if {
	"free_lines" in object.keys(r)
	r.failed == []
} else := _for_message_parts(check, subj, r) if {
	r.failed == []
} else := _for_message_parts(check, subj, object.union(r, {"failed": [_for_second_skipping(check, f, skip, hoisted) | some f in r.failed]})) if {
	skip := array.concat(once, [m | some x in _for_second_roots(check, subj); some m in x.raw])
	hoisted := _for_hoisted_texts(check, r)
}

_for_second_skipping(check, f, skip, hoisted) := object.union(f, {"skip": skip, "failed_assertions": [_for_line_skipping(check, l, skip, hoisted) | some l in f.failed_assertions]}) if f.failed_assertions != []

else := object.union(f, {"skip": skip})

_for_line_skipping(check, l, skip, hoisted) := object.union(l, {"skip": [s | some s in skip; not s in hoisted]}) if {
	some i, c in check.checks
	check.assertions[i] == l.assertion
	_for_reads_an_alias(check, c)
	not _for_reads_a_tally(c)
} else := l

_for_free_texts(check, r) := array.concat(
	[p |
		some f in r.failed
		some l in object.get(f, "failed_assertions", [])
		_for_free_line(check, l)
		some m in _m_line_msg(l, f)
		some p in split(m, "; ")
	],
	[p |
		some l in object.get(r, "free_lines", [])
		some m in l.msg
		some p in split(m, "; ")
	],
)

_for_free_line(check, l) if {
	not "items" in object.keys(l)
	some i, a in check.assertions
	a == l.assertion
	not _for_reads_an_alias(check, check.checks[i])
}

_for_reads_an_alias(check, c) if {
	some a in _for_aliases(check)
	_reads_name(c, a)
}

_for_aliases(check) := {item.as | some item in check.items} | {check.later.as | "later" in object.keys(check)}

_for_alias_marks(check) := {concat("", ["$", a]) | some a in _for_aliases(check)}

_for_outer(check, subj, names) := object.union(_for_outer_of(_for_after_first(check), subj, names), {"inputs": _for_inputs(check, subj, names, check.items[0], w), "said_items": [check.items[1]]}) if {
	count(check.items) == 2
	object.get(check.items[0], "if_any", false) == true
	not _for_needs_first(check)
	_for_after_first(check).checks != []
	w := _for_walk(check.items[0], subj, names)
	_for_none_kept(check.items[0], w, names)
} else := _for_outer_of(check, subj, names)

_for_none_kept(item, w, names) if {
	object.get(item, "if_any", false) == true
	not "unread" in object.keys(w)
	w.fails == []
	_walk_stop(w) == []
	every e in w.items {
		wh := _for_whose(item, e, names)
		wh.undecided == []
		wh.kept == false
	}
}

_for_needs_first(check) if _for_from_first(check)

_for_needs_first(check) if _for_whose_reads(object.get(check.items[1], "whose", []), check.items[0].as)

_for_needs_first(check) if _for_sorts_by_first(check)

_for_after_first(check) := object.union(_for_without(check, check.items[0].as), {"items": [check.items[1]]})

_for_unaliased(check) := object.union(check, {
	"checks": [x | some x in check.checks; not _for_reads_an_alias(check, x)],
	"assertions": [check.assertions[i] | some i, x in check.checks; not _for_reads_an_alias(check, x)],
})

_for_with_free(check, subj, names, item, w, r) := object.union(r, {"cause": free.cause, "free_lines": free.lines}) if {
	r.cause == "satisfied"
	_for_none_kept(item, w, names)
	free := _for_lines(_for_unaliased(check), subj, names)
	not free.passed
} else := r

_for_outer_of(check, subj, names) := {"cause": w.unread, "inputs": _for_unread_inputs(check, subj, names, w), "failed": _for_failed(check, w.unread, [object.union(f, {"lines": []}) | some f in w.fails])} if {
	w := _for_walk(check.items[0], subj, names)
	"unread" in object.keys(w)
} else := {"cause": cause, "inputs": _for_inputs(check, subj, names, check.items[0], _for_walk(check.items[0], subj, names)), "failed": _for_failed(check, cause, [_for_pick_why(check, names, object.union(f, {"lines": []})) | some f in _for_pick_fails(check, pre)])} if {
	pre := _for_pre(check, subj, names)
	pre != null
	"pick" in object.keys(check.items[1])
	not _for_pick_reads_first(check)
	cause := _for_pick_failure(pre)
} else := _for_with_free(check, subj, names, item, w, {"cause": cause, "inputs": inputs, "failed": failed, "passed_items": passed}) if {
	item := check.items[0]
	w := _for_walk(item, subj, names)
	pre := _for_pre(check, subj, names)
	whs := [_for_whose(item, e, names) | some e in w.items]
	known := _for_known(check, subj, names, pre, whs)
	raw := [_for_judge_outer(check, subj, names, item, e, whs[k], pre, known, w) | some k, e in w.items]
	judged := _for_copies_merged(item, names, w, raw)
	passed := _for_passed_items(item, w, raw)
	fails := array.concat(array.concat([object.union(f, {"lines": []}) | some f in w.fails], [object.union(f, {"lines": []}) | some f in _walk_stop(w)]), [j.failure | some j in judged; j.failure != null])
	cause := _for_verdict(item, w, judged, fails)
	failed := _for_failed(check, cause, _for_shared(check, fails, pre, names))
	inputs := _for_with_later(_for_outer_inputs(check, subj, names, item, w), _for_later_input(check, judged))
}

_for_unread_inputs(check, subj, names, w) := _for_outer_inputs(check, subj, names, check.items[0], w) if w.walked != set()

else := _for_inputs(check, subj, names, check.items[0], w)

_for_outer_inputs(check, subj, names, item, w) := _merged_inputs(array.concat(_for_inputs(check, subj, names, item, w), _for_alias_field_inputs(check, subj, names))) if _for_writes_field_named_by(check)

else := _for_inputs(check, subj, names, item, w)

_for_writes_field_named_by(check) if {
	some a in check.assertions
	is_string(a)
	contains(a, "field named by")
}

_for_with_later(ins, []) := ins

_for_with_later(ins, [x]) := array.concat(array.concat([i | some i in ins; i.name < x.name], [x]), [i | some i in ins; i.name >= x.name])

_for_passed_items(item, w, raw) := {w.items[k].i | some k, j in raw; j.passed} if item.q == "some"

else := set()

_for_unwalked(check, w) := [f | some f in array.concat(w.fails, _walk_stop(w))] if not "unread" in object.keys(w)

else := w.fails if w.fails != []

else := array.concat([object.union(object.union({"path": check.items[1].path, "item": check.items[1].path, "cause": w.unread, "value": null}, object.get(w, "unread_at", {})), _for_input_key_why(check.items[1].path))], [{"path": f.prefix, "item": f.prefix, "cause": f.cause, "value": _key_list_value(f.value)} | some f in _key_list_flaws(object.get(input, ["ergo/names", "ergo/subject"], null), check.items[1].path, object.get(check.items[1], "if_any", false) == true)])

_for_input_key_why(path) := {"why": [_m_isnt("$input", data.ergo_document, "an object")]} if _reads_input_key({"path": path})

else := {"why": ks, "root_why": true, "free": true} if {
	ks := _walk_key_ref_texts(path)
	ks != []
} else := {"why": ks, "root_why": true, "free": true} if {
	ks := [_m_isnt(_ref_label(seg.ref), _ref_read(seg.ref), "text") | some seg in path; _ref_step_flaw(seg) == "unusable"]
	ks != []
} else := {}

_m_unread_text(f) := f.msg if is_array(object.get(f, "msg", null))

else := []

_m_inner_fail(x) := x.text if count(object.get(x, "text", [])) > 0

else := [_m_named_fail(object.union(x, {"path": object.get(x, "msg", x.path)}))]

_m_unread_names(path, subj, f) := {"msg": ms} if {
	f.path == path
	f.value == null
	is_array(path)
	ms := [_m_name_state(n, v) | some seg in path; [n, v] := _m_step_name(seg, subj); not is_string(v)]
	ms != []
} else := {}

_m_step_name(seg, _) := [_ns_text(seg), _ns_value(seg)] if _name_step(seg)

_m_step_name(seg, subj) := [_fk_said(seg), _fk_get(_fb(subj, seg), seg, _absent)] if {
	_field_step(seg)
	is_object(subj)
	_fk_holds(_fb(subj, seg), seg)
}

_m_name_state(n, v) := concat("", [n, " is missing"]) if v == _absent

else := concat("", [n, " is null"]) if v == null

else := _m_isnt(n, v, "text")

_for_pick_fails(check, pre) := _for_unwalked(check, pre) if pre.walked == set()

else := pre.fails

_for_pick_why(check, names, f) := object.union(object.remove(f, ["pick_of"]), {"whose_of": [check.items[1], f.pick_of[0], names, f.pick_of[1]]}) if "pick_of" in object.keys(f)

else := f

_for_shared(_, fails, null, _) := fails

_for_shared(check, fails, pre, names) := array.concat([trimmed[i] | some i, f in fails; not _for_only_shared(f, trimmed[i])], shared) if {
	pre != null
	seen := {h.path | some f in fails; some h in object.get(f, "inner", [])}
	shared := [object.union(g, {"hoisted": true}) | some g in array.concat([object.union(f, {"lines": []}) | some f in _for_unwalked(check, pre)], _for_free_undecided(check, pre, names)); g.path in seen]
	paths := {g.path | some g in shared}
	trimmed := [_for_trim(f, [g | some g in object.get(f, "inner", []); not g.path in paths]) | some f in fails]
}

_for_free_undecided(check, _, _) := [] if _for_whose_reads(check.items[1].whose, check.items[0].as)

_for_free_undecided(check, pre, names) := [{"path": e.i, "item": e.i, "rest": _for_rest(e), "cause": wh.undecided[0], "value": _walk_value(e.v, e, pre), "lines": [], "at": _walk_at(pre, e), "whose_of": [check.items[1], e, names, wh]} |
	some e in pre.items
	wh := _for_whose(check.items[1], e, names)
	wh.undecided != []
] if not _for_whose_reads(check.items[1].whose, check.items[0].as)

_for_whose_reads(whose, name) if {
	some c in whose
	_reads_name(c, name)
}

_for_trim(f, own) := object.union(f, {"inner": own, "cause": _walk_worst([{"cause": c} | some c in ({l.cause | some l in f.lines} | {g.cause | some g in own})])}) if {
	count(own) < count(object.get(f, "inner", []))
	count(f.lines) + count(own) > 0
} else := object.union(f, {"inner": own})

_for_only_shared(f, t) if {
	f.lines == []
	object.get(f, "inner", []) != []
	t.inner == []
}

_for_walk(item, subj, names) := _for_held(item, keys, w, names) if {
	keys := _walk_keys(item, subj) with input as {"ergo/names": names}
	w := _walk(_walk_start(item, subj), keys, _for_empty_ok(item)) with input as {"ergo/names": names}
} else := object.union({"items": [], "fails": _for_null_fails(item, subj, names), "walked": set(), "trail": [], "unread": _for_unread(subj, item.path, names)}, _unread_at(subj, item, names))

_for_held(item, keys, w, names) := {"items": [], "fails": [{"path": e.c, "item": e.c, "cause": cause, "value": e.v, "at": _walk_at(w, e), "msg": "an object"}], "walked": set(), "trail": [], "input": [_walk_name(item.path, set()), [], [], cause]} if {
	"pick" in object.keys(item)
	[n, cause] := _for_held_at(item.path)
	not is_number(keys[n])
	e := w.trail[n]
	e.c == array.slice(item.path, 0, n + 1)
	is_array(e.v)
} else := _for_picked(item, w, names)

_for_held_at(path) := [_part_of(path).n, "unusable"] if {
	_part_start(path)
} else := [0, "not_an_object"] if {
	path[0] == "$$input"
}

_for_unread(subj, path, names) := _fk_state(_fb(subj, path[i]), path[i]) if {
	is_object(subj)
	i := _bad_field_at(subj, path)
	_fk_holds(_fb(subj, path[i]), path[i])
	_open_before_field(subj, array.slice(path, 0, i)) with input as {"ergo/names": names}
} else := "null" if {
	is_object(subj)
	i := _bad_field_at(subj, path)
	_null_before_field(subj, array.slice(path, 0, i)) with input as {"ergo/names": names}
} else := s if {
	s := _walk_list_state(subj, path) with input as {"ergo/names": names}
}

_open_before_field(subj, prefix) if _read_before_field(_resolved(subj, prefix))

_open_before_field(subj, prefix) if _walks_before_field(subj, prefix)

_unread_at(subj, item, names) := {"unread_at": {"at": at}} if at := _unread_pointer(subj, item.path) with input as {"ergo/names": names}

else := {}

_unread_pointer(subj, path) := _pointer(_start_at(path), start, _leading_keys(subj, path)) if start := _start_of(subj, path)

_for_empty_ok(item) if "pick" in object.keys(item)

else := item.if_any == true

_for_picked(item, w, _) := w if not "pick" in object.keys(item)

_for_picked(item, w, _) := w if {
	"pick" in object.keys(item)
	w.walked == set()
}

_for_picked(item, w, names) := _for_pick_sorted(item, object.union(w, {"items": kept}), w.items, names) if {
	"pick" in object.keys(item)
	w.walked != set()
	judged := [[e, _for_whose(item, e, names)] | some e in w.items]
	whose_fails := [{"path": j[0].i, "item": j[0].i, "cause": j[1].undecided[0], "value": _walk_value(j[0].v, j[0], w), "at": _walk_at(w, j[0])} | some j in judged; j[1].undecided != []]
	kept := [j[0] | some j in judged; j[1].undecided == []; j[1].kept]
	_for_no_fails(w, whose_fails)
}

_for_picked(item, w, names) := object.union(w, {"items": [], "fails": array.concat(w.fails, whose_fails), "input": _for_list_input(item, w)}) if {
	"pick" in object.keys(item)
	w.walked != set()
	whose_fails := [object.union({"path": e.i, "item": e.i, "rest": _for_rest(e), "cause": wh.undecided[0], "value": _walk_value(e.v, e, w), "at": _walk_at(w, e), "pick_of": [e, wh]}, _for_raw(e)) | some e in w.items; wh := _for_whose(item, e, names); wh.undecided != []]
	not _for_no_fails(w, whose_fails)
}

_for_no_fails(w, whose_fails) if {
	w.fails == []
	whose_fails == []
}

_for_pick_sorted(item, w, read, names) := object.union(w, {"items": [], "fails": bad, "input": _for_list_input(item, object.union(w, {"items": read}))}) if {
	bad := _for_unsortable(item, w, names)
	bad != []
} else := object.union(w, {"items": read, "unread": "absent"}) if {
	not _for_pick_index(item, w.items, names)
} else := object.union(w, {"items": [], "fails": tied, "input": _for_list_input(item, object.union(w, {"items": read}))}) if {
	tied := _for_tied(item, w, names)
	count(tied) > 1
} else := object.union(w, {"items": [e], "input": [_path_name(e.i), _walk_value(e.v, e, w), [_walk_at(w, e)]]}) if {
	e := w.items[_for_pick_index(item, w.items, names)]
}

_for_pick_failure(w) := w.unread if "unread" in object.keys(w)

else := _walk_worst(fails) if {
	fails := array.concat(w.fails, _walk_stop(w))
	fails != []
}

_for_list_input(item, w) := [_walk_name(item.path, w.walked), [], [], s] if {
	s := _ref_step_state(item.path)
} else := [_walk_name(item.path, w.walked), [], [], _walk_stop_state(_walk_stopped_at(w.trail).v)] if w.walked == set()

else := [_walk_name(item.path, w.walked), [_walk_value(e.v, e, w) | some e in w.items], _walk_locations(w)]

_for_sort_key(item, x, names) := _for_sortable_exact(_for_sortable(_for_prepared_key(item.pick, v), object.get(item.pick, "alphabetically", false)), [json.marshal(v) | is_number(v)]) if {
	"by" in object.keys(item.pick)
	e := _focus_entry(x)
	is_object(e.iv)
	v := _resolved(e.iv, item.pick.by) with input as {"ergo/names": names}
}

_for_prepared_key(pick, v) := _prepared(v, pick.ignoring) if is_string(v)

else := v

_for_sortable_exact(k, []) := k

_for_sortable_exact(k, [t]) := [k[0], json.unmarshal(t)]

_for_sortable(v, false) := ["number", v] if is_number(v)

_for_sortable(v, false) := ["time", _time_ns(v)] if _rfc3339_shaped(v)

_for_sortable(v, false) := ["date", v] if _date_shaped(v)

_for_sortable(v, true) := ["text", v] if is_string(v)

_for_kept_kind(kinds) := [k | some k in ["number", "time", "date", "text"]; k in kinds][0]

_for_unsortable(item, _, _) := [] if not "by" in object.keys(item.pick)

_for_unsortable(item, w, names) := array.concat(unread, mixed) if {
	"by" in object.keys(item.pick)
	items := w.items
	unread := [object.union({"path": e.i, "item": e.i, "cause": _for_sort_state(item, e, names), "value": _for_sort_shown(item, e, names), "raw": _focus_entry(e).iv, "at": _for_sort_at(item, w, e, names), "sorted": _for_sorted(item, w, e, _for_sort_state(item, e, names))}, _m_sort_why(item, _focus_entry(e), names)) | some e in items; not _for_sort_key(item, e, names)]
	kinds := {_for_sort_key(item, e, names)[0] | some e in items}
	mixed := [{"path": e.i, "item": e.i, "cause": "unusable", "value": _for_sort_shown(item, e, names), "at": _for_sort_at(item, w, e, names), "sorted": _for_sorted(item, w, e, "unusable"), "why": [_m_leaf(_focus_entry(e).i, _m_isnt(_input_name(item.pick.by), _for_sort_shown(item, e, names), _m_kind_word[_for_kept_kind(kinds)]))]} |
		count(kinds) > 1
		some e in items
		_for_sort_key(item, e, names)[0] != _for_kept_kind(kinds)
	]
}

_m_sort_why(item, e, names) := {"why": array.concat(array.slice(ps, 0, n), [_m_leaf(e.i, concat("; ", array.slice(ps, n, count(ps))))]), "why_roots": [[f, ps[i]] | some i, f in fs]} if {
	is_object(e.iv)
	_key_base_flaws(e.iv, item.pick.by, "object") != [] with input as {"ergo/names": names}
	fs := [f | some seg in item.pick.by; f := _ref_step_flaw(seg)] with input as {"ergo/names": names}
	n := count(fs)
	ps := split(_m_sort_text(item, e, "absent"), "; ") with input as {"ergo/names": names}
	count(ps) > n
} else := {"why": [m], "why_roots": [[state, m]]} if {
	is_object(e.iv)
	state := _for_sort_state(item, e, names)
	m := _m_sort_text(item, e, state) with input as {"ergo/names": names}
	_m_sort_said_once(item, m, e.iv) with input as {"ergo/names": names}
} else := {"why": [_m_leaf(e.i, m)]} if {
	is_object(e.iv)
	state := _for_sort_state(item, e, names)
	m := _m_sort_text(item, e, state) with input as {"ergo/names": names}
} else := {}

_m_sort_said_once(_, m, _) if startswith(m, "$")

_m_sort_said_once(item, _, subj) if {
	some seg in item.pick.by
	_field_step(seg)
	_from_root(seg)
	not is_string(_fk_get(_fb(subj, seg), seg, null))
}

_m_kind_word := {"number": "a number", "time": "a time", "date": "a date", "text": "text"}

_m_sort_kind(true) := "text"

_m_sort_kind(false) := "a number, a time or a date"

_m_sort_text(item, e, state) := _message({"op": "present", "path": item.pick.by}, e.iv, state) if state in _no_value_states

else := m if {
	ms := _m_key_faults(e.iv, {"op": "present", "path": item.pick.by})
	ms != []
	m := concat(", and ", ms)
} else := m if {
	ms := [c.text | some c in _m_blocked(e.iv, {"op": "present", "path": item.pick.by})]
	ms != []
	m := concat(", and ", ms)
} else := _m_isnt(_input_name(item.pick.by), v, _m_sort_kind(object.get(item.pick, "alphabetically", false))) if {
	v := _resolved(e.iv, item.pick.by)
	v != _absent
}

_for_sort_state(item, x, names) := s if {
	e := _focus_entry(x)
	is_object(e.iv)
	s := _worst_of({_walk_read_state(e.iv, item.pick.by)} | _key_base_causes(e.iv, item.pick.by, "object")) with input as {"ergo/names": names}
	s != "value"
} else := "unusable" if is_object(_focus_entry(x).iv)

else := "not_an_object"

_for_sort_at(item, w, x, names) := _item_read_at(w, _focus_entry(x), item.pick.by) if is_object(_focus_entry(x).iv) with input as {"ergo/names": names}

else := _item_at(w, _focus_entry(x))

_for_sort_shown(item, x, names) := _walk_shown(v) if {
	e := _focus_entry(x)
	is_object(e.iv)
	v := _resolved(e.iv, item.pick.by) with input as {"ergo/names": names}
}

else := null

_for_order(item, items, names) := [pair[2] | some pair in sort([[k, _tie_rank(keys, i), i] | some i, k in keys])] if {
	"by" in object.keys(item.pick)
	keys := [_for_sort_key(item, e, names)[1] | some e in items]
}

_tie_rank(keys, i) := count([j | some j, k in keys; k == keys[i]; is_number(k); _text_order(json.marshal(k), json.marshal(keys[i])) < 0])

_for_order(item, items, _) := numbers.range(0, count(items) - 1) if not "by" in object.keys(item.pick)

_for_pick_index(item, items, names) := order[_for_pick_slot(item.pick, count(order))] if {
	order := _for_order(item, items, names)
	count(items) > 0
}

_for_pick_slot(pick, n) := pick.at - 1 if {
	not pick.from_last
	pick.at <= n
}

_for_pick_slot(pick, n) := n - pick.at if {
	pick.from_last
	pick.at <= n
}

_for_sorted(item, w, e, outcome) := {"name": _for_sorted_name(_input_name(array.concat(e.i, item.pick.by)), e.i[0]), "value": _walk_value(e.v, e, w), "at": _walk_at(w, e), "outcome": outcome}

_for_sorted_name(name, start) := substring(name, 1, -1) if {
	is_string(start)
	startswith(start, "$")
	not startswith(start, "$$")
} else := name

_for_tied(item, _, _) := [] if not "by" in object.keys(item.pick)

_for_tied(item, w, names) := [{"path": e.i, "item": e.i, "cause": "ambiguous", "value": _for_sort_shown(item, e, names), "at": _for_sort_at(item, w, e, names), "sorted": _for_sorted(item, w, e, "usable")} |
	some e in w.items
	k := _for_sort_key(item, e, names)[1]
	k == key
	_same_texts(json.marshal(k), json.marshal(key))
] if {
	"by" in object.keys(item.pick)
	key := _for_sort_key(item, w.items[_for_pick_index(item, w.items, names)], names)[1]
}

_for_pre(check, subj, names) := _for_walk(check.items[1], subj, names) if {
	count(check.items) == 2
	not _for_from_first(check)
	not _for_pick_reads_first(check)
} else := w if {
	count(check.items) == 2
	not _for_from_first(check)
	_for_pick_reads_first(check)
	w := _for_plain_walk(check, subj, names)
	w.walked == set()
} else := null

_for_plain_walk(check, subj, names) := _for_walk(object.union(object.remove(check.items[1], ["pick", "whose"]), {"if_any": true}), subj, names)

_for_pick_reads_first(check) if {
	"pick" in object.keys(check.items[1])
	_for_whose_reads(check.items[1].whose, check.items[0].as)
}

_for_pick_reads_first(check) if _for_sorts_by_first(check)

_for_sorts_by_first(check) if _reads_name(object.get(check.items[1], ["pick", "by"], []), check.items[0].as)

_for_from_first(check) if check.items[1].path[0] == concat("", ["$", check.items[0].as])

_for_from_first(check) if {
	some step in check.items[1].path
	_name_step(step)
	step.named_by == check.items[0].as
}

_for_judge_outer(check, subj, names, item, e, wh, pre, known, w) := _for_judged_outer(check, subj, names, item, e, wh, pre, known, w, bound, _for_later_read(check, subj, bound, wh)) if {
	bound := _bound(names, item.as, e.v, _walk_at(w, e))
}

_for_judged_outer(check, subj, names, item, e, wh, pre, known, w, bound, then) := {"passed": false, "kept": true, "failure": _for_looked_failure(e, w, then, bound), "lines": [], "then": then} if {
	then != null
	then.cause != "satisfied"
} else := {"passed": res.passed, "kept": wh.kept, "failure": _for_then_kept(_for_why(true, item, e, names, wh, _for_failure(e, wh.undecided, wh.kept, res, w)), then), "lines": res.lines, "then": then} if {
	res := _for_outer_next(check, subj, _for_later_bound(check, bound, then), wh.undecided, wh.kept, pre, known)
}

_for_later_read(check, subj, bound, wh) := object.union(read, {"name": name}) if {
	"later" in object.keys(check)
	wh.undecided == []
	wh.kept
	read := _lookup_read(subj, check.later.path) with input as {"ergo/names": bound}
	name := _for_input_name(_input_name(check.later.path), {check.items[0].as}) with input as {"ergo/names": bound}
} else := null

_for_rest(e) := e.r if is_object(e.iv)

else := []

_for_later_bound(_, bound, null) := bound

_for_then_kept(failure, then) := object.union(failure, {"then": then}) if {
	failure != null
	then != null
} else := failure

_for_later_bound(check, bound, then) := _bound(bound, check.later.as, then.value, then.locations[0]) if then != null

_for_looked_failure(e, w, then, bound) := {"path": e.i, "item": e.i, "rest": _for_rest(e), "cause": then.cause, "value": _walk_value(e.v, e, at), "lines": [], "inner": [], "at": at, "lv": _item_levels(w, e), "looked": {"read": then, "names": bound}} if at := _walk_at(w, e)

_for_later_input(check, raw) := [{"name": reads[0].name, "value": [r.value | some r in reads], "locations": [l | some r in reads; some l in r.locations]}] if {
	"later" in object.keys(check)
	reads := [j.then | some j in raw; j.then != null]
	reads != []
	every r in reads {
		r.cause == "satisfied"
	}
} else := [{"name": failed[0].name, "value": null, "locations": [l | some r in failed; some l in r.locations], "ergo/outcome": _worst_of({r.cause | some r in failed})}] if {
	"later" in object.keys(check)
	failed := [j.then | some j in raw; j.then != null; j.then.cause != "satisfied"]
	failed != []
} else := []

_for_alias_field_inputs(check, subj, names) := [] if count(_for_alias_field_paths(check)) == 0

else := array.concat([_for_alias_field_merged(n, [r | some r in reads; r.read[0] == n]) | some n in read], [{"name": n, "value": [], "locations": []} | some n in unread]) if {
	bindings := _for_alias_field_bindings(check, subj, names)
	reads := [r | some b in bindings; some r in _for_alias_field_reads(check, subj, b.names, b.aliases)]
	read := {r.read[0] | some r in reads}
	bound := {a | some b in bindings; some a in b.aliases}
	unread := {_input_name(p) | some [p, _] in _for_alias_field_paths(check); not p[0].named_by in bound} - read
}

_for_alias_field_paths(check) := {[p, list] |
	some [p, list] in _for_alias_read_paths(check)
	not p in _for_item_paths(check)
}

_for_alias_read_paths(check) := ((({[p, false] |
	some c in check.checks
	not _walks(c)
	some p in _for_read_paths(c)
	_for_alias_keyed(check, p)
} | {[c.path, true] |
	some c in check.checks
	_walks(c)
	_for_alias_keyed(check, c.path)
}) | {[p, false] |
	some c in check.checks
	_walks(c)
	some side in _for_read_paths(c.check)
	side[0] == _root_marker
	p := array.slice(side, 1, count(side))
	_for_alias_keyed(check, p)
}) | {[p, true] |
	some c in check.checks
	some side in _derived_sides(c)
	some part in _tally_parts(side)
	p := part[_basic_form(part)]
	_for_alias_keyed(check, p)
}) | {[p, false] |
	some c in check.checks
	some side in _derived_sides(c)
	_basic_form(side) == "elapsed"
	some p in [side.elapsed_from, side.elapsed_to]
	_for_alias_keyed(check, p)
}

_for_alias_keyed(check, p) if {
	is_array(p)
	_name_step(p[0])
	p[0].named_by in _for_aliases(check)
}

_for_item_paths(check) := {item.path | some item in check.items} | {check.later.path | "later" in object.keys(check)}

_for_alias_field_reads(check, subj, bound, aliases) := [{"list": list, "read": r} |
	some [p, list] in _for_alias_field_paths(check)
	p[0].named_by in aliases
	r := _for_alias_field_read(subj, p, list) with input as {"ergo/names": bound}
]

_for_alias_field_read(subj, p, false) := _for_pair(subj, p)

_for_alias_field_read(subj, p, true) := [_walk_name(p, w.walked), [_walk_value(e.v, e, w) | some e in w.items], _walk_locations(w)] if {
	w := _walk(_walk_start({"path": p}, subj), _walk_keys({"path": p}, subj), false)
} else := [_input_name(p), [], []]

_for_alias_field_merged(n, reads) := {"name": n, "value": null, "locations": [l | some r in failed; some l in r[2]], "ergo/outcome": _worst_of({r[3] | some r in failed})} if {
	failed := [r.read | some r in reads; count(r.read) == 4]
	failed != []
} else := {"name": n, "value": [v | some r in reads; some v in _for_alias_field_values(r)], "locations": [l | some r in reads; some l in r.read[2]]}

_for_alias_field_values(r) := r.read[1] if r.list

else := [r.read[1]]

_for_alias_field_bindings(check, subj, names) := array.concat(outer, [b |
	count(check.items) == 2
	some o in outer
	some b in _for_alias_field_level(check.items[1], subj, o.names, {check.items[1].as}, {})
]) if {
	outer := _for_alias_field_level(check.items[0], subj, names, {check.items[0].as} | {check.later.as | "later" in object.keys(check); count(check.items) == 1}, check)
}

_for_alias_field_level(item, subj, names, aliases, check) := [{"names": bound, "aliases": aliases} |
	w := _for_walk(item, subj, names)
	some e in w.items
	wh := _for_whose(item, e, names)
	wh.undecided == []
	wh.kept
	bound := _for_alias_field_bound(check, subj, _bound(names, item.as, e.v, _walk_at(w, e)), wh)
]

_for_alias_field_bound(check, subj, bound, wh) := bound if not "later" in object.keys(check)

else := _for_later_bound(check, bound, then) if {
	then := _for_later_read(check, subj, bound, wh)
	then.cause == "satisfied"
}

_for_judge_inner(check, subj, names, item, e, w, known) := {"passed": res.passed, "kept": wh.kept, "failure": _for_why(false, item, e, names, wh, _for_failure(e, wh.undecided, wh.kept, res, w)), "lines": res.lines} if {
	wh := _for_whose(item, e, names)
	res := _for_inner_next(check, subj, _bound(names, item.as, e.v, _walk_at(w, e)), wh.undecided, wh.kept, known)
}

_for_copies_merged(item, _, _, judged) := judged if object.get(item, "distinct", false) != true

_for_copies_merged(item, names, w, judged) := [_for_copied(j, i, w, copies) | some i, j in judged; not i in copies.dropped] if {
	object.get(item, "distinct", false) == true
	copies := _for_copies(item, names, w)
}

_for_copied(j, i, w, copies) := object.union(j, {"failure": _copied_failure(j.failure, [_walk_at(w, w.items[k]) | some k in copies.groups[i]])}) if {
	j.failure != null
	i in object.keys(copies.groups)
} else := j

_copied_failure(f, ats) := object.union(f, {"ats": ats})

_copied_inputs(xs, c) := [object.union(x, {"locations": _copied_locations(x.locations, c)}) | some x in xs]

_copied_locations(ls, c) := [m | some l in ls; some m in _copied_location(l, c)]

_copied_location(l, c) := [concat("", [a, substring(l, count(c.from), -1)]) | some a in c.to] if _under_location(l, c.from)

else := [l]

_under_location(l, at) if l == at

_under_location(l, at) if startswith(l, concat("", [at, "/"]))

_for_whose(item, e, names) := {"undecided": _for_undecided(undecided, kept, e), "kept": kept} if {
	causes := [_for_focus_cause(c, e) | some c in item.whose] with input as {"ergo/names": names}
	undecided := [x | some i, x in causes; _for_cause_undecided(x, item.whose[i]); not _for_guarded_out(item.whose, causes)] with input as {"ergo/names": names}
	kept := count([c | some c in causes; c == "value"]) == 0
}

_for_cause_undecided(x, _) if not x in _not_failing_causes

_for_cause_undecided("value", c) if "value" in _walked_root_states(c)

_for_guarded_out(whose, causes) if {
	some i, c in whose
	c.op == "present"
	causes[i] == "value"
	not _for_cause_undecided("value", c)
}

_for_focus_cause(c, e) := "unusable" if {
	_node_param_broken(c)
} else := _focus_cause(c, e)

_for_undecided(undecided, true, e) := _for_worst_first(array.concat(undecided, _for_mark_cause(e)))

_for_undecided(undecided, false, _) := _for_worst_first(undecided)

_for_worst_first(causes) := array.concat([c | some p in _cause_precedence; some c in causes; c == p], [c | some c in causes; not c in _cause_precedence])

_for_mark_cause(e) := ["not_an_object"] if {
	_walk_marked(e.v)
	not is_object(e.iv)
}

_for_mark_cause(e) := ["absent"] if {
	e.v == _absent
	is_object(e.iv)
}

_for_mark_cause(e) := ["unusable"] if {
	e.v == _unusable_mark
	is_object(e.iv)
}

_for_mark_cause(e) := [] if not _walk_marked(e.v)

_for_outer_next(_, _, _, undecided, _, _, _) := {"passed": false, "cause": undecided[0], "lines": []} if undecided != []

_for_outer_next(_, _, _, [], false, _, _) := {"passed": false, "cause": "value", "lines": []}

_for_outer_next(check, subj, bound, [], true, null, known) := _for_inner(check, subj, bound, _for_walk(check.items[1], subj, bound), known) if count(check.items) == 2

_for_outer_next(check, subj, bound, [], true, pre, known) := _for_inner(check, subj, bound, pre, known) if pre != null

_for_outer_next(check, subj, bound, [], true, _, _) := _for_lines(check, subj, bound) if count(check.items) == 1

_for_inner_next(_, _, _, undecided, _, _) := {"passed": false, "cause": undecided[0], "lines": []} if undecided != []

_for_inner_next(_, _, _, [], false, _) := {"passed": false, "cause": "value", "lines": []}

_for_inner_next(check, subj, bound, [], true, known) := _for_lines_known(check, subj, bound, known)

_for_failure(_, [], false, _, _) := null

_for_failure(e, undecided, _, res, w) := object.union({"path": e.i, "item": e.i, "rest": _for_rest(e), "cause": res.cause, "value": _walk_value(e.v, e, at), "lines": res.lines, "inner": object.get(res, "unchecked", []), "at": at, "lv": _item_levels(w, e)}, _for_raw(e)) if {
	undecided != []
	at := _walk_at(w, e)
}

_for_failure(e, [], true, res, w) := {"path": e.i, "item": e.i, "rest": _for_rest(e), "cause": res.cause, "value": _walk_value(e.v, e, at), "lines": res.lines, "inner": object.get(res, "unchecked", []), "at": at, "lv": _item_levels(w, e), "nothing_picked": object.get(res, "nothing_picked", false)} if {
	not res.passed
	at := _walk_at(w, e)
}

_for_failure(_, [], true, res, _) := null if res.passed

_for_raw(e) := {"raw": e.iv} if {
	_walk_marked(e.v)
	not is_object(e.iv)
} else := {}

_for_inner(check, subj, names, w, known) := _for_inner_freed(check, own, _for_inner_raw(check, subj, names, w, known.second, own)) if {
	own := _for_first_known(check, subj, names, known)
}

_for_known(check, subj, names, pre, whs) := {"free": free, "second": _for_second_known(check, subj, names, pre)} if {
	count(check.items) == 2
	_for_some_kept(whs)
	free := {i: _for_check_lines(check, subj, names, {}, i, c) | some i, c in check.checks; not _for_reads_an_alias(check, c)}
} else := {"free": {}, "second": []}

_for_some_kept(whs) if {
	some wh in whs
	wh.undecided == []
	wh.kept
}

_for_second_known(check, subj, names, pre) := [_for_second_item_known(check, subj, names, pre, e) | some e in pre.items] if {
	pre != null
	not _for_needs_first(check)
	_for_some_second_only(check)
} else := []

_for_some_second_only(check) if {
	some c in check.checks
	_for_reads_only(c, check.items[1].as, check.items[0].as)
}

_for_second_item_known(check, subj, names, pre, e) := {i: _for_check_lines(check, subj, bound, {}, i, c) | some i, c in check.checks; _for_reads_only(c, item.as, check.items[0].as)} if {
	item := check.items[1]
	_for_some_kept([_for_whose(item, e, names)])
	bound := _bound(names, item.as, e.v, _walk_at(pre, e))
} else := {}

_for_first_known(check, subj, names, known) := object.union(known.free, {i: _for_check_lines(check, subj, names, {}, i, c) | some i, c in check.checks; _for_reads_only(c, check.items[0].as, check.items[1].as)})

_for_reads_only(c, name, other) if {
	_reads_name(c, name)
	not _reads_name(c, other)
}

_for_bound_reads(check, c, names) := [[item.as, object.get(names, item.as, _absent), object.get(names, ["$at", "names", item.as], null)] | some item in check.items; _reads_name(c, item.as)]

_for_parent_of(req, prepared, entries, longs) := {check: known |
	some check in prepared
	_for_parent_check(check)
	known := _for_parent_known(check, subj, s["ergo/names"], count(entries)) with input as s
} if {
	count(entries) > 1
	some check in prepared
	_for_parent_check(check)
	longs == set()
	_parent_names != {}
	_scoped(req)
	subj := entries[0].subject
	is_object(subj)
	s := _scope_of(req, subj)
} else := {}

_for_parent_check(check) if {
	is_object(check)
	check.op == "for"
	some c in check.checks
	_for_parent_sentence(check, c)
}

_for_parent_known(check, subj, names, n) := _for_parent_known_of(check, subj, names, n, _for_parent_lines(check, subj, names, false))

_for_parent_known_of(check, subj, names, n, lines) := {
	"lines": {i: object.union(ls, again[i]) | some i, ls in lines},
	"inputs": {c: object.union(xs, again_inputs[c]) | some c, xs in _for_parent_inputs(check, subj, names, false)},
} if {
	n > 2
	_for_parent_reads_again(check, lines)
	_list_or_case(check)
	again := _for_parent_lines(check, subj, names, true)
	again_inputs := _for_parent_inputs(check, subj, names, true)
} else := {"lines": lines, "inputs": _for_parent_inputs(check, subj, names, false)}

_for_parent_lines(check, subj, names, roots) := {i: {[roots, _for_bound_reads(check, c, b)]: ls |
	some b in _for_parent_bindings(check, c, subj, names)
	ls := _for_check_lines(check, subj, b, {}, i, c) with _walk_roots_on as roots
} |
	some i, c in check.checks
	_for_parent_sentence(check, c)
}

_for_parent_inputs(check, subj, names, roots) := {c: {[roots, _for_bound_reads(check, c, names)]: xs} |
	some c in check.checks
	_walks(c)
	_for_parent_sentence(check, c)
	xs := _walk_read_row(c, subj).inputs with _walk_roots_on as roots
}

_for_parent_reads_again(_, lines) if {
	some ls in lines
	some l in ls
	l == []
}

_for_parent_reads_again(check, _) if {
	some c in check.checks
	c.ignoring
}

_for_parent_bindings(check, c, _, names) := [names] if not _for_reads_an_alias(check, c)

_for_parent_bindings(check, c, subj, names) := [_bound(names, item.as, e.v, _walk_at(w, e)) | some e in w.items] if {
	[item] := [x | some x in check.items; _reads_name(c, x.as)]
	w := _for_walk(item, subj, names)
}

_for_parent_sentence(check, c) if {
	c.op in {"every", "some"}
	_for_parent_keys(c, {"op", "path", "if_any", "whose", "check"})
	_for_parent_path(check, c.path)
	c.whose == []
	_for_parent_keys(c.check, {"op", "cmp", "left", "right"})
	c.check.op in {"compare", "compare_time"}
	_for_parent_path(check, c.check.right)
	_for_parent_aliases(check, c)
}

_for_parent_sentence(check, c) if {
	c.op in {"compare", "compare_time"}
	_for_parent_keys(c, {"op", "cmp", "left", "right"})
	_for_parent_path(check, c.left)
	_for_parent_path(check, c.right)
	_for_parent_aliases(check, c)
}

_for_parent_keys(x, allowed) if {
	is_object(x)
	every k in object.keys(x) {
		_for_parent_key(k, allowed)
	}
}

_for_parent_key(k, allowed) if k in allowed

_for_parent_key(k, _) if startswith(k, "$")

_for_parent_aliases(check, c) if {
	read := [item | some item in check.items; _reads_name(c, item.as)]
	count(read) < 2
	every item in read {
		_for_parent_item(item)
	}
}

_for_parent_item(item) if {
	_for_parent_keys(item, {"as", "if_any", "path", "q", "whose"})
	item.whose == []
	_for_parent_path({"items": []}, item.path)
}

_for_parent_path(check, p) if {
	is_array(p)
	is_string(p[0])
	startswith(p[0], "$")
	not startswith(p[0], "$$")
	substring(p[0], 1, -1) in ({n | some n, _ in _parent_names} | {item.as | some item in check.items})
	every seg in array.slice(p, 1, count(p)) {
		is_string(seg)
	}
}

_for_known_at(xs, k) := x if {
	x := xs[k]
} else := {}

_for_inner_freed(check, own, res) := object.union(res, {"cause": _worst_or_value({res.cause} | {l.cause | some l in lines}), "lines": array.concat(res.lines, lines)}) if {
	not res.passed
	ran := {l.assertion | some l in res.lines}
	lines := [l | some l in _for_own_lines(check, own); not l.assertion in ran]
	lines != []
} else := res

_for_inner_raw(check, subj, names, w, second, own) := {"passed": false, "cause": "not_an_object", "lines": []} if {
	check.items[1].path[0] == concat("", ["$", check.items[0].as])
	count(check.items[1].path) > 1
	not is_object(names[check.items[0].as])
	not _for_alias_list(check.items[1], names[check.items[0].as])
} else := {"passed": false, "cause": w.unread, "lines": [], "unchecked": [], "nothing_picked": true} if {
	"unread" in object.keys(w)
	"pick" in object.keys(check.items[1])
	not _for_from_first(check)
	w.walked != set()
} else := {"passed": false, "cause": w.unread, "lines": [], "unchecked": u} if {
	"unread" in object.keys(w)
	u := [object.union(f, _m_unread_names(check.items[1].path, subj, f)) | some f in _for_unwalked(check, w)] with input as {"ergo/names": names}
} else := res if {
	item := check.items[1]
	judged := _for_copies_merged(item, names, w, [_for_judge_inner(check, subj, names, item, e, w, object.union(own, _for_known_at(second, k))) | some k, e in w.items])
	fails := array.concat(array.concat([_for_pick_why(check, names, object.union(f, {"lines": []})) | some f in w.fails], [object.union(f, {"lines": []}) | some f in _walk_stop(w)]), [j.failure | some j in judged; j.failure != null])
	cause := _for_verdict(item, w, judged, fails)
	res := _for_inner_result(check, own, judged, fails, cause)
}

_for_inner_result(check, own, judged, fails, cause) := _for_lines_of(_for_own_lines(check, own)) if {
	cause == "satisfied"
	check.items[1].if_any == true
	every j in judged {
		j.kept == false
	}
} else := {"passed": cause == "satisfied", "cause": cause, "lines": _for_merge_lines(check, cause, fails), "unchecked": [f | some f in fails; f.lines == []]}

_for_without(check, name) := object.union(check, {
	"checks": [c | some c in check.checks; not _reads_name(c, name)],
	"assertions": [check.assertions[i] | some i, c in check.checks; not _reads_name(c, name)],
})

_for_lines(check, subj, names) := _for_lines_known(check, subj, names, {})

_for_lines_known(check, subj, names, known) := _for_lines_of([l | some i, c in check.checks; some l in _for_check_lines(check, subj, names, known, i, c)])

_for_lines_of(lines) := {"passed": count(lines) == 0, "cause": _all_of_cause(lines), "lines": lines}

_for_own_lines(check, own) := [l | some i, _ in check.checks; some l in own[i]]

_for_check_lines(check, subj, names, known, i, c) := ls if {
	ls := known[i]
} else := ls if {
	parent := data.ergo_for_parent[check].lines[i]
	ls := parent[[_walk_roots_on, _for_bound_reads(check, c, names)]]
} else := [object.union({"assertion": check.assertions[i], "cause": cause, "inputs": _for_line_inputs(check, c, o.read), "msg": [_m_aliased(x) | some x in said.msg], "ergo/clauses": said["ergo/clauses"]}, object.remove(o, ["read"])) |
	w := _walk_row(c, subj) with input as {"ergo/names": names}
	cause := _for_cause(c, subj, w) with input as {"ergo/names": names}
	cause != "satisfied"
	read := _for_read(c, subj, w) with input as {"ergo/names": names}
	said := _m_line(c, subj, cause, w) with input as {"ergo/names": names}
	o := _m_own_msg(check, c, said.msg, [read, subj, cause]) with input as {"ergo/names": names}
] if {
	_walks(c)
} else := [_for_with_said(object.union({"assertion": check.assertions[i], "cause": cause, "inputs": _for_line_inputs(check, c, o.read), "msg": [_m_aliased(x) | some x in said.msg]}, object.remove(o, ["read"])), said) |
	cause := _for_cause(c, subj, {}) with input as {"ergo/names": names}
	cause != "satisfied"
	read := _for_read(c, subj, {}) with input as {"ergo/names": names}
	said := _m_line(c, subj, cause, {}) with input as {"ergo/names": names}
	o := _m_own_msg(check, c, said.msg, [read, subj, cause]) with input as {"ergo/names": names}
]

_for_with_said(x, l) := object.union(x, {"ergo/said": s}) if s := l["ergo/said"]

else := x

_for_walked(c, subj) := _walk_row(c, subj) if _walks(c)

_for_walked(c, _) := {} if not _walks(c)

_for_cause(c, subj, walked) := e.cause if {
	_derived_once(c)
	e := _derived_eval(c, subj)
} else := _assertion_cause(c, subj, "unusable") if {
	not _walks(c)
	_node_param_broken(c)
} else := walked.cause if _walks(c)

else := _assertion_cause(c, subj, "")

_for_read(c, subj, walked) := _with_key_fields(subj, c, [object.union(i, {"ergo/outcome": "unusable" | i.name in unfit; i.value != null}) | some i in e.inputs]) if {
	_derived_once(c)
	e := _derived_eval(c, subj)
	unfit := {_input_name(p) |
		some side in _derived_sides(c)
		some y in _tally_parts(side)
		some w in array.concat(y.whose, object.get(y, ["kept", "whose"], []))
		some p in _condition_paths(w)
		_alias_start(p)
		_root_kind(subj, w, p)
	}
} else := _with_key_fields(subj, c, walked.inputs) if _walks(c)

else := _with_key_fields(subj, c, _assertion_inputs(subj, c))

_for_merge_lines(_, "satisfied", _) := []

_for_merge_lines(check, cause, fails) := [object.union({"assertion": a, "cause": _walk_worst([{"cause": c} | some c in causes])}, _for_line_items(check, i, a, fails)) |
	some i, a in check.assertions
	causes := [l.cause | some f in fails; some l in f.lines; l.assertion == a]
	count(causes) > 0
] if cause != "satisfied"

_for_line_inputs(check, c, inputs) := [_for_key_marked(check, i) | some i in _for_line_reads(check, c, inputs)]

_for_line_reads(check, c, inputs) := array.concat([r | some i in inputs; r := _for_renamed(check, i); r.name != i.name], [i | some i in inputs; _for_renamed(check, i).name == i.name]) if _walks(c)

_for_line_reads(check, c, inputs) := [_for_renamed(check, i) | some i in inputs] if not _walks(c)

_for_renamed(check, i) := object.union(i, {"name": _for_input_name(i.name, _for_aliases(check))})

_for_key_marked(check, i) := object.union(i, {"ergo/outcome": "unusable"}) if {
	i.name in _for_key_fields(check)
	i.value != null
	not is_string(i.value)
} else := i

_for_input_name(name, aliases) := concat("", [parts[0], alias, rest]) if {
	parts := split(name, "\u0002")
	count(parts) == 2
	regex.match(`^(?:item [0-9]+ of )?$`, parts[0])
	some alias in aliases
	startswith(parts[1], alias)
	rest := substring(parts[1], count(alias), -1)
	_alias_rest(rest)
} else := name

_alias_rest("")

_alias_rest(rest) if regex.match(`^[.\[ ]`, rest)

_for_line_items(check, i, a, fails) := {"items": [_for_with_said({"item": _for_item_name(check, f.path), "cause": l.cause, "inputs": l.inputs, "value": f.value, "locations": _fail_locations(f), "msg": [_m_under(_m_for_item_name(check, f.path), x) | some x in l.msg], "own": _m_own_under(_m_for_item_name(check, f.path), object.get(l, "own_msg", null)), "ergo/levels": object.get(f, "lv", [])}, l) |
	some p in sort({f.path | some f in fails; some l in f.lines; l.assertion == a})
	some f in fails
	f.path == p
	some l in f.lines
	l.assertion == a
]} if _reads_name(check.checks[i], check.items[1].as)

else := _for_with_said({"inputs": l.inputs, "msg": l.msg}, l) if l := _for_line_first(a, fails)

_for_line_first(a, fails) := ls[0] if ls := [l | some f in fails; some l in f.lines; l.assertion == a]

_reads_name(c, name) if {
	walk(c, [at, x])
	not _under_data(at)
	not _under_literal(c, at)
	_name_read(x, name)
}

_under_data(at) if {
	some k in at
	k in _check_argument_keys
}

_name_read(x, name) if {
	is_array(x)
	count(x) > 0
	x[0] == concat("", ["$", name])
}

_name_read(x, name) if {
	is_object(x)
	x.named_by == name
}

_for_item_name(check, p) := _input_name(array.concat([substring(p[0], 1, -1)], array.slice(p, 1, count(p)))) if p[0] in _for_alias_marks(check)

else := _failed_name(p, _for_dotted(check))

_for_read_name(check, p) := _steps_name(array.concat([substring(p[0], 1, -1)], array.slice(p, 1, count(p)))) if p[0] in _for_alias_marks(check)

else := _failed_read_name(p, _for_dotted(check))

_m_for_item_name(check, p) := _for_item_name(check, p) if p[0] in _for_alias_marks(check)

_m_for_item_name(check, p) := _m_item_name(p, _for_dotted(check)) if not p[0] in _for_alias_marks(check)

_for_verdict(item, w, judged, fails) := _walk_stop(w)[0].cause if {
	w.walked == set()
	count(_walk_stop(w)) > 0
} else := _walk_worst(fails) if {
	some j in judged
	j.failure != null
	"looked" in object.keys(j.failure)
} else := _walk_verdict(item.q, item.if_any == true, judged, fails)

_for_dotted(check) := _dotted_roots([item.path | some item in check.items])

_dotted_roots(paths) := {_dotted_root_name(p[0], count(paths)) |
	some p in paths
	is_array(p)
	_dotted_start(p[0])
}

_dotted_start(s) if {
	_string_literal(s)
	not startswith(s.literal, "$")
}

_dotted_start(s) if _lookup_start(s)

_dotted_root_name(s, n) := s.literal if {
	_string_literal(s)
} else := {"lookup": _path_name([s])} if {
	n == 1
} else := {"lookup": _path_name([s]), "key": k} if {
	[k] := _keys_in(object.get(_for_names, "ergo/subject", null), [s])
}

default _dotted_root(_, _) := false

_dotted_root(path, roots) if path[0] in roots

_failed_name(path, roots) := n if {
	count(path) == 1
	n := min({r.lookup | some r in roots; _lookup_root(r, path[0])})
} else := _input_name(path) if not _dotted_root(path, roots)

else := _with_dot(_input_name(path), true)

_lookup_root(r, _) if {
	is_object(r)
	not "key" in object.keys(r)
}

_lookup_root(r, k) if r.key == k

_failed_read_name(path, roots) := _item_read_name(path) if not _dotted_root(path, roots)

_failed_read_name(path, roots) := _with_dot(_item_read_name(path), true) if _dotted_root(path, roots)

_item_read_name(path) := _steps_name(path) if not _has_parents

_item_read_name(path) := _with_dot(_steps_name(path), _dot_kept(path)) if _has_parents

_for_failed(_, "satisfied", _) := []

_for_failed(check, cause, fails) := [_for_failed_row(check, f) |
	some p in sort({f.path | some f in fails; not object.get(f, "nothing_picked", false)})
	some f in fails
	f.path == p
	not object.get(f, "nothing_picked", false)
] if cause != "satisfied"

_for_failed_row(check, f) := object.union(object.union(_for_failed_base(check, f), _for_unchecked(check, object.get(f, "inner", []))), _for_failed_flags(f))

_for_failed_base(check, f) := {
	"path": _failed_name(f.path, _for_dotted(check)),
	"item": _failed_name(f.item, _for_dotted(check)),
	"cause": f.cause,
	"value": f.value,
	"failed_assertions": f.lines,
	"locations": _fail_locations(f),
	"said": _m_for_item_name(check, f.item),
	"bare": _m_rest_named(_m_for_item_name(check, f.item), f),
	"ergo/steps": f.path,
}

_for_failed_flags(f) := object.union(object.union(object.union(object.union({"msg": f.why | "why" in object.keys(f)}, {"raw": f.raw | "raw" in object.keys(f)}), {"hoisted": true | object.get(f, "hoisted", false) == true}), object.union({"whose_of": f.whose_of | "whose_of" in object.keys(f)}, object.union({"ergo/looked": f.looked | "looked" in object.keys(f)}, {"ergo/then": f.then | "then" in object.keys(f)}))), object.union(object.union(_fail_levels(f), {"ergo/sorted": f.sorted | "sorted" in object.keys(f)}), object.union({"wants": f.msg | object.get(f, "msg", "") == "an object"}, {"ergo/why_roots": f.why_roots | "why_roots" in object.keys(f)})))

_fail_levels(f) := {"ergo/levels": f.lv} if {
	"lv" in object.keys(f)
	f.lv != []
} else := {}

_for_unchecked(_, []) := {}

_for_unchecked(check, inner) := {"failed_items": [_for_unchecked_item(check, f) |
	some p in sort({f.path | some f in inner})
	some f in inner
	f.path == p
]} if inner != []

_for_unchecked_item(check, f) := object.union({"path": _for_unchecked_name(check, f, f.path), "item": _for_unchecked_name(check, f, f.item), "cause": f.cause, "value": f.value, "locations": _fail_locations(f), "msg": _m_rest_named(_for_unchecked_said(check, f), f), "text": _m_inner_text(check, f), "free": _m_inner_free(f), "ergo/steps": f.path}, object.union({"ergo/sorted": f.sorted | "sorted" in object.keys(f)}, {"wants": f.msg | object.get(f, "msg", "") == "an object"}))

_for_unchecked_name(check, f, p) := _input_name(check.items[1].path) if {
	p == f.path
	_for_second_field_list(check, f)
} else := _for_item_name(check, p)

_for_unchecked_said(check, f) := _input_name(check.items[1].path) if _for_second_field_list(check, f)

else := _m_for_item_name(check, f.path)

_for_second_field_list(check, f) if {
	p := check.items[1].path
	count(p) == 1
	_name_step(p[0])
	p[0].named_by in _for_aliases(check)
	count(f.path) == 1
	is_string(f.path[0])
}

_for_inputs(check, subj, names, item, w) := _merged_inputs([_for_input_of(t) | some t in ((_for_input_pairs(check, subj, names, item, w) | _for_listed_pairs(check, subj)) | _for_whose_pairs(check, subj))])

_for_pair(subj, path) := [n, v, l] if {
	n := _input_name(path)
	v := _value_at(subj, path)
	v != null
	l := _locations_of(subj, path)
} else := [_input_name(path), null, _locations_of(subj, path), _outcome_word(_input_state(subj, path))]

_for_key_pair(subj, f) := _for_key_marked_tuple(_key_path_input(subj, f)) if _long_key_field(f)

else := array.concat(t, ["unusable"]) if {
	t := _for_pair(subj, [f])
	count(t) == 3
	not is_string(t[1])
} else := _for_pair(subj, [f])

_long_key_field(f) if _name_path_step(f)

_long_key_field(f) if {
	is_object(f)
	_fk_steps(f) != []
}

_for_key_marked_tuple(i) := [i.name, i.value, i.locations, "unusable"] if {
	i.value != null
	not is_string(i.value)
} else := _for_tuple(i)

_for_tuple(i) := [i.name, i.value, i.locations] if i.value != null

else := [i.name, i.value, i.locations, o] if o := i["ergo/outcome"]

else := [i.name, i.value, i.locations]

_for_input_of(t) := {"name": t[0], "value": t[1], "locations": t[2]} if count(t) == 3

else := {"name": t[0], "value": t[1], "locations": t[2], "ergo/outcome": t[3]}

_for_whose_pairs(check, subj) := {[x[1].name, x[1].value, x[1].locations] |
	some item in check.items
	some x in _listed_reads(subj, object.get(item, "whose", []))
	x[1].value != []
} | {_for_tuple(i) |
	some item in check.items
	some i in _input_ref_inputs(object.get(item, "whose", []))
}

_for_listed_pairs(check, subj) := {[r.name, r.value, r.locations] |
	some c in check.checks
	not _walks(c)
	some p in _leaf_paths(c)
	_for_listed(subj, c, p)
	r := _rwalk(subj, p)
}

_for_listed(subj, c, p) if {
	_for_listed_right(c, p)
	not _named(p)
	_rwalks(subj, p)
}

_for_listed(subj, c, p) if {
	_for_listed_right(c, p)
	_list_start(p, subj)
	_rwalks(subj, p)
}

_for_listed(subj, c, p) if {
	_for_listed_right(c, p)
	is_string(p[0])
	_parent_name(p[0])
	_rwalks(subj, p)
}

_for_listed(subj, c, p) if {
	_for_listed_right(c, p)
	_part_start(p)
	_rwalks(subj, p)
}

_for_listed_right(c, p) if {
	_list_cmp(c)
	not _one_right(c)
	p == c.right
}

_for_input_pairs(check, subj, names, item, w) := (((((((((({object.get(w, "input", _for_list_input(item, w))} | _for_inner_pairs(check, subj, names, item, w)) | {_for_pair(subj, shown) |
	some c in check.checks
	not _walks(c)
	some p in _for_read_paths(c)
	not _for_listed(subj, c, p)
	shown := _before_names(p)
}) | {_for_pair(subj, shown) |
	some c in check.checks
	not _walks(c)
	some p in _for_read_paths(c)
	_starts_at_name(p)
	not p[0] in _for_alias_marks(check)
	not _for_listed(subj, c, p)
	shown := _before_later_names(p)
}) | {_for_tuple(i) |
	some c in check.checks
	some side in _derived_sides(c)
	not _tally_named(check, side)
	some i in _side_inputs(subj, side)
}) | {_for_tuple(i) |
	some c in check.checks
	some side in _derived_sides(c)
	_tally_named(check, side)
	some part in _tally_parts(side)
	some i in _tally_kept_inputs(check, subj, part)
}) | {_for_tuple(i) |
	some c in check.checks
	_walks(c)
	not _for_alias_path(check, c.path)
	some i in _for_walk_inputs(check, c, subj)
	not i in _named_inputs(subj, [p | some p in _walk_condition_paths(c); _for_alias_path(check, p)])
	not i.name in {c.field.name | some w in c.whose; some p in _condition_paths(w); _for_alias_path(check, p)}
}) | {_for_tuple(i) |
	some c in check.checks
	_walks(c)
	_for_alias_path(check, c.path)
	some i in array.concat(_conds_named_inputs_but(subj, array.concat([c.check], c.whose), {p | some p in _walk_condition_paths(c); _for_alias_path(check, p)}), _input_ref_inputs(array.concat([c.check], c.whose)))
}) | {_for_pair(subj, shown) |
	some c in check.checks
	_walks(c)
	shown := _before_alias_name(check, subj, c.path)
}) | {_for_tuple(i) |
	some c in check.checks
	_walks(c)
	some i in _named_inputs(subj, [shown | some p in _walk_condition_paths(c); shown := _before_alias_name(check, subj, p)])
}) | {_for_key_pair(subj, f) |
	some f in _for_key_fields(check)
}) | {_for_tuple(i) |
	some c in check.checks
	c.op in _right_ref_ops
	some i in _ref_inputs(object.remove(c, ["path"]))
}

_for_walk_inputs(check, c, subj) := xs if {
	parent := data.ergo_for_parent[check].inputs[c]
	xs := parent[[_walk_roots_on, _for_bound_reads(check, c, _for_names)]]
} else := _walk_read_row(c, subj).inputs

_for_read_paths(c) := array.concat(
	array.concat(_leaf_paths(c), [piece |
		some f in _compare_side_list
		_side_form(object.get(c, f, null)) == "join"
		some piece in c[f].join
		is_array(piece)
	]),
	[piece |
		not _params_not_an_object
		some f in _compare_side_list
		_side_form(object.get(c, f, null)) == "add"
		some piece in c[f].add
		is_array(piece)
	],
)

_for_alias_path(check, p) if p[0] in _for_alias_marks(check)

_for_alias_path(_, p) if _has_name_step(p)

_before_alias_name(check, subj, p) := shown if {
	_has_name_step(p)
	_starts_at_name(p)
	not p[0] in _for_alias_marks(check)
	shown := _before_later_names(p)
	not _through_list(subj, shown)
}

_before_alias_name(check, subj, p) := shown if {
	_has_name_step(p)
	not _starts_at_name(p)
	not p[0] in _for_alias_marks(check)
	shown := _before_names(p)
	not _through_list(subj, shown)
}

_through_list(subj, path) if {
	count(path) > 1
	some i in numbers.range(1, count(path) - 1)
	is_array(_value_at(subj, array.slice(path, 0, i)))
}

_for_key_fields(check) := (({_key_field(seg) |
	some item in check.items
	some seg in item.path
	_field_step(seg)
} | {f | some c in check.checks; some f in _key_fields(c)}) | {_key_field(seg) |
	some c in check.checks
	contains(json.marshal(c), "\\u0003")
	walk(c, [_, seg])
	_subject_keyed_step(seg)
}) | {_key_field(seg) |
	some c in check.checks
	_walks(c)
	walk(c.check, [_, seg])
	_field_step(seg)
}

_subject_keyed_step(seg) if {
	is_object(seg)
	is_string(object.get(seg, "named_by_field", null))
	startswith(seg.named_by_field, _subject_key)
}

_for_inner_pairs(check, _, _, _, _) := set() if count(check.items) == 1

_for_inner_pairs(check, subj, names, item, w) := {_for_inner_stopped(check, _for_inner_read([_for_list_name(check, check.items[1].path, walked), values, locations], inner))} if {
	count(check.items) == 2
	_for_from_first(check)
	dropped := _for_dropped(item, names, w)
	inner := [_for_walk(check.items[1], subj, _bound(names, item.as, e.v, _walk_at(w, e))) |
		some i, e in w.items
		not i in dropped
		wh := _for_whose(item, e, names)
		wh.undecided == []
		wh.kept
	]
	walked := {i | some iw in inner; some i in iw.walked}
	values := [_walk_value(e2.v, e2, iw) | some iw in inner; some e2 in iw.items]
	locations := [_walk_at(iw, e2) | some iw in inner; some e2 in iw.items]
}

_for_inner_pairs(check, subj, names, item, w) := {object.get(iw, "input", _for_inner_list_input(check, iw)) | some iw in inner} if {
	count(check.items) == 2
	not _for_from_first(check)
	_for_pick_reads_first(check)
	w.items != []
	dropped := _for_dropped(item, names, w)
	inner := [_for_walk(check.items[1], subj, _bound(names, item.as, e.v, _walk_at(w, e))) | some i, e in w.items; not i in dropped]
}

_for_inner_read(t, inner) := array.concat(t, [_worst_of({s | some s in stops})]) if {
	t[1] == []
	stops := [s | some iw in inner; s := _for_inner_end_stop(iw)]
	count(stops) == count(inner)
	stops != []
} else := t

_for_inner_end_stop(iw) := _stopped_list_outcome(iw.items, fails) if {
	object.get(iw, "members", false) == true
	fails := array.concat(iw.fails, _walk_stop(iw))
	every f in fails {
		object.get(f, "msg", "") == "an object"
	}
}

_for_inner_stopped(check, t) := [t[0], [], [], s] if {
	s := _ref_step_state(check.items[1].path)
} else := t

_for_inner_list_input(check, iw) := [_for_list_name(check, check.items[1].path, iw.walked), [], [], s] if {
	s := _ref_step_state(check.items[1].path)
} else := [_for_list_name(check, check.items[1].path, iw.walked), [], [], _walk_stop_state(_walk_stopped_at(iw.trail).v)] if iw.walked == set()

else := [_for_list_name(check, check.items[1].path, iw.walked), [_walk_value(e.v, e, iw) | some e in iw.items], _walk_locations(iw)]

_for_dropped(item, _, _) := set() if object.get(item, "distinct", false) != true

_for_dropped(item, names, w) := _for_copies(item, names, w).dropped if object.get(item, "distinct", false) == true

_for_copies(item, names, w) := _copies_of([[keys[i], i] | some i, e in w.items; wh := _for_whose(item, e, names); wh.kept; wh.undecided == []; not _walk_marked(e.v)]) if {
	vs := [e.v | some e in w.items]
	keys := _exact_keys(vs, json.marshal(vs))
}

_for_inner_pairs(check, subj, names, _, w) := {object.get(pw, "input", _for_inner_list_input(check, pw))} if {
	count(check.items) == 2
	not _for_from_first(check)
	_for_pick_reads_first(check)
	w.items == []
	pw := _for_plain_walk(check, subj, names)
}

_for_inner_pairs(check, subj, names, _, _) := {object.get(iw, "input", _for_inner_list_input(check, iw))} if {
	count(check.items) == 2
	not _for_from_first(check)
	not _for_pick_reads_first(check)
	iw := _for_walk(check.items[1], subj, names)
}

_tally_named(check, side) if {
	some p in _side_paths(side)
	_for_alias_path(check, p)
}

_tally_named(check, side) if {
	some t in _tally_parts(side)
	some c in array.concat(t.whose, object.get(t, ["kept", "whose"], []))
	some p in _condition_paths(c)
	_for_alias_path(check, p)
}

_tally_named(_, side) if {
	some t in _tally_parts(side)
	_tally_field_aliased(t)
}

_tally_field_aliased(t) if t.kept.path == t[_basic_form(t)]

_tally_shown_list(check, t, part) := t.listed if _tally_field_aliased(part)

else := t.listed if {
	some c in part.kept.whose
	some p in _condition_paths(c)
	_for_alias_path(check, p)
}

else := t

_tally_kept_inputs(check, subj, part) := _basic_inputs(subj, part) if not _tally_named(check, part)

_tally_kept_inputs(check, subj, part) := array.concat(
	array.concat(
		[_tally_list_input(_tally_shown_list(check, _tally(subj, part), part)) | not _for_alias_path(check, part[_basic_form(part)])],
		[{"name": _input_name(shown), "value": _value_at(subj, shown), "locations": _locations_of(subj, shown)} | shown := _before_alias_name(check, subj, part[_basic_form(part)])],
	),
	_merged_inputs(array.concat(
		array.concat(
			_conds_named_inputs_but(subj, whose, {p | some c in whose; some p in _condition_paths(c); _for_alias_path(check, p)}),
			_named_inputs(subj, [shown | some c in whose; some p in _condition_paths(c); shown := _before_alias_name(check, subj, p)]),
		),
		_input_ref_inputs(whose),
	)),
) if {
	_tally_named(check, part)
	whose := array.concat(part.whose, object.get(part, ["kept", "whose"], []))
}

_tally_parts(side) := [side] if _basic_form(side) in _tally_forms

_tally_parts(side) := [o | some o in side.add; _basic_form(o) in _tally_forms] if _side_form(side) == "add"

_for_list_name(check, path, walked) := substring(_walk_name(path, walked), 1, -1) if path[0] in _for_alias_marks(check)

_for_list_name(check, path, walked) := _walk_name(path, walked) if not path[0] in _for_alias_marks(check)

_starts_at_name(p) if {
	_off_subject(p)
	not _builtin(p)
}

_before_names(p) := p if {
	not _starts_at_name(p)
	not _has_item_name_step(p)
} else := array.slice(p, 0, i) if {
	not _starts_at_name(p)
	i := min([j | some j, step in p; _item_name_step(step)])
	i > 0
}

_has_item_name_step(p) if {
	some step in p
	_item_name_step(step)
}

_item_name_step(step) if {
	_name_step(step)
	not _parent_key_step(step)
}

_before_later_names(p) := array.slice(p, 0, min(array.concat([count(p)], [j | some j, step in p; j > 0; _name_step(step)])))

_has_name_step(p) if {
	is_array(p)
	some step in p
	_name_step(step)
}
