package ergo_test

import data.ergo
import rego.v1

test_a_check_problem_quotes_the_words_of_the_grammar_it_names if {
	every sentence, problem in {
		"xs whose k is 1 is 1": `a "whose" goes after "every", "some", "count of" or "sum of"`,
		`ws that is "a" is "a"`: `a "that" goes after "every", "some", "count of" or "sum of"`,
		"x is distinct y": `"distinct" goes after "every", "some", "count of" or "sum of"`,
		"every distinct member of xs is 1": `"distinct" can't go with "every member of"`,
		`every ws that is "a" and is "b"`: `a condition after "and" starts with "whose" or "that"`,
		`n is "x" followed by t within 1`: `"within" can't take "followed by"`,
		`x is at least "a" followed by y`: `"is at least" can't take "followed by"`,
		`v is y plus 1 followed by "a"`: `"followed by" can't take a "count of", a "sum of" or a "plus"`,
		"1 plus y contains 1": `"contains" can't follow a "count of", a "sum of" or a "plus"`,
		"every xs.ys contains 1": `"contains" after "every" or "some" would check each item of the last list, not the list: put the walk on a for line`,
		"every cost that is at least count of $params.allowed of tests is 1": `a "that" in front of the list can't have "of" on its right side: put the list on a for line`,
		`sum of seconds of tests whose kind is "unit" is at most 15`: `"seconds" is a word of the grammar: write ".seconds"`,
		"x is at least 1 ignoring case": `"is at least" can't take "ignoring case"`,
	} {
		problem in ergo._sentence(sentence).problems
	}
}

test_a_check_problem_for_a_list_ignoring_case_quotes_the_words_of_the_grammar_it_names if {
	ergo._sentence("count of xs is in ps.b ignoring case").problems == [`"is in" can't take "ignoring case" yet`, `"is one of" can't follow a "count of", a "sum of" or a "plus"`]
}

test_the_contains_of_phrases_cant_take_the_ignoring_words_yet_after_a_list_of_more_than_one_step if {
	every sentence, problem in {
		"labels contains none of $input.m named by k ignoring case": `"contains none of" can't take "ignoring case" yet`,
		"labels contains some of xs[0] ignoring case": `"contains some of" can't take "ignoring case" yet`,
		"labels contains all of meta.wanted ignoring case": `"contains all of" can't take "ignoring case" yet`,
		"labels does not contain all of $input.cfg.labels ignoring surrounding spaces": `"does not contain all of" can't take "ignoring surrounding spaces" yet`,
	} {
		ergo._sentence(sentence).problems == [problem]
	}
	not ergo._sentence("labels contains all of wanted ignoring case").problems
	not ergo._sentence("labels contains all of $params.wanted ignoring case").problems
}

test_a_for_line_problem_quotes_the_words_of_the_grammar_it_names if {
	every line, problem in {
		"every ts sorted by k as t": `"sorted by" goes after a position, like "last of", not after "every" or "some"`,
		"first of ys, if any, as y": `"if any" can't go with a position`,
		"last of ts sorted by i as i": `"sorted by" reads a field of the item, not i: write ".i"`,
	} {
		problem in ergo._for_line(line).problems
	}
}

test_a_from_line_problem_quotes_the_words_of_the_grammar_it_names if {
	every line, problem in {
		"x whose count of y whose z is 1 is 1": `a condition after "whose" can't have a "whose" of its own`,
		"x whose y is 1 and z": `a condition after "and" starts with "whose" or "that"`,
	} {
		problem in ergo._from_line(line).problems
	}
}

test_a_sentence_that_is_not_supported_yet_quotes_the_words_of_the_grammar_it_names if {
	every sentence, problem in {
		"every xs is y plus 1": `"count of", "sum of" and "plus" after "every" or "some" aren't supported yet`,
		"last of xs is 1": `"last of" isn't supported yet here: pick the item on a for line, like "for: last of commits as commit"`,
		`every xs is "a" followed by y`: `"followed by" isn't supported yet after "every" or "some", or in a "whose"`,
		"every p1.p2.p3.p4.p5.p6.p7.p8.p9.p10.p11 is 1": `"every" and "some" over more than ten steps aren't supported yet`,
		"some xs is days elapsed from p to q": `an elapsed time isn't supported yet after "every" or "some", or in a from line`,
	} {
		problem in ergo._s_unsupported(ergo._sentence(sentence))
	}
}

test_a_sum_or_a_self_comparison_in_a_whose_quotes_the_words_of_the_grammar_and_what_to_write if {
	every sentence, problem in {
		"sum of tests.v that equals $params.m named by k is 0": concat("", [`that k: "sum of" adds up numbers, which have no fields, so k can't be read from one: to read the subject's k, write "`, "\u0001", `.k"`]),
		"sum of tests.v whose k is 1 is 0": `whose k: "sum of" adds up numbers, which have no fields: to keep numbers by their value, write "that" instead of "whose"`,
		"count of items whose x equals x is 1": concat("", [`x is compared with itself, because in a "whose" it's read from the item: to read the subject's x, write "`, "\u0001", `.x"`]),
	} {
		problem in ergo._s_self_problems([ergo._s_aliased(a, ergo._s_names(set(), set())) | some a in ergo._sentence(sentence).assertions])
	}
}

test_a_sum_names_only_the_first_name_of_a_key_read_from_the_item if {
	every sentence, problem in {
		"sum of tests.v that equals $params.m named by pr.key is 0": concat("", [`that pr: "sum of" adds up numbers, which have no fields, so pr can't be read from one: to read the subject's pr, write "`, "\u0001", `.pr"`]),
	} {
		problem in ergo._s_self_problems([ergo._s_aliased(a, ergo._s_names(set(), set())) | some a in ergo._sentence(sentence).assertions])
	}
}

test_what_to_write_after_the_subjects_name_is_quoted_and_escaped_after_the_mark if {
	ergo._s_marked_example("x") == concat("", [`"`, "\u0001", `.x"`])
	ergo._s_marked_example(`"a b"`) == concat("", [`"`, "\u0001", `.\"a b\""`])
}

test_field_alone_is_a_word_of_the_grammar if {
	every line in ["field is 1", "x is field", "field.a is 1", "field[$params.k] is 1", "count of xs whose field is 1 is 0"] {
		_read(line) == {"problems": [`"field" is a word of the grammar: write ".field"`]}
	}
}

test_field_named_by_reads_on_the_left_and_the_right_of_an_assertion_on_the_subject if {
	every line in [
		"field named by $params.f is 1",
		"field named by $input.f is 1",
		"field named by k is 1 and x is 2",
		"x is 2 and field named by cfg.k exists",
		"field named by $params.ks[0] is 1",
		"field named by item 2 of $params.ks is 1",
		"x is field named by $params.f",
		"x is in field named by $params.f",
		"x is at least field named by k",
		`field named by $params.f is "a" ignoring case`,
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_reads_as_the_list_of_an_assertion_on_the_subject if {
	every line in [
		"count of field named by $params.f is 1",
		"sum of field named by $params.f is 1",
		"count of distinct field named by $params.f is 1",
		"every field named by $params.f is 1",
		"every field named by k, if any, exists",
		"first of field named by $params.f is 1",
		"item 2 of field named by $params.f is 1",
		"x is first of field named by $params.f",
		"x is 2 and count of field named by k is 1",
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_reads_as_a_for_item_on_the_subject if {
	every line in [
		"every field named by $params.f as r",
		"every field named by $params.f, if any, as r",
		"some field named by $params.f as r",
		"first of field named by $params.f as r",
		"every field named by k whose v is 1 as r",
		"field named by $params.k as r",
		"every xs as x, every field named by $params.f as r",
		"every xs as x, field named by k as r",
	] {
		"items" in object.keys(ergo._for_line(line))
	}
}

test_field_named_by_reads_on_the_left_of_the_whose_of_a_count_of_or_a_sum_of_the_subject if {
	every line in [
		"count of xs whose field named by $params.f is 1 is 0",
		`sum of n of xs whose field named by $input.f is "a" is 0`,
		"count of n of xs whose field named by k is 1 is 0",
		"count of xs whose field named by k exists is 1",
		"count of xs whose field named by pr.k is at least 2 is 1",
		"count of xs whose v is 1 and whose field named by k is 1 is 0",
		"count of field named by $params.l whose field named by k is 1 is 0",
		"x is 2 and count of xs whose field named by k is 1 is 0",
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_stays_written_wrong_beside_the_whose_of_a_count_of_or_a_sum_of if {
	_read("sum of n of field named by $params.l whose v is 1 is 0") == {"problems": [`"field named by" isn't supported yet here`]}
}

test_field_named_by_reads_on_the_left_of_the_whose_of_an_every_or_a_some if {
	every line in [
		"every xs whose field named by $params.f is 1 exists",
		`some xs whose field named by $input.f is "a" exists`,
		"every xs whose field named by k is 1, if any, is in $params.l",
		"every xs whose v is 1 and whose field named by pr.k exists is 2",
		"every v of xs whose field named by k is 1 is 2",
		"x is 2 and some xs whose field named by k is 1 exists",
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_stays_written_wrong_beside_the_whose_of_an_every_or_a_some if {
	_read("every field named by $params.f of xs whose ok is true is 1") == {"problems": [`"field named by" isn't supported yet here`]}
}

test_field_named_by_reads_on_the_left_of_the_whose_of_a_for_item if {
	every line in [
		"every xs whose field named by $params.f is 1 as r",
		"some xs whose field named by k is 1 as r",
		"every xs whose field named by k is 1, if any, as r",
		"first of xs whose field named by pr.k is 1 as r",
		"every ys as y, every xs whose field named by y is 1 as r",
		"every ys as y, every xs whose field named by y.k is 1, if any, as r",
	] {
		"items" in object.keys(ergo._for_line(line))
	}
}

test_field_named_by_reads_on_the_left_of_the_whose_of_a_from_line if {
	every line in [
		"xs whose field named by $params.f is 1",
		`xs whose field named by k is "a"`,
		"xs whose v is 1 and whose field named by $input.f exists",
	] {
		not "problems" in object.keys(ergo._from_line(line))
	}
}

test_field_named_by_reads_on_the_right_of_the_whose_of_a_count_an_every_a_some_a_for_item_and_a_from_line if {
	every line in [
		"count of xs whose v is field named by k is 0",
		"sum of n of xs whose v equals field named by $params.f is 0",
		"count of xs whose field named by k is field named by j is 0",
		"count of xs whose v is 1 and whose w is at least field named by pr.k is 0",
		"count of xs whose v is in field named by $input.l is 0",
		"every xs whose v is field named by k exists",
		"some xs whose field named by k is field named by j exists",
		"every v of xs whose w starts with field named by $params.f is 2",
		"count of xs whose count of ys is field named by k is 0",
	] {
		"assertions" in object.keys(_read(line))
	}
	every line in [
		"every xs whose v is field named by k as r",
		"first of xs whose v is field named by $params.f as r",
		"every ys as y, every xs whose v is field named by y, if any, as r",
		"every xs whose v is in field named by k as r",
	] {
		"items" in object.keys(ergo._for_line(line))
	}
	not "problems" in object.keys(ergo._from_line("xs whose v is field named by $params.f"))
	not "problems" in object.keys(ergo._from_line("xs whose v is in field named by $params.f"))
}

test_field_named_by_stays_written_wrong_on_the_right_of_a_whose_when_added if {
	every line in [
		"count of xs whose v is field named by k plus 1 is 0",
		"x plus count of xs whose v is field named by k plus 1 is 2",
	] {
		_read(line) == {"problems": [`"field named by" isn't supported yet here`]}
	}
}

test_field_named_by_reads_as_a_piece_of_followed_by_wherever_a_lone_path_on_that_side_reads if {
	every line in [
		`sx is "a" followed by field named by $params.s`,
		`sx starts with field named by $input.k followed by "-"`,
		`sx is field named by which followed by "z"`,
		`sx is field named by $input.a followed by "-" followed by field named by $input.b`,
		`tags contains field named by $params.s followed by "x"`,
		`sx is not "a" followed by field named by $params.s`,
		`sx does not end with field named by $params.s followed by "!"`,
		`sx is alphabetically before "a" followed by field named by $params.s`,
		`sx is "A" followed by field named by $params.s ignoring case`,
		`field named by $params.s is "" followed by field named by $params.s`,
		`sx is "a" followed by item 1 of field named by $params.l`,
		`x is field named by $params.f followed by "a"`,
		`x.v is "a" followed by field named by x.which`,
		`every tags is "a" followed by field named by $params.s`,
		`count of xs whose v is "a" followed by field named by $params.s is 1`,
	] {
		"assertions" in object.keys(_read(line))
	}
	"items" in object.keys(ergo._for_line(`every xs whose v is "a" followed by field named by $params.s as x`))
	_read(`count of tags is "a" followed by field named by $params.s`) == {"problems": [`"followed by" can't follow a "count of", a "sum of" or a "plus"`]}
	_read(`count of xs that is "a" followed by field named by k is 0`) == {"problems": [`"field named by" isn't supported yet here`]}
}

test_field_named_by_stays_written_wrong_in_a_piece_of_followed_by_that_adds_terms if {
	_read(`sx is field named by k plus 1 followed by "a"`) == {"problems": [
		`"field named by" isn't supported yet here`,
		`"followed by" can't take a "count of", a "sum of" or a "plus"`,
	]}
}

test_field_named_by_stays_written_wrong_after_that_because_only_the_sides_of_a_whose_read_it if {
	every line in [
		"count of xs that is field named by k is 0",
		"sum of xs that is at least field named by $params.f is 0",
		"every xs that is field named by k exists",
		"some xs that is in field named by $input.l exists",
		"count of es that is field named by x is 0",
	] {
		_read(line) == {"problems": [`"field named by" isn't supported yet here`]}
	}
	every line in [
		"every xs that is field named by k as r",
		"first of xs that is field named by $params.f as r",
		"every xs as x, every es that is field named by x, if any, as e",
	] {
		ergo._for_line(line) == {"problems": [`"field named by" isn't supported yet here`]}
	}
	ergo._from_line("xs that is field named by $params.f").problems == [`"field named by" isn't supported yet here`]
}

test_a_from_line_refused_for_an_elapsed_time_does_not_also_refuse_field_named_by_on_its_right if {
	every line in [
		"runs whose hours elapsed from .a to .b is field named by k",
		"runs whose days elapsed from .a to .b is at most field named by $params.k",
	] {
		own := {"run": {"from": line, "identified_by": "id"}}
		ergo._s_from_reads(own, ergo._p_parts(own)).run.problems == [`an elapsed time isn't supported yet after "every" or "some", or in a from line`]
	}
}

test_field_named_by_stays_written_wrong_where_it_is_timed_beside_a_plus if {
	every line in [
		"hours elapsed from field named by $params.f to y plus 1 is 1",
		"x is 1 plus days elapsed from y to field named by $params.f",
		"1 plus days elapsed from field named by k to y is 2",
	] {
		_read(line) == {"problems": [`"field named by" isn't supported yet here`]}
	}
}

test_field_named_by_reads_in_a_time_elapsed_at_the_top_on_the_right_and_in_a_whose if {
	every line in [
		"hours elapsed from field named by $params.f to y is 1",
		"days elapsed from started to field named by k is at most 2",
		"days elapsed from field named by $input.k to field named by pa.k is 1",
		"days elapsed from started to done is at most field named by $params.k",
		"age is at most days elapsed from field named by $params.t to done",
		"count of runs whose days elapsed from field named by $params.t to done is at most 2 is 1",
		"count of runs whose age is at most days elapsed from field named by k to done is 1",
		"sum of n of runs whose days elapsed from started to field named by k is 1 is 2",
		"every runs whose days elapsed from field named by k to done is 1 is at least 1",
		"days elapsed from field named by x.which to x.end is at most 2",
	] {
		"assertions" in object.keys(_read(line))
	}
	"items" in object.keys(ergo._for_line("every runs whose days elapsed from field named by $params.t to done is 1 as r"))
}

test_field_named_by_reads_on_the_right_of_an_every_a_some_a_count_of_or_a_sum_of_on_the_subject if {
	every line in [
		"every xs is field named by k",
		"every nums, if any, is field named by $params.k",
		"every nums is not field named by $input.k",
		"some nums is at least field named by k",
		"some nums is in field named by $params.k",
		"every names is field named by k ignoring case",
		"count of xs is field named by k",
		"count of nums is at most field named by $input.k",
		"count of distinct nums is field named by k",
		"sum of nums is field named by kk.k",
		"every n of xs is field named by $params.k",
		"count of n of xs is field named by $params.k",
		"every xs whose v is 1 is field named by k",
		"count of xs whose v is 1 is field named by k",
		"x is 2 and every nums is field named by k",
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_reads_on_the_right_of_the_every_or_some_in_the_whose_of_a_from_line if {
	every line in [
		"xs whose every ys is field named by k",
		"xs whose some ys is in field named by $params.l",
		"xs whose v is 1 and whose every ys is field named by $input.k",
	] {
		not "problems" in object.keys(ergo._from_line(line))
	}
}

test_field_named_by_stays_written_wrong_on_the_right_after_a_field_of_a_list_whose if {
	every line in [
		"every n of xs whose v is 1 is field named by k",
		"count of n of xs whose v is 1 is field named by k",
		"every n of xs whose v is 1 is field named by k plus 1",
		"count of n of xs whose v is 1 is count of field named by k",
	] {
		_read(line) == {"problems": [`"field named by" isn't supported yet here`]}
	}
}

test_field_named_by_reads_as_a_term_of_a_plus_on_either_side_of_an_assertion if {
	every line in [
		"field named by $params.f plus 1 is 2",
		"v plus field named by $input.f is 2",
		"field named by k plus v is 3",
		"v plus 1 is field named by k plus 1",
		"v plus 1 is at least field named by cfg.k plus 1",
		"x is y plus field named by $params.f",
		"count of field named by $params.l plus 1 is 3",
		"v plus sum of field named by $params.l is 3",
		"v is count of field named by $params.l plus 1",
		"v is count of field named by $params.l",
		"v plus 1 is field named by $params.k",
		"v plus 1 is days elapsed from field named by $params.k to t",
		"days elapsed from started to t is field named by $params.k plus 1",
		"every nums is field named by k plus 1",
		"some nums is count of field named by $params.l",
		"count of nums plus 1 is field named by k",
		"x is 2 and v plus field named by k is 3",
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_reads_in_the_whose_of_a_count_of_or_a_sum_of_that_is_a_later_term_of_a_plus if {
	every line in [
		"v plus count of xs whose field named by $params.k is 1 is 2",
		"v plus count of xs whose n is field named by $params.k is 2",
		"v plus count of xs whose v is 1 and whose field named by pr.k is 1 is 2",
		"1 plus count of xs whose days elapsed from field named by k to y is 1 is 2",
	] {
		"assertions" in object.keys(_read(line))
	}
}

test_field_named_by_reads_as_the_list_of_a_count_of_or_a_sum_of_on_the_left_of_a_whose if {
	every line in [
		"count of xs whose count of field named by $params.l is 2 is 1",
		"count of xs whose count of field named by k is 1 is 0",
		"count of xs whose count of field named by pc.l is 2 is 1",
		"count of xs whose count of distinct field named by $input.l is 1 is 0",
		"sum of n of xs whose sum of field named by k is 1 is 0",
		"every xs whose sum of field named by $params.l is 3, if any, exists",
		"some xs whose count of field named by k is 1 exists",
		"every v of xs whose count of field named by k is 1 is 2",
		"v plus count of xs whose count of field named by k is 1 is 2",
		"count of xs whose v is 1 and whose count of field named by k is 1 is 0",
		"count of xs whose count of field named by k is field named by j is 0",
	] {
		"assertions" in object.keys(_read(line))
	}
	every line in [
		"every xs whose count of field named by $params.l is 2 as x",
		"every xs whose count of field named by k is 1 as r",
		"every ys as y, every xs whose sum of field named by y is 1, if any, as r",
	] {
		"items" in object.keys(ergo._for_line(line))
	}
}

test_field_named_by_reads_as_the_list_inside_the_whose_of_a_from_line if {
	every line in [
		"xs whose count of field named by $params.l is 2",
		"xs whose count of field named by k is field named by j",
		"xs whose sum of field named by $input.l is 1",
		"xs whose every field named by $params.l is 1",
		"xs whose some field named by k exists",
		"xs whose v is 1 and whose every field named by k is field named by j",
	] {
		not "problems" in object.keys(ergo._from_line(line))
	}
}

test_field_named_by_stays_written_wrong_in_a_plus_or_a_list_on_the_right_inside_a_whose if {
	every line in [
		"count of xs whose v is field named by k plus 1 is 0",
		"count of xs whose v is count of field named by k is 0",
		"v plus count of xs that is field named by k is 2",
	] {
		_read(line) == {"problems": [`"field named by" isn't supported yet here`]}
	}
}

test_field_named_by_reads_on_the_right_after_a_field_with_a_that_in_front_of_the_list_and_no_whose if {
	every line in [
		"some m.n that is first of k of xs equals field named by j",
		"every m that is count of k of xs is field named by j",
		"count of m that is first of k of xs is field named by j",
	] {
		_read(line) == {"problems": [`a "that" in front of the list can't have "of" on its right side: put the list on a for line`]}
	}
	_read("every m that is count of k of xs whose v is 1 is field named by j") == {"problems": [
		`"field named by" isn't supported yet here`,
		`a "that" in front of the list can't have "of" on its right side: put the list on a for line`,
	]}
}

test_field_named_by_is_written_wrong_for_now_wherever_it_is_written if {
	not_yet := {"problems": [`"field named by" isn't supported yet here`]}
	every line in [
		"count of distinct n of field named by $params.f whose v is 1 is 1",
		"sum of n that is 1 of field named by $params.f whose v is 1 is 1",
		"every field named by $params.f of xs whose ok is true is 1",
		"count of field named by $params.f of xs is 1",
		"some field named by $params.f of xs exists",
		"sum of distinct field named by $params.f of xs is 1",
	] {
		_read(line) == not_yet
	}
}

test_a_message_that_writes_field_named_by_back_writes_it_as_written if {
	ergo._for_line("first of xs sorted by field named by $params.k ignoring case as r") == {"problems": [
		`"sorted by" can't take "ignoring case": to put text in order, write "sorted by field named by $params.k alphabetically ignoring case"`,
	]}
}

_left_root(left) := concat("", [left, ` can't follow "whose", which reads a field of each item: put it on the right of the phrase, or write "field named by `, left, `" to read the field it names`])

_left_root_on_the_right(left) := concat("", [left, ` can't follow "whose", which reads a field of each item: put it on the right of the phrase`])

test_a_params_path_on_the_left_of_whose_is_written_wrong if {
	every sentence, left in {
		"count of xs whose $params.q is 1 is 0": "$params.q",
		"count of xs whose $input.q is null is 0": "$input.q",
		"sum of xs.v whose $params.q exists is 0": "$params.q",
		"every xs whose $params.q is at most v exists": "$params.q",
		"some xs whose $input.a.b does not exist exists": "$input.a.b",
		"every xs whose n is at least 1 and whose $input.q is at least z exists": "$input.q",
		"count of xs whose $params.k is in $params.l ignoring case is 0": "$params.k",
		"count of xs whose $params.l[0] is 1 is 0": "$params.l[0]",
		"count of xs whose $params.l[0].k is 1 is 0": "$params.l[0].k",
		"count of xs whose first of $params.l is 1 is 0": "first of $params.l",
		"count of xs whose item 2 of $params.l is 1 is 0": "item 2 of $params.l",
		`count of xs whose $params."a b" is 1 is 0`: `$params."a b"`,
		"count of ys plus count of xs whose $params.q is 1 is 0": "$params.q",
		`count of xs whose $params["a b"] is 1 is 0`: `$params."a b"`,
	} {
		ergo._sentence(sentence).problems == [_left_root(left)]
	}
}

test_a_root_on_the_left_of_whose_where_field_named_by_would_not_read_is_only_told_to_move if {
	every sentence, left in {
		"count of xs whose $params.limits named by kind is 1 is 0": "$params.limits named by kind",
		"count of xs whose $params.m named by $input.k is 1 is 0": "$params.m named by $input.k",
		"count of xs whose $params.m[k] is 1 is 0": "$params.m[k]",
		"count of xs whose $params is 1 is 0": "$params",
		"count of xs whose $input exists is 0": "$input",
		"count of xs whose count of $params.l is 1 is 0": "$params.l",
		"count of xs whose sum of $input.l is 1 is 0": "$input.l",
		"count of xs whose days elapsed from $params.a to t is at most 3 is 0": "$params.a",
		"count of xs whose hours elapsed from t to $input.b is at most 3 is 0": "$input.b",
	} {
		ergo._sentence(sentence).problems == [_left_root_on_the_right(left)]
	}
	ergo._sentence("count of xs whose days elapsed from $params.a to $input.b is at most 3 is 0").problems == [_left_root_on_the_right("$input.b"), _left_root_on_the_right("$params.a")]
}

test_a_root_on_the_left_of_the_whose_of_a_for_or_from_line_is_written_wrong if {
	ergo._for_line("every xs whose $params.q is more than v as x").problems == [_left_root("$params.q")]
	ergo._for_line("first of xs whose $input.q is 1 as x").problems == [_left_root("$input.q")]
	ergo._for_line("every xs whose $params.m named by key is 1, if any, as x").problems == [_left_root_on_the_right("$params.m named by key")]
	ergo._from_line("prs whose $params.q is 1").problems == [_left_root("$params.q")]
	ergo._from_line("prs whose every $params.l is 1").problems == [_left_root_on_the_right("$params.l")]
	ergo._from_line("prs whose some $input.l exists").problems == [_left_root_on_the_right("$input.l")]
}

test_a_root_on_the_right_of_whose_or_after_that_is_not_moved if {
	every sentence in [
		"count of xs whose v is $params.q is 0",
		"count of xs whose field named by $params.q is 1 is 0",
		"count of xs that is $params.q is 0",
		"count of xs whose v is count of $params.l is 0",
		"count of xs whose days elapsed from t to u is at most $params.n is 0",
		"$params.q is 1",
		"count of $params.l whose v is 1 is 0",
	] {
		not ergo._sentence(sentence).problems
	}
	not ergo._from_line("$input.prs whose v is $params.q").problems
}

test_a_check_that_reads_as_a_from_line_with_a_root_on_the_left_of_its_whose_still_doesnt_parse if {
	ergo._sentence(`artifact.attestations named by each of $params.required_tests whose $input.deployment.change_type is "normal"`).problems == ["doesn't parse"]
}

test_field_named_by_reads_after_sorted_by if {
	every line in [
		"first of xs sorted by field named by k as r",
		"last of xs sorted by field named by $params.s as r",
		"first of xs sorted by field named by $input.s alphabetically as r",
		"item 2 of xs sorted by field named by pc.k as r",
		"every ws as w, first of ys sorted by field named by w.k as r",
		"first of xs sorted by field named by $params.s alphabetically ignoring case as r",
	] {
		"items" in object.keys(ergo._for_line(line))
	}
}
