use super::{Lines, Position, byte_of, byte_of_char, line_end, position};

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
fn the_end_of_a_line_is_before_its_line_break() {
    let text = "ab\r\ncd\n";
    assert_eq!(line_end(text, 0), 2);
    assert_eq!(line_end(text, 5), 6);
    assert_eq!(line_end(text, text.len()), text.len());
}

#[test]
fn a_position_from_the_editor_is_the_byte_it_counts_to_in_utf16_code_units() {
    let text = "a\r\nb: thé 🍵 x\nz";
    assert_eq!(&text[byte_of(text, at(1, 10))..], "x\nz");
    assert_eq!(byte_of(text, at(2, 0)), text.len() - 1);
}

#[test]
fn lines_place_a_byte_in_utf16_code_units_after_accents_and_an_emoji() {
    let text = "a: thé 🍵 x\n";
    let lines = Lines::new(text);
    assert_eq!(lines.position(text.find('x').unwrap()), at(0, 10));
    assert_eq!(lines.position(0), at(0, 0));
}

#[test]
fn lines_end_at_a_line_feed_a_carriage_return_or_both() {
    let text = "a\nb\r\nc\rd: 🍵x\r";
    let lines = Lines::new(text);
    assert_eq!(lines.position(text.find('x').unwrap()), at(3, 5));
    assert_eq!(lines.position(text.find('c').unwrap()), at(2, 0));
    assert_eq!(lines.position(text.find('\n').unwrap() + 3), at(1, 2));
    assert_eq!(lines.position(text.len()), at(4, 0));
}

#[test]
fn lines_place_a_byte_past_the_end_at_the_end_and_one_inside_a_character_at_its_start() {
    let text = "a\nb🍵";
    let lines = Lines::new(text);
    assert_eq!(lines.position(1000), at(1, 3));
    assert_eq!(lines.position(4), at(1, 1));
    assert_eq!(Lines::new("").position(3), at(0, 0));
}

#[test]
fn lines_find_the_byte_of_a_character_index_after_an_emoji() {
    let text = "key: \"🍵\" y\n";
    let lines = Lines::new(text);
    let byte = lines.byte_of_char(9);
    assert_eq!(&text[byte..byte + 1], "y");
    assert_eq!(lines.byte_of_char(0), 0);
    assert_eq!(lines.byte_of_char(1000), text.len());
}

#[test]
fn lines_give_a_range_from_two_bytes() {
    let lines = Lines::new("ab\ncd");
    assert_eq!(lines.range(1, 4).start, at(0, 1));
    assert_eq!(lines.range(1, 4).end, at(1, 1));
}

#[test]
fn a_position_past_the_end_of_its_line_or_inside_an_emoji_stays_on_its_line() {
    let text = "ab🍵\ncd";
    assert_eq!(byte_of(text, at(0, 3)), 2);
    assert_eq!(byte_of(text, at(0, 99)), 6);
    assert_eq!(byte_of(text, at(9, 0)), text.len());
}
