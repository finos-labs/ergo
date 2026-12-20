use super::{Slot, Word, at, word_at};

fn owned(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| key.to_string()).collect()
}

fn key(mapping: &[&str], written: &[&str], start: usize) -> Option<Slot> {
    Some(Slot::Key {
        mapping: owned(mapping),
        written: owned(written),
        start,
    })
}

#[test]
fn a_key_typed_on_its_own_line_is_a_key_of_the_mapping_its_indent_puts_it_in() {
    let text = "r:\n  subject: d\n  re";
    assert_eq!(at(text, text.len()), key(&["r"], &["subject"], 18));
}

#[test]
fn an_empty_line_is_a_key_of_the_mapping_its_indent_puts_it_in() {
    let text = "r:\n  subject: d\n  \nq: 1\n";
    assert_eq!(at(text, 18), key(&["r"], &["subject"], 18));
    assert_eq!(at(text, 16), key(&[], &["q", "r"], 16));
}

#[test]
fn a_key_typed_in_an_item_of_a_list_is_a_key_of_that_item() {
    let text = "tests:\n  examples:\n    - name: a\n      ";
    assert_eq!(
        at(text, text.len()),
        key(&["tests", "examples", "0"], &["name"], text.len())
    );
}

#[test]
fn a_key_typed_before_the_rest_of_its_line_is_still_that_key() {
    let text = "r:\n  su: d\n";
    assert_eq!(at(text, 7), key(&["r"], &[], 5));
}

#[test]
fn a_value_typed_after_its_key_is_the_value_of_that_key() {
    let text = "r:\n  require: ev";
    assert_eq!(
        at(text, text.len()),
        Some(Slot::Value {
            path: owned(&["r", "require"]),
            start: 14,
        })
    );
}

#[test]
fn there_is_no_slot_when_the_text_does_not_read_with_the_cursor_in_it() {
    let text = "r: [1\n  ";
    assert_eq!(at(text, text.len()), None);
    assert_eq!(at("a:\n\tb", 5), None);
}

fn word(path: &[&str], is_key: bool, start: usize, end: usize) -> Option<Word> {
    Some(Word {
        path: owned(path),
        is_key,
        start,
        end,
    })
}

#[test]
fn a_word_under_the_cursor_is_a_key_with_its_whole_path() {
    let text = "r:\n  subject: d\n";
    assert_eq!(word_at(text, 6), word(&["r", "subject"], true, 5, 12));
    assert_eq!(word_at(text, 12), word(&["r", "subject"], true, 5, 12));
}

#[test]
fn a_word_under_the_cursor_after_a_colon_is_the_value_of_its_key() {
    let text = "r:\n  require: every\n";
    assert_eq!(word_at(text, 17), word(&["r", "require"], false, 14, 19));
}

#[test]
fn a_word_in_an_item_of_a_list_has_the_index_in_its_path() {
    let text = "tests:\n  examples:\n    - name: a\n";
    assert_eq!(
        word_at(text, 27),
        word(&["tests", "examples", "0", "name"], true, 25, 29)
    );
}

#[test]
fn no_word_is_under_a_cursor_between_words_or_in_text_that_does_not_parse() {
    let text = "r:\n  subject:  d\n";
    assert_eq!(word_at(text, 14), None);
    assert_eq!(word_at("a: [", 1), None);
}
