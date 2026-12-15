use super::{Item, at};
use crate::lsp::format::Format;
use crate::lsp::place::{Position, Range};

fn here(line: u32, character: u32) -> Position {
    Position { line, character }
}

fn words(format: Format, text: &str, line: u32, character: u32) -> Vec<String> {
    at(format, text, here(line, character))
        .into_iter()
        .map(|item| item.word)
        .collect()
}

#[test]
fn the_words_the_parser_expected_at_the_cursor_are_offered_where_the_cursor_is() {
    let text = "requirements:\n  r:\n    checks: {age: it.age is at lest}\n";
    let item = |word: &str| Item {
        word: word.to_string(),
        range: Range {
            start: here(2, 31),
            end: here(2, 31),
        },
    };
    assert_eq!(
        at(Format::Yaml, text, here(2, 31)),
        [item("least"), item("most")]
    );
}

#[test]
fn a_word_being_typed_is_replaced_from_where_it_starts() {
    let text = "requirements:\n  r:\n    checks: {age: 'it.label is \"🍵\" ig'}\n";
    let found = at(Format::Yaml, text, here(2, 38));
    assert_eq!(
        found,
        [Item {
            word: "ignoring".to_string(),
            range: Range {
                start: here(2, 36),
                end: here(2, 38),
            },
        }]
    );
}

#[test]
fn the_sentence_under_the_cursor_is_read_as_its_kind() {
    let text =
        "requirements:\n  r:\n    checks:\n      a: x is at \n      b:\n        for: every xs \n";
    assert_eq!(words(Format::Yaml, text, 3, 17), ["least", "most"]);
    assert!(
        words(Format::Yaml, text, 5, 22).contains(&"as".to_string()),
        "{:?}",
        words(Format::Yaml, text, 5, 22)
    );
}

#[test]
fn nothing_is_offered_outside_a_sentence_or_in_a_file_that_does_not_read() {
    let text = "description: x is at \nrequirements:\n  r:\n    checks: {age: x is at }\n";
    assert_eq!(words(Format::Yaml, text, 0, 21), Vec::<String>::new());
    assert_eq!(words(Format::Yaml, text, 3, 4), Vec::<String>::new());
    assert_eq!(
        words(Format::Yaml, "requirements: [\n", 0, 15),
        Vec::<String>::new()
    );
}

#[test]
fn a_json_sentence_is_completed_after_its_escapes() {
    let text =
        r#"{"requirements": {"r": {"checks": {"age": "it.label is \"\u00e9\" ignoring "}}}}"#;
    let character = text.find("ignoring ").unwrap() as u32 + 9;
    assert_eq!(
        words(Format::Json, text, 0, character),
        ["case", "surrounding"]
    );
}
