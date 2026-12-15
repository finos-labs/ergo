use super::{Error, parse, repeated_keys, scalars, top_key};

fn stop(text: &str) -> Option<usize> {
    parse(text).unwrap_err().at()
}

#[test]
fn a_control_character_stops_reading_at_that_character_counted_in_characters() {
    assert_eq!(
        parse("d: 🍵\nx: \"\u{1}\"\n"),
        Err(Error::Invalid(
            "line 2 holds the control character U+0001, which YAML doesn't allow".to_string(),
            Some(9)
        ))
    );
}

#[test]
fn a_syntax_error_stops_reading_where_the_parser_stopped_counted_in_characters() {
    assert_eq!(
        stop("ergo_spec: v9.99-dev\nrequirements:\n  a: 1\n b: 2\n"),
        Some(43)
    );
    assert_eq!(stop("description: thé\nkey: \"🍵\" y\n"), Some(26));
    assert_eq!(stop("a: 1\n---\nb: [\n"), Some(14));
}

#[test]
fn a_stop_after_a_quoted_value_indented_again_is_counted_in_the_text_as_written() {
    assert_eq!(stop("x: \"a\nb\"\ny: [\n"), Some(14));
    assert_eq!(stop("x: \"a\nb\"\nz: 'c\nd'\ny: [\n"), Some(23));
}

#[test]
fn a_stop_after_a_next_line_character_is_counted_with_that_character_as_one() {
    assert_eq!(stop("x: a\u{85}y: [\n"), Some(10));
}

#[test]
fn a_value_or_key_json_can_not_hold_stops_reading_where_it_is_written() {
    assert_eq!(
        parse("description: x\nlimit: .inf\n"),
        Err(Error::NotJson(
            ".inf isn't a JSON number".to_string(),
            Some(22)
        ))
    );
    assert_eq!(stop("a: 1\n~: 2\n"), Some(5));
    assert_eq!(stop("a: 1\nb: !!int x\n"), Some(8));
}

#[test]
fn a_directive_stops_reading_at_the_start_of_its_line() {
    assert_eq!(stop("%FOO bar\n---\na: 1\n"), Some(0));
    assert_eq!(stop("# c\n%YAML 1.2\n---\na: 1\n"), Some(4));
    assert_eq!(stop("\u{feff}%FOO\n---\na: 1\n"), Some(1));
    assert_eq!(stop("a: 1\n...\n%FOO\n---\nb: 2\n"), Some(9));
}

#[test]
fn a_refusal_stops_reading_at_the_node_it_refuses() {
    assert_eq!(stop("a: &x 1\nb: {*x : 1, *x : 2}\n"), Some(20));
    assert_eq!(stop("a: 1\nb: *nowhere\n"), Some(8));
}

#[test]
fn repeated_keys_stop_where_parse_does() {
    assert_eq!(
        repeated_keys("description: x\nlimit: .inf\n")
            .unwrap_err()
            .at(),
        Some(22)
    );
}

#[test]
fn a_top_key_spans_from_the_key_to_the_end_of_its_value() {
    assert_eq!(top_key("a: 1\nergo_spec: v0.8\n", "ergo_spec"), Some(5..20));
    assert_eq!(
        top_key("ergo_spec: \"v0.8\" # old\n", "ergo_spec"),
        Some(0..17)
    );
    assert_eq!(top_key("'ergo_spec': v0.8\n", "ergo_spec"), Some(0..17));
    assert_eq!(
        top_key("x: &a v0.8\nergo_spec: *a\n", "ergo_spec"),
        Some(11..24)
    );
}

#[test]
fn a_top_key_whose_value_is_a_list_or_a_mapping_spans_the_key() {
    assert_eq!(top_key("ergo_spec: [v0.8]\n", "ergo_spec"), Some(0..9));
    assert_eq!(
        top_key("ergo_spec:\n  a: 1\nb: 2\n", "ergo_spec"),
        Some(0..9)
    );
}

#[test]
fn a_top_key_written_twice_is_the_last_one_as_parse_reads_it() {
    assert_eq!(
        top_key("ergo_spec: v0.1\nergo_spec: v0.8\n", "ergo_spec"),
        Some(16..31)
    );
}

#[test]
fn a_key_below_the_top_or_in_a_later_document_is_not_a_top_key() {
    assert_eq!(
        top_key(
            "requirements:\n  ergo_spec: v0.8\n  b: [ergo_spec]\nergo_spec: v0.7\n",
            "ergo_spec"
        ),
        Some(49..64)
    );
    assert_eq!(
        top_key("requirements:\n  ergo_spec: v0.8\n", "ergo_spec"),
        None
    );
    assert_eq!(top_key("a: 1\n---\nergo_spec: v0.8\n", "ergo_spec"), None);
    assert_eq!(top_key("- ergo_spec: v0.8\n", "ergo_spec"), None);
    assert_eq!(top_key("a: ergo_spec\n", "ergo_spec"), None);
    assert_eq!(top_key("ergo_spec: v0.8\nb: [\n", "ergo_spec"), None);
}

#[test]
fn a_top_key_after_a_quoted_value_indented_again_is_counted_in_the_text_as_written() {
    assert_eq!(
        top_key("x: \"a\nb\"\nergo_spec: v0.8\n", "ergo_spec"),
        Some(9..24)
    );
    assert_eq!(
        top_key("x: \"a\nb\"\nergo_spec: \"v0.8\nc\"\n", "ergo_spec"),
        Some(9..28)
    );
}

#[test]
fn a_top_key_after_a_next_line_character_or_an_emoji_is_counted_in_characters() {
    assert_eq!(
        top_key("x: a\u{85}ergo_spec: v0.8\n", "ergo_spec"),
        Some(5..20)
    );
    assert_eq!(
        top_key("{\"d\": \"🍵\", \"ergo_spec\": \"v0.8\"}", "ergo_spec"),
        Some(11..30)
    );
}

#[test]
fn a_top_key_a_merge_key_brings_in_is_that_merge_key_unless_it_is_written() {
    assert_eq!(
        top_key(
            "requirements: {}\nbase: &b\n  ergo_spec: v0.8\n<<: *b\n",
            "ergo_spec"
        ),
        Some(44..50)
    );
    assert_eq!(
        top_key("<<: [{a: 1}, {ergo_spec: v0.8}]\n", "ergo_spec"),
        Some(0..2)
    );
    assert_eq!(
        top_key("<<: {ergo_spec: v0.1}\nergo_spec: v0.8\n", "ergo_spec"),
        Some(22..37)
    );
    assert_eq!(
        top_key("a: &a {ergo_spec: v0.1}\n<<: *a\n<<: *a\n", "ergo_spec"),
        Some(24..30)
    );
}

#[test]
fn a_quoted_top_key_ends_at_its_closing_quote_when_a_comment_holds_the_same_quote() {
    assert_eq!(
        top_key("ergo_spec: \"v0.8\" # \"x\"\n", "ergo_spec"),
        Some(0..17)
    );
    assert_eq!(
        top_key("ergo_spec: 'v0.8' # it's\n", "ergo_spec"),
        Some(0..17)
    );
    assert_eq!(
        top_key("ergo_spec: \"v0.\n8\" # \"\n", "ergo_spec"),
        Some(0..18)
    );
}

#[test]
fn a_quoted_top_key_skips_escaped_quotes_before_its_closing_quote() {
    assert_eq!(top_key("ergo_spec: 'v''0' # '\n", "ergo_spec"), Some(0..17));
    assert_eq!(
        top_key("ergo_spec: \"v\\\"0\" # \"\n", "ergo_spec"),
        Some(0..17)
    );
}

#[test]
fn a_plain_top_key_ends_at_its_value_when_a_comment_holds_a_quote() {
    assert_eq!(
        top_key("ergo_spec: v0.8 # \"x\"\n", "ergo_spec"),
        Some(0..15)
    );
}

#[test]
fn a_key_that_is_a_list_or_a_mapping_is_a_not_json_problem_placed_where_it_starts() {
    let at = |text: &str| match parse(text) {
        Err(Error::NotJson(_, at)) => at,
        other => panic!("{other:?}"),
    };
    assert_eq!(at("? [1, 2]\n: x\n"), Some(2));
    assert_eq!(at("{[1]: 2}"), Some(1));
    assert_eq!(at("x: \"a\nb\"\n? [1]\n: 2\n"), Some(11));
    assert_eq!(at("a: 1\n? {b: 1}\n: x\n"), Some(7));
}

fn scalar(text: &str, keys: &[&str]) -> Option<std::ops::Range<usize>> {
    scalars(text)?.at(keys)
}

#[test]
fn a_scalar_spans_where_it_is_written_counted_in_characters() {
    let text = "d: 🍵\nr:\n  c: x is 1\n  l:\n    - a\n    - b c\n";
    assert_eq!(scalar(text, &["r", "c"]), Some(13..19));
    assert_eq!(scalar(text, &["r", "l", "1"]), Some(39..42));
    assert_eq!(scalar(text, &["d"]), Some(3..4));
}

#[test]
fn a_quoted_scalar_spans_its_quotes_when_a_comment_holds_the_same_quote() {
    assert_eq!(scalar("c: \"x \\\"y\" # \"\n", &["c"]), Some(3..10));
    assert_eq!(scalar("c: 'x ''y' # '\n", &["c"]), Some(3..10));
    assert_eq!(scalar("c: \"x\n  y\"\n", &["c"]), Some(3..10));
}

#[test]
fn a_block_scalar_spans_from_its_indicator_to_the_end_of_its_last_line() {
    assert_eq!(scalar("c: |\n  x is 1\nd: 2\n", &["c"]), Some(3..13));
    assert_eq!(scalar("c: >-\n  x is\n  1\n\nd: 2\n", &["c"]), Some(3..16));
}

#[test]
fn a_scalar_an_alias_or_a_merge_key_brings_in_spans_where_it_is_written() {
    assert_eq!(scalar("x: &a hello\ny: *a\n", &["y"]), Some(6..11));
    let merged = "base: &b {c: x is 1}\nr:\n  <<: *b\n";
    assert_eq!(scalar(merged, &["r", "c"]), Some(13..19));
    assert_eq!(scalar("c: &a !!str x is 1\n", &["c"]), Some(12..18));
}

#[test]
fn a_scalar_written_twice_is_the_last_one_as_parse_reads_it() {
    assert_eq!(scalar("c: a\nc: bb\n", &["c"]), Some(8..10));
}

#[test]
fn a_scalar_after_a_quoted_value_indented_again_is_counted_in_the_text_as_written() {
    assert_eq!(scalar("x: \"a\nb\"\nc: dd\n", &["c"]), Some(12..14));
}

#[test]
fn there_is_no_scalar_at_a_mapping_a_missing_key_or_in_yaml_that_does_not_read() {
    assert_eq!(scalar("c: {d: 1}\n", &["c"]), None);
    assert_eq!(scalar("c: 1\n", &["e"]), None);
    assert_eq!(scalar("c: [1]\n", &["c", "x"]), None);
    assert!(scalars("c: [\n").is_none());
}

fn key(text: &str, keys: &[&str]) -> Option<std::ops::Range<usize>> {
    scalars(text)?.key(keys)
}

#[test]
fn a_key_spans_where_it_is_written_counted_in_characters_at_any_depth() {
    let text = "d: 🍵\nr:\n  c: x is 1\n  'q k': {a: 1}\n";
    assert_eq!(key(text, &["d"]), Some(0..1));
    assert_eq!(key(text, &["r"]), Some(5..6));
    assert_eq!(key(text, &["r", "c"]), Some(10..11));
    assert_eq!(key(text, &["r", "q k"]), Some(22..27));
    assert_eq!(key(text, &["r", "q k", "a"]), Some(30..31));
}

#[test]
fn a_key_in_a_flow_mapping_or_a_list_spans_where_it_is_written() {
    assert_eq!(key("c: {d: 1, 'e': 2}\n", &["c", "d"]), Some(4..5));
    assert_eq!(key("c: {d: 1, 'e': 2}\n", &["c", "e"]), Some(10..13));
    assert_eq!(key("l:\n  - a: 1\n", &["l", "0", "a"]), Some(7..8));
}

#[test]
fn a_key_written_twice_is_the_last_one_as_parse_reads_it() {
    assert_eq!(key("c: a\nc: bb\n", &["c"]), Some(5..6));
}

#[test]
fn a_key_after_a_quoted_value_indented_again_is_counted_in_the_text_as_written() {
    assert_eq!(key("x: \"a\nb\"\nc: dd\n", &["c"]), Some(9..10));
}

#[test]
fn there_is_no_key_for_an_item_a_missing_key_a_merged_key_or_an_alias_key() {
    assert_eq!(key("l: [1]\n", &["l", "0"]), None);
    assert_eq!(key("c: 1\n", &["e"]), None);
    assert_eq!(key("c: 1\n", &[]), None);
    assert_eq!(key("base: &b {c: 1}\nr:\n  <<: *b\n", &["r", "c"]), None);
    assert_eq!(key("a: &k x\nm:\n  *k : 1\n", &["m", "x"]), None);
}
