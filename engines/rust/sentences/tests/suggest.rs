use ergo_policy_sentences::{LineKind, Suggestions, suggest};

fn words(kind: LineKind, before: &str) -> Vec<String> {
    suggest(kind, before).words
}

fn has(found: &[String], wanted: &[&str]) -> bool {
    wanted
        .iter()
        .all(|word| found.iter().any(|found| found == word))
}

#[test]
fn after_a_space_a_check_offers_the_words_the_parser_expected_there() {
    assert_eq!(
        suggest(LineKind::Check, "x is at "),
        Suggestions {
            start: 8,
            words: vec!["least".to_string(), "most".to_string()],
            kinds: Vec::new(),
        }
    );
}

#[test]
fn a_word_being_typed_keeps_the_words_it_starts_and_says_where_it_starts() {
    let found = suggest(LineKind::Check, "x is at le");
    assert_eq!(found.words, ["least"]);
    assert_eq!(found.start, 8);
}

#[test]
fn a_word_typed_in_full_is_not_offered_again() {
    assert_eq!(
        words(LineKind::Check, "x is at least"),
        Vec::<String>::new()
    );
}

#[test]
fn where_a_value_or_a_path_can_go_the_kinds_are_offered_whatever_is_being_typed() {
    let found = suggest(LineKind::Check, "x is ab");
    assert!(
        has(&found.kinds, &["a number", "a path", "a string"]),
        "{found:?}"
    );
    assert!(
        found.words.iter().all(|word| word.starts_with("ab")),
        "{found:?}"
    );
}

#[test]
fn an_empty_check_offers_the_words_a_check_starts_with() {
    let found = suggest(LineKind::Check, "");
    assert!(has(&found.words, &["every", "some"]), "{found:?}");
    assert!(has(&found.kinds, &["a path"]), "{found:?}");
    assert_eq!(found.start, 0);
}

#[test]
fn a_check_that_reads_whole_offers_what_can_follow_it() {
    assert!(has(&words(LineKind::Check, "x is 1 "), &["and"]));
    assert_eq!(
        words(LineKind::Check, "x is \"thé 🍵\" ignoring "),
        ["case", "surrounding"]
    );
}

#[test]
fn a_line_that_stops_reading_before_the_cursor_offers_nothing() {
    assert_eq!(
        suggest(LineKind::Check, "x iz at "),
        Suggestions {
            start: 8,
            words: Vec::new(),
            kinds: Vec::new(),
        }
    );
}

#[test]
fn spaces_before_a_line_count_in_where_the_word_starts() {
    let found = suggest(LineKind::Check, "  x is at m");
    assert_eq!(found.words, ["most"]);
    assert_eq!(found.start, 10);
}

#[test]
fn a_for_line_a_from_line_a_when_line_and_an_example_for_line_offer_their_own_words() {
    assert!(has(&words(LineKind::For, "every xs "), &["as", "whose"]));
    assert!(has(
        &words(LineKind::From, "every deployments "),
        &["whose"]
    ));
    assert!(has(&words(LineKind::When, "d.x "), &["becomes"]));
    assert!(has(
        &words(LineKind::ExampleFor, "one of deployments "),
        &["as"]
    ));
    assert!(!has(
        &words(LineKind::ExampleFor, "one of deployments "),
        &["whose"]
    ));
}
