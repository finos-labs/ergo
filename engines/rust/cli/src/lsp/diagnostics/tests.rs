use super::{Diagnostic, of_text};
use crate::lsp::format::Format;
use crate::lsp::place::{Position, Range};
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

#[test]
fn yaml_that_reads_and_follows_the_spec_has_no_diagnostic() {
    let text = format!("ergo_spec: {SPEC}\nrequirements: {{}}\n");
    assert_eq!(of_text(Format::Yaml, &text), []);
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
        of_text(Format::Yaml, "x: \"a\nb\"\nergo_spec: v0.8\n"),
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
        of_text(Format::Yaml, "base: &b\n  ergo_spec: v0.8\n<<: *b\n"),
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
        of_text(
            Format::Json,
            "{\"\\ud83c\\udf75\": 1,\n \"ergo\\u005fspec\" :\t\"v0.8\" }"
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
        of_text(
            Format::Json,
            "{\"ergo_spec\": \"v0.1\", \"ergo_spec\": {\"a\": \"}\"}}"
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
        of_text(Format::Yaml, "description: x\nergo_spec: v0.8\n"),
        one(
            (1, 0),
            (1, 15),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn an_ergo_spec_that_is_not_a_string_gets_the_engine_problem_on_its_key() {
    assert_eq!(
        of_text(Format::Yaml, "ergo_spec: [v0.8]\n"),
        one((0, 0), (0, 9), "not a string")
    );
}

#[test]
fn json_for_another_spec_version_gets_the_engine_problem_on_its_ergo_spec_member() {
    assert_eq!(
        of_text(
            Format::Json,
            "{\"description\": \"thé 🍵\", \"ergo_spec\": \"v0.8\"}"
        ),
        one(
            (0, 26),
            (0, 45),
            &format!("unsupported version v0.8, expected {SPEC}")
        )
    );
}

#[test]
fn a_policy_without_ergo_spec_gets_no_underline_from_the_server_yet() {
    assert_eq!(of_text(Format::Yaml, "requirements: {}\n"), []);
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
        of_text(Format::Yaml, text),
        one((2, 31), (2, 35), "doesn't parse: expected least, most")
    );
}

#[test]
fn a_sentence_that_stops_at_its_end_is_underlined_on_its_last_word() {
    let text = "requirements:\n  r:\n    checks: {age: '  it.age is at least  '}\n";
    assert_eq!(
        of_text(Format::Yaml, text),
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
        of_text(Format::Yaml, text),
        one((2, 31), (2, 35), "unclosed quote at column 12")
    );
}

#[test]
fn a_sentence_problem_without_a_column_is_underlined_on_the_whole_sentence() {
    let text = "{\"tests\": {\"examples\": [{\"for\": \" evry xs as x \"}]}}";
    let found = of_text(Format::Json, text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].range, range((0, 34), (0, 46)));
}

#[test]
fn a_sentence_problem_comes_after_the_ergo_spec_problem() {
    let text = "ergo_spec: v0.8\nrequirements:\n  r:\n    checks: {age: it.age is at lest}\n";
    let found = of_text(Format::Yaml, text);
    let lines: Vec<u32> = found.iter().map(|found| found.range.start.line).collect();
    assert_eq!(lines, [0, 3]);
}
