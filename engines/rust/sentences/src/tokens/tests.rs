use super::*;

fn token(start: usize, end: usize, kind: TokenKind) -> Token {
    Token { start, end, kind }
}

#[test]
fn a_token_inside_an_earlier_one_is_dropped_instead_of_panicking() {
    assert_eq!(
        with_words(
            "abc def",
            vec![token(0, 7, TokenKind::Start), token(4, 7, TokenKind::Key)]
        ),
        [token(0, 7, TokenKind::Start)]
    );
}

#[test]
fn a_token_that_overlaps_an_earlier_one_keeps_only_what_is_left_of_it() {
    assert_eq!(
        with_words(
            "abc def",
            vec![token(0, 5, TokenKind::Start), token(3, 7, TokenKind::Key)]
        ),
        [token(0, 5, TokenKind::Start), token(5, 7, TokenKind::Key)]
    );
}

#[test]
fn a_token_past_the_end_of_the_line_stops_at_its_end() {
    assert_eq!(
        with_words("ab cd", vec![token(3, 9, TokenKind::Key)]),
        [token(0, 2, TokenKind::Word), token(3, 5, TokenKind::Key)]
    );
}
