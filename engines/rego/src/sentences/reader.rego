package ergo

import rego.v1

_assertion_kinds(kinds) if {
	every k in kinds {
		k == "assertion"
	}
}

_s_patterns := _s_pattern_set("", "()")

_s_key_patterns := object.union(_s_patterns, {"keyed": true})

_s_ignoring_words := `case(?: +and +surrounding +spaces)?|surrounding +spaces(?: +and +case)?`

_s_ignoring_patterns := object.union(
	_s_pattern_set(concat("", [`(?: +ignoring +(?:`, _s_ignoring_words, `))?`]), concat("", [`(?: +ignoring +(`, _s_ignoring_words, `))?`])),
	{"ignoring": concat("", [`^(.*\S) +ignoring +(`, _s_ignoring_words, `)$`])},
)

_s_ignoring_key_patterns := object.union(_s_ignoring_patterns, {"keyed": true})

_s_patterns_for(raw) := _s_ignoring_key_patterns if {
	contains(raw, "ignoring")
	_s_may_hold_a_key(raw)
} else := _s_ignoring_patterns if contains(raw, "ignoring")

else := _s_key_patterns if _s_may_hold_a_key(raw)

else := _s_patterns

_s_may_hold_a_key(raw) if contains(raw, "named ")

_s_may_hold_a_key(raw) if contains(raw, "[")

_s_pattern_set(tail, sort_tail) := {
	"assertions": concat("", [`(`, assertion, `)(?: +and +|$)`]),
	"assertion": concat("", [`^(?:(every|some) +(`, qpath, `)|(`, left, `))(?: +(`, conds, `))?(, +if +any,)? +(`, phrase, `)$`]),
	"for_items": concat("", [`(`, for_item, `)(?:, +|$)`]),
	"for_item": concat("", [`^(?:(every|some) +)?(`, qpath, `)(?: +(`, conds, `))?(?: +sorted +by +(`, path, `)( +alphabetically)?`, sort_tail, `)?(, +if +any,)? +as +(`, key, `)$`]),
	"from": concat("", [`^(`, qpath, `)(?: +named +by +each +of +(`, rpath, `))?(?: +(`, from_conds, `))?$`]),
	"from_conds": concat("", [`(`, from_cond, `)(?: +and +|$)`]),
	"from_cond": concat("", [`^(?:whose +(?:(every|some) +(`, qpath, `)(, +if +any,)?|(`, left, `)) +|that +)(`, phrase, `)$`]),
	"conds": concat("", [`(`, cond, `)(?: +and +|$)`]),
	"cond": concat("", [`^(?:whose +(`, left, `) +|that +)(`, phrase, `)$`]),
	"phrases": phrases,
	"kinds": object.union({kind[0]: concat("", [`^(?:`, kind[1], `)$`]) | some kind in kinds}, {"operand": concat("", [`^(?:`, joined, `)$`]), "operand_within": concat("", [`^(?:`, joined, `(?: +within +`, num, `)?)$`])}),
	"plain": concat("", [`^(`, path, `) +(\S.*)$`]),
	"quantified": concat("", [`^(every|some) +(`, qpath, `) +(\S.*)$`]),
	"path": concat("", [`^`, path, `$`]),
	"path_parts": concat("", [`^(?:(item +([1-9][0-9]*)( +from +last)?|first|last) +of +)?(`, start, `)((?:`, step, `)*)$`]),
	"steps": concat("", [`\.(`, key, `|`, dq, `)| +named +by +(`, kref, `)|\[(`, bref, `)\]|\[(`, dq, `)\]|\[(0|[1-9][0-9]*)\]`]),
	"ref": concat("", [`^(?:(item +([1-9][0-9]*)( +from +last)?|first|last) +of +)?(`, name, `|`, key, `)((?:\.(?:`, key, `|`, dq, `))*)$`]),
	"ref_keys": concat("", [`\.(`, key, `|`, dq, `)`]),
	"terms": concat("", [`(`, term, `)(?: +plus +|$)`]),
	"number": concat("", [`^`, num, `$`]),
	"derived": concat("", [`^(count|sum) +of +(`, qpath, `)$`]),
	"elapsed": concat("", [`^(seconds|minutes|hours|days|weeks) +elapsed +from +(`, path, `) +to +(`, path, `)$`]),
	"value": concat("", [`^`, value, `$`]),
	"values": concat("", [`^`, values, `$`]),
	"each_value": value,
	"range": concat("", [`^(`, num, `) +and +(`, num, `)$`]),
	"operand_within": concat("", [`^(`, joined, `)(?: +within +(`, num, `))?$`]),
	"join": concat("", [`^(`, single, `)((?:`, later, `)+)$`]),
	"join_rest": concat("", [` +followed +by +(`, value, `|`, rpath, `)`]),
	"quotes": `^(?:"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|[^"']+)*`,
	"strings": `"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'`,
	"string": concat("", [`^(?:`, dq, `|`, sq, `)$`]),
	"quantified_path": concat("", [`^(?:(?:every|some) +)?`, qpath, `$`]),
	"pieces": {"key": key, "dq": dq, "step": step, "path": path, "qpath": qpath, "left": left, "phrase": phrase, "conds": conds},
	"keyed": false,
} if {
	key := `[A-Za-z_][A-Za-z0-9_-]*`
	dq := `"(?:[^"\\\x00-\x1f]|\\["\\/bfnrt]|\\u[0-9a-fA-F]{4})*"`
	sq := `'(?:[^'\\\x00-\x1f]|\\[^\x00-\x1f])*'`
	num := `-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?`
	name := `\$[A-Za-z_]\w*`
	pos := `(?:item +[1-9][0-9]*(?: +from +last)?|first|last) +of +`
	kpos := concat("", [`(?:`, pos, `)?`])
	kref := concat("", [kpos, `(?:`, name, `(?:\.(?:`, key, `|`, dq, `))?|`, key, `)`])
	bref := concat("", [`(?:`, name, `|`, key, `)(?:\.(?:`, key, `|`, dq, `))*`])
	step := concat("", [`\.(?:`, key, `|`, dq, `)| +named +by +`, kpos, `(?:`, name, `|`, key, `)|\[(?:`, bref, `|`, dq, `|0|[1-9][0-9]*)\]`])
	start := concat("", [name, `|\.?(?:`, key, `|`, dq, `)`])
	rstart := concat("", [name, `|`, key, `|\.(?:`, key, `|`, dq, `)`])
	plain := concat("", [`(?:`, start, `)(?:`, step, `)*`])
	path := concat("", [`(?:`, pos, `)?`, plain])
	qpath := concat("", [`(?:distinct +)?(?:member +of +)?`, path])
	rpath := concat("", [`(?:`, pos, `)?(?:`, rstart, `)(?:`, step, `)*`])
	elapsed := concat("", [`(?:seconds|minutes|hours|days|weeks) +elapsed +from +`, path, ` +to +`, path])
	derived := concat("", [`(?:(?:count|sum) +of +`, qpath, `|`, elapsed, `)`])
	term := concat("", [`(?:`, derived, `|`, rpath, `|`, num, `)`])
	terms := concat("", [term, `(?: +plus +`, term, `)*`])
	left := concat("", [`(?:`, path, `|`, terms, `)`])
	value := concat("", [`(?:`, dq, `|`, sq, `|`, num, `|true|false|null)`])
	values := concat("", [value, `(?:, *`, value, `)*`])
	single := concat("", [`(?:`, num, `(?: +plus +`, term, `)+|`, value, `|(?:`, derived, `|`, rpath, `)(?: +plus +`, term, `)*)`])
	later := concat("", [` +followed +by +(?:`, value, `|`, rpath, `)`])
	bit := `(?:[^\s"'\\]|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\\.)+`
	roughly := concat("", [` +followed +by +(?:`, pos, `)?`, bit, `(?: +named +by +`, kpos, bit, `)*`])
	operand := single
	joined := concat("", [single, `(?:`, later, `)*`])
	list := concat("", [`(?:`, values, `|`, rpath, `)`])
	type := `(?:list|string|number|boolean|object|date +or +time|date|time)`
	phrases := [
		["is not one of", `is +not +(?:one +of|in) +`, list, "list"],
		["is one of", `is +(?:one +of|in) +`, list, "list"],
		["is a non-empty string", `is +(?:not +)?a +non-empty +string`, ``, "none", [["not", "is not a non-empty string"]]],
		["is a", `is +(?:not +)?an? +`, type, "type", [["not", "is not a"]]],
		["is not empty", `is +not +empty`, ``, "none"],
		["is empty", `is +empty`, ``, "none"],
		["does not exist", `does +not +exist`, ``, "none"],
		["exists", `exists`, ``, "none"],
		["contains all of", `(?:contains|does +not +contain) +all +of +`, list, "list", [["not", "does not contain all of"]]],
		["contains none of", `contains +(?:none|some) +of +`, list, "list", [["some", "contains some of"]]],
		["does not contain", `does +not +contain +`, operand, "operand"],
		["contains", `contains +`, operand, "operand"],
		["does not match", `does +not +match +`, list, "list"],
		["matches", `matches +`, list, "list"],
		["starts with", `(?:starts|does +not +start) +with +`, operand, "operand", [["not", "does not start with"]]],
		["ends with", `(?:ends|does +not +end) +with +`, operand, "operand", [["not", "does not end with"]]],
		["is alphabetically before", `is +alphabetically +(?:on +or +)?before +`, operand, "operand", [["on", "is alphabetically on or before"]]],
		["is alphabetically after", `is +alphabetically +(?:on +or +)?after +`, operand, "operand", [["on", "is alphabetically on or after"]]],
		["is at least", `is +at +least +`, operand, "operand"],
		["is at most", `is +at +most +`, operand, "operand"],
		["is more than", `is +more +than +`, operand, "operand"],
		["is less than", `is +less +than +`, operand, "operand"],
		["is between", `is +(?:not +)?between +`, concat("", [num, ` +and +`, num]), "range", [["not", "is not between"]]],
		["is on or after", `is +on +or +after +`, operand, "operand"],
		["is on or before", `is +on +or +before +`, operand, "operand"],
		["is before", `is +before +`, operand, "operand"],
		["is after", `is +after +`, operand, "operand"],
		["is not", `(?:is +not|does +not +equal) +`, concat("", [operand, `(?: +within +`, num, `)?`]), "operand_within"],
		["is", `(?:is +equal +to|equals|is) +`, concat("", [operand, `(?: +within +`, num, `)?`]), "operand_within"],
	]
	kinds := [
		["none", ``],
		["type", type],
		["range", concat("", [num, ` +and +`, num])],
		["list", list],
		["operand", operand],
		["operand_within", concat("", [operand, `(?:`, roughly, `)*(?: +within +`, num, `)?`])],
	]
	phrase := concat("", [`(?:`, concat("|", [concat("", [`(?:`, concat("|", [ph[1] | some ph in phrases; ph[3] == kind[0]]), `)`, kind[1]]) | some kind in kinds]), `)(?:`, roughly, `)*`, tail])
	cond := concat("", [`(?:whose +(?:`, derived, `|`, path, `) +|that +)(?:`, phrase, `)`])
	conds := concat("", [cond, `(?: +and +`, cond, `)*`])
	from_cond := concat("", [`(?:whose +(?:(?:every|some) +`, qpath, `(?:, +if +any,)?|(?:`, derived, `|`, path, `)) +|that +)(?:`, phrase, `)`])
	from_conds := concat("", [from_cond, `(?: +and +`, from_cond, `)*`])
	assertion := concat("", [`(?:(?:every|some) +`, qpath, `|`, left, `)(?: +`, conds, `)?(?:, +if +any,)? +(?:`, phrase, `)`])
	for_item := concat("", [`(?:(?:every|some) +)?`, qpath, `(?: +`, conds, `)?(?: +sorted +by +`, path, `(?: +alphabetically)?`, tail, `)?(?:, +if +any,)? +as +`, key])
}

_s_kept_patterns := _s_kept_pattern_set(_s_patterns.pieces)

_s_kept_ignoring_patterns := _s_kept_pattern_set(_s_ignoring_patterns.pieces)

_s_kept_patterns_for(pat) := _s_kept_ignoring_patterns if pat.ignoring

else := _s_kept_patterns

_s_kept_pattern_set(p) := {
	"assertions": concat("", [`((?:(?:every|some) +`, p.qpath, `|`, p.left, `|(?:every|some|count +of|sum +of) +`, field_of, `)(?: +`, p.conds, `)?(?:, +if +any,)? +(?:`, p.phrase, `))(?: +and +|$)`]),
	"assertions_field_of_first": concat("", [`((?:(?:every|some) +`, p.qpath, `|(?:every|some|count +of|sum +of) +`, field_of, `|`, p.left, `)(?: +`, p.conds, `)?(?:, +if +any,)? +(?:`, p.phrase, `))(?: +and +|$)`]),
	"assertion": concat("", [`^(every|some|count +of|sum +of) +(`, field_of, `)(?: +(`, p.conds, `))?(, +if +any,)? +(`, p.phrase, `)$`]),
	"field_of": concat("", [`^(?:(distinct) +)?(`, xpath, `)((?: +`, fronts, `)?) +of +(`, p.path, `)$`]),
} if {
	xpath := concat("", [`\.?(?:`, p.key, `|`, p.dq, `)(?:`, p.step, `)*`])
	fronts := concat("", [`that +(?:`, p.phrase, `)(?: +and +that +(?:`, p.phrase, `))*`])
	field_of := concat("", [`(?:distinct +)?`, xpath, `(?: +`, fronts, `)? +of +`, p.path])
}

_s_may_keep(text) if {
	contains(text, " of ")
	some word in ["every ", "some ", "count ", "sum "]
	contains(text, word)
}

_s_word(key) if key in _s_words

_s_word("ignoring")

_s_words := {
	"a", "after", "alphabetically", "an", "and", "as", "at", "before", "between", "count", "days", "distinct",
	"each", "empty", "equal", "every", "false", "field", "first", "hours", "in", "item", "last", "less", "minutes",
	"more", "named", "not", "null", "of", "on", "one", "or", "plus", "seconds", "some", "sorted",
	"sum", "that", "to", "true", "weeks", "whose", "within",
}

_s_assertion_pieces(text, pat) := pieces if {
	pieces := _s_pieces(pat.assertions, text)
} else := pieces if {
	_s_may_keep(text)
	pieces := _s_pieces(_s_kept_patterns_for(pat).assertions, text)
} else := _s_pieces(_s_kept_patterns_for(pat).assertions_field_of_first, text) if _s_may_keep(text)

_s_pieces(pattern, text) := [m[1] | some m in matches] if {
	matches := regex.find_all_string_submatch_n(pattern, text, -1)
	concat("", [m[0] | some m in matches]) == text
}

_sentence(raw) := {"assertions": [assertion]} if {
	pat := _s_patterns_for(raw)
	m := regex.find_all_string_submatch_n(pat.plain, trim_space(raw), 1)[0]
	assertion := {"path": _s_path_of(m[1], pat), "phrase": _s_phrase_of(m[2], pat)}
	count(_s_sentence_problems({"assertions": [assertion]}, pat)) == 0
	count(_s_text_names(trim_space(raw))) == 0
} else := {"assertions": [assertion]} if {
	pat := _s_patterns_for(raw)
	m := regex.find_all_string_submatch_n(pat.quantified, trim_space(raw), 1)[0]
	assertion := object.union({m[1]: _s_qpath_of(m[2], pat), "phrase": _s_phrase_of(m[3], pat)}, _s_list_words_of(m[2]))
	count(_s_sentence_problems({"assertions": [assertion]}, pat)) == 0
	count(_s_text_names(trim_space(raw))) == 0
} else := {"assertions": assertions} if {
	pat := _s_patterns_for(raw)
	text := trim_space(raw)
	pieces := _s_assertion_pieces(text, pat)
	assertions := [_s_assertion_of(a, pat) | some a in pieces]
	count(assertions) == count(pieces)
	count(pieces) > 0
	count(_s_sentence_problems({"assertions": assertions}, pat)) == 0
	count(_s_text_names(text)) == 0
} else := {"problems": _s_problems(trim_space(raw), _s_patterns_for(raw), false)}

_for_line(raw) := {"items": items} if {
	pat := _s_patterns_for(raw)
	text := trim_space(raw)
	pieces := _s_pieces(pat.for_items, text)
	items := [_s_for_item_of(a, pat) | some a in pieces]
	count(items) == count(pieces)
	count(pieces) in {1, 2}
	count(_s_sentence_problems({"items": items}, pat)) == 0
	count(_s_text_names(text)) == 0
} else := {"problems": sort(names)} if {
	pat := _s_patterns_for(raw)
	text := trim_space(raw)
	names := _s_text_names(text)
	count(names) > 0
	pieces := _s_pieces(pat.for_items, text)
	items := [_s_for_item_of(a, pat) | some a in pieces]
	count(items) == count(pieces)
	count(pieces) in {1, 2}
	count(_s_sentence_problems({"items": items}, pat)) == 0
} else := {"problems": sort(lefts | _s_text_names(text)), "parsed": {"items": items}} if {
	pat := _s_patterns_for(raw)
	text := trim_space(raw)
	pieces := _s_pieces(pat.for_items, text)
	items := [_s_for_item_of(a, pat) | some a in pieces]
	count(items) == count(pieces)
	count(pieces) in {1, 2}
	lefts := _s_left_root_problems({"items": items})
	count(lefts) > 0
	_s_sentence_problems({"items": items}, pat) == lefts
} else := {"problems": _for_line_problems(trim_space(raw), _s_patterns_for(raw))}

_for_line_problems(text, pat) := ["a for line holds two items at most"] if {
	pieces := _s_pieces(pat.for_items, text)
	count(pieces) > 2
	count([a | some a in pieces; _s_for_item_of(a, pat)]) == count(pieces)
} else := [`an item starts with "every", "some" or a position, like "last of"`] if {
	not regex.match(`^(?:every|some|first|last|item) `, text)
	not _s_looks_like_lookup(text)
} else := [`an item ends with "as" and a name, like "every pull_requests as pr"`] if {
	not regex.match(` as +[^ ,]+$`, text)
} else := _s_problems(text, pat, false)

_from_line(raw) := line if {
	pat := _s_patterns_for(raw)
	line := _s_from_of(trim_space(raw), pat)
	count(_s_sentence_problems(line, pat)) == 0
	count(_s_text_names(trim_space(raw))) == 0
} else := {"problems": sort(names), "parsed": line} if {
	pat := _s_patterns_for(raw)
	line := _s_from_of(trim_space(raw), pat)
	count(_s_sentence_problems(line, pat)) == 0
	names := _s_text_names(trim_space(raw))
	count(names) > 0
} else := {"problems": sort(own | _s_text_names(trim_space(raw))), "parsed": line} if {
	pat := _s_patterns_for(raw)
	line := _s_from_of(trim_space(raw), pat)
	own := _s_key_problems_of(line, pat) | _s_left_root_problems(line)
	count(own) > 0
	_s_sentence_problems(line, pat) == own
} else := {"problems": _from_problems(_s_after_every(trim_space(raw)), _s_patterns_for(raw))}

_from_problems(text, pat) := ["a condition after \"whose\" can't have a \"whose\" of its own"] if {
	_s_problems(text, pat, true) in [["doesn't parse"], [_s_bare_and]]
	regex.match(` +whose +(?:.* +and +whose +)?(?:(?:every|some) +|(?:count|sum) +of +)\S+ +whose +`, text)
} else := _s_problems(text, pat, true)

_s_pick_problems(parsed) := _s_pick_shape_problems(parsed) | _s_sort_ignoring_problems(parsed.items) if is_array(parsed.items)

else := _s_pick_shape_problems(parsed)

_s_sort_ignoring_problems(items) := {concat("", [`"sorted by" can't take "ignoring `, item.ignoring, `": to put text in order, write "sorted by `, _s_dotted_path_text(item.sorted_by), ` alphabetically ignoring `, item.ignoring, `"`]) |
	some item in items
	"ignoring" in object.keys(item)
	object.get(item, "alphabetically", false) != true
}

_s_dotted_path_text(p) := concat("", [".", t]) if {
	object.get(p, "dot", false) == true
	t := _s_path_text(p, "left")
	not startswith(t, ".")
} else := _s_path_text(p, "left")

_s_pick_shape_problems(parsed) := (((((({_s_distinct_misplaced |
	some item in object.get(parsed, "items", [])
	"pick" in object.keys(item)
	object.get(item, "distinct", false) == true
} | {`an item starts with "every", "some" or a position, like "last of"` |
	some item in object.get(parsed, "items", [])
	_s_starts_wrong(item)
}) | {`write the lookup with "named by", not brackets` |
	some item in object.get(parsed, "items", [])
	_s_bracket_lookup(item)
}) | {`"sorted by" goes after a position, like "last of", not after "every" or "some"` |
	some item in object.get(parsed, "items", [])
	"sorted_by" in object.keys(item)
	not "pick" in object.keys(item)
}) | {"\"if any\" can't go with a position" |
	some item in object.get(parsed, "items", [])
	"pick" in object.keys(item)
	not _s_lookup_item(item)
	object.get(item, "if_any", false) == true
}) | {`"sorted by" reads a field of each item` |
	some item in object.get(parsed, "items", [])
	not _s_lookup_item(item)
	object.keys(item.sorted_by) & _sort_keys != set()
}) | _s_lookup_problems(object.get(parsed, "items", []))) | {concat("", [`"sorted by" reads a field of the item, not `, name, `: write ".`, name, `"`]) |
	some item in object.get(parsed, "items", [])
	not _s_lookup_item(item)
	object.keys(item.sorted_by) & _sort_keys == set()
	object.get(item.sorted_by, "dot", false) != true
	name := item.sorted_by.steps[0]
	name in {i.as | some i in parsed.items}
}

_s_lookup_item(item) if {
	is_object(object.get(item, "pick", null))
	not "position" in object.keys(item.pick)
	some step in object.get(item.pick, "steps", [])
	_s_named_by_step(step)
}

_s_starts_wrong(item) if {
	is_object(object.get(item, "pick", null))
	not "position" in object.keys(item.pick)
	not _s_lookup_item(item)
}

_s_starts_wrong(item) if {
	_s_lookup_item(item)
	"sorted_by" in object.keys(item)
}

_s_bracket_lookup(item) if {
	_s_lookup_item(item)
	steps := item.pick.steps
	last := steps[count(steps) - 1]
	is_object(last)
	object.get(last, "brackets", false) == true
}

_s_lookup_problems(items) := {`a lookup names one value, so it takes no "whose"` |
	some item in items
	_s_lookup_item(item)
	"where" in object.keys(item)
} | {`a lookup names one value, so it takes no "if any"` |
	some item in items
	_s_lookup_item(item)
	object.get(item, "if_any", false) == true
}

_s_looks_like_lookup(text) if {
	contains(text, " named ")
	regex.match(` named +by(?: |$)`, text)
}

_s_looks_like_lookup(text) if {
	contains(text, "[")
	regex.match(`\[[^0-9"']`, text)
}

_s_after_every(text) := m[1] if {
	m := regex.find_all_string_submatch_n(`^every +(\S.*)$`, text, 1)[0]
} else := text

_s_from_of(text, pat) := object.union(_s_from_plain(m[1], pat), {"every": true}) if {
	m := regex.find_all_string_submatch_n(`^every +(\S.*)$`, text, 1)[0]
} else := _s_from_plain(text, pat)

_s_from_plain(text, pat) := object.union(_s_from_path_line(rest, pat), {"member": true}) if {
	contains(text, "member ")
	rest := _s_member_rest(text)
} else := _s_from_path_line(text, pat)

_s_member_rest(text) := concat("", ["distinct ", _s_after_member(trim_left(substring(text, 9, -1), " "))]) if startswith(text, "distinct ")

else := _s_after_member(text)

_s_after_member(text) := rest if {
	startswith(text, "member ")
	after := trim_left(substring(text, 7, -1), " ")
	startswith(after, "of ")
	rest := trim_left(substring(after, 3, -1), " ")
	rest != ""
}

_s_from_path_line(text, pat) := object.union(object.union({"path": _s_qpath_of(m[1], pat)}, _s_list_words_of(m[1])), object.union(_s_each_of(m[2], pat), _s_from_where_of(m[3], pat))) if {
	m := regex.find_all_string_submatch_n(pat.from, text, 1)[0]
}

_s_member_text(a) := "member of " if object.get(a, "member", false) == true

else := ""

_s_each_of("", _) := {}

_s_each_of(text, pat) := {"named_by_each_of": _s_path_of(text, pat)} if text != ""

_s_assertion_of(text, pat) := _s_assertion_at(regex.find_all_string_submatch_n(pat.assertion, text, 1), text, pat)

_s_assertion_at([m], _, pat) := object.union(
	object.union({m[1]: _s_qpath_of(m[2], pat), "phrase": _s_phrase_of(m[6], pat)}, _s_list_words_of(m[2])),
	object.union(_s_where_of(m[4], pat), _s_if_any(m[5])),
) if m[1] != ""

_s_assertion_at([m], _, pat) := object.union(_s_left_of(m[3], pat), object.union(_s_where_of(m[4], pat), {"phrase": _s_phrase_of(m[6], pat)})) if {
	m[1] == ""
	m[5] == ""
}

_s_assertion_at([], text, pat) := _s_kept_assertion(regex.find_all_string_submatch_n(_s_kept_patterns_for(pat).assertion, text, 1)[0], pat) if _s_may_keep(text)

_s_kept_assertion(m, pat) := object.union(
	object.union(_s_kept_list(m[1], m[2], m[3], pat), {"phrase": _s_phrase_of(m[5], pat)}),
	_s_if_any(m[4]),
) if m[1] in {"every", "some"}

_s_kept_assertion(m, pat) := object.union({"terms": [object.remove(kept, ["where"])], "phrase": _s_phrase_of(m[5], pat)}, object.filter(kept, {"where"})) if {
	word := split(m[1], " ")[0]
	word in {"count", "sum"}
	m[4] == ""
	kept := _s_kept_list(word, m[2], m[3], pat)
}

_s_kept_list(word, text, conds, pat) := object.union(object.union({word: list, "field_of": field}, distinct), object.union(fronts, _s_where_of(conds, pat))) if {
	m := regex.find_all_string_submatch_n(_s_kept_patterns_for(pat).field_of, text, 1)[0]
	_s_field_name(m[2])
	not regex.match(`^(?:item +[1-9][0-9]*(?: +from +last)?|first|last) +of +`, m[4])
	list := _s_path_of(m[4], pat)
	field := _s_unlifted_path_of(m[2], pat)
	distinct := {"distinct": true | m[1] != ""}
	front_where := _s_where_of(trim_left(m[3], " "), object.union(pat, {"key_picks": true}))
	fronts := {"field_of_where": w | some w in front_where}
	_s_kept_whose(conds, object.get(fronts, "field_of_where", []), field)
} else := object.union(object.union({word: _s_path_of(concat(".", [m[4], trim_prefix(m[2], ".")]), pat)}, {"distinct": true | m[1] != ""}), _s_where_of(trim_left(m[3], " "), pat)) if {
	conds == ""
	m := regex.find_all_string_submatch_n(_s_kept_patterns_for(pat).field_of, text, 1)[0]
	_s_field_name(m[2])
	not regex.match(`^(?:item +[1-9][0-9]*(?: +from +last)?|first|last) +of +`, m[4])
}

_s_field_name(text) if not regex.match(`^member(?:[.\[ ]|$)`, text)

_s_kept_whose(conds, _, _) if conds != ""

_s_kept_whose("", fronts, _) if {
	some c in fronts
	_s_holds_of(c)
}

_s_kept_whose("", _, field) if "bare_word" in object.keys(field)

_s_kept_whose("", _, field) if "field_named_by" in object.keys(field)

_s_holds_of(c) if {
	walk(c.phrase, [_, node])
	is_object(node)
	_s_of_node(node)
}

_s_of_node(node) if "count" in object.keys(node)

_s_of_node(node) if "sum" in object.keys(node)

_s_of_node(node) if {
	"position" in object.keys(node)
	object.get(node, "bracketed", false) != true
}

_s_for_item_of(text, pat) := out if {
	m := regex.find_all_string_submatch_n(pat.for_item, text, 1)[0]
	out := object.union(
		object.union({_s_item_word(m[1]): _s_item_path_of(m[1], _s_unmember(_s_undistinct(m[2])), pat), "as": m[8]}, _s_list_words_of(m[2])),
		object.union(object.union(object.union(_s_where_of(m[3], pat), _s_if_any(m[7])), _s_sorted_by(m[4], m[5], pat)), _s_sort_ignoring(m[4], m[6])),
	)
}

_s_sort_ignoring(_, "") := {}

_s_sort_ignoring(text, words) := {"ignoring": _s_spaced_words(words)} if {
	text != ""
	words != ""
}

_s_spaced_words(words) := concat(" ", [w | some w in split(words, " "); w != ""])

_s_item_path_of("", text, pat) := _s_unlifted_path_of(text, pat)

_s_item_path_of(q, text, pat) := _s_path_of(text, pat) if q != ""

_s_item_word("") := "pick"

_s_item_word(q) := q if q != ""

_s_sorted_by("", _, _) := {}

_s_sorted_by(text, "", pat) := {"sorted_by": _s_unlifted_path_of(text, pat)} if text != ""

_s_sorted_by(text, alphabetically, pat) := {"sorted_by": _s_unlifted_path_of(text, pat), "alphabetically": true} if {
	text != ""
	alphabetically != ""
}

_s_alphabetically_text(item) := " alphabetically" if object.get(item, "alphabetically", false) == true

else := ""

_s_if_any("") := {}

_s_if_any(text) := {"if_any": true} if text != ""

_s_where_of("", _) := {}

_s_where_of(text, pat) := {"where": conds} if {
	text != ""
	pieces := _s_pieces(pat.conds, text)
	conds := [_s_cond_of(c, pat) | some c in pieces]
	count(conds) == count(pieces)
}

_s_from_where_of("", _) := {}

_s_from_where_of(text, pat) := {"where": conds} if {
	text != ""
	pieces := _s_pieces(pat.from_conds, text)
	conds := [_s_from_cond_of(c, pat) | some c in pieces]
	count(conds) == count(pieces)
}

_s_from_cond_of(text, pat) := object.union(object.union({m[1]: _s_qpath_of(m[2], pat), "phrase": _s_phrase_of(m[5], pat)}, _s_list_words_of(m[2])), _s_if_any(m[3])) if {
	m := regex.find_all_string_submatch_n(pat.from_cond, text, 1)[0]
	m[1] != ""
}

_s_from_cond_of(text, pat) := object.union(_s_left_of(m[4], pat), {"phrase": _s_phrase_of(m[5], pat)}) if {
	m := regex.find_all_string_submatch_n(pat.from_cond, text, 1)[0]
	m[1] == ""
	m[4] != ""
}

_s_from_cond_of(text, pat) := {"path": _s_that_path, "phrase": _s_phrase_of(m[5], pat)} if {
	m := regex.find_all_string_submatch_n(pat.from_cond, text, 1)[0]
	m[1] == ""
	m[4] == ""
}

_s_that_path := {"steps": ["that"], "that": true}

_s_place_word(node) := "that" if object.get(node.where[0], ["path", "that"], false) == true

else := "whose"

_s_cond_of(text, pat) := object.union(_s_left_of(m[1], pat), {"phrase": _s_phrase_of(m[2], pat)}) if {
	m := regex.find_all_string_submatch_n(pat.cond, text, 1)[0]
	m[1] != ""
}

_s_cond_of(text, pat) := {"path": _s_that_path, "phrase": _s_phrase_of(m[2], pat)} if {
	m := regex.find_all_string_submatch_n(pat.cond, text, 1)[0]
	m[1] == ""
}

_s_left_of(text, pat) := {"path": _s_path_of(text, pat)} if {
	regex.match(pat.path, text)
} else := {"terms": _s_terms_of(text, pat)}

_s_terms_of(text, pat) := terms if {
	pieces := _s_pieces(pat.terms, text)
	terms := [_s_term_of(t, pat) | some t in pieces]
	count(terms) == count(pieces)
}

_s_term_of(text, pat) := _s_number(text) if {
	regex.match(pat.number, text)
} else := object.union({m[1]: _s_qpath_of(m[2], pat)}, _s_list_words_of(m[2])) if {
	m := regex.find_all_string_submatch_n(pat.derived, text, 1)[0]
} else := {"unit": m[1], "elapsed_from": _s_path_of(m[2], pat), "elapsed_to": _s_path_of(m[3], pat)} if {
	m := regex.find_all_string_submatch_n(pat.elapsed, text, 1)[0]
} else := _s_path_of(text, pat)

_s_path_of(text, pat) := _s_lifted(_s_unlifted_path_of(text, pat))

_s_qpath_of(text, pat) := _s_path_of(_s_unmember(_s_undistinct(text)), pat)

_s_unmember(text) := m[1] if {
	startswith(text, "member ")
	m := regex.find_all_string_submatch_n(`^member +of +(\S.*)$`, text, 1)[0]
} else := text

_s_list_words_of(text) := object.union(_s_distinct_of(text), {"member": true}) if {
	contains(text, "member ")
	_s_unmember(_s_undistinct(text)) != _s_undistinct(text)
} else := _s_distinct_of(text)

_s_undistinct(text) := m[1] if {
	m := regex.find_all_string_submatch_n(`^distinct +(\S.*)$`, text, 1)[0]
	not _s_starts_with_named_by(m[1])
} else := text

_s_starts_with_named_by(text) if {
	startswith(text, "named ")
	regex.match(`^named +by(?: |$)`, text)
}

_s_distinct_of(text) := {"distinct": true} if _s_undistinct(text) != text

else := {}

_s_distinct_of_node(a) := {"distinct": true} if object.get(a, "distinct", false) == true

else := {}

_s_list_words_of_node(a) := object.union(_s_distinct_of_node(a), {"member": true | object.get(a, "member", false) == true})

_s_distinct_text(a) := "distinct " if object.get(a, "distinct", false) == true

else := ""

_s_unlifted_path_of(text, pat) := object.union(_s_position_of(m[1], m[2], m[3]), _s_start_of(m[4], _s_steps_of(m[5], pat))) if {
	m := regex.find_all_string_submatch_n(pat.path_parts, text, 1)[0]
}

_s_lifted(path) := object.union(object.union(object.remove(path, ["steps"]), object.remove(last, ["index"])), {"bracketed": true, "position": last.index + 1, "steps": array.slice(path.steps, 0, count(path.steps) - 1)}) if {
	not "position" in object.keys(path)
	not _s_itself(path)
	last := path.steps[count(path.steps) - 1]
	is_object(last)
	"index" in object.keys(last)
} else := path

_s_position_of("", _, _) := {}

_s_position_of(word, "", _) := {"position": word} if word != ""

_s_position_of(_, digits, "") := _s_counted("position", digits) if digits != ""

_s_position_of(_, digits, from_last) := object.union(_s_counted("position", digits), {"from_last": true}) if {
	digits != ""
	from_last != ""
}

_s_start_of("$params", steps) := {"start": "params", "steps": steps}

_s_start_of("$input", steps) := {"start": "input", "steps": steps}

_s_start_of(key, steps) := {"start": key, "steps": steps} if {
	startswith(key, "$")
	not key in _reserved_name_markers
}

_s_start_of("field", [step]) := {"field_named_by": true, "steps": [step]} if {
	_s_named_by_step(step)
	not _s_bracket_step(step)
}

_s_start_of(key, steps) := {"steps": array.concat([key], steps), "bare_word": key} if {
	_s_word(key)
	not _s_field_lookup(key, steps)
}

_s_field_lookup("field", [step]) if {
	_s_named_by_step(step)
	not _s_bracket_step(step)
}

_s_start_of(key, steps) := {"steps": array.concat([_s_key_of(key)], steps)} if {
	not _s_word(key)
	not startswith(key, "$")
	not startswith(key, ".")
}

_s_start_of(key, steps) := {"steps": array.concat([_s_key_of(substring(key, 1, -1))], steps), "dot": true} if startswith(key, ".")

_s_key_of(text) := json.unmarshal(text) if startswith(text, `"`)

_s_key_of(text) := text if not startswith(text, `"`)

_s_steps_of(text, pat) := steps if {
	matches := regex.find_all_string_submatch_n(pat.steps, text, -1)
	concat("", [m[0] | some m in matches]) == text
	read := [_s_step_of(m, pat) | some m in matches]
	count(read) == count(matches)
	steps := [_s_key_placed(st, pat) | some st in _s_keys_to_the_end(read)]
}

_s_key_placed(st, pat) := _s_key_as_index(st) if not pat.key_picks

else := st

_s_key_as_index(st) := object.union(object.remove(st, ["named_by"]), {"named_by": object.union(object.remove(st.named_by, ["position"]), {"steps": array.concat(st.named_by.steps, [{"index": _s_key_index(st.named_by.position)}])})}) if {
	_s_named_by_step(st)
	not _s_bracket_step(st)
	not object.get(st.named_by, "from_last", false)
	not "bad_index" in object.keys(st.named_by)
	_s_key_index(object.get(st.named_by, "position", null))
} else := st

_s_key_index("first") := 0

_s_key_index(n) := n - 1 if is_number(n)

_s_keys_to_the_end(steps) := array.concat(array.slice(steps, 0, i), [{"named_by": object.union(steps[i].named_by, {"steps": array.concat(steps[i].named_by.steps, array.slice(steps, i + 1, count(steps)))})}]) if {
	keys := {j | some j, s in steps; _s_named_by_step(s); not _s_bracket_step(s)}
	keys != set()
	i := min(keys)
} else := steps

_s_named_by_step(s) if {
	is_object(s)
	is_object(object.get(s, "named_by", null))
}

_s_bracket_step(s) if {
	is_object(s)
	object.get(s, "brackets", false) == true
}

_s_step_of(m, _) := _s_key_of(m[1]) if m[1] != ""

_s_step_of(m, pat) := {"named_by": _s_ref_of(m[2], pat)} if m[2] != ""

_s_step_of(m, pat) := {"named_by": _s_ref_of(m[3], pat), "brackets": true} if m[3] != ""

_s_step_of(m, _) := _s_key_of(m[4]) if m[4] != ""

_s_step_of(m, _) := _s_counted("index", m[5]) if m[5] != ""

_s_counted(f, digits) := {f: to_number(digits)} if to_number(digits) <= 9007199254740991

_s_counted(f, digits) := {f: to_number(digits), "bad_index": digits} if to_number(digits) > 9007199254740991

_s_ref_of(text, pat) := object.union(_s_position_of(m[1], m[2], m[3]), _s_ref_head(m[4], [_s_key_of(k[1]) | some k in regex.find_all_string_submatch_n(pat.ref_keys, m[5], -1)])) if {
	m := regex.find_all_string_submatch_n(pat.ref, text, 1)[0]
}

_s_ref_head("$params", keys) := {"start": "params", "steps": keys} if keys != []

_s_ref_head("$input", keys) := {"start": "input", "steps": keys} if keys != []

_s_ref_head(name, keys) := {"start": name, "steps": keys} if {
	startswith(name, "$")
	not name in _reserved_name_markers
}

_s_ref_head(name, keys) := {"steps": array.concat([name], keys)} if {
	not startswith(name, "$")
	not _s_bad_name(name)
}

_s_ref_head(name, keys) := {"steps": array.concat([name], keys), "bad_name": name} if _s_bad_name(name)

_s_phrase_of(text, pat) := object.union(bare, {"ignoring": _s_spaced_words(m[2])}) if {
	contains(text, " ignoring ")
	m := regex.find_all_string_submatch_n(pat.ignoring, text, 1)[0]
	bare := _s_bare_phrase_of(m[1], pat)
} else := _s_bare_phrase_of(text, pat)

_s_bare_phrase_of(text, pat) := object.union({"op": _s_op_of(pat.phrases[hit[0]], text, hit[1])}, _s_args_of(pat.phrases[hit[0]][3], hit[1], pat)) if {
	hits := [[i, m[1]] |
		some i, ph in pat.phrases
		m := regex.find_all_string_submatch_n(concat("", [`^(?:`, ph[1], `)(.*)$`]), text, 1)[0]
		regex.match(pat.kinds[ph[3]], m[1])
	]
	hit := hits[0]
}

_s_op_of(phrase, _, _) := phrase[0] if count(phrase) == 4

_s_op_of(phrase, text, rest) := phrase[0] if {
	count(phrase) == 5
	prefix := substring(text, 0, count(text) - count(rest))
	every choice in phrase[4] {
		not contains(prefix, choice[0])
	}
}

_s_op_of(phrase, text, rest) := choice[1] if {
	count(phrase) == 5
	some choice in phrase[4]
	contains(substring(text, 0, count(text) - count(rest)), choice[0])
}

_s_args_of("none", _, _) := {}

_s_args_of("type", text, _) := {"type": concat(" ", [w | some w in split(text, " "); w != ""])}

_s_args_of("list", text, pat) := {"values": _s_values_of(text, pat)} if {
	regex.match(pat.values, text)
} else := {"path": _s_path_of(text, pat)}

_s_args_of("operand", text, pat) := _s_operand_of(text, pat)

_s_args_of("range", text, pat) := {"min": _s_number(m[1]), "max": _s_number(m[2])} if {
	m := regex.find_all_string_submatch_n(pat.range, text, 1)[0]
}

_s_args_of("operand_within", text, pat) := object.union(_s_operand_of(m[1], pat), _s_within_of(m[2])) if {
	m := regex.find_all_string_submatch_n(pat.operand_within, text, 1)[0]
}

_s_within_of("") := {}

_s_within_of(number) := {"within": _s_number(number)} if number != ""

_s_operand_of(text, pat) := {"value": _s_value_of(text)} if {
	regex.match(pat.value, text)
} else := {"join": array.concat([_s_piece_of(joined[1], pat)], later)} if {
	joined := regex.find_all_string_submatch_n(pat.join, text, 1)[0]
	rest := regex.find_all_string_submatch_n(pat.join_rest, joined[2], -1)
	concat("", [m[0] | some m in rest]) == joined[2]
	later := [_s_piece_of(m[1], pat) | some m in rest]
	count(later) == count(rest)
} else := {"terms": _s_terms_of(text, pat)}

_s_piece_of(text, pat) := {"value": _s_value_of(text)} if regex.match(pat.value, text)

_s_piece_of(text, pat) := {"terms": _s_terms_of(text, pat)} if not regex.match(pat.value, text)

_s_values_of(text, pat) := [_s_value_of(m[0]) | some m in regex.find_all_string_submatch_n(pat.each_value, text, -1)]

_s_value_of(text) := _s_number(text) if regex.match(`^-?[0-9]`, text)

_s_value_of(text) := json.unmarshal(text) if {
	not startswith(text, "'")
	not regex.match(`^-?[0-9]`, text)
}

_s_value_of(text) := concat("", [_s_sq_char(m[0]) | some m in regex.find_all_string_submatch_n(`\\'|\\\\|\\.|[^\\]`, substring(text, 1, count(text) - 2), -1)]) if startswith(text, "'")

_s_number(text) := 0 if {
	regex.match(`^-?[0.]+[eE]`, text)
} else := n if {
	not _s_above_max(text)
	not _s_below_min(text)
	count(_s_significant(text)) <= 15
	n := to_number(text)
	_fits_a_float(n)
} else := {"out_of_range": text, "too_long": true} if {
	not _s_above_max(text)
	not _s_below_min(text)
	count(_s_significant(text)) > 15
} else := {"out_of_range": text}

_s_magnitude(text) := (count(m[1]) + _exponent(m[3])) - (count(digits) - count(trim_left(digits, "0"))) if {
	m := regex.find_all_string_submatch_n(`^-?([0-9]+)(?:\.([0-9]*))?(?:[eE]([+-]?[0-9]+))?$`, text, 1)[0]
	digits := concat("", [m[1], m[2]])
}

_s_above_max(text) if _s_magnitude(text) > 309

_s_above_max(text) if {
	_s_magnitude(text) == 309
	digits := _s_significant(text)
	width := max({count(digits), 17})
	_s_padded(digits, width) > _s_padded("17976931348623157", width)
}

_s_below_min(text) if {
	_s_significant(text) != ""
	_s_magnitude(text) < -307
}

_s_below_min(text) if {
	_s_magnitude(text) == -307
	digits := _s_significant(text)
	width := max({count(digits), 17})
	_s_padded(digits, width) < _s_padded("22250738585072014", width)
}

_s_significant(text) := trim_right(trim_left(concat("", [m[1], m[2]]), "0"), "0") if {
	m := regex.find_all_string_submatch_n(`^-?([0-9]+)(?:\.([0-9]*))?`, text, 1)[0]
}

_s_padded(digits, width) := concat("", array.concat([digits], ["0" | some i in numbers.range(count(digits), width); i < width]))

_s_sq_char(`\'`) := "'"

_s_sq_char(`\\`) := `\`

_s_sq_char(c) := c if not c in {`\'`, `\\`}
