use super::Scalars;
use crate::lsp::format::Format;

fn bytes(
    format: Format,
    text: &str,
    place: &str,
    sentence: &str,
    from: usize,
    to: usize,
) -> String {
    let (start, end) = Scalars::read(format, text)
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
    let found = Scalars::read(Format::Yaml, text).sentence("/c", "x is\n🍵 1");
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
