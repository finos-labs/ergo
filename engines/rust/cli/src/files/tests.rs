use super::char_at;

#[test]
fn a_line_and_byte_column_from_the_json_parser_is_counted_in_characters_after_an_emoji() {
    let text = "{\"d\": \"thé 🍵\", x}\n";
    assert_eq!(text.chars().nth(char_at(text, 1, 20)), Some('x'));
    assert_eq!(char_at("🍵x", 1, 3), 0);
}

#[test]
fn a_json_column_on_a_later_line_counts_from_the_start_of_that_line() {
    let text = "{\"ergo_spec\": \"v\",\n \"a\": [1, x]}\n";
    assert_eq!(char_at(text, 2, 11), 29);
}

#[test]
fn a_json_column_of_zero_is_the_start_of_its_line_and_one_past_the_end_is_clamped() {
    let text = "{\n";
    assert_eq!(char_at(text, 2, 0), 2);
    assert_eq!(char_at(text, 1, 0), 0);
    assert_eq!(char_at(text, 1, 99), 1);
    assert_eq!(char_at(text, 9, 1), 2);
}
