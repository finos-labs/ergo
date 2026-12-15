use super::{Position, byte_of_char, byte_of_line_column, line_end, position};

fn at(line: u32, character: u32) -> Position {
    Position { line, character }
}

#[test]
fn a_position_counts_utf16_code_units_after_accents_and_an_emoji() {
    let text = "a: thé 🍵 x\n";
    let x = text.find('x').unwrap();
    assert_eq!(position(text, x), at(0, 10));
}

#[test]
fn a_position_counts_lines_ended_by_a_line_feed_a_carriage_return_or_both() {
    let text = "a\nb\r\nc\rd: 🍵x";
    let x = text.find('x').unwrap();
    assert_eq!(position(text, x), at(3, 5));
    assert_eq!(position(text, text.find('c').unwrap()), at(2, 0));
}

#[test]
fn a_position_past_the_end_is_the_end_of_the_text() {
    let text = "a\nbé";
    assert_eq!(position(text, text.len()), at(1, 2));
    assert_eq!(position(text, 1000), at(1, 2));
}

#[test]
fn a_byte_inside_a_character_is_the_start_of_that_character() {
    let text = "🍵x";
    assert_eq!(position(text, 2), at(0, 0));
}

#[test]
fn a_character_index_from_the_yaml_parser_is_found_after_an_emoji() {
    let text = "key: \"🍵\" y\n";
    let byte = byte_of_char(text, 9);
    assert_eq!(&text[byte..byte + 1], "y");
    assert_eq!(position(text, byte), at(0, 10));
    assert_eq!(byte_of_char(text, 1000), text.len());
}

#[test]
fn a_line_and_byte_column_from_the_json_parser_is_found_after_an_emoji() {
    let text = "{\"d\": \"thé 🍵\", x}\n";
    let byte = byte_of_line_column(text, 1, 20);
    assert_eq!(&text[byte..byte + 1], "x");
    assert_eq!(position(text, byte), at(0, 17));
}

#[test]
fn a_json_column_on_a_later_line_counts_from_the_start_of_that_line() {
    let text = "{\"ergo_spec\": \"v\",\n \"a\": [1, x]}\n";
    let byte = byte_of_line_column(text, 2, 11);
    assert_eq!(&text[byte..byte + 1], "x");
    assert_eq!(position(text, byte), at(1, 10));
}

#[test]
fn a_json_column_of_zero_is_the_start_of_its_line_and_one_past_the_end_is_clamped() {
    let text = "{\n";
    assert_eq!(byte_of_line_column(text, 2, 0), text.len());
    assert_eq!(byte_of_line_column(text, 1, 0), 0);
    assert_eq!(byte_of_line_column(text, 1, 99), 1);
    assert_eq!(byte_of_line_column(text, 9, 1), text.len());
}

#[test]
fn the_end_of_a_line_is_before_its_line_break() {
    let text = "ab\r\ncd\n";
    assert_eq!(line_end(text, 0), 2);
    assert_eq!(line_end(text, 5), 6);
    assert_eq!(line_end(text, text.len()), text.len());
}
