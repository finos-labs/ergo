use super::decoded;

fn read(raw: &str) -> (String, Vec<usize>) {
    let found = decoded(raw).unwrap();
    (found.text, found.at)
}

fn ends(raw: &str) -> Vec<usize> {
    decoded(raw).unwrap().ends
}

#[test]
fn a_plain_scalar_is_its_own_text() {
    assert_eq!(
        read("x is 1"),
        ("x is 1".to_string(), vec![0, 1, 2, 3, 4, 5, 6])
    );
}

#[test]
fn a_plain_scalar_over_two_lines_folds_the_line_break_into_a_space_on_that_break() {
    assert_eq!(
        read("x is  \n    1"),
        ("x is 1".to_string(), vec![0, 1, 2, 3, 6, 11, 12])
    );
}

#[test]
fn an_empty_line_in_a_plain_scalar_is_a_line_feed() {
    assert_eq!(read("a\n\n  b"), ("a\nb".to_string(), vec![0, 2, 5, 6]));
}

#[test]
fn a_double_quoted_scalar_maps_each_escape_to_its_backslash_counted_in_bytes() {
    assert_eq!(
        read("\"a\\\"é\\u00e9\""),
        ("a\"éé".to_string(), vec![1, 2, 4, 6, 12])
    );
}

#[test]
fn a_surrogate_pair_is_one_character() {
    assert_eq!(
        read("\"\\ud83c\\udf75 x\""),
        ("🍵 x".to_string(), vec![1, 13, 14, 15])
    );
}

#[test]
fn an_escaped_line_break_in_double_quotes_joins_the_lines() {
    assert_eq!(read("\"a \\\n  b\""), ("a b".to_string(), vec![1, 2, 7, 8]));
}

#[test]
fn a_single_quoted_scalar_reads_two_quotes_as_one() {
    assert_eq!(read("'it''s'"), ("it's".to_string(), vec![1, 2, 3, 5, 6]));
}

#[test]
fn a_quoted_scalar_over_two_lines_folds_the_line_break() {
    assert_eq!(read("'a\n   b'"), ("a b".to_string(), vec![1, 2, 6, 7]));
}

#[test]
fn a_literal_block_keeps_its_line_breaks_and_drops_its_indentation() {
    assert_eq!(
        read("|\n  x é\n  y"),
        ("x é\ny".to_string(), vec![4, 5, 6, 8, 11, 12])
    );
}

#[test]
fn a_folded_block_joins_its_lines_with_a_space() {
    assert_eq!(read(">-\n  a\n  b"), ("a b".to_string(), vec![5, 6, 9, 10]));
}

#[test]
fn a_block_with_a_comment_after_its_indicator_starts_on_the_next_line() {
    assert_eq!(read("| # note\n  a"), ("a".to_string(), vec![11, 12]));
}

#[test]
fn a_quoted_scalar_without_its_closing_quote_is_not_decoded() {
    assert_eq!(decoded("\"a"), None);
    assert_eq!(decoded("\"a\\q\""), None);
}

#[test]
fn each_character_ends_where_what_writes_it_ends() {
    assert_eq!(ends("x é"), vec![1, 2, 4]);
    assert_eq!(ends("\"\\x61\\\"🍵\""), vec![5, 7, 11]);
    assert_eq!(ends("\"\\ud83c\\udf75\""), vec![13]);
    assert_eq!(ends("'''a'"), vec![3, 4]);
    assert_eq!(ends("|\n  ab"), vec![5, 6]);
}

#[test]
fn a_character_before_a_folded_line_break_ends_before_the_spaces_and_the_break() {
    assert_eq!(ends("x is  \n  1"), vec![1, 2, 3, 4, 9, 10]);
    assert_eq!(ends("\"x \\\n  1\""), vec![2, 3, 8]);
}
