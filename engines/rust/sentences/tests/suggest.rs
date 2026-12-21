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

#[test]
fn an_identified_by_offers_its_forms_after_its_and_its_first_word_at_the_start() {
    assert_eq!(
        words(LineKind::Id, "its "),
        ["location", "position", "value"]
    );
    assert_eq!(words(LineKind::Id, "its po"), ["position"]);
    assert!(has(&words(LineKind::Id, ""), &["its"]));
    assert!(has(&suggest(LineKind::Id, "").kinds, &["a path"]));
}

#[test]
fn an_identified_by_or_a_part_that_reads_whole_offers_no_word_a_path_can_not_take() {
    assert_eq!(words(LineKind::Id, "build.number "), Vec::<String>::new());
    assert_eq!(words(LineKind::Path, "approvals "), Vec::<String>::new());
    assert_eq!(words(LineKind::Path, "its "), Vec::<String>::new());
    assert!(!has(&words(LineKind::Path, ""), &["every"]));
    assert!(has(&suggest(LineKind::Path, "").kinds, &["a path"]));
}

#[test]
fn a_path_in_a_check_offers_named_where_a_lookup_can_follow_it() {
    assert!(has(&words(LineKind::Check, "approvals "), &["named"]));
    assert!(has(&words(LineKind::Check, "every xs "), &["named"]));
    assert!(has(&words(LineKind::Check, "count of xs "), &["named"]));
    assert_eq!(words(LineKind::Check, "approvals na"), ["named"]);
}

#[test]
fn a_walk_item_and_a_lookup_item_of_a_for_line_offer_named_and_a_condition_of_a_from_line_too() {
    assert_eq!(words(LineKind::For, "$params.limits "), ["named"]);
    assert_eq!(words(LineKind::For, "every xs as x, x.refs "), ["named"]);
    for head in [
        "every xs ",
        "some xs ",
        "every pull_requests ",
        "some approvers ",
        "every $input.artifact.developers ",
        "every xs as x, every x.refs ",
        "every xs as x, some x.refs ",
    ] {
        assert_eq!(
            words(LineKind::For, head),
            ["as", "named", "that", "whose"],
            "{head}"
        );
        let full = format!("{head}named by zz as r");
        assert!(ergo_policy_sentences::parse_for(&full).is_ok(), "{full}");
    }
    assert!(has(
        &words(LineKind::From, "lockfile whose status "),
        &["named"]
    ));
}

#[test]
fn after_if_a_check_offers_any_where_if_any_can_go() {
    assert_eq!(words(LineKind::Check, "every xs, if "), ["any"]);
    assert_eq!(words(LineKind::Check, "every xs, if a"), ["any"]);
    assert!(words(LineKind::Check, "x is 1, if ").is_empty());
}

#[test]
fn null_is_not_offered_after_is_not_because_is_not_null_is_written_wrong() {
    let found = words(LineKind::Check, "x is not ");
    assert!(has(&found, &["empty", "false", "true"]));
    assert!(!has(&found, &["null"]));
    assert!(has(&words(LineKind::Check, "x is one of "), &["null"]));
}

#[test]
fn a_comma_with_no_space_offers_no_word_that_needs_the_space_after_it() {
    assert!(words(LineKind::Check, "every xs,").is_empty());
    assert!(words(LineKind::Check, "every xs, if any,").is_empty());
    assert!(!words(LineKind::Check, "every xs, if any, ").is_empty());
}

#[test]
fn a_comma_with_no_space_offers_the_values_a_list_can_go_on_with() {
    assert_eq!(
        words(LineKind::Check, "x is one of 1,"),
        ["false", "null", "true"]
    );
    assert!(words(LineKind::For, "every xs as x,").is_empty());
    assert!(!words(LineKind::For, "every xs as x, ").is_empty());
}
