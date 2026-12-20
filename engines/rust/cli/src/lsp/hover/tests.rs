use super::{Hover, at};
use crate::lsp::format::Format;
use crate::lsp::place::{Position, Range};

fn here(line: u32, character: u32) -> Position {
    Position { line, character }
}

fn hover(text: &str, line: u32, character: u32) -> Option<Hover> {
    at(Format::Yaml, text, here(line, character))
}

const POLICY: &str = "ergo_spec: v9.99-dev\nrequirements:\n  r:\n    subject: d\n    require: every\n    checks:\n      c: a is b\n";

#[test]
fn a_key_the_schema_describes_says_its_description_and_the_range_is_the_key() {
    let found = hover(POLICY, 3, 6).unwrap();
    assert_eq!(
        found.text,
        "The name of an entry in subjects.\n\nType: `string`"
    );
    assert_eq!(
        found.range,
        Range {
            start: here(3, 4),
            end: here(3, 11)
        }
    );
}

#[test]
fn a_value_from_a_list_of_values_says_the_values_the_schema_allows() {
    let found = hover(POLICY, 4, 17).unwrap();
    assert_eq!(found.text, "Allowed values: `every`, `some`");
    assert_eq!(
        found.range,
        Range {
            start: here(4, 13),
            end: here(4, 18)
        }
    );
}

#[test]
fn the_cursor_at_the_end_of_a_word_still_says_what_the_word_is() {
    assert!(hover(POLICY, 3, 11).is_some());
}

#[test]
fn a_sentence_a_name_or_a_place_the_schema_does_not_describe_says_nothing() {
    assert_eq!(hover(POLICY, 6, 14), None);
    assert_eq!(hover(POLICY, 3, 14), None);
    assert_eq!(hover(POLICY, 3, 3), None);
    assert_eq!(hover("a: [", 0, 0), None);
}

#[test]
fn json_says_nothing() {
    let text = "{\"ergo_spec\": \"v9.99-dev\"}";
    assert_eq!(at(Format::Json, text, here(0, 4)), None);
}

#[test]
fn a_key_with_no_description_says_its_type() {
    assert_eq!(hover(POLICY, 1, 0).unwrap().text, "Type: `object`");
}
