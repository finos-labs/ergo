package ergo

import rego.v1

_s_sentence_problems(parsed, pat) := ((((_s_base_problems(parsed) | _s_join_problems(parsed)) | _s_ignoring_problems(parsed)) | _s_that_of_problems(parsed)) | _s_key_problems_of(parsed, pat)) | _s_left_root_problems(parsed) if pat.ignoring

else := (((_s_base_problems(parsed) | _s_join_problems(parsed)) | _s_that_of_problems(parsed)) | _s_key_problems_of(parsed, pat)) | _s_left_root_problems(parsed)

_s_left_root_problems(parsed) := {_s_left_root_problem(left[0], left[1]) |
	walk(parsed, [at, conditions])
	count(at) > 0
	at[count(at) - 1] == "where"
	is_array(conditions)
	some condition in conditions
	is_object(condition)
	some left in _s_whose_lefts(condition)
	object.get(left[0], "start", null) in {"params", "input"}
}

_s_left_roots_of_a_from_shape(parsed, from_line) := _s_left_root_problems(parsed) if {
	not from_line
	not "assertions" in object.keys(parsed)
	not "items" in object.keys(parsed)
} else := set()

_s_whose_lefts(condition) := ({[condition.path, true] | is_object(condition.path)} | {[condition[q], false] |
	some q in {"every", "some"}
	is_object(condition[q])
}) | {[term[k], false] |
	some term in object.get(condition, "terms", [])
	is_object(term)
	some k in {"count", "sum", "elapsed_from", "elapsed_to"}
	is_object(term[k])
}

_s_left_root_problem(path, in_place) := concat("", [left, ` can't follow "whose", which reads a field of each item: put it on the right of the phrase`, _s_field_named_by_fix(path, left, in_place)]) if left := _s_as_written_text(path)

_s_field_named_by_fix(path, left, in_place) := concat("", [`, or write "field named by `, left, `" to read the field it names`]) if {
	in_place
	_s_reads_as_key(path)
} else := ""

_s_reads_as_key(path) if {
	count(path.steps) > 0
	object.get(path, "position", null) != "last"
	object.get(path, "from_last", false) != true
	every step in path.steps {
		_s_key_or_index(step)
	}
}

_s_key_or_index(step) if is_string(step)

_s_key_or_index(step) if object.keys(step) == {"index"}

_s_key_problems_of(parsed, pat) := _s_key_problems(parsed) if pat.keyed

else := set()

_s_key_problems(parsed) := _s_key_problems_in(parsed, [[at, node] |
	walk(parsed, [at, node])
	not "named_by" in at
	_s_key_node(node)
])

_s_key_node(node) if _s_named_by_step(node)

_s_key_node(node) if {
	is_object(node)
	is_array(object.get(node, "steps", null))
}

_s_key_problems_in(parsed, nodes) := ({concat("", ["named by ", _s_ref_text(_s_key_as_index(node).named_by), _s_each_tail(parsed, at), `: a key can't hold another "named by": `, _s_nested_fix(parsed)]) |
	some [at, node] in nodes
	_s_named_by_step(node)
	some k in node.named_by.steps
	_s_named_by_step(k)
} | {concat("", ["named by ", _s_ref_text(last.named_by), " named by each of ", _s_path_text(parsed.named_by_each_of, "right"), `: a key can't hold another "named by": `, _s_nested_fix(parsed)]) |
	is_object(object.get(parsed, "named_by_each_of", null))
	steps := object.get(parsed.path, "steps", [])
	last := steps[max({i | some i, s in steps; not _s_position_step(s)})]
	_s_named_by_step(last)
	every k in last.named_by.steps {
		not _s_named_by_step(k)
	}
}) | {concat("", [_s_as_written_text(_s_unpicked_key_path(at, node)), ": nothing can follow [", _s_ref_text(s.named_by), "], which looks up a key: name the lookup as a part or on a for line"]) |
	some [at, node] in nodes
	steps := object.get(node, "steps", null)
	is_array(steps)
	some i, s in steps
	_s_bracket_step(s)
	_s_followed_step(node, i)
}

_s_position_step(s) if {
	is_object(s)
	is_number(object.get(s, "index", null))
}

_s_each_tail(parsed, at) := concat("", [" named by each of ", _s_path_text(parsed.named_by_each_of, "right")]) if {
	is_object(object.get(parsed, "named_by_each_of", null))
	at == ["path", "steps", count(parsed.path.steps) - 1]
} else := ""

_s_unpicked_key_path(at, node) := object.remove(node, ["position", "from_last"]) if {
	count(at) > 0
	at[count(at) - 1] == "pick"
} else := node

_s_followed_step(node, i) if i + 1 < count(node.steps)

_s_followed_step(node, i) if {
	i + 1 == count(node.steps)
	object.get(node, "bracketed", false) == true
}

_s_nested_keys(parsed) := {node.named_by |
	walk(parsed, [_, node])
	_s_named_by_step(node)
	some k in node.named_by.steps
	_s_named_by_step(k)
}

_s_nested_fix(parsed) := "name the first lookup as a subject, and start this line at its name" if {
	"path" in object.keys(parsed)
	not "assertions" in object.keys(parsed)
	not "items" in object.keys(parsed)
} else := `name the first lookup on a for line, like "for: … named by … as x"`

_s_that_of_problems(parsed) := {"a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line" |
	some a in object.get(parsed, "assertions", [])
	some node in _s_kept_places(a)
	some c in object.get(node, "field_of_where", [])
	_s_holds_of(c)
}

_s_kept_places(a) := [a, a.terms[0]] if _s_kept_term(a)

else := [a]

_s_ignoring_problems(parsed) := (({concat("", [`"ignoring surrounding spaces and case" is written "ignoring case and surrounding spaces"`]) |
	some node in _s_nodes(parsed)
	is_object(node)
	object.get(node, "ignoring", "") == "surrounding spaces and case"
} | {concat("", [`"`, _s_ignoring_op(node), `" can't take "ignoring `, node.ignoring, `"`]) |
	some node in _s_nodes(parsed)
	_s_ignoring_node(node)
	not _s_takes_ignoring(node)
}) | {concat("", [`"`, _s_ignoring_list_op[node.op], `" can't take "ignoring `, node.ignoring, `" yet`]) |
	some node in _s_nodes(parsed)
	_s_ignoring_node(node)
	_s_ignoring_long_list_path(node)
}) | {_s_ignoring_flaw(holder, node) |
	some holder in _s_nodes(parsed)
	is_object(holder)
	node := object.get(holder, "phrase", null)
	_s_ignoring_node(node)
	_s_takes_ignoring(node)
	not _s_ignoring_long_list_path(node)
}

_s_ignoring_node(node) if {
	is_object(node)
	"op" in object.keys(node)
	is_string(object.get(node, "ignoring", null))
}

_s_takes_ignoring(node) if {
	node.op in {"is", "is not"}
	not "within" in object.keys(node)
}

_s_takes_ignoring(node) if node.op in _s_text_phrase_ops

_s_text_phrase_ops := {
	"is one of", "is not one of",
	"contains", "does not contain", "contains all of", "contains none of", "contains some of", "does not contain all of",
	"starts with", "ends with", "does not start with", "does not end with",
	"is alphabetically before", "is alphabetically after", "is alphabetically on or before", "is alphabetically on or after",
}

_s_ignoring_list_op := {
	"is one of": "is in",
	"is not one of": "is not in",
	"contains all of": "contains all of",
	"contains none of": "contains none of",
	"contains some of": "contains some of",
	"does not contain all of": "does not contain all of",
}

_s_ignoring_long_list_path(node) if {
	node.op in object.keys(_s_ignoring_list_op)
	count(node.path.steps) + count([1 | "position" in object.keys(node.path)]) > 1
}

_s_ignoring_op(node) := "within" if "within" in object.keys(node)

else := node.op

_s_ignoring_flaw(holder, node) := concat("", [`"ignoring `, node.ignoring, `" can't follow a "count of", a "sum of" or a "plus"`]) if {
	"terms" in object.keys(holder)
} else := concat("", [`"ignoring `, node.ignoring, `" takes text`]) if {
	_s_not_text_written(node)
} else := concat("", [`"ignoring `, node.ignoring, `" can't take a "count of", a "sum of" or a "plus"`]) if {
	terms := object.get(node, "terms", [])
	terms != []
	not _s_one_path(terms)
}

_s_not_text_written(node) if {
	"value" in object.keys(node)
	not is_string(node.value)
}

_s_not_text_written(node) if {
	some v in object.get(node, "values", [])
	not is_string(v)
}

_s_join_problems(parsed) := set() if not _s_joins(parsed)

_s_join_problems(parsed) := _s_join_flaws([node |
	_s_joins(parsed)
	some node in _s_nodes(parsed)
	is_object(node)
	_s_has_join(node)
])

_s_joins(x) if contains(json.marshal(x), `"join":`)

_s_has_join(node) if "join" in object.keys(node)

_s_has_join(node) if {
	"terms" in object.keys(node)
	"phrase" in object.keys(node)
	"join" in object.keys(node.phrase)
}

_s_join_flaws(nodes) := ((({`"followed by" takes text` |
	some node in nodes
	some piece in object.get(node, "join", [])
	"value" in object.keys(piece)
	not is_string(piece.value)
} | {`"followed by" can't take a "count of", a "sum of" or a "plus"` |
	some node in nodes
	some piece in object.get(node, "join", [])
	"terms" in object.keys(piece)
	not _s_one_path(piece.terms)
}) | {concat("", [`"`, node.op, `" can't take "followed by"`]) |
	some node in nodes
	"join" in object.keys(node)
	node.op in object.keys(_s_takes)
}) | {`"within" can't take "followed by"` |
	some node in nodes
	"join" in object.keys(node)
	"within" in object.keys(node)
}) | {`"followed by" can't follow a "count of", a "sum of" or a "plus"` |
	some node in nodes
	"terms" in object.keys(node)
	"join" in object.keys(object.get(node, "phrase", {}))
}

_s_text_names(text) := {concat("", ["unknown name ", m[1]]) |
	some m in regex.find_all_string_submatch_n(concat("", [_s_patterns.strings, `|(?:^|[ ,\[])(\$[A-Za-z_]\w*)`]), text, -1)
	not m[1] in {"", "$params", "$input"}
} if contains(text, "$")

else := set()

_s_base_problems(parsed) := ((((((((((((((((((({concat("", [`"`, node.bare_word, `" is a word of the grammar: write ".`, node.bare_word, `"`]) |
	some node in nodes
	is_object(node)
	"bare_word" in object.keys(node)
} | {`"field named by" isn't supported yet here` |
	some at in _s_field_named_by_places(parsed)
	not _s_subject_field_lookup(parsed, at)
	not _s_elapsed_field_lookup(parsed, at)
	not _s_joined_field_lookup(parsed, at)
}) | {"\"distinct\" can't go with \"every member of\"" |
	some node in nodes
	is_object(node)
	object.get(node, "member", false) == true
	object.get(node, "distinct", false) == true
	some k in {"every", "some", "count", "sum"}
	is_object(object.get(node, k, null))
}) | {concat("", [node.bad_name, " can't be an alias"]) |
	some node in nodes
	is_object(node)
	"bad_name" in object.keys(node)
	not node in _s_nested_keys(parsed)
}) | {concat("", [node.as, " can't be an alias"]) |
	some node in nodes
	is_object(node)
	_s_bad_name(object.get(node, "as", ""))
}) | {concat("", [name, " is given twice"]) |
	some i, item in object.get(parsed, "items", [])
	name := item.as
	parsed.items[j].as == name
	j < i
}) | _s_pick_problems(parsed)) | {`"if any" can't go with "some"` |
	some node in nodes
	is_object(node)
	"some" in object.keys(node)
	object.get(node, "if_any", false) == true
}) | {concat("", [`a "`, _s_place_word(node), `" goes after "every", "some", "count of" or "sum of"`]) |
	some node in nodes
	node != parsed
	is_object(node)
	"where" in object.keys(node)
	object.keys(node) & _item_quantifier_keys == set()
	not _s_derived_term(object.get(node, "terms", [null])[count(object.get(node, "terms", [null])) - 1])
}) | {concat("", [`"`, node.phrase.op, `" can't follow a "count of", a "sum of" or a "plus"`]) |
	some node in nodes
	is_object(node)
	"terms" in object.keys(node)
	not node.phrase.op in {"is", "is not", "is at least", "is at most", "is more than", "is less than", "is between", "is not between"}
}) | {"a number can't start a sentence" |
	some node in nodes
	is_object(node)
	node.terms == [node.terms[0]]
	is_number(node.terms[0])
}) | {"min above max" |
	some node in nodes
	is_object(node)
	node.op in _between_phrases
	is_number(node.min)
	is_number(node.max)
	node.min > node.max
}) | {concat("", [node.bad_index, " can't be a list position"]) |
	some node in nodes
	is_object(node)
	"bad_index" in object.keys(node)
}) | {concat("", [_s_number_problem(object.get(node, "too_long", false)), node.out_of_range]) |
	some node in nodes
	is_object(node)
	"out_of_range" in object.keys(node)
}) | {concat("", ["invalid pattern ", _json_text(v)]) |
	some node in nodes
	is_object(node)
	node.op in _matches_phrases
	some v in object.get(node, "values", [])
	not is_object(v)
	not _re2_pattern(v)
}) | {`"is not null" is written "exists"` |
	some node in nodes
	is_object(node)
	node.op == "is not"
	"value" in object.keys(node)
	node.value == null
}) | {concat("", [`"`, node.op, `" takes text`]) |
	some node in nodes
	is_object(node)
	node.op in _s_text_ops
	"value" in object.keys(node)
	not is_string(node.value)
}) | {concat("", [`"`, node.op, `" takes `, _s_takes[node.op]]) |
	some node in nodes
	is_object(node)
	node.op in object.keys(_s_takes)
	"value" in object.keys(node)
	not _s_takes_value(node.op, node.value)
}) | {concat("", [`"`, node.phrase.op, `" after "every" or "some" would check each item of the last list, not the list: put the walk on a for line`]) |
	some node in nodes
	is_object(node)
	object.keys(node) & _quantifier_keys != set()
	node.phrase.op in {"contains", "does not contain", "contains all of", "contains none of", "contains some of", "does not contain all of"}
}) | {`"within" only compares numbers` |
	some node in nodes
	is_object(node)
	"within" in object.keys(node)
	"value" in object.keys(node)
	not is_number(node.value)
}) | {`"within" needs a number of 0 or more` |
	some node in nodes
	is_object(node)
	is_number(node.within)
	node.within < 0
} if nodes := _s_nodes(parsed)

_s_derived_term(t) if {
	is_object(t)
	object.keys(t) & _term_tally_keys != set()
}

_s_bad_name(name) if _s_word(name)

_s_bad_name(name) if name in _reserved_names

_s_nodes(x) := {y | walk(x, [_, y])}

_s_text_ops := {"starts with", "ends with", "does not start with", "does not end with", "is alphabetically before", "is alphabetically after", "is alphabetically on or before", "is alphabetically on or after"}

_s_self_ops := {"is", "is not", "is at least", "is at most", "is more than", "is less than", "is before", "is after", "is on or after", "is on or before"} | _s_text_ops

_s_self_term(node) := node.phrase.terms[0] if {
	node.phrase.op in _s_self_ops
	count(node.phrase.terms) == 1
	is_object(node.phrase.terms[0])
	"steps" in object.keys(node.phrase.terms[0])
}

_s_self_compared(node) if {
	is_object(node.path)
	object.remove(node.path, _term_mark_keys) == object.remove(_s_self_term(node), _term_mark_keys)
}

_s_self_problems(assertions) := ({concat("", [_s_path_text(a.path, "left"), " is compared with itself"]) |
	some a in assertions
	_s_self_compared(a)
} | _s_whose_self_problems(assertions)) | _s_sum_whose_problems(assertions)

_s_sum_whose_problems(assertions) := {concat("", ["whose ", names[0], `: "sum of" adds up numbers, which have no fields: to keep numbers by their value, write "that" instead of "whose"`]) |
	some a in assertions
	_s_sums(a)
	names := [n | some c in object.get(a, "where", []); not _s_that(c); some n in _s_focus_names(c)]
	count(names) > 0
} | {concat("", ["that ", names[0], ": \"sum of\" adds up numbers, which have no fields, so ", names[0], " can't be read from one: to read the subject's ", names[0], ", write ", _s_marked_example(names[0])]) |
	some a in assertions
	some conds in _s_sum_thats(a)
	names := [n | some c in conds; _s_that(c); some n in _s_focus_names(c)]
	count(names) > 0
}

_s_sum_thats(a) := [object.get(a, "where", [])] if _s_sums(a)

else := [object.get(t, "field_of_where", [])] if {
	terms := object.get(a, "terms", [])
	count(terms) == 1
	t := terms[0]
	is_object(t)
	"sum" in object.keys(t)
	"field_of" in object.keys(t)
}

_s_sums(a) if {
	terms := object.get(a, "terms", [])
	count(terms) > 0
	is_object(terms[count(terms) - 1])
	"sum" in object.keys(terms[count(terms) - 1])
	not "field_of" in object.keys(terms[count(terms) - 1])
}

_s_focus_names(c) := array.concat(
	array.concat(
		[_s_unmarked_text(c.path) | is_object(object.get(c, "path", null)); not _s_that(c); not "start" in object.keys(c.path)],
		[_s_unmarked_text(t[k]) | some t in object.get(c, "terms", []); is_object(t); some k in _term_keys; is_object(object.get(t, k, null)); not "start" in object.keys(t[k])],
	),
	array.concat(
		[_s_unmarked_text(p) | some p in _s_cond_right_paths(c.phrase); _s_focus_read(p)],
		[_s_unmarked_text(object.union(s.named_by, {"steps": array.slice(s.named_by.steps, 0, 1)})) |
			some p in _s_cond_paths(c)
			some s in object.get(p, "steps", [])
			is_object(s)
			is_object(object.get(s, "named_by", null))
			_s_focus_read(s.named_by)
			not _s_named_key(s.named_by, object.get(c, "names", set()))
		],
	),
)

_s_named_key(key, names) if {
	is_array(object.get(key, "steps", null))
	key.steps[0] in names
	object.get(key, "dot", false) != true
}

_s_cond_paths(c) := array.concat(
	array.concat(
		[c.path | is_object(object.get(c, "path", null))],
		[t[k] | some t in object.get(c, "terms", []); is_object(t); some k in _term_keys; is_object(object.get(t, k, null))],
	),
	_s_cond_right_paths(object.get(c, "phrase", {})),
)

_s_cond_right_paths(ph) := array.concat(array.concat(_s_cond_step_terms(ph), _s_cond_count_terms(ph)), _s_cond_own_path(ph))

_s_cond_step_terms(ph) := [t | some t in object.get(ph, "terms", []); is_object(t); "steps" in object.keys(t)]

_s_cond_count_terms(ph) := [t[k] | some t in object.get(ph, "terms", []); is_object(t); some k in _term_keys; is_object(object.get(t, k, null))]

_s_cond_own_path(ph) := [ph.path | is_object(object.get(ph, "path", null))]

_s_focus_read(p) if {
	not "start" in object.keys(p)
	not _s_itself(p)
	object.get(p, "alias", false) != true
	object.get(p, "part", false) != true
}

_s_unmarked_text(p) := _s_path_text(object.remove(p, ["dot", "field", "own", "part", "alias"]), "left")

_s_whose_self_problems(holders) := {concat("", [_s_unmarked_text(w.path), " is compared with itself, because in a \"whose\" it's read from the item", _s_whose_advice(w)]) |
	some h in holders
	some w in object.get(h, "where", [])
	is_object(w)
	_s_self_compared(w)
}

_s_whose_advice(w) := concat("", [": to read the subject's ", _s_unmarked_text(w.path), ", write ", _s_marked_example(_s_unmarked_text(w.path))])

_s_subject_mark := "\u0001"

_s_marked_example(path) := concat("", [`"`, _s_subject_mark, trim_prefix(_quoted_text(concat("", [".", path])), `"`)])

_s_marked(p, names, own) := object.union(p, {"field": true, "own": own}) if {
	_s_markable(p, names.all)
	_s_own_field(p, names.all, own)
} else := object.union(p, {"alias": true}) if {
	_s_markable(p, names.for)
	object.get(p, "dot", false) != true
} else := object.union(p, {"part": true}) if {
	own == false
	_s_markable(p, names.all)
	object.get(p, "dot", false) != true
} else := p

_s_markable(p, keys) if {
	is_object(p)
	not _s_itself(p)
	is_array(p.steps)
	not "start" in object.keys(p)
	p.steps[0] in keys
}

_s_own_field(p, aliases, true) if p.steps[0] in aliases

_s_own_field(p, _, _) if object.get(p, "dot", false) == true

_s_marked_term(t, names) := object.union(t, {f: _s_marked(t[f], names, false) |
	some f in _term_keys
	f in object.keys(t)
}) if {
	is_object(t)
	not "steps" in object.keys(t)
} else := _s_marked(t, names, false)

_s_marked_phrase(ph, names) := object.union(ph, {"terms": [_s_marked_term(t, names) | some t in ph.terms]}) if is_array(object.get(ph, "terms", null))

else := object.union(ph, {"path": _s_marked(ph.path, names, false)}) if is_object(object.get(ph, "path", null))

else := ph

_s_marked_cond(c, names) := object.union(c, {"path": _s_marked(c.path, names, true), "phrase": _s_marked_phrase(c.phrase, names), "names": names.all}) if "path" in object.keys(c)

else := object.union(c, {"terms": [_s_own_term(t, names) | some t in c.terms], "phrase": _s_marked_phrase(c.phrase, names), "names": names.all})

_s_own_term(t, names) := object.union(t, {f: _s_marked(t[f], names, true) |
	some f in _term_keys
	f in object.keys(t)
})

_s_aliased(a, names) := object.union(object.union(a, {k: _s_marked(a[k], names, false) | some k in _path_quantifier_keys; k in object.keys(a)}), object.union(
	{"phrase": _s_marked_phrase(a.phrase, names)},
	object.union(
		{"terms": [_s_marked_kept_term(t, names) | some t in a.terms] | is_array(object.get(a, "terms", null))},
		object.union(
			{"where": [_s_marked_cond(c, names) | some c in a.where] | is_array(object.get(a, "where", null))},
			{"field_of": _s_aliased_field_of(a.field_of, names) | is_object(object.get(a, "field_of", null))},
		),
	),
))

_s_aliased_field_of(p, names) := object.union(p, {"alias": true}) if {
	_s_markable(p, names.for)
	object.get(p, "dot", false) != true
} else := p

_s_marked_kept_term(t, names) := object.union(_s_marked_term(t, names), object.union(
	{"field_of_where": [_s_marked_cond(c, names) | some c in t.field_of_where] | is_array(object.get(t, "field_of_where", null))},
	{"field_of": _s_aliased_field_of(t.field_of, names) | is_object(object.get(t, "field_of", null))},
)) if is_object(t)

else := _s_marked_term(t, names)

_s_names(aliases, parts) := {"for": aliases, "all": (aliases | parts)}

_s_aliased_item(item, names) := object.union(object.union(item, {q: _s_marked(item[q], names, false) | some q in _item_quantifier_keys; q in object.keys(item)}), {"where": [_s_marked_cond(c, names) | some c in item.where] | is_array(object.get(item, "where", null))})

_s_problems(text, pat, from_line) := [concat("", ["unclosed quote at column ", _json_text(count(closed) + 1)])] if {
	closed := regex.find_all_string_submatch_n(pat.quotes, text, 1)[0][0]
	count(closed) < count(text)
} else := invalid if {
	tokens := [m[0] | some m in regex.find_all_string_submatch_n(concat("", [pat.strings, `|[^"']+`]), text, -1)]
	invalid := [concat("", ["invalid string at column ", _json_text(count(concat("", array.slice(tokens, 0, i))) + 1)]) |
		some i, token in tokens
		regex.match(`^["']`, token)
		not regex.match(pat.string, token)
	]
	count(invalid) > 0
} else := sort(problems) if {
	parsed := _s_parsed_anyway(text, pat)
	problems := (_s_sentence_problems(parsed, pat) - _s_left_roots_of_a_from_shape(parsed, from_line)) | _s_text_names(text)
	count(problems) > 0
} else := ["two quantifiers in one sentence: put them on a for line"] if {
	regex.match(`^(?:every|some) +\S+ +(?:every|some) `, text)
} else := [`"within" needs a number after it`] if {
	regex.match(` within$`, text)
} else := ["doesn't parse"] if {
	regex.match(`(?: named +by +|\[)\$(?:params|input)(?:[^.A-Za-z0-9_]|$)`, text)
} else := [concat("", ["nothing after the path at column ", _json_text(count(text) + 1), `: expected a phrase, like "is" or "exists"`])] if {
	regex.match(pat.quantified_path, text)
} else := sort(((_s_sentence_problems({"assertions": [pick]}, pat) | _s_text_names(text)) | {_s_pick_place})) if {
	pick := _s_pick_field_in(text, pat)
} else := [_s_bare_and] if {
	_s_bare_and_in(text, pat)
} else := [_s_distinct_misplaced] if {
	_s_distinct_misplaced_in(text, pat)
} else := ["doesn't parse"]

_s_pick_place := `a pick goes on a for line, like "for: first of items whose ok is true as x"`

_s_pick_start(text) if startswith(text, "first ")

_s_pick_start(text) if startswith(text, "last ")

_s_pick_start(text) if substring(text, 0, 5) == "item "

_s_pick_field_in(text, pat) := a if {
	_s_pick_start(text)
	m := regex.find_all_string_submatch_n(`^(?:first|last|item +[1-9][0-9]*(?: +from +last)?) +of +(\S.*)$`, text, 1)[0]
	a := _s_assertion_of(concat(" ", ["every", m[1]]), pat)
	"field_of" in object.keys(a)
	"where" in object.keys(a)
}

_s_distinct_misplaced := "\"distinct\" goes after \"every\", \"some\", \"count of\" or \"sum of\""

_s_distinct_misplaced_in(text, pat) if {
	tokens := [m[0] | some m in regex.find_all_string_submatch_n(concat("", [`(?:`, pat.strings, `|[^ ])+`]), trim_space(text), -1)]
	some i, word in tokens
	word == "distinct"
	i > 0
	i + 1 < count(tokens)
	not _s_distinct_after(array.slice(tokens, max([0, i - 2]), i))
}

_s_distinct_after(before) if before[count(before) - 1] in _quantifier_words

_s_distinct_after(before) if {
	count(before) == 2
	before[0] in _term_tally_keys
	before[1] == "of"
}

_s_bare_and := "a condition after \"and\" starts with \"whose\" or \"that\""

_s_bare_and_in(text, pat) if {
	tokens := [m[0] | some m in regex.find_all_string_submatch_n(concat("", [`(?:`, pat.strings, `|[^ ])+`]), trim_space(text), -1)]
	some i, word in tokens
	word in {"whose", "that"}
	some j, token in tokens
	j > i
	token == "and"
	before := array.slice(tokens, 0, j)
	count([1 | some t in before; t == "between"]) <= count([1 | some t in before; t == "and"])
	next := tokens[j + 1]
	not next in {"whose", "that", "every", "some", "count", "sum", "first", "last", "item"}
	not regex.match(`^["'$0-9-]`, next)
}

_s_parsed_anyway(text, pat) := {"assertions": assertions} if {
	pieces := _s_assertion_pieces(text, pat)
	assertions := [_s_assertion_of(a, pat) | some a in pieces]
	count(assertions) == count(pieces)
	count(pieces) > 0
} else := {"items": items} if {
	pieces := _s_pieces(pat.for_items, text)
	items := [_s_for_item_of(a, pat) | some a in pieces]
	count(items) == count(pieces)
	count(pieces) in {1, 2}
} else := _s_from_plain(text, pat)

_s_number_problem(false) := "number out of range: "

_s_number_problem(true) := concat("", [_too_long_problem, ": "])

_s_subject_field_lookup(_, ["assertions", _, "path"])

_s_subject_field_lookup(parsed, ["assertions", i, "phrase", "terms", 0]) if {
	"path" in object.keys(parsed.assertions[i])
	count(parsed.assertions[i].phrase.terms) == 1
}

_s_subject_field_lookup(parsed, ["assertions", i, "phrase", "path"]) if "path" in object.keys(parsed.assertions[i])

_s_subject_field_lookup(parsed, ["assertions", i, q]) if {
	q in {"every", "some"}
	not "field_of" in object.keys(parsed.assertions[i])
}

_s_subject_field_lookup(parsed, ["assertions", i, "terms", t, d]) if {
	d in {"count", "sum"}
	not "field_of" in object.keys(parsed.assertions[i])
	not "field_of" in object.keys(parsed.assertions[i].terms[t])
}

_s_subject_field_lookup(parsed, ["assertions", i, "terms", t]) if {
	count(parsed.assertions[i].terms) > 1
	not "field_of" in object.keys(parsed.assertions[i])
	_s_path_term(parsed.assertions[i].terms[t])
}

_s_subject_field_lookup(parsed, ["assertions", i, "phrase", "terms", 0]) if {
	count(parsed.assertions[i].phrase.terms) == 1
	_s_compared_on_the_subject(parsed.assertions[i])
}

_s_subject_field_lookup(parsed, ["assertions", i, "phrase", "terms", t]) if {
	count(parsed.assertions[i].phrase.terms) > 1
	_s_path_term(parsed.assertions[i].phrase.terms[t])
	_s_right_on_the_subject(parsed.assertions[i])
}

_s_subject_field_lookup(parsed, ["assertions", i, "phrase", "terms", _, d]) if {
	d in {"count", "sum"}
	_s_right_on_the_subject(parsed.assertions[i])
}

_s_path_term(term) if object.get(term, "field_named_by", false) == true

_s_right_on_the_subject(sentence) if "path" in object.keys(sentence)

_s_right_on_the_subject(sentence) if _s_compared_on_the_subject(sentence)

_s_subject_field_lookup(parsed, ["assertions", i, "phrase", "path"]) if _s_compared_on_the_subject(parsed.assertions[i])

_s_subject_field_lookup(parsed, ["where", j, "phrase", "terms", 0]) if {
	"path" in object.keys(parsed)
	count(parsed.where[j].phrase.terms) == 1
	_s_compared_on_the_subject(parsed.where[j])
}

_s_subject_field_lookup(parsed, ["where", j, "phrase", "path"]) if {
	"path" in object.keys(parsed)
	_s_compared_on_the_subject(parsed.where[j])
}

_s_compared_on_the_subject(sentence) if {
	some q in {"every", "some"}
	q in object.keys(sentence)
	not _s_field_of_a_list_whose(sentence, sentence)
}

_s_compared_on_the_subject(sentence) if {
	count(sentence.terms) == 1
	"elapsed_from" in object.keys(sentence.terms[0])
}

_s_compared_on_the_subject(sentence) if {
	count(sentence.terms) > 1
	not "field_of" in object.keys(sentence)
}

_s_compared_on_the_subject(sentence) if {
	count(sentence.terms) == 1
	some d in {"count", "sum"}
	d in object.keys(sentence.terms[0])
	not _s_field_of_a_list_whose(sentence.terms[0], sentence)
}

_s_field_of_a_list_whose(term, sentence) if {
	"field_of" in object.keys(term)
	count(object.get(sentence, "where", [])) > 0
}

_s_subject_field_lookup(_, ["items", _, q]) if q in {"every", "some", "pick", "sorted_by"}

_s_subject_field_lookup(_, ["path"])

_s_subject_field_lookup(_, ["named_by_each_of"])

_s_subject_field_lookup(parsed, at) if _s_whose_either_side(parsed, at)

_s_whose_left(parsed, ["assertions", i, "where", _, "path"]) if {
	terms := parsed.assertions[i].terms
	some d in {"count", "sum"}
	d in object.keys(terms[count(terms) - 1])
}

_s_whose_left(parsed, ["assertions", i, "where", _, "path"]) if {
	some q in {"every", "some"}
	q in object.keys(parsed.assertions[i])
}

_s_whose_left(_, ["items", _, "where", _, "path"])

_s_whose_left(parsed, ["where", _, "path"]) if "path" in object.keys(parsed)

_s_whose_right(parsed, ["assertions", i, "where", j, "phrase", "terms", 0]) if {
	_s_whose_left(parsed, ["assertions", i, "where", j, "path"])
	_s_one_term(parsed.assertions[i].where[j])
}

_s_whose_right(parsed, ["assertions", i, "where", j, "phrase", "path"]) if {
	_s_whose_left(parsed, ["assertions", i, "where", j, "path"])
	_s_whose_condition(parsed.assertions[i].where[j])
}

_s_whose_right(parsed, ["items", i, "where", j, "phrase", "terms", 0]) if _s_one_term(parsed.items[i].where[j])

_s_whose_right(parsed, ["items", i, "where", j, "phrase", "path"]) if _s_whose_condition(parsed.items[i].where[j])

_s_whose_right(parsed, ["where", j, "phrase", "terms", 0]) if {
	"path" in object.keys(parsed)
	_s_one_term(parsed.where[j])
	_s_plain_condition(parsed.where[j])
}

_s_whose_right(parsed, ["where", j, "phrase", "path"]) if {
	"path" in object.keys(parsed)
	_s_plain_condition(parsed.where[j])
}

_s_whose_either_side(parsed, at) if _s_whose_left(parsed, at)

_s_whose_either_side(parsed, at) if {
	n := count(at)
	at[n - 1] in {"count", "sum"}
	array.slice(at, n - 3, n - 1) == ["terms", 0]
	count(object.get(parsed, array.slice(at, 0, n - 2), [])) == 1
	_s_whose_left(parsed, array.concat(array.slice(at, 0, n - 3), ["path"]))
}

_s_whose_either_side(parsed, at) if {
	n := count(at)
	at[n - 1] in {"every", "some"}
	_s_whose_left(parsed, array.concat(array.slice(at, 0, n - 1), ["path"]))
}

_s_elapsed_field_lookup(parsed, at) if {
	n := count(at)
	at[n - 1] in {"elapsed_from", "elapsed_to"}
	_s_subject_field_lookup(parsed, array.slice(at, 0, n - 1))
}

_s_elapsed_field_lookup(parsed, at) if {
	n := count(at)
	at[n - 1] in {"elapsed_from", "elapsed_to"}
	array.slice(at, n - 3, n - 1) == ["terms", 0]
	sentence := object.get(parsed, array.slice(at, 0, n - 3), {})
	count(sentence.terms) == 1
	_s_elapsed_sentence_on_the_subject(parsed, array.slice(at, 0, n - 3))
}

_s_joined_field_lookup(parsed, at) if {
	n := count(at)
	at[n - 4] == "join"
	array.slice(at, n - 2, n) == ["terms", 0]
	count(object.get(parsed, array.slice(at, 0, n - 1), [])) == 1
	_s_subject_field_lookup(parsed, array.concat(array.slice(at, 0, n - 4), ["path"]))
}

_s_elapsed_sentence_on_the_subject(_, ["assertions", _])

_s_elapsed_sentence_on_the_subject(parsed, at) if _s_whose_left(parsed, array.concat(at, ["path"]))

_s_whose_either_side(parsed, at) if _s_whose_right(parsed, at)

_s_one_term(condition) if {
	count(condition.phrase.terms) == 1
	_s_whose_condition(condition)
}

_s_plain_condition(condition) if {
	not "every" in object.keys(condition)
	not "some" in object.keys(condition)
	_s_whose_condition(condition)
}

_s_whose_condition(condition) if not _s_that(condition)

_s_field_named_by_places(parsed) := {at |
	walk(parsed, [at, node])
	is_object(node)
	object.get(node, "field_named_by", false) == true
}
