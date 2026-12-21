use super::Scalars;
use crate::lsp::format::Format;
use crate::lsp::place::Lines;

fn bytes(
    format: Format,
    text: &str,
    place: &str,
    sentence: &str,
    from: usize,
    to: usize,
) -> String {
    let (start, end) = Scalars::read(format, &Lines::new(text))
        .sentence(place, sentence)
        .bytes(from, to);
    text[start..end].to_string()
}

#[test]
fn characters_of_a_plain_sentence_are_where_they_are_written() {
    let text = "d: thé 🍵\nr:\n  c:  x is 1\n";
    assert_eq!(bytes(Format::Yaml, text, "/r/c", "x is 1", 2, 4), "is");
    assert_eq!(bytes(Format::Yaml, text, "/r/c", "x is 1", 6, 6), "");
}

#[test]
fn characters_of_a_folded_sentence_are_on_the_lines_they_are_written() {
    let text = "c: >-\n  x is\n\n  🍵 1\n";
    let found = Scalars::read(Format::Yaml, &Lines::new(text)).sentence("/c", "x is\n🍵 1");
    let (start, end) = found.bytes(5, 7);
    assert_eq!(&text[start..end], "🍵 ");
    assert_eq!(text[..start].matches('\n').count(), 3);
}

#[test]
fn characters_of_a_quoted_sentence_skip_its_escapes() {
    let text = "c: \"a \\\"é\\\" b\"\n";
    assert_eq!(
        bytes(Format::Yaml, text, "/c", "a \"é\" b", 2, 5),
        "\\\"é\\\""
    );
    let json = "{\"c\": [\"x\", \"th\\u00e9 is 1\"]}";
    assert_eq!(
        bytes(Format::Json, json, "/c/1", "thé is 1", 2, 3),
        "\\u00e9"
    );
}

#[test]
fn a_place_reads_its_escaped_slash_and_tilde() {
    let text = "a/b:\n  ~c: x is 1\n";
    assert_eq!(bytes(Format::Yaml, text, "/a~1b/~0c", "x is 1", 0, 1), "x");
}

#[test]
fn a_sentence_that_is_not_what_is_written_there_goes_on_the_first_character_of_its_scalar() {
    let text = "c: 'é is 1'\n";
    assert_eq!(bytes(Format::Yaml, text, "/c", "other words", 3, 5), "'");
}

#[test]
fn a_sentence_whose_place_is_not_written_goes_on_the_first_character_of_the_file() {
    let text = "é: 1\n";
    assert_eq!(bytes(Format::Yaml, text, "/c", "x is 1", 3, 5), "é");
    assert_eq!(bytes(Format::Json, "{}", "/c", "x is 1", 3, 5), "{");
}

fn key(format: Format, text: &str, keys: &[&str]) -> Option<String> {
    let keys: Vec<String> = keys.iter().map(|key| key.to_string()).collect();
    Scalars::read(format, &Lines::new(text))
        .key(&keys)
        .map(|(start, end)| text[start..end].to_string())
}

#[test]
fn a_key_spans_from_where_it_is_written_to_the_end_of_its_value_when_that_is_a_scalar() {
    let yaml = "d: 🍵\nr:\n  c: x is 1\n  m: {a: 1}\n";
    assert_eq!(key(Format::Yaml, yaml, &["d"]).as_deref(), Some("d: 🍵"));
    assert_eq!(key(Format::Yaml, yaml, &["r"]).as_deref(), Some("r"));
    assert_eq!(
        key(Format::Yaml, yaml, &["r", "c"]).as_deref(),
        Some("c: x is 1")
    );
    assert_eq!(key(Format::Yaml, yaml, &["r", "m"]).as_deref(), Some("m"));
    let json = "{\"d\": \"🍵\", \"r\": {\"c\": \"x is 1\", \"m\": {\"a\": 1}}}";
    assert_eq!(
        key(Format::Json, json, &["r", "c"]).as_deref(),
        Some("\"c\": \"x is 1\"")
    );
    assert_eq!(
        key(Format::Json, json, &["r", "m"]).as_deref(),
        Some("\"m\"")
    );
}

#[test]
fn a_key_with_no_value_in_a_flow_mapping_ends_where_the_key_ends() {
    let yaml = "r: {subject: d, re}\ns: {a: 1, re }\n";
    assert_eq!(key(Format::Yaml, yaml, &["r", "re"]).as_deref(), Some("re"));
    assert_eq!(key(Format::Yaml, yaml, &["s", "re"]).as_deref(), Some("re"));
    assert_eq!(
        key(Format::Yaml, yaml, &["r", "subject"]).as_deref(),
        Some("subject: d")
    );
}

#[test]
fn a_top_level_key_a_merge_key_brings_in_is_that_merge_key() {
    let text = "requirements: {}\nbase: &b\n  ergo_spec: v0.8\n<<: *b\n";
    assert_eq!(
        key(Format::Yaml, text, &["ergo_spec"]).as_deref(),
        Some("<<: *b")
    );
}

#[test]
fn there_is_no_key_where_the_keys_lead_nowhere() {
    assert_eq!(key(Format::Yaml, "c: 1\n", &["e"]), None);
    assert_eq!(key(Format::Yaml, "c: 1\n", &["c", "d"]), None);
    assert_eq!(key(Format::Yaml, "c: 1\n", &[]), None);
    assert_eq!(key(Format::Json, "{\"c\": 1}", &["e"]), None);
    assert_eq!(key(Format::Json, "{\"c\": 1}", &[]), None);
}

fn head(format: Format, text: &str, place: &str, sentence: &str, cursor: &str) -> Option<String> {
    let cursor = text.find(cursor).unwrap();
    Scalars::read(format, &Lines::new(text))
        .sentence(place, sentence)
        .head(text, sentence, cursor)
}

#[test]
fn the_head_of_a_sentence_is_what_it_says_before_the_cursor() {
    let text = "c:  x is at  \nd: 1\n";
    let before = |cursor: &str| head(Format::Yaml, text, "/c", "x is at", cursor);
    assert_eq!(before("t  \n").as_deref(), Some("x is a"));
    assert_eq!(before("  \nd").as_deref(), Some("x is at"));
    assert_eq!(before(" \nd").as_deref(), Some("x is at "));
    assert_eq!(before("\nd").as_deref(), Some("x is at  "));
}

#[test]
fn there_is_no_head_before_a_sentence_after_its_closing_quote_or_on_another_line() {
    let text = "c: 'x is at ' \nd: 1\n";
    let before = |cursor: &str| head(Format::Yaml, text, "/c", "x is at ", cursor);
    assert_eq!(before("' \n").as_deref(), Some("x is at "));
    assert_eq!(before(" \nd"), None);
    assert_eq!(before("'x"), None);
    assert_eq!(before("d:"), None);
}

#[test]
fn the_head_of_a_folded_sentence_folds_the_line_break_into_a_space() {
    let text = "c: >-\n  x is\n  at\n";
    assert_eq!(
        head(Format::Yaml, text, "/c", "x is at", "at").as_deref(),
        Some("x is ")
    );
}

#[test]
fn the_head_of_a_json_sentence_reads_its_escapes() {
    let text = r#"{"c": "x is at "}"#;
    assert_eq!(
        head(Format::Json, text, "/c", "x is at ", "\"}").as_deref(),
        Some("x is at ")
    );
}

#[test]
fn a_sentence_that_can_not_be_placed_has_no_head() {
    let text = "c: x is at\n";
    assert_eq!(head(Format::Yaml, text, "/c", "other", "at"), None);
}

#[test]
fn a_character_of_a_sentence_is_at_the_byte_where_it_is_written() {
    let text = "c: 'é is ''x'''\n";
    let found = Scalars::read(Format::Yaml, &Lines::new(text)).sentence("/c", "é is 'x'");
    assert_eq!(found.byte(5), Some(10));
    assert_eq!(found.byte(8), Some(15));
    assert_eq!(found.byte(9), None);
}

fn word(text: &str, place: &str, sentence: &str, from: usize, to: usize) -> Option<String> {
    Scalars::read(Format::Yaml, &Lines::new(text))
        .sentence(place, sentence)
        .word(from, to)
        .map(|(start, end)| text[start..end].to_string())
}

#[test]
fn a_word_of_a_sentence_spans_what_writes_its_characters() {
    let text = "c: \"\\x61ge is \\\"🍵\\\"\"\n";
    assert_eq!(
        word(text, "/c", "age is \"🍵\"", 0, 3).as_deref(),
        Some("\\x61ge")
    );
    assert_eq!(
        word(text, "/c", "age is \"🍵\"", 7, 10).as_deref(),
        Some("\\\"🍵\\\"")
    );
    let single = "c: 'x is ''a'''\n";
    assert_eq!(
        word(single, "/c", "x is 'a'", 5, 8).as_deref(),
        Some("''a''")
    );
}

#[test]
fn a_word_before_a_folded_line_break_ends_before_the_spaces_after_it() {
    let text = "c: x is   \n  1\n";
    assert_eq!(word(text, "/c", "x is 1", 2, 4).as_deref(), Some("is"));
    assert_eq!(word(text, "/c", "x is 1", 5, 6).as_deref(), Some("1"));
}

#[test]
fn there_is_no_word_that_is_empty_out_of_the_sentence_or_in_a_sentence_not_placed() {
    let text = "c: x is 1\n";
    assert_eq!(word(text, "/c", "x is 1", 2, 2), None);
    assert_eq!(word(text, "/c", "x is 1", 5, 7), None);
    assert_eq!(word(text, "/c", "other", 0, 1), None);
}
