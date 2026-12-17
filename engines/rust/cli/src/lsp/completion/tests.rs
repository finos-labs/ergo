use super::{Item, Kind, at};
use crate::lsp::format::Format;
use crate::lsp::place::{Position, Range};

fn here(line: u32, character: u32) -> Position {
    Position { line, character }
}

fn offered(kind: Kind, words: &[&str], start: Position, end: Position) -> Vec<Item> {
    words
        .iter()
        .map(|word| Item {
            word: word.to_string(),
            range: Range { start, end },
            kind,
        })
        .collect()
}

#[test]
fn the_keys_the_schema_lists_where_a_key_is_typed_are_offered_but_the_ones_written() {
    let text = "ergo_spec: x\nrequirements:\n  r:\n    subject: d\n    re";
    assert_eq!(
        at(Format::Yaml, text, here(4, 6)),
        offered(
            Kind::Key,
            &["checks", "description", "meta", "min_subjects", "require"],
            here(4, 4),
            here(4, 6)
        )
    );
}

#[test]
fn the_values_the_schema_lists_after_a_key_are_offered() {
    let text = "requirements:\n  r:\n    require: \n";
    assert_eq!(
        at(Format::Yaml, text, here(2, 13)),
        offered(Kind::Value, &["every", "some"], here(2, 13), here(2, 13))
    );
}

#[test]
fn no_key_is_offered_in_the_middle_of_a_word_or_in_json() {
    let text = "requirements:\n  r:\n    subject: d\n";
    assert_eq!(words(Format::Yaml, text, 2, 4), Vec::<String>::new());
    assert_eq!(words(Format::Yaml, text, 2, 6), Vec::<String>::new());
    let json = "{\"requirements\": {\"r\": {\"\": 1}}}";
    assert_eq!(words(Format::Json, json, 0, 25), Vec::<String>::new());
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
        kind: Kind::Word,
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
            kind: Kind::Word,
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
