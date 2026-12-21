use super::{Colour, Type, of_text};
use crate::lsp::format::Format;
use Type::{Keyword, Number, Parameter, Property, String, Variable};

fn colours(text: &str) -> Vec<(u32, u32, u32, Type)> {
    of_text(Format::Yaml, text)
        .into_iter()
        .map(
            |Colour {
                 start,
                 length,
                 kind,
             }| (start.line, start.character, length, kind),
        )
        .collect()
}

fn checks(sentences: &[&str]) -> std::string::String {
    let mut text = "requirements:\n  r:\n    checks:\n".to_string();
    for (at, sentence) in sentences.iter().enumerate() {
        text.push_str(&format!("      c{at}: {sentence}\n"));
    }
    text
}

#[test]
fn each_word_of_a_check_gets_the_type_of_its_class() {
    let text = checks(&[
        "p.b is \"x\"",
        "$params.n is at least 2",
        "t is true",
        "u is null",
    ]);
    assert_eq!(
        colours(&text),
        [
            (3, 10, 1, Variable),
            (3, 12, 1, Property),
            (3, 14, 2, Keyword),
            (3, 17, 3, String),
            (4, 10, 7, Parameter),
            (4, 18, 1, Property),
            (4, 20, 2, Keyword),
            (4, 23, 2, Keyword),
            (4, 26, 5, Keyword),
            (4, 32, 1, Number),
            (5, 10, 1, Variable),
            (5, 12, 2, Keyword),
            (5, 15, 4, Keyword),
            (6, 10, 1, Variable),
            (6, 12, 2, Keyword),
            (6, 15, 4, Keyword),
        ]
    );
}

#[test]
fn from_for_and_example_lines_are_coloured_as_their_reader_reads_them() {
    let text = "subjects:
  s:
    from: every xs whose k is 1
    identified_by: its position
requirements:
  r:
    checks:
      c:
        for: every ys as y
        assert: y is 1
tests:
  examples:
    - for: one of ys as y
      when: y becomes the value v
";
    let found = colours(text);
    let on = |line: u32| -> Vec<(u32, u32, Type)> {
        found
            .iter()
            .filter(|colour| colour.0 == line)
            .map(|&(_, character, length, kind)| (character, length, kind))
            .collect()
    };
    assert_eq!(
        on(2),
        [
            (10, 5, Keyword),
            (16, 2, Variable),
            (19, 5, Keyword),
            (25, 1, Variable),
            (27, 2, Keyword),
            (30, 1, Number)
        ]
    );
    assert_eq!(on(3), []);
    assert_eq!(
        on(8),
        [
            (13, 5, Keyword),
            (19, 2, Variable),
            (22, 2, Keyword),
            (25, 1, Variable)
        ]
    );
    assert_eq!(
        on(9),
        [(16, 1, Variable), (18, 2, Keyword), (21, 1, Number)]
    );
    assert_eq!(
        on(12),
        [
            (11, 3, Keyword),
            (15, 2, Keyword),
            (18, 2, Variable),
            (21, 2, Keyword),
            (24, 1, Variable)
        ]
    );
    assert_eq!(
        on(13),
        [
            (12, 1, Variable),
            (14, 7, Keyword),
            (22, 3, Keyword),
            (26, 5, Keyword),
            (32, 1, Variable)
        ]
    );
}

#[test]
fn a_sentence_that_does_not_read_gets_no_colour() {
    assert_eq!(colours(&checks(&["x is at lest", "x is", "x is 1 1"])), []);
}

#[test]
fn a_word_written_over_two_lines_is_left_out_and_the_others_kept() {
    let text = "requirements:\n  r:\n    checks:\n      c0: \"x is \\\"a\n        b\\\"\"\n";
    assert_eq!(colours(text), [(3, 11, 1, Variable), (3, 13, 2, Keyword)]);
}

#[test]
fn a_sentence_an_alias_repeats_is_coloured_once_where_it_is_written() {
    let text = checks(&["&s x is 1", "*s"]);
    assert_eq!(
        colours(&text),
        [
            (3, 13, 1, Variable),
            (3, 15, 2, Keyword),
            (3, 18, 1, Number)
        ]
    );
}

#[test]
fn json_yaml_that_does_not_read_and_a_file_with_no_sentence_get_no_colour() {
    let json = "{\"requirements\": {\"r\": {\"checks\": {\"c\": \"x is 1\"}}}}";
    assert_eq!(of_text(Format::Json, json), []);
    assert_eq!(colours("requirements: [\n"), []);
    assert_eq!(colours(""), []);
    assert_eq!(colours("a: x is 1\n"), []);
}
