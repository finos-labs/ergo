use super::{Slot, at};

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
