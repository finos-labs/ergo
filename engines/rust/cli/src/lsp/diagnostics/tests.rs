use super::{Diagnostic, STOPPED, checked, of_text};
use crate::lsp::format::Format;
use crate::lsp::place::{Lines, Position, Range};
use ergo_policy_engine::SPEC;

fn range(start: (u32, u32), end: (u32, u32)) -> Range {
    Range {
        start: Position {
            line: start.0,
            character: start.1,
        },
        end: Position {
            line: end.0,
            character: end.1,
        },
    }
}

fn one(start: (u32, u32), end: (u32, u32), message: &str) -> Vec<Diagnostic> {
    vec![Diagnostic {
        range: range(start, end),
        message: message.to_string(),
    }]
}

fn saying(format: Format, text: &str, message: impl Fn(&str) -> bool) -> Vec<Diagnostic> {
    of_text(format, text)
        .into_iter()
        .filter(|found| message(&found.message))
        .collect()
}

fn version_problem(found: &str) -> bool {
    found.starts_with("unsupported version") || found == "not a string"
}

fn sentence_problem(found: &str) -> bool {
    found.starts_with("doesn't parse") || found.starts_with("unclosed quote")
}

fn valid(lines: &str) -> String {
    format!(
        "ergo_spec: {SPEC}\nsubjects:\n  d:\n    from: every ds\n    identified_by: id\n{lines}requirements:\n  r:\n    subject: d\n    checks:\n      c: it.a exists\n"
    )
}

#[test]
fn yaml_that_the_engine_accepts_has_no_diagnostic() {
    assert_eq!(of_text(Format::Yaml, &valid("")), []);
}

#[test]
fn an_engine_that_stops_on_a_policy_gives_one_underline_on_the_first_line() {
    let lines = Lines::new("ergo_spec: x\nrequirements: {}\n");
    assert_eq!(
        checked(&lines, || panic!("the engine stopped")),
        one((0, 0), (0, 12), STOPPED)
    );
}

#[test]
fn an_engine_that_does_not_stop_gives_its_own_underlines() {
    let lines = Lines::new("ergo_spec: x\n");
    assert_eq!(
        checked(&lines, || one((0, 11), (0, 12), "found")),
        one((0, 11), (0, 12), "found")
    );
}

#[test]
fn a_structure_problem_is_underlined_from_the_key_it_names_to_the_end_of_its_value() {
    assert_eq!(
        of_text(Format::Yaml, &valid("    of: x\n")),
        one((5, 4), (5, 9), "unknown field")
    );
}

#[test]
fn a_structure_problem_about_a_key_that_holds_a_mapping_is_underlined_on_the_key() {
    let text = valid("").replace(
        "      c: it.a exists\n",
        "      c:\n        op: eq\n        assert: x exists\n",
    );
    assert_eq!(
        of_text(Format::Yaml, &text),
        one((9, 6), (9, 7), "unknown field op")
    );
}

#[test]
fn a_structure_problem_in_json_is_underlined_on_the_member_it_names() {
    let text = format!(
        "{{\"ergo_spec\": \"{SPEC}\", \"subjects\": {{\"d\": {{\"from\": \"every ds\", \"identified_by\": \"id\", \"of\": 1}}}}, \"requirements\": {{\"r\": {{\"subject\": \"d\", \"checks\": {{\"c\": \"it.a exists\"}}}}}}}}"
    );
    let start = text.find("\"of\"").unwrap() as u32;
    assert_eq!(
        of_text(Format::Json, &text),
        one((0, start), (0, start + 7), "unknown field")
    );
}

#[test]
fn a_structure_problem_whose_key_is_not_written_goes_on_the_nearest_written_key_with_its_name() {
    let text = valid("").replace("    checks:\n      c: it.a exists\n", "");
    assert_eq!(
        of_text(Format::Yaml, &text),
        one(
            (6, 2),
            (6, 3),
            "checks: missing: write at least one check, a name and then a sentence"
        )
    );
}

#[test]
fn a_structure_problem_with_no_written_key_goes_on_the_first_line_with_its_name() {
    let text = format!("ergo_spec: {SPEC}\n");
    assert_eq!(
        of_text(Format::Yaml, &text),
        one(
            (0, 0),
            (0, text.trim_end().len() as u32),
            "requirements: missing: write at least one requirement, with its subject and its checks"
        )
    );
}

#[test]
fn a_policy_without_ergo_spec_gets_the_engine_problem_on_its_first_line() {
    let text = valid("").replace(&format!("ergo_spec: {SPEC}\n"), "");
    assert_eq!(
        of_text(Format::Yaml, &text),
        one(
            (0, 0),
            (0, 9),
            &format!("policy ergo_spec: missing: write the spec version, like \"{SPEC}\"")
        )
    );
}

#[test]
fn a_structure_problem_a_sentence_underline_already_gives_is_not_given_again() {
    let text = valid("").replace(
        "      c: it.a exists\n",
        "      c: it.age is at lest\n      l:\n        assert:\n          - it.a exists\n          - it.b is at\n",
    );
    assert_eq!(
        of_text(Format::Yaml, &text),
        [
            Diagnostic {
                range: range((9, 22), (9, 26)),
                message: "doesn't parse: expected least, most".to_string(),
            },
            Diagnostic {
                range: range((13, 12), (13, 22)),
                message: "\"at\" is a word of the grammar: write \".at\"".to_string(),
            },
        ]
    );
}

#[test]
fn a_structure_problem_beside_sentence_problems_in_the_same_check_is_still_given() {
    let text = valid("").replace(
        "      c: it.a exists\n",
        "      c:\n        for: every xs whos y is 1 as x\n        assert: x is at lest 1\n        any_of:\n          o: x exists\n",
    );
    let found: Vec<String> = of_text(Format::Yaml, &text)
        .into_iter()
        .map(|found| found.message)
        .collect();
    assert_eq!(
        found,
        [
            "unknown field any_of",
            "doesn't parse: expected least, most",
            "doesn't parse: expected as, named, that, whose",
        ]
    );
}

#[test]
fn yaml_that_does_not_parse_is_underlined_from_where_the_parser_stopped_to_the_end_of_that_line() {
    let text = "ergo_spec: v9.99-dev\nrequirements:\n  a: 1\n b: 2\n";
    assert_eq!(
        of_text(Format::Yaml, text),
        one(
            (3, 1),
            (3, 5),
            "isn't valid YAML: while parsing a block mapping, did not find expected key at byte 43 line 4 column 2"
        )
    );
}

#[test]
fn a_yaml_stop_after_an_emoji_on_its_line_is_placed_in_utf16_code_units() {
    let text = "description: thé\nkey: \"🍵\" y\n";
    assert_eq!(
        of_text(Format::Yaml, text),
        one(
            (1, 10),
            (1, 11),
            "isn't valid YAML: invalid trailing content after double-quoted scalar at byte 26 line 2 column 10"
        )
    );
}

#[test]
fn a_yaml_stop_at_the_end_of_the_file_is_an_empty_range_there() {
    let text = "a: [1, 2\n";
    let found = of_text(Format::Yaml, text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].range, range((1, 0), (1, 0)));
}

#[test]
fn a_yaml_value_json_can_not_hold_is_underlined_from_where_it_is_written() {
    let text = "description: x\nlimit: .inf\n";
    assert_eq!(
        of_text(Format::Yaml, text),
        one(
            (1, 7),
            (1, 11),
            "is valid YAML that JSON can't hold: .inf isn't a JSON number"
        )
    );
}

#[test]
fn a_control_character_is_underlined_from_that_character() {
    let text = "description: thé\nx: \"🍵\u{1}\"\n";
    assert_eq!(
        of_text(Format::Yaml, text),
        one(
            (1, 6),
            (1, 8),
            "isn't valid YAML: line 2 holds the control character U+0001, which YAML doesn't allow"
        )
    );
}

#[test]
fn an_ergo_spec_after_a_quoted_value_the_engine_indents_again_is_underlined_where_it_is_written() {
    assert_eq!(
        saying(
            Format::Yaml,
            "x: \"a\nb\"\nergo_spec: v0.8\n",
            version_problem
        ),
        one(
            (2, 0),
            (2, 15),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn an_ergo_spec_a_merge_key_brings_in_is_underlined_on_that_merge_key() {
    assert_eq!(
        saying(
            Format::Yaml,
            "base: &b\n  ergo_spec: v0.8\n<<: *b\n",
            version_problem
        ),
        one(
            (2, 0),
            (2, 6),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn json_for_another_spec_version_after_an_escaped_key_gets_the_engine_problem_on_its_member() {
    assert_eq!(
        saying(
            Format::Json,
            "{\"\\ud83c\\udf75\": 1,\n \"ergo\\u005fspec\" :\t\"v0.8\" }",
            version_problem
        ),
        one(
            (1, 1),
            (1, 26),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn json_whose_ergo_spec_is_written_twice_is_underlined_on_the_last_one() {
    assert_eq!(
        saying(
            Format::Json,
            "{\"ergo_spec\": \"v0.1\", \"ergo_spec\": {\"a\": \"}\"}}",
            version_problem
        ),
        one((0, 22), (0, 33), "not a string")
    );
}

#[test]
fn json_that_does_not_parse_is_underlined_where_the_parser_stopped() {
    let text = "{\"d\": \"thé 🍵\", x}\n";
    assert_eq!(
        of_text(Format::Json, text),
        one(
            (0, 16),
            (0, 18),
            "isn't valid JSON: key must be a string at line 1 column 20"
        )
    );
}

#[test]
fn a_json_file_is_read_as_json_and_not_as_yaml() {
    let text = format!("ergo_spec: {SPEC}\n");
    assert_eq!(
        of_text(Format::Json, &text),
        one(
            (0, 0),
            (0, text.trim_end().len() as u32),
            "isn't valid JSON: expected value at line 1 column 1"
        )
    );
}

#[test]
fn yaml_for_another_spec_version_gets_the_engine_problem_on_its_ergo_spec_line() {
    assert_eq!(
        of_text(
            Format::Yaml,
            &valid("").replace(&format!("ergo_spec: {SPEC}"), "ergo_spec: v0.8")
        ),
        one(
            (0, 0),
            (0, 15),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn an_ergo_spec_that_is_not_a_string_gets_the_engine_problem_on_its_key() {
    assert_eq!(
        saying(Format::Yaml, "ergo_spec: [v0.8]\n", version_problem),
        one((0, 0), (0, 9), "not a string")
    );
}

#[test]
fn json_for_another_spec_version_gets_the_engine_problem_on_its_ergo_spec_member() {
    assert_eq!(
        saying(
            Format::Json,
            "{\"description\": \"thé 🍵\", \"ergo_spec\": \"v0.8\"}",
            version_problem
        ),
        one(
            (0, 26),
            (0, 45),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn a_yaml_that_does_not_parse_gets_only_the_parser_underline() {
    let found = of_text(Format::Yaml, "ergo_spec: v0.8\nb: [\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].message.starts_with("isn't valid YAML: "),
        "{found:?}"
    );
}

#[test]
fn a_sentence_that_does_not_parse_is_underlined_on_the_word_it_stopped_at_with_the_words_it_expected()
 {
    let text = "requirements:\n  r:\n    checks: {age: it.age is at lest}\n";
    assert_eq!(
        saying(Format::Yaml, text, sentence_problem),
        one((2, 31), (2, 35), "doesn't parse: expected least, most")
    );
}

#[test]
fn a_sentence_that_stops_at_its_end_is_underlined_on_its_last_word() {
    let text = "requirements:\n  r:\n    checks: {age: '  it.age is at least  '}\n";
    assert_eq!(
        saying(Format::Yaml, text, sentence_problem),
        one(
            (2, 34),
            (2, 39),
            "doesn't parse: expected a number, a path, a string, count, days, false, first, hours, item, last, minutes, null, seconds, sum, true, weeks"
        )
    );
}

#[test]
fn a_sentence_problem_with_a_column_is_underlined_from_its_quote_to_the_end_of_that_string() {
    let text = "requirements:\n  r:\n    checks: {name: 'it.name is \"thé'}\n";
    assert_eq!(
        saying(Format::Yaml, text, sentence_problem),
        one((2, 31), (2, 35), "unclosed quote at column 12")
    );
}

#[test]
fn a_sentence_problem_without_a_column_is_underlined_on_the_whole_sentence() {
    let text = "{\"tests\": {\"examples\": [{\"for\": \" evry xs as x \"}]}}";
    let found = saying(Format::Json, text, |found| {
        !found.starts_with("requirements: ") && !found.starts_with("policy ")
    });
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].range, range((0, 34), (0, 46)));
}

#[test]
fn a_sentence_problem_comes_after_the_structure_problems() {
    let text = "ergo_spec: v0.8\nrequirements:\n  r:\n    checks: {age: it.age is at lest}\n";
    let found = of_text(Format::Yaml, text);
    let lines: Vec<u32> = found.iter().map(|found| found.range.start.line).collect();
    assert_eq!(lines, [2, 0, 3]);
}
