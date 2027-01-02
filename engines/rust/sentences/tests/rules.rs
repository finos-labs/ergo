mod support;

use ergo_policy_sentences::*;
use support::*;

fn none() -> Vec<String> {
    Vec::new()
}

fn one(message: &str) -> Vec<String> {
    vec![message.to_string()]
}

#[test]
fn is_not_null_is_written_exists() {
    assert_eq!(
        problems("x is not null"),
        one("\"is not null\" is written \"exists\"")
    );
    assert_eq!(problems("x is not \"a\""), none());
    assert_eq!(problems("x is null"), none());
    assert_eq!(problems("x does not equal y"), none());
}

#[test]
fn within_only_compares_numbers() {
    assert_eq!(
        problems("x is \"a\" within 2"),
        one("\"within\" only compares numbers")
    );
    assert_eq!(
        problems("x is true within 2"),
        one("\"within\" only compares numbers")
    );
    assert_eq!(
        problems("x is null within 2"),
        one("\"within\" only compares numbers")
    );
    assert_eq!(problems("x is 1 within 2"), none());
    assert_eq!(problems("x equals y within 2"), none());
}

#[test]
fn within_needs_a_number_of_zero_or_more() {
    assert_eq!(
        problems("x is 1 within -2"),
        one("\"within\" needs a number of 0 or more")
    );
    assert_eq!(
        problems("x equals y within -0.5"),
        one("\"within\" needs a number of 0 or more")
    );
    assert_eq!(
        problems("x is 1 within -1e-5"),
        one("\"within\" needs a number of 0 or more")
    );
    assert_eq!(problems("x is 1 within 0"), none());
    assert_eq!(problems("x is 1 within -0"), none());
    assert_eq!(problems("x is 1 within -0.0e5"), none());
    assert_eq!(problems("x is 1 within 0.5"), none());
}

#[test]
fn order_phrases_take_a_number() {
    for op in ["is at least", "is at most", "is more than", "is less than"] {
        for bad in ["\"a\"", "true", "false", "null"] {
            assert_eq!(
                problems(&format!("x {op} {bad}")),
                one(&format!("\"{op}\" takes a number")),
                "{op} {bad}"
            );
        }
        assert_eq!(problems(&format!("x {op} 3")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} y")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} y plus 1")), none(), "{op}");
    }
}

#[test]
fn text_phrases_take_text() {
    for op in [
        "starts with",
        "ends with",
        "is alphabetically before",
        "is alphabetically after",
    ] {
        for bad in ["1", "true", "false", "null"] {
            assert_eq!(
                problems(&format!("x {op} {bad}")),
                one(&format!("\"{op}\" takes text")),
                "{op} {bad}"
            );
        }
        assert_eq!(problems(&format!("x {op} \"a\"")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} ''")), none(), "{op}");
        assert_eq!(problems(&format!("x {op} y")), none(), "{op}");
    }
}

#[test]
fn time_phrases_take_a_time_or_a_number() {
    for op in ["is before", "is after", "is on or after", "is on or before"] {
        let message = format!("\"{op}\" takes a time or a number");
        for bad in ["\"yesterday\"", "true", "false", "null", "\"\"", "\"2020\""] {
            assert_eq!(
                problems(&format!("x {op} {bad}")),
                one(&message),
                "{op} {bad}"
            );
        }
        for good in [
            "5",
            "-1.5",
            "\"2020-01-01\"",
            "\"2020-01-01T10:00:00Z\"",
            "'2020-01-01'",
            "y",
            "y plus 1",
        ] {
            assert_eq!(problems(&format!("x {op} {good}")), none(), "{op} {good}");
        }
    }
}

fn takes_a_time(written: &str) -> bool {
    problems(&format!("x is before \"{written}\"")).is_empty()
}

#[test]
fn a_written_date_has_years_from_1678_to_2261() {
    assert!(takes_a_time("1678-01-01"));
    assert!(takes_a_time("2261-12-31"));
    assert!(!takes_a_time("1677-12-31"));
    assert!(!takes_a_time("2262-01-01"));
    assert!(!takes_a_time("1650-01-01"));
    assert!(!takes_a_time("1600-01-01"));
    assert!(!takes_a_time("2299-01-01"));
    assert!(!takes_a_time("0999-01-01"));
}

#[test]
fn a_written_date_is_a_real_date() {
    assert!(takes_a_time("2020-02-29"));
    assert!(!takes_a_time("2021-02-29"));
    assert!(!takes_a_time("1900-02-29"));
    assert!(takes_a_time("2000-02-29"));
    assert!(takes_a_time("2020-04-30"));
    assert!(!takes_a_time("2020-04-31"));
    assert!(takes_a_time("2020-01-31"));
    assert!(!takes_a_time("2020-01-32"));
    assert!(!takes_a_time("2020-00-10"));
    assert!(!takes_a_time("2020-13-10"));
    assert!(!takes_a_time("2020-01-00"));
    assert!(!takes_a_time("2020-1-1"));
    assert!(!takes_a_time("20200101"));
    assert!(!takes_a_time("2020/01/01"));
    assert!(!takes_a_time("2020-01-01 "));
    assert!(!takes_a_time(" 2020-01-01"));
}

#[test]
fn a_written_instant_has_a_time_and_an_offset() {
    assert!(takes_a_time("2020-01-01T00:00:00Z"));
    assert!(takes_a_time("2020-01-01T23:59:59Z"));
    assert!(takes_a_time("2020-01-01T10:00:00+00:00"));
    assert!(takes_a_time("2020-01-01T10:00:00-23:59"));
    assert!(takes_a_time("2020-01-01T10:00:00.5Z"));
    assert!(takes_a_time("2020-01-01T10:00:00.123456789012Z"));
    assert!(takes_a_time("2020-02-29T10:00:00Z"));
    assert!(takes_a_time("1678-01-01T00:00:00Z"));
    assert!(takes_a_time("2261-12-31T23:59:59Z"));
}

#[test]
fn a_written_instant_that_breaks_a_bound_is_not_a_time() {
    assert!(!takes_a_time("2020-01-01T24:00:00Z"));
    assert!(!takes_a_time("2020-01-01T23:60:00Z"));
    assert!(!takes_a_time("2020-01-01T23:59:60Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00.Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00+24:00"));
    assert!(!takes_a_time("2020-01-01T10:00:00-00:60"));
    assert!(!takes_a_time("2020-01-01T10:00:00+0000"));
    assert!(!takes_a_time("2020-01-01T10:00:00"));
    assert!(!takes_a_time("2020-01-01t10:00:00Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00z"));
    assert!(!takes_a_time("2020-01-01 10:00:00Z"));
    assert!(!takes_a_time("2021-02-29T10:00:00Z"));
    assert!(!takes_a_time("1677-12-31T23:59:59Z"));
    assert!(!takes_a_time("2262-01-01T00:00:00Z"));
    assert!(!takes_a_time("2020-01-01T10:00:00Zx"));
}

#[test]
fn a_time_is_read_from_the_decoded_string() {
    assert_eq!(
        problems("x is before \"2020-01-01\\n\""),
        one("\"is before\" takes a time or a number")
    );
    assert_eq!(problems("x is before \"\\u0032020-01-01\""), none());
}

#[test]
fn an_out_of_range_number_is_exempt_from_the_takes_rules() {
    assert_eq!(
        problems("x is at least 1e999"),
        one("number out of range: 1e999")
    );
    assert_eq!(
        problems("x is before 1e999"),
        one("number out of range: 1e999")
    );
    assert_eq!(
        problems("x is at most -1e999"),
        one("number out of range: -1e999")
    );
}

#[test]
fn between_is_min_above_max_compared_on_the_digits() {
    assert_eq!(problems("x is between 2 and 1"), one("min above max"));
    assert_eq!(problems("x is between 1 and 2"), none());
    assert_eq!(problems("x is between 1 and 1"), none());
    assert_eq!(problems("x is between 1.0 and 1"), none());
    assert_eq!(problems("x is between 1e2 and 99"), one("min above max"));
    assert_eq!(problems("x is between 100 and 1e2"), none());
    assert_eq!(problems("x is between -1 and -2"), one("min above max"));
    assert_eq!(problems("x is between -2 and -1"), none());
    assert_eq!(problems("x is between -0 and 0"), none());
    assert_eq!(
        problems("x is between 0.5 and 0.499999999999999"),
        one("min above max")
    );
    assert_eq!(
        problems("x is between 123456789012346 and 123456789012345"),
        one("min above max")
    );
    assert_eq!(
        problems("x is between 123456789012345 and 123456789012346"),
        none()
    );
    assert_eq!(problems("x is between 1e-5 and 1e-6"), one("min above max"));
    assert_eq!(problems("x is between -1e5 and 1e-6"), none());
}

#[test]
fn a_number_with_more_than_15_significant_digits_is_written_wrong() {
    for written in [
        "1234567890.1209567890",
        "1234567890123456",
        "12345678901234567890",
        "1234567890123456000000",
        "-0.1234567890123456",
        "1.7976931348623157e308",
        "2.2250738585072014e-308",
    ] {
        assert_eq!(
            problems(&format!("x is {written}")),
            one(&format!(
                "number with more than 15 significant digits: {written}"
            )),
            "{written}"
        );
    }
    for written in [
        "123456789012345",
        "1.50000000000000000000",
        "1e20",
        "0.000000000000000000001",
        "123456789012345000",
    ] {
        assert_eq!(problems(&format!("x is {written}")), none(), "{written}");
    }
    assert_eq!(
        problems("x is at least 1.2345678901234567e400"),
        one("number out of range: 1.2345678901234567e400")
    );
}

#[test]
fn a_number_outside_what_a_float_holds_is_out_of_range() {
    for written in [
        "1e309",
        "1e999",
        "-1e999",
        "1e-999",
        "1.7976931348623158e308",
        "2.2250738585072013e-308",
        "1e99999999999999999999",
    ] {
        assert_eq!(
            problems(&format!("x is {written}")),
            one(&format!("number out of range: {written}")),
            "{written}"
        );
    }
    for written in [
        "1.79769313486231e308",
        "2.22507385850721e-308",
        "1e308",
        "1e-307",
        "0e999",
        "0.000e5",
        "0",
        "-0",
        "1e0",
    ] {
        assert_eq!(problems(&format!("x is {written}")), none(), "{written}");
    }
}

#[test]
fn an_out_of_range_number_is_found_in_every_place_a_number_is_read() {
    let message = one("number out of range: 1e999");
    assert_eq!(problems("x is one of 1, 1e999"), message);
    assert_eq!(problems("x equals y plus 1e999"), message);
    assert_eq!(problems("x is between 1 and 1e999"), message);
    assert_eq!(problems("x is 1 within 1e999"), message);
    assert_eq!(problems("x contains 1e999"), message);
    assert_eq!(problems("every items whose k is 1e999 exists"), message);
    assert_eq!(problems("count of items whose k is 1e999 is 1"), message);
}

#[test]
fn a_pattern_that_re2_rejects_is_invalid() {
    assert_eq!(problems("x matches \"(\""), one("invalid pattern \"(\""));
    assert_eq!(
        problems("x does not match \"[a\""),
        one("invalid pattern \"[a\"")
    );
    assert_eq!(
        problems("x matches \"a\", \"(\""),
        one("invalid pattern \"(\"")
    );
    assert_eq!(problems("x matches \"^a.*\""), none());
    assert_eq!(problems("x does not match \"\""), none());
}

#[test]
fn a_pattern_that_is_not_text_is_invalid() {
    assert_eq!(problems("x matches 1"), one("invalid pattern 1"));
    assert_eq!(problems("x matches 1.50"), one("invalid pattern 1.5"));
    assert_eq!(problems("x matches true"), one("invalid pattern true"));
    assert_eq!(problems("x matches false"), one("invalid pattern false"));
    assert_eq!(problems("x matches null"), one("invalid pattern null"));
}

#[test]
fn a_pattern_in_a_path_is_not_checked() {
    assert_eq!(problems("x matches $params.p"), none());
    assert_eq!(problems("x matches p"), none());
}

#[test]
fn an_invalid_pattern_is_named_as_written_in_json() {
    assert_eq!(
        problems("x matches \"(\\\\\""),
        one("invalid pattern \"(\\\\\"")
    );
    assert_eq!(
        problems("x matches \"\\\\q\""),
        one("invalid pattern \"\\\\q\"")
    );
}

#[test]
fn contains_after_every_or_some_checks_each_item_of_the_last_list() {
    for op in [
        "contains",
        "does not contain",
        "contains all of",
        "contains none of",
    ] {
        let message = format!(
            "\"{op}\" after \"every\" or \"some\" would check each item of the last list, not the list: put the walk on a for line"
        );
        assert_eq!(
            problems(&format!("every items {op} 1")),
            one(&message),
            "{op}"
        );
        assert_eq!(
            problems(&format!("some items {op} 1")),
            one(&message),
            "{op}"
        );
        assert_eq!(problems(&format!("items {op} 1")), none(), "{op}");
    }
    assert_eq!(problems("every items matches \"a\""), none());
    assert_eq!(problems("every items is empty"), none());
}

#[test]
fn if_any_cannot_go_with_some() {
    assert_eq!(
        problems("some items, if any, exists"),
        one("\"if any\" can't go with \"some\"")
    );
    assert_eq!(problems("every items, if any, exists"), none());
    assert_eq!(problems("some items exists"), none());
    assert_eq!(
        for_problems(&for_line("some items, if any, as i"), &[]),
        one("\"if any\" can't go with \"some\"")
    );
    assert_eq!(
        for_problems(&for_line("every items, if any, as i"), &[]),
        none()
    );
    assert_eq!(
        from_problems(&from("x whose some y, if any, exists")),
        one("\"if any\" can't go with \"some\"")
    );
    assert_eq!(
        from_problems(&from("x whose every y, if any, exists")),
        none()
    );
}

#[test]
fn a_list_position_is_at_most_9007199254740991() {
    let message = one("9007199254740992 can't be a list position");
    assert_eq!(problems("item 9007199254740992 of x exists"), message);
    assert_eq!(problems("x[9007199254740992] exists"), message);
    assert_eq!(problems("x.y[9007199254740992].z exists"), message);
    assert_eq!(problems("x equals y[9007199254740992]"), message);
    assert_eq!(problems("item 9007199254740991 of x exists"), none());
    assert_eq!(problems("x[9007199254740991] exists"), none());
    assert_eq!(problems("x[0] exists"), none());
    assert_eq!(
        for_problems(&for_line("item 9007199254740992 of items as t"), &[]),
        message
    );
    assert_eq!(
        from_problems(&from("x whose y[9007199254740993] exists")),
        one("9007199254740993 can't be a list position")
    );
}

#[test]
fn a_word_of_the_grammar_is_not_a_first_key_in_a_tree() {
    let tree = Check {
        assertions: vec![Assertion::Plain {
            path: key("empty"),
            phrase: Phrase::Exists { not: false },
        }],
    };
    assert_eq!(
        check_problems(&tree, &[]),
        one("\"empty\" is a word of the grammar: write \".empty\"")
    );
    let dotted_tree = Check {
        assertions: vec![Assertion::Plain {
            path: dotted("empty"),
            phrase: Phrase::Exists { not: false },
        }],
    };
    assert_eq!(check_problems(&dotted_tree, &[]), none());
}

#[test]
fn a_word_after_named_by_cannot_be_an_alias() {
    assert_eq!(
        problems("x named by empty exists"),
        one("empty can't be an alias")
    );
    assert_eq!(
        problems("x named by params exists"),
        one("params can't be an alias")
    );
    assert_eq!(
        problems("x named by input exists"),
        one("input can't be an alias")
    );
    assert_eq!(problems("x[of] exists"), one("of can't be an alias"));
    assert_eq!(problems("x named by k exists"), none());
    assert_eq!(problems("x named by $params.empty exists"), none());
}

#[test]
fn it_can_name_a_key_because_it_is_an_ordinary_field() {
    assert_eq!(problems("x named by it exists"), none());
    assert_eq!(problems("x[it] exists"), none());
    assert_eq!(problems("x named by itx exists"), none());
}

#[test]
fn an_alias_of_a_for_item_cannot_be_a_word() {
    for word in ["empty", "params", "input", "every"] {
        assert_eq!(
            for_problems(&for_line(&format!("every items as {word}")), &[]),
            one(&format!("{word} can't be an alias")),
            "{word}"
        );
    }
    assert_eq!(
        for_problems(&for_line("every items as item_1"), &[]),
        none()
    );
}

#[test]
fn an_alias_of_a_for_item_can_be_called_it() {
    assert_eq!(for_problems(&for_line("every items as it"), &[]), none());
}

#[test]
fn an_alias_given_twice_is_reported() {
    assert_eq!(
        for_problems(&for_line("every items as i, some other as i"), &[]),
        one("i is given twice")
    );
    assert_eq!(
        for_problems(&for_line("every items as i, some other as j"), &[]),
        none()
    );
}

#[test]
fn it_is_an_ordinary_field_everywhere_in_a_check() {
    for line in [
        "it is empty",
        "every it is 1",
        "some it is 1",
        "count of it is 1",
        "sum of it is 1",
        "count of it plus 1 is 1",
        "first of it is 1",
        "every item 2 of it is 1",
        "it is 1 and it is 2",
        "it.name is 1",
        "x equals it",
        "x equals it plus 1",
        "x is one of it",
        "every items whose it is 1 is empty",
        "every items whose count of it is 1 is empty",
        "days elapsed from it to y is 1",
        "it plus 1 is 1",
        "x contains it",
    ] {
        match parse_check(line) {
            Ok(read) => assert_eq!(check_problems(&read, &[]), none(), "{line}"),
            Err(_) => panic!("{line} should parse"),
        }
    }
}

#[test]
fn it_in_a_for_line_is_an_ordinary_field() {
    assert_eq!(for_problems(&for_line("every it as i"), &[]), none());
    assert_eq!(
        for_problems(&for_line("last of items sorted by it as i"), &[]),
        none()
    );
    assert_eq!(
        for_problems(&for_line("every items whose it is 1 as i"), &[]),
        none()
    );
}

#[test]
fn it_in_a_from_line_is_an_ordinary_field() {
    for line in [
        "x whose it is 1",
        "x whose some it is 1",
        "x whose count of it is 1",
        "x whose first of it exists",
        "x whose y equals it",
        "x whose days elapsed from it to y is 1",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn a_count_cannot_take_a_phrase_that_is_not_a_comparison() {
    assert_eq!(
        check_failure("count of items exists"),
        one("\"exists\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        check_failure("sum of items.p is empty"),
        one("\"is empty\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        check_failure("1 plus y matches \"a\""),
        one("\"matches\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        failure("x whose count of y exists"),
        one("\"exists\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    for ok in [
        "is 1",
        "is not 1",
        "is at least 1",
        "is at most 1",
        "is more than 1",
        "is less than 1",
        "is between 1 and 2",
    ] {
        assert_eq!(problems(&format!("count of items {ok}")), none(), "{ok}");
    }
}

#[test]
fn a_number_cannot_start_a_sentence() {
    assert_eq!(
        check_failure("5 is 1"),
        one("a number can't start a sentence")
    );
    assert_eq!(problems("5 plus y is 1"), none());
    assert_eq!(
        check_failure("1e999 is 1"),
        one("number out of range: 1e999")
    );
}

#[test]
fn a_walk_compared_with_itself_names_the_path() {
    assert_eq!(problems("x equals x"), one("x is compared with itself"));
    assert_eq!(
        problems("x.y is not x.y"),
        one("x.y is compared with itself")
    );
    assert_eq!(
        problems("x is at least x"),
        one("x is compared with itself")
    );
    assert_eq!(
        problems("x starts with x"),
        one("x is compared with itself")
    );
    assert_eq!(problems("x is before x"), one("x is compared with itself"));
    assert_eq!(
        problems("x is alphabetically after x"),
        one("x is compared with itself")
    );
    assert_eq!(problems("x equals .x"), one("x is compared with itself"));
    assert_eq!(
        problems("x[1] equals item 2 of x"),
        one("item 2 of x is compared with itself")
    );
    assert_eq!(problems("x equals y"), none());
    assert_eq!(problems("x equals x plus 1"), none());
    assert_eq!(problems("x contains x"), none());
    assert_eq!(problems("x is one of x"), none());
    assert_eq!(problems("x.y equals x"), none());
    assert_eq!(
        problems("$params.x equals $params.x"),
        one("$params.x is compared with itself")
    );
    assert_eq!(problems("$params.x equals $input.x"), none());
}

#[test]
fn an_alias_and_the_field_with_its_name_are_different_paths() {
    assert_eq!(
        problems_with("pr equals pr", &["pr"]),
        one("pr is compared with itself")
    );
    assert_eq!(problems_with("pr equals .pr", &["pr"]), none());
    assert_eq!(problems_with(".pr equals pr", &["pr"]), none());
    assert_eq!(
        problems_with(".pr equals .pr", &["pr"]),
        one(".pr is compared with itself")
    );
    assert_eq!(
        problems_with("pr equals .pr", &[]),
        one("pr is compared with itself")
    );
    assert_eq!(
        problems_with("pr.q equals pr.q", &["pr"]),
        one("pr.q is compared with itself")
    );
}

#[test]
fn after_every_or_some_a_field_on_the_right_is_the_subjects_so_it_is_not_compared_with_itself() {
    assert_eq!(problems("every items.x equals x"), none());
    assert_eq!(problems("some items.x.y equals x.y"), none());
    assert_eq!(problems("every items.x.y equals y"), none());
    assert_eq!(problems("every items.x is at least x"), none());
    assert_eq!(problems("every x equals x"), none());
    assert_eq!(problems("every x.y equals x"), none());
    assert_eq!(problems("every items.x equals y"), none());
    assert_eq!(problems("every items.x equals x plus 1"), none());
    assert_eq!(
        problems("every items.x contains x"),
        one(
            "\"contains\" after \"every\" or \"some\" would check each item of the last list, not the list: put the walk on a for line"
        )
    );
    assert_eq!(problems("every items.x equals $params.x"), none());
    assert_eq!(problems_with("every items.pr equals pr", &["pr"]), none());
    assert_eq!(problems_with("every items.pr equals .pr", &["pr"]), none());
}

#[test]
fn in_a_whose_the_left_is_the_item_and_the_right_is_the_subject() {
    let message = |path: &str| {
        one(&format!(
            "{path} is compared with itself, because in a \"whose\" it's read from the item: to read the subject's {path}, write \"\u{1}.{path}\""
        ))
    };
    assert_eq!(
        problems("every items whose x equals x is empty"),
        message("x")
    );
    assert_eq!(
        problems("every items whose x equals .x is empty"),
        message("x")
    );
    assert_eq!(
        problems("every items whose x.y equals x.y is empty"),
        message("x.y")
    );
    assert_eq!(problems("every items whose x equals y is empty"), none());
    assert_eq!(problems("every items whose x contains x is empty"), none());
    assert_eq!(
        problems_with("every items whose pr equals pr is empty", &["pr"]),
        none()
    );
    assert_eq!(
        problems_with("every items whose pr equals .pr is empty", &["pr"]),
        message("pr")
    );
    assert_eq!(
        problems_with("every items whose .pr equals pr is empty", &["pr"]),
        none()
    );
}

#[test]
fn the_subjects_path_to_write_escapes_line_separators_and_next_line() {
    for (ch, escaped) in [
        ('\u{2028}', "\\u2028"),
        ('\u{2029}', "\\u2029"),
        ('\u{85}', "\\u0085"),
    ] {
        let path = format!("x.\"a{ch}b\"");
        let example = format!("\"\u{1}.x.\\\"a{escaped}b\\\"\"");
        assert_eq!(
            problems(&format!("every items whose {path} equals {path} is empty")),
            one(&format!(
                "{path} is compared with itself, because in a \"whose\" it's read from the item: to read the subject's {path}, write {example}"
            ))
        );
        assert_eq!(
            problems(&format!("sum of xs.v that is at least {path} is 3")),
            one(&format!(
                "that {path}: \"sum of\" adds up numbers, which have no fields, so {path} can't be read from one: to read the subject's {path}, write {example}"
            ))
        );
    }
}

#[test]
fn a_count_with_a_whose_that_compares_a_field_with_itself_says_to_write_the_subjects_name() {
    assert_eq!(
        problems("count of items whose x equals x is 1"),
        one(
            "x is compared with itself, because in a \"whose\" it's read from the item: to read the subject's x, write \"\u{1}.x\""
        )
    );
    assert_eq!(problems("count of items whose x equals y is 1"), none());
}

#[test]
fn a_sum_whose_whose_reads_a_name_against_the_focus_names_the_first_one() {
    let message = |name: &str| {
        one(&format!(
            "whose {name}: \"sum of\" adds up numbers, which have no fields: to keep numbers by their value, write \"that\" instead of \"whose\""
        ))
    };
    assert_eq!(problems("sum of xs.v whose k is 1 is 3"), message("k"));
    assert_eq!(problems("sum of xs whose k is 1 is 3"), message("k"));
    assert_eq!(
        problems("sum of xs.v whose count of ys is 1 is 3"),
        message("ys")
    );
    assert_eq!(problems("sum of xs.v that is 1 is 3"), none());
    assert_eq!(
        problems("sum of xs.v that is at least lo is 3"),
        one(
            "that lo: \"sum of\" adds up numbers, which have no fields, so lo can't be read from one: to read the subject's lo, write \"\u{1}.lo\""
        )
    );
    assert_eq!(
        problems("sum of xs.v that is at least $params.lo is 3"),
        none()
    );
    assert_eq!(problems("count of xs whose k is 1 is 3"), none());
}

#[test]
fn a_sum_of_a_field_in_front_of_a_list_is_written_wrong_as_the_dot_path_when_its_that_reads_a_name_against_the_number()
 {
    for (field, dotted) in [
        (
            "sum of m that is not n of tests whose kind is \"unit\" is 1",
            "sum of tests.m that is not n is 1",
        ),
        (
            "sum of m that is not n named by key of tests whose kind is \"unit\" is 1",
            "sum of tests.m that is not n named by key is 1",
        ),
        (
            "sum of distinct m that is at least lo of tests whose kind is \"unit\" is 1",
            "sum of distinct tests.m that is at least lo is 1",
        ),
    ] {
        assert_ne!(problems(dotted), none(), "{dotted}");
        assert_eq!(problems(field), problems(dotted), "{field}");
    }
    for fine in [
        "sum of m that is not 2 of tests whose kind is \"unit\" is 1",
        "sum of m that is at least $params.lo of tests whose kind is \"unit\" is 1",
        "sum of m of tests whose kind is k is 1",
        "count of m that is not n of tests whose kind is \"unit\" is 1",
    ] {
        assert_eq!(problems(fine), none(), "{fine}");
    }
    assert_eq!(
        problems_with(
            "sum of m that is not t.n of tests whose kind is \"unit\" is 1",
            &["t"]
        ),
        none()
    );
}

#[test]
fn a_for_item_whose_is_compared_with_the_aliases_before_it() {
    let message = one(
        "x is compared with itself, because in a \"whose\" it's read from the item: to read the subject's x, write \"\u{1}.x\"",
    );
    assert_eq!(
        for_problems(&for_line("every items whose x equals x as i"), &[]),
        message
    );
    assert_eq!(
        for_problems(
            &for_line("every items as pr, every other whose pr equals pr as j"),
            &[]
        ),
        none()
    );
    assert_eq!(
        for_problems(
            &for_line("every items as pr, every other whose pr equals .pr as j"),
            &[]
        ),
        one(
            "pr is compared with itself, because in a \"whose\" it's read from the item: to read the subject's pr, write \"\u{1}.pr\""
        )
    );
    assert_eq!(
        for_problems(&for_line("every items whose pr equals pr as j"), &["pr"]),
        none()
    );
}

#[test]
fn sorted_by_reads_a_field_of_each_item() {
    let message = one("\"sorted by\" reads a field of each item");
    assert_eq!(
        for_failure("last of items sorted by $params.x as l"),
        message
    );
    assert_eq!(
        for_failure("last of items sorted by $input.x as l"),
        message
    );
    assert_eq!(
        for_failure("last of items sorted by first of x as l"),
        message
    );
    assert_eq!(
        for_problems(&for_line("last of items sorted by created as l"), &[]),
        none()
    );
}

#[test]
fn sorted_by_alphabetically_takes_ignoring_words() {
    for line in [
        "first of owners sorted by name alphabetically ignoring case as owner",
        "last of owners sorted by meta.name alphabetically ignoring surrounding spaces as o",
        "item 2 of owners sorted by name alphabetically ignoring case and surrounding spaces as o",
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), none(), "{line}");
    }
}

#[test]
fn ignoring_words_after_sorted_by_without_alphabetically_say_to_write_alphabetically() {
    for (line, problem) in [
        (
            "first of deploys sorted by created_at ignoring case as d",
            "\"sorted by\" can't take \"ignoring case\": to put text in order, write \"sorted by created_at alphabetically ignoring case\"",
        ),
        (
            "last of deploys sorted by meta.created ignoring case and surrounding spaces as d",
            "\"sorted by\" can't take \"ignoring case and surrounding spaces\": to put text in order, write \"sorted by meta.created alphabetically ignoring case and surrounding spaces\"",
        ),
        (
            "item 2 of deploys sorted by .name ignoring surrounding spaces as d",
            "\"sorted by\" can't take \"ignoring surrounding spaces\": to put text in order, write \"sorted by .name alphabetically ignoring surrounding spaces\"",
        ),
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), one(problem), "{line}");
    }
}

#[test]
fn the_key_of_a_sort_field_that_sorted_by_says_to_write_has_its_position_in_words() {
    assert_eq!(
        for_problems(
            &for_line(
                "first of deploys sorted by .x named by first of $params.k ignoring case as d"
            ),
            &[]
        ),
        one(
            "\"sorted by\" can't take \"ignoring case\": to put text in order, write \"sorted by .x named by item 1 of $params.k alphabetically ignoring case\""
        )
    );
}

#[test]
fn ignoring_words_in_the_wrong_order_after_sorted_by_are_written_wrong() {
    assert_eq!(
        for_problems(
            &for_line(
                "first of owners sorted by name alphabetically ignoring surrounding spaces and case as owner"
            ),
            &[]
        ),
        one(
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
        )
    );
}

#[test]
fn sorted_by_does_not_read_an_alias_without_a_dot() {
    assert_eq!(
        for_problems(&for_line("last of items sorted by l as l"), &[]),
        one("\"sorted by\" reads a field of the item, not l: write \".l\"")
    );
    assert_eq!(
        for_problems(
            &for_line("every items as i, last of other sorted by i.x as l"),
            &[]
        ),
        one("\"sorted by\" reads a field of the item, not i: write \".i\"")
    );
    assert_eq!(
        for_problems(&for_line("last of items sorted by .l as l"), &[]),
        none()
    );
    assert_eq!(
        for_problems(&for_line("last of items sorted by m as l"), &[]),
        none()
    );
}

#[test]
fn a_for_item_without_every_some_or_a_position_is_reported() {
    assert_eq!(
        for_failure("items as i"),
        vec!["an item starts with \"every\", \"some\" or a position, like \"last of\""]
    );
    assert_eq!(
        for_failure("every items as i, other as j"),
        vec!["an item starts with \"every\", \"some\" or a position, like \"last of\""]
    );
}

#[test]
fn sorted_by_after_every_or_some_is_reported() {
    assert_eq!(
        for_failure("every items sorted by k as i"),
        vec![
            "\"sorted by\" goes after a position, like \"last of\", not after \"every\" or \"some\""
        ]
    );
}

#[test]
fn if_any_after_a_position_is_reported() {
    assert_eq!(
        for_failure("last of items, if any, as i"),
        vec!["\"if any\" can't go with a position"]
    );
}

#[test]
fn a_whose_after_a_plain_path_is_reported() {
    let message = "a \"whose\" goes after \"every\", \"some\", \"count of\" or \"sum of\"";
    assert_eq!(check_failure("items whose k is 1 is empty"), vec![message]);
    assert_eq!(check_failure("y plus 1 whose k is 1 is 3"), vec![message]);
    assert_eq!(
        check_failure("days elapsed from a1 to b1 whose k is 1 is 3"),
        vec![message]
    );
}

#[test]
fn problems_are_sorted_and_listed_once() {
    let found = problems("x is not null and y is not null and z starts with 1");
    let mut sorted = found.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(found, sorted);
    assert_eq!(found.len(), 2);
}

#[test]
fn a_problem_in_a_whose_is_found() {
    assert_eq!(
        problems("every items whose k matches \"(\" is empty"),
        one("invalid pattern \"(\"")
    );
    assert_eq!(
        problems("count of items whose k is between 2 and 1 is 1"),
        one("min above max")
    );
}

#[test]
fn from_lines_report_the_same_rules() {
    assert_eq!(
        from_problems(&from("x whose y is between 2 and 1")),
        one("min above max")
    );
    assert_eq!(
        from_problems(&from("x whose y matches \"(\"")),
        one("invalid pattern \"(\"")
    );
    assert_eq!(
        from_problems(&from("x whose y is not null")),
        one("\"is not null\" is written \"exists\"")
    );
    assert_eq!(from_problems(&from("x whose y is 1")), none());
}

#[test]
fn a_parse_failure_lists_the_tree_problems_of_the_lenient_reading_too() {
    assert_eq!(
        check_failure("empty matches \"(\" and y is not null"),
        vec![
            "\"empty\" is a word of the grammar: write \".empty\"",
            "\"is not null\" is written \"exists\"",
            "invalid pattern \"(\"",
        ]
    );
    assert_eq!(
        failure("empty whose y is between 2 and 1"),
        vec![
            "\"empty\" is a word of the grammar: write \".empty\"",
            "min above max"
        ]
    );
}

#[test]
fn a_quoted_first_key_is_not_a_bare_word_of_the_grammar() {
    assert_eq!(problems("\"every\" is 1"), none());
    assert_eq!(problems("\"and\".x is 1"), none());
    assert_eq!(
        print_check(&parse_check("\"every\" is 1").unwrap(), &[]),
        ".every is 1"
    );
    assert_eq!(
        from_problems(&parse_from("\"every\".y").unwrap()),
        Vec::<String>::new()
    );
}

#[test]
fn compared_with_itself_is_only_named_when_nothing_else_is_wrong() {
    assert_eq!(
        problems("x is at least x and y is between 5 and 1"),
        one("min above max")
    );
    assert_eq!(
        problems("x equals x and y is not null"),
        one("\"is not null\" is written \"exists\"")
    );
    assert_eq!(
        problems("x equals x and y matches \"(\""),
        one("invalid pattern \"(\"")
    );
    assert_eq!(problems("x equals x"), one("x is compared with itself"));
    assert_eq!(
        for_problems(
            &parse_for("some conditions whose type equals type as every").unwrap(),
            &[]
        ),
        vec!["every can't be an alias".to_string()]
    );
}

#[test]
fn a_comparison_with_itself_is_listed_next_to_an_unknown_name_and_next_to_no_other_problem() {
    assert_eq!(
        problems("x is x and y is $foo"),
        vec![
            "unknown name $foo".to_string(),
            "x is compared with itself".to_string()
        ]
    );
    assert_eq!(
        problems("$foo is $foo"),
        vec![
            "$foo is compared with itself".to_string(),
            "unknown name $foo".to_string()
        ]
    );
    assert_eq!(
        problems("x is x and x is not null and y is $foo"),
        vec![
            "\"is not null\" is written \"exists\"".to_string(),
            "unknown name $foo".to_string()
        ]
    );
}

#[test]
fn followed_by_takes_text_and_goes_where_text_goes() {
    assert_eq!(problems("x is \"a\" followed by y"), none());
    assert_eq!(problems("x starts with y followed by \"a\""), none());
    assert_eq!(
        problems("x is \"a\" followed by 1"),
        one("\"followed by\" takes text")
    );
    assert_eq!(
        problems("x is null followed by y"),
        one("\"followed by\" takes text")
    );
    assert_eq!(
        problems("x is at least \"a\" followed by y"),
        one("\"is at least\" can't take \"followed by\"")
    );
    assert_eq!(
        problems("x is before \"a\" followed by y"),
        one("\"is before\" can't take \"followed by\"")
    );
    assert_eq!(
        problems("x is \"a\" followed by y within 1"),
        one("\"within\" can't take \"followed by\"")
    );
    assert_eq!(
        problems("count of xs is \"a\" followed by y"),
        one("\"followed by\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("x is y plus 1 followed by \"a\""),
        one("\"followed by\" can't take a \"count of\", a \"sum of\" or a \"plus\"")
    );
}

#[test]
fn ignoring_words_go_after_is_and_is_one_of() {
    for line in [
        "x is \"a\" ignoring case",
        "x is not \"a\" ignoring surrounding spaces",
        "x equals y ignoring case and surrounding spaces",
        "x does not equal y ignoring case",
        "x is \"a\" followed by y ignoring case",
        "x is one of \"a\", \"b\" ignoring case",
        "x is in \"a\", \"b\" ignoring case",
        "every xs is \"a\" ignoring case",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn ignoring_words_after_a_list_read_from_a_path_are_read() {
    for line in [
        "x is in $params.l ignoring case",
        "x is one of $params.l ignoring case",
        "x is in ys ignoring surrounding spaces",
        "x is one of $input.ys ignoring case and surrounding spaces",
        "x is not in $params.l ignoring case",
        "x is not one of ys ignoring case",
        "x is in $input[0] ignoring case",
        "x is in .ys ignoring case",
        "x is in it ignoring case",
        "x is in $params[k] ignoring case",
        "every xs.v is in $params.l ignoring case",
        "some xs.v is not in ys ignoring case",
        "count of xs whose v is in ys ignoring case is 1",
        "every xs whose v is in ys ignoring case, if any, exists",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        for_problems(
            &for_line("every xs whose v is not in $params.l ignoring case as x"),
            &[]
        ),
        none()
    );
    assert_eq!(
        problems("x is in ys ignoring surrounding spaces and case"),
        one(
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
        )
    );
}

#[test]
fn ignoring_words_after_a_list_from_a_path_of_more_than_one_step_are_written_wrong_for_now() {
    for (line, problem) in [
        (
            "x is in pl.name ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in xs[0] ignoring surrounding spaces",
            "\"is in\" can't take \"ignoring surrounding spaces\" yet",
        ),
        (
            "x is in item 2 of xs ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in first of xs ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in $input.cs named by k ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in $input.cs.name ignoring case and surrounding spaces",
            "\"is in\" can't take \"ignoring case and surrounding spaces\" yet",
        ),
        (
            "x is one of $params.cs.name ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is not in $input.cs[0] ignoring case",
            "\"is not in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is not one of it.x ignoring case",
            "\"is not in\" can't take \"ignoring case\" yet",
        ),
        (
            "x is in $params.l[k] ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "count of xs whose v is in thing.ys ignoring case is 1",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
        (
            "every xs.v is in .a.b ignoring case",
            "\"is in\" can't take \"ignoring case\" yet",
        ),
    ] {
        assert_eq!(problems(line), one(problem), "{line}");
    }
    assert_eq!(
        for_problems(
            &for_line("every xs whose v is not in $params.a.l ignoring case as x"),
            &[]
        ),
        one("\"is not in\" can't take \"ignoring case\" yet")
    );
    assert_eq!(
        problems("x is in ps.b ignoring surrounding spaces and case"),
        vec![
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
                .to_string(),
            "\"is in\" can't take \"ignoring surrounding spaces and case\" yet".to_string(),
        ]
    );
}

#[test]
fn ignoring_words_in_the_wrong_order_are_written_wrong() {
    assert_eq!(
        problems("x is \"a\" ignoring surrounding spaces and case"),
        one(
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
        )
    );
}

#[test]
fn other_phrases_cant_take_ignoring_words() {
    for (line, op) in [
        ("x is at least 3 ignoring case", "is at least"),
        ("x is before \"2020-01-01\" ignoring case", "is before"),
        ("x is between 1 and 2 ignoring case", "is between"),
        ("x matches \"a\" ignoring case", "matches"),
        ("x is empty ignoring case", "is empty"),
        ("x exists ignoring case", "exists"),
        ("x is a string ignoring case", "is a"),
        (
            "x is a non-empty string ignoring case",
            "is a non-empty string",
        ),
    ] {
        assert_eq!(
            problems(line),
            one(&format!("\"{op}\" can't take \"ignoring case\"")),
            "{line}"
        );
    }
    assert_eq!(
        problems("x is 1 within 2 ignoring surrounding spaces"),
        one("\"within\" can't take \"ignoring surrounding spaces\"")
    );
}

#[test]
fn ignoring_words_take_text() {
    for line in [
        "x is 1 ignoring case",
        "x is null ignoring case",
        "x is not true ignoring case",
        "x is one of \"a\", 1 ignoring case",
        "x is one of \"a\", null ignoring case",
    ] {
        assert!(
            problems(line).contains(&"\"ignoring case\" takes text".to_string()),
            "{line}"
        );
    }
    assert_eq!(
        problems("x is y plus 1 ignoring case"),
        one("\"ignoring case\" can't take a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("count of xs is \"a\" ignoring case"),
        one("\"ignoring case\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("x is y ignoring case and y is 1 ignoring surrounding spaces"),
        one("\"ignoring surrounding spaces\" takes text")
    );
}

#[test]
fn the_phrases_that_compare_or_order_text_take_ignoring_words() {
    for line in [
        "x contains \"a\" ignoring case",
        "x does not contain y ignoring surrounding spaces",
        "x contains \"a\" followed by $params.p ignoring case",
        "x contains all of \"a\", \"b\" ignoring case",
        "x contains none of $params.l ignoring case",
        "x contains some of ys ignoring case and surrounding spaces",
        "x does not contain all of $input.l ignoring case",
        "x starts with \"a\" ignoring case",
        "x ends with y ignoring surrounding spaces",
        "x does not start with \"a\" followed by y ignoring case",
        "x does not end with $params.s ignoring case",
        "x is alphabetically before \"a\" ignoring case",
        "x is alphabetically after y ignoring case",
        "x is alphabetically on or before $params.low ignoring case",
        "x is alphabetically on or after \"a\" ignoring surrounding spaces",
        "every xs.v starts with \"a\" ignoring case",
        "count of xs whose v contains \"a\" ignoring case is 1",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn ignoring_words_read_a_path_that_is_never_walked_whatever_its_steps() {
    for line in [
        "meta.labels contains \"bug\" ignoring case",
        "x contains $input.cfg.label ignoring case",
        "m.b starts with c.d ignoring case",
        "x[0] ends with $params.a.b ignoring case",
        "m.b is alphabetically before c.d ignoring case",
        "x contains \"a\" followed by c.d ignoring case",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn ignoring_words_after_a_contains_of_phrase_read_a_list_of_one_step_at_most_for_now() {
    for (line, problem) in [
        (
            "labels contains all of meta.wanted ignoring case",
            "\"contains all of\" can't take \"ignoring case\" yet",
        ),
        (
            "labels contains none of $input.m named by k ignoring case",
            "\"contains none of\" can't take \"ignoring case\" yet",
        ),
        (
            "labels contains some of xs[0] ignoring case",
            "\"contains some of\" can't take \"ignoring case\" yet",
        ),
        (
            "labels does not contain all of $input.cfg.labels ignoring surrounding spaces",
            "\"does not contain all of\" can't take \"ignoring surrounding spaces\" yet",
        ),
    ] {
        assert_eq!(problems(line), one(problem), "{line}");
    }
    assert_eq!(
        problems("labels contains all of $params.need ignoring case"),
        none()
    );
}

#[test]
fn ignoring_words_after_the_text_phrases_take_text() {
    for line in [
        "labels contains 5 ignoring case",
        "x starts with 1 ignoring case",
        "x does not end with true ignoring case",
        "x is alphabetically before 3 ignoring case",
        "x contains all of \"a\", 1 ignoring case",
        "x does not contain all of \"a\", null ignoring case",
    ] {
        assert!(
            problems(line).contains(&"\"ignoring case\" takes text".to_string()),
            "{line}: {:?}",
            problems(line)
        );
    }
    assert_eq!(
        problems("x starts with \"a\" ignoring surrounding spaces and case"),
        one(
            "\"ignoring surrounding spaces and case\" is written \"ignoring case and surrounding spaces\""
        )
    );
}

#[test]
fn ignoring_is_a_word_of_the_grammar() {
    assert_eq!(
        check_failure("ignoring is 1"),
        one("\"ignoring\" is a word of the grammar: write \".ignoring\"")
    );
    assert_eq!(problems(".ignoring is 1"), none());
}

#[test]
fn a_field_compared_with_itself_ignoring_case_is_written_wrong() {
    assert_eq!(
        problems("x equals x ignoring case"),
        one("x is compared with itself")
    );
}

const THAT_OF: &str = "a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line";

#[test]
fn a_that_in_front_of_the_list_with_a_last_of_in_a_key_on_its_right_side_is_written_wrong() {
    assert_eq!(
        problems("every x that is m named by last of $params.k of xs is 1"),
        one(THAT_OF)
    );
    assert_eq!(
        problems("every x that is m named by item 2 from last of $params.k of xs is 1"),
        one(THAT_OF)
    );
}

#[test]
fn a_that_in_front_of_the_list_with_a_first_of_or_an_item_of_in_a_key_on_its_right_side_is_written_wrong()
 {
    for line in [
        "every x that is m named by first of $params.k of xs is 1",
        "every x that is m named by item 2 of $params.k of xs is 1",
        "every x that is m named by first of ks of xs is 1",
    ] {
        assert_eq!(problems(line), one(THAT_OF), "{line:?}");
    }
    assert_eq!(
        problems("every x that is m named by $params.k[0] of xs is 1"),
        none()
    );
}

#[test]
fn a_that_in_front_of_the_list_with_of_on_its_right_side_is_written_wrong() {
    for line in [
        r#"every status that is first of build.allowed of tests whose kind is "unit" is "passed""#,
        r#"every status that is in last of $params.lists of tests whose kind is "unit" is "passed""#,
        r#"some n that is at least count of xs of tests whose kind is "unit" exists"#,
        r#"count of n that is not sum of member of m of tests whose kind is "unit" is 1"#,
        r#"every status that is first of build.allowed of tests is "passed""#,
        r#"every n that is item 2 of ys followed by "a" of tests is "a""#,
    ] {
        assert_eq!(problems(line), one(THAT_OF), "{line:?}");
    }
    for line in [
        r#"every status that is not "skipped" of tests whose kind is "unit" is "passed""#,
        r#"every status that is one of "a", "b" of tests whose kind is "unit" is "passed""#,
        r#"every status of tests whose kind is first of build.kinds is "passed""#,
    ] {
        assert_eq!(problems(line), none(), "{line:?}");
    }
}

const PICK_PLACE: &str =
    r#"a pick goes on a for line, like "for: first of items whose ok is true as x""#;

#[test]
fn a_pick_in_front_of_a_field_says_an_unknown_name_too() {
    assert_eq!(
        problems(r#"first of status of tests whose kind is $nope is "passed""#),
        vec![PICK_PLACE.to_string(), "unknown name $nope".to_string()]
    );
}

#[test]
fn a_pick_in_front_of_a_field_of_a_list_with_a_whose_is_written_wrong() {
    for line in [
        r#"first of status of tests whose kind is "unit" is "passed""#,
        r#"last of status of tests whose kind is "unit" is "passed""#,
        r#"item 2 of status of tests whose kind is "unit" is "passed""#,
        r#"item 2 from last of status of tests whose kind is "unit" is "passed""#,
        r#"first of status that is "passed" of tests whose kind is "unit" is "passed""#,
        r#"first of status of tests whose kind is "unit" and whose cost is at least 1 is "passed""#,
        r#"last of detail.status of tests whose kind is "unit" is "passed""#,
        r#"last of "status" of tests whose kind is "unit" is "passed""#,
    ] {
        assert_eq!(problems(line), one(PICK_PLACE), "{line:?}");
    }
}

#[test]
fn a_pick_beside_no_whose_no_field_or_item_0_keeps_its_old_reading() {
    assert_eq!(
        check_failure(r#"first of status of tests is "passed""#),
        one("doesn't parse")
    );
    assert_eq!(
        check_failure(r#"first of tests whose kind is "unit" exists"#),
        one("a \"whose\" goes after \"every\", \"some\", \"count of\" or \"sum of\"")
    );
    assert_eq!(problems(r#"first of tests.status is "passed""#), none());
    for line in [
        r#"first of status of tests whose kind is "unit" is "passed" and every y is 1"#,
        r#"every y is 1 and last of status of tests whose kind is "unit" is "passed""#,
    ] {
        assert_eq!(check_failure(line), one("doesn't parse"), "{line:?}");
    }
    assert_eq!(
        check_failure(r#"item 0 of status of tests whose kind is "unit" is "passed""#),
        one("doesn't parse")
    );
    assert_eq!(
        check_failure(r#"first of status of tests whose kind is "unit" is"#),
        one("doesn't parse")
    );
}

#[test]
fn a_field_in_front_of_a_list_named_like_a_word_of_the_grammar_is_written_wrong() {
    assert_eq!(
        check_failure(r#"sum of seconds of tests whose kind is "unit" is at most 15"#),
        one("\"seconds\" is a word of the grammar: write \".seconds\"")
    );
}

#[test]
fn a_sum_of_a_field_of_the_items_a_whose_keeps_reads_the_whose_on_the_items_not_on_the_numbers() {
    assert_eq!(
        problems(r#"sum of cost of tests whose kind is "unit" is at most 15"#),
        none()
    );
}

const NESTED_CHECK: &str = ": a key can't hold another \"named by\": name the first lookup on a for line, like \"for: … named by … as x\"";
const NESTED_FROM: &str = ": a key can't hold another \"named by\": name the first lookup as a subject, and start this line at its name";

#[test]
fn a_key_that_holds_another_named_by_is_one_problem_for_the_path_with_the_key_as_written() {
    assert_eq!(
        problems("m named by $params.a named by $params.b is 1"),
        one(&format!(
            "named by $params.a named by $params.b{NESTED_CHECK}"
        ))
    );
    assert_eq!(
        problems("m named by $params.a named by $params.b named by $params.c is 1"),
        one(&format!(
            "named by $params.a named by $params.b named by $params.c{NESTED_CHECK}"
        ))
    );
    assert_eq!(
        problems("count of tests whose v equals $params.m named by pr.key named by pr.j is 1"),
        one(&format!("named by pr.key named by pr.j{NESTED_CHECK}"))
    );
}

#[test]
fn a_key_that_holds_another_named_by_still_says_every_unknown_name_in_it_and_the_alias_names_of_the_inner_keys()
 {
    assert_eq!(
        problems("m named by $q named by $r is 1"),
        vec![
            format!("named by $q named by $r{NESTED_CHECK}"),
            "unknown name $q".to_string(),
            "unknown name $r".to_string(),
        ]
    );
    assert_eq!(
        problems("m named by item 2 of $q.k[$r.j] is 1"),
        vec![
            format!("named by $q.k[$r.j][1]{NESTED_CHECK}"),
            "unknown name $q".to_string(),
            "unknown name $r".to_string(),
        ]
    );
    assert_eq!(
        problems("m named by k named by every is 1"),
        vec![
            "every can't be an alias".to_string(),
            format!("named by k named by every{NESTED_CHECK}"),
        ]
    );
    assert_eq!(
        problems("m named by every named by k is 1"),
        one(&format!("named by every named by k{NESTED_CHECK}"))
    );
    assert_eq!(
        from_problems(&from("xs named by $q named by each of $params.l")),
        vec![
            format!("named by $q named by each of $params.l{NESTED_FROM}"),
            "unknown name $q".to_string(),
        ]
    );
}

#[test]
fn the_path_of_a_from_line_that_a_step_after_a_reference_in_brackets_is_said_in_ends_with_its_lookup()
 {
    assert_eq!(
        from_problems(&from("sha[$params.b].and named by $params.k named by each of $params.l")),
        vec![
            format!("named by $params.k named by each of $params.l{NESTED_FROM}"),
            "sha[$params.b].and named by $params.k: nothing can follow [$params.b], which looks up a key: name the lookup as a part or on a for line".to_string(),
        ]
    );
}

#[test]
fn a_reference_in_brackets_and_positions_before_named_by_each_of_is_a_key_that_holds_another_named_by()
 {
    assert_eq!(
        from_problems(&from("y[$params.a][0] named by each of $params.l")),
        vec![
            format!("named by $params.a named by each of $params.l{NESTED_FROM}"),
            "y[$params.a][0]: nothing can follow [$params.a], which looks up a key: name the lookup as a part or on a for line".to_string(),
        ]
    );
}

#[test]
fn a_reference_in_brackets_before_named_by_each_of_is_a_key_that_holds_another_named_by() {
    assert_eq!(
        from_problems(&from("y[env] named by each of $params.l")),
        one(&format!(
            "named by env named by each of $params.l{NESTED_FROM}"
        ))
    );
}

#[test]
fn the_list_of_named_by_each_of_in_the_key_of_a_from_line_is_named_as_a_list_is() {
    assert_eq!(
        from_problems(&from("xs named by k named by each of ys[9]")),
        one(&format!(
            "named by k named by each of item 10 of ys{NESTED_FROM}"
        ))
    );
    assert_eq!(
        from_problems(&from("xs named by k named by j named by each of ys[9]")),
        one(&format!(
            "named by k named by j named by each of item 10 of ys{NESTED_FROM}"
        ))
    );
}

#[test]
fn a_reference_in_brackets_inside_a_key_of_the_list_of_named_by_each_of_keeps_its_brackets() {
    assert_eq!(
        from_problems(&from(
            "x named by $params.c named by each of w named by k[$params.b][0]"
        )),
        [
            format!(
                "named by $params.c named by each of w named by item 1 of k[$params.b]{NESTED_FROM}"
            ),
            format!("named by k[$params.b][0]{NESTED_FROM}"),
        ]
        .to_vec()
    );
    assert_eq!(
        from_problems(&from(
            "x named by $params.c named by each of field named by k[$params.b]"
        )),
        [
            format!("named by $params.c named by each of field named by k[$params.b]{NESTED_FROM}"),
            format!("named by k[$params.b]{NESTED_FROM}"),
        ]
        .to_vec()
    );
}

#[test]
fn a_key_that_holds_another_named_by_on_a_for_line_has_the_problem_of_a_check() {
    assert_eq!(
        for_problems(
            &for_line("every m named by $params.a named by $params.b as x"),
            &[]
        ),
        one(&format!(
            "named by $params.a named by $params.b{NESTED_CHECK}"
        ))
    );
}

#[test]
fn a_key_that_holds_another_named_by_on_a_from_line_says_to_name_the_first_lookup_as_a_subject() {
    assert_eq!(
        from_problems(&from("every x named by $params.a named by $params.b")),
        one(&format!(
            "named by $params.a named by $params.b{NESTED_FROM}"
        ))
    );
    assert_eq!(
        from_problems(&from("x named by $params.k named by each of $params.l")),
        one(&format!(
            "named by $params.k named by each of $params.l{NESTED_FROM}"
        ))
    );
    assert_eq!(from_problems(&from("x named by each of $params.l")), none());
}

#[test]
fn a_step_after_a_reference_in_brackets_is_written_wrong_but_not_after_a_written_position_or_key() {
    assert_eq!(
        problems("obj[$params.k].v is 1"),
        one(
            "obj[$params.k].v: nothing can follow [$params.k], which looks up a key: name the lookup as a part or on a for line"
        )
    );
    assert_eq!(
        problems("obj[$params.a.b].v is 1"),
        one(
            "obj[$params.a.b].v: nothing can follow [$params.a.b], which looks up a key: name the lookup as a part or on a for line"
        )
    );
    assert_eq!(problems("xs[1].k is 1"), none());
    assert_eq!(problems("r[\"k\"].x is 1"), none());
}

const FIELD_NAMED_BY_NOT_YET: &str = "\"field named by\" isn't supported yet here";

#[test]
fn a_that_in_front_of_the_list_sees_the_of_in_the_key_of_field_named_by() {
    assert_eq!(
        problems("count of .k that contains field named by last of $params.i of xs is 1"),
        [
            FIELD_NAMED_BY_NOT_YET.to_string(),
            "a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line".to_string()
        ]
        .to_vec(),
    );
}

#[test]
fn a_field_before_of_goes_into_the_key_of_field_named_by_as_into_any_key() {
    let nested = |key: &str| {
        format!(
            "named by {key}: a key can't hold another \"named by\": name the first lookup on a for line, like \"for: … named by … as x\""
        )
    };
    for line in [
        "some env of field named by $params.a named by $params.b exists",
        "some env that is 1 of field named by $params.a named by $params.b exists",
    ] {
        assert_eq!(
            problems(line),
            [nested("$params.a named by $params.b.env")].to_vec(),
            "{line}"
        );
    }
    assert_eq!(
        problems("sum of y[k] of field named by $params.p is 1"),
        [nested("$params.p.y[k]")].to_vec(),
    );
}

#[test]
fn field_named_by_reads_on_the_left_and_the_right_of_an_assertion_on_the_subject() {
    for line in [
        "field named by $params.f is 1",
        "field named by $input.f is 1",
        "field named by k is 1 and x is 2",
        "x is 2 and field named by cfg.k exists",
        "field named by $params.ks[0] is 1",
        "field named by item 2 of $params.ks is 1",
        "x is field named by $params.f",
        "x is in field named by $params.f",
        "x is at least field named by k",
        "field named by $params.f is \"a\" ignoring case",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn field_named_by_reads_as_the_list_of_an_assertion_on_the_subject() {
    for line in [
        "count of field named by $params.f is 1",
        "sum of field named by $params.f is 1",
        "count of distinct field named by $params.f is 1",
        "every field named by $params.f is 1",
        "every field named by k, if any, exists",
        "x is first of field named by $params.f",
        "first of field named by $params.f is 1",
        "item 2 of field named by $params.f is 1",
        "x is 2 and count of field named by k is 1",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn field_named_by_reads_as_a_for_item_on_the_subject() {
    for line in [
        "every field named by $params.f as r",
        "every field named by $params.f, if any, as r",
        "some field named by $params.f as r",
        "first of field named by $params.f as r",
        "every field named by k whose v is 1 as r",
        "field named by $params.k as r",
        "every xs as x, every field named by $params.f as r",
        "every xs as x, field named by k as r",
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), none(), "{line}");
    }
}

#[test]
fn field_named_by_reads_on_the_left_of_the_whose_of_a_count_of_or_a_sum_of_the_subject() {
    for line in [
        "count of xs whose field named by $params.f is 1 is 0",
        "sum of n of xs whose field named by $input.f is \"a\" is 0",
        "count of n of xs whose field named by k is 1 is 0",
        "count of xs whose field named by k exists is 1",
        "count of xs whose field named by pr.k is at least 2 is 1",
        "count of xs whose v is 1 and whose field named by k is 1 is 0",
        "count of field named by $params.l whose field named by k is 1 is 0",
        "x is 2 and count of xs whose field named by k is 1 is 0",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn field_named_by_stays_written_wrong_beside_the_whose_of_a_count_of_or_a_sum_of() {
    assert_eq!(
        problems("sum of n of field named by $params.l whose v is 1 is 0"),
        one(FIELD_NAMED_BY_NOT_YET)
    );
}

#[test]
fn field_named_by_reads_on_the_left_of_the_whose_of_an_every_or_a_some() {
    for line in [
        "every xs whose field named by $params.f is 1 exists",
        "some xs whose field named by $input.f is \"a\" exists",
        "every xs whose field named by k is 1, if any, is in $params.l",
        "every xs whose v is 1 and whose field named by pr.k exists is 2",
        "every v of xs whose field named by k is 1 is 2",
        "x is 2 and some xs whose field named by k is 1 exists",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
}

#[test]
fn field_named_by_stays_written_wrong_beside_the_whose_of_an_every_or_a_some() {
    assert_eq!(
        problems("every field named by $params.f of xs whose ok is true is 1"),
        one(FIELD_NAMED_BY_NOT_YET)
    );
}

#[test]
fn field_named_by_reads_on_the_left_of_the_whose_of_a_for_item() {
    for line in [
        "every xs whose field named by $params.f is 1 as r",
        "some xs whose field named by k is 1 as r",
        "every xs whose field named by k is 1, if any, as r",
        "first of xs whose field named by pr.k is 1 as r",
        "every ys as y, every xs whose field named by y is 1 as r",
        "every ys as y, every xs whose field named by y.k is 1, if any, as r",
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), none(), "{line}");
    }
}

#[test]
fn field_named_by_reads_on_the_left_of_the_whose_of_a_from_line() {
    for line in [
        "xs whose field named by $params.f is 1",
        "xs whose field named by k is \"a\"",
        "xs whose v is 1 and whose field named by $input.f exists",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn field_named_by_reads_on_the_right_of_the_whose_of_a_count_an_every_a_some_a_for_item_and_a_from_line()
 {
    for line in [
        "count of xs whose v is field named by k is 0",
        "sum of n of xs whose v equals field named by $params.f is 0",
        "count of xs whose field named by k is field named by j is 0",
        "count of xs whose v is 1 and whose w is at least field named by pr.k is 0",
        "count of xs whose v is in field named by $input.l is 0",
        "every xs whose v is field named by k exists",
        "some xs whose field named by k is field named by j exists",
        "every v of xs whose w starts with field named by $params.f is 2",
        "count of xs whose count of ys is field named by k is 0",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    for line in [
        "every xs whose v is field named by k as r",
        "first of xs whose v is field named by $params.f as r",
        "every ys as y, every xs whose v is field named by y, if any, as r",
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), none(), "{line}");
    }
    assert_eq!(
        from_problems(&from("xs whose v is field named by $params.f")),
        none()
    );
}

#[test]
fn field_named_by_stays_written_wrong_on_the_right_of_a_whose_when_added() {
    for line in [
        "count of xs whose v is field named by k plus 1 is 0",
        "x plus count of xs whose v is field named by k plus 1 is 2",
    ] {
        assert_eq!(problems(line), one(FIELD_NAMED_BY_NOT_YET), "{line}");
    }
}

#[test]
fn field_named_by_reads_as_a_piece_of_followed_by_wherever_a_lone_path_on_that_side_reads() {
    for line in [
        "sx is \"a\" followed by field named by $params.s",
        "sx starts with field named by $input.k followed by \"-\"",
        "sx is field named by which followed by \"z\"",
        "sx is field named by $input.a followed by \"-\" followed by field named by $input.b",
        "tags contains field named by $params.s followed by \"x\"",
        "sx is not \"a\" followed by field named by $params.s",
        "sx does not end with field named by $params.s followed by \"!\"",
        "sx is alphabetically before \"a\" followed by field named by $params.s",
        "sx is \"A\" followed by field named by $params.s ignoring case",
        "field named by $params.s is \"\" followed by field named by $params.s",
        "sx is \"a\" followed by item 1 of field named by $params.l",
        "x is field named by $params.f followed by \"a\"",
        "every tags is \"a\" followed by field named by $params.s",
        "count of xs whose v is \"a\" followed by field named by $params.s is 1",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        problems_with("x.v is \"a\" followed by field named by x.which", &["x"]),
        none()
    );
    assert_eq!(
        for_problems(
            &for_line("every xs whose v is \"a\" followed by field named by $params.s as x"),
            &[]
        ),
        none()
    );
    assert_eq!(
        problems("count of tags is \"a\" followed by field named by $params.s"),
        one("\"followed by\" can't follow a \"count of\", a \"sum of\" or a \"plus\"")
    );
    assert_eq!(
        problems("count of xs that is \"a\" followed by field named by k is 0"),
        one(FIELD_NAMED_BY_NOT_YET)
    );
}

#[test]
fn field_named_by_stays_written_wrong_in_a_piece_of_followed_by_that_adds_terms() {
    assert_eq!(
        problems("sx is field named by k plus 1 followed by \"a\""),
        vec![
            FIELD_NAMED_BY_NOT_YET.to_string(),
            "\"followed by\" can't take a \"count of\", a \"sum of\" or a \"plus\"".to_string()
        ]
    );
}

#[test]
fn field_named_by_stays_written_wrong_after_that_because_only_the_sides_of_a_whose_read_it() {
    for line in [
        "count of xs that is field named by k is 0",
        "sum of xs that is at least field named by $params.f is 0",
        "every xs that is field named by k exists",
        "some xs that is in field named by $input.l exists",
    ] {
        assert_eq!(problems(line), one(FIELD_NAMED_BY_NOT_YET), "{line}");
    }
    assert_eq!(
        problems_with("count of es that is field named by x is 0", &["x"]),
        one(FIELD_NAMED_BY_NOT_YET)
    );
    for line in [
        "every xs that is field named by k as r",
        "first of xs that is field named by $params.f as r",
    ] {
        assert_eq!(
            for_problems(&for_line(line), &[]),
            one(FIELD_NAMED_BY_NOT_YET),
            "{line}"
        );
    }
    assert_eq!(
        from_problems(&from("xs that is field named by $params.f")),
        one(FIELD_NAMED_BY_NOT_YET)
    );
}

#[test]
fn field_named_by_stays_written_wrong_where_it_is_timed_beside_a_plus() {
    for line in [
        "hours elapsed from field named by $params.f to y plus 1 is 1",
        "x is 1 plus days elapsed from y to field named by $params.f",
        "1 plus days elapsed from field named by k to y is 2",
    ] {
        assert_eq!(problems(line), one(FIELD_NAMED_BY_NOT_YET), "{line}");
    }
}

#[test]
fn field_named_by_stays_written_wrong_on_the_right_of_a_number_that_starts_a_sentence() {
    for line in [
        "3 is field named by which",
        "3 is at least field named by which",
        "3 is count of field named by which",
    ] {
        assert_eq!(
            check_failure(line),
            vec![
                FIELD_NAMED_BY_NOT_YET.to_string(),
                "a number can't start a sentence".to_string()
            ],
            "{line}"
        );
    }
    assert_eq!(
        check_failure("3 is in field named by which"),
        vec![
            FIELD_NAMED_BY_NOT_YET.to_string(),
            "\"is one of\" can't follow a \"count of\", a \"sum of\" or a \"plus\"".to_string(),
            "a number can't start a sentence".to_string()
        ]
    );
}

#[test]
fn field_named_by_reads_in_a_time_elapsed_at_the_top_on_the_right_and_in_a_whose() {
    for line in [
        "hours elapsed from field named by $params.f to y is 1",
        "days elapsed from started to field named by k is at most 2",
        "days elapsed from field named by $input.k to field named by pa.k is 1",
        "days elapsed from started to done is at most field named by $params.k",
        "age is at most days elapsed from field named by $params.t to done",
        "count of runs whose days elapsed from field named by $params.t to done is at most 2 is 1",
        "count of runs whose age is at most days elapsed from field named by k to done is 1",
        "sum of n of runs whose days elapsed from started to field named by k is 1 is 2",
        "every runs whose days elapsed from field named by k to done is 1 is at least 1",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        problems_with(
            "days elapsed from field named by x.which to x.end is at most 2",
            &["x"]
        ),
        none()
    );
    assert_eq!(
        for_problems(
            &for_line(
                "every runs whose days elapsed from field named by $params.t to done is 1 as r"
            ),
            &[]
        ),
        none()
    );
}

#[test]
fn field_named_by_reads_on_the_right_of_an_every_a_some_a_count_of_or_a_sum_of_on_the_subject() {
    for line in [
        "every xs is field named by k",
        "every nums, if any, is field named by $params.k",
        "every nums is not field named by $input.k",
        "some nums is at least field named by k",
        "some nums is in field named by $params.k",
        "every names is field named by k ignoring case",
        "count of xs is field named by k",
        "count of nums is at most field named by $input.k",
        "count of distinct nums is field named by k",
        "sum of nums is field named by kk.k",
        "every n of xs is field named by $params.k",
        "count of n of xs is field named by $params.k",
        "every xs whose v is 1 is field named by k",
        "count of xs whose v is 1 is field named by k",
        "x is 2 and every nums is field named by k",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        problems_with("every nums is field named by x.which", &["x"]),
        none()
    );
}

#[test]
fn field_named_by_reads_on_the_right_of_the_every_or_some_in_the_whose_of_a_from_line() {
    for line in [
        "xs whose every ys is field named by k",
        "xs whose some ys is in field named by $params.l",
        "xs whose v is 1 and whose every ys is field named by $input.k",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn field_named_by_stays_written_wrong_on_the_right_after_a_field_of_a_list_whose() {
    for line in [
        "every n of xs whose v is 1 is field named by k",
        "count of n of xs whose v is 1 is field named by k",
        "every n of xs whose v is 1 is field named by k plus 1",
        "count of n of xs whose v is 1 is count of field named by k",
    ] {
        assert_eq!(problems(line), one(FIELD_NAMED_BY_NOT_YET), "{line}");
    }
}

#[test]
fn field_named_by_reads_as_a_term_of_a_plus_on_either_side_of_an_assertion() {
    for line in [
        "field named by $params.f plus 1 is 2",
        "v plus field named by $input.f is 2",
        "field named by k plus v is 3",
        "v plus 1 is field named by k plus 1",
        "v plus 1 is at least field named by cfg.k plus 1",
        "x is y plus field named by $params.f",
        "count of field named by $params.l plus 1 is 3",
        "v plus sum of field named by $params.l is 3",
        "v is count of field named by $params.l plus 1",
        "v is count of field named by $params.l",
        "v plus 1 is field named by $params.k",
        "v plus 1 is days elapsed from field named by $params.k to t",
        "days elapsed from started to t is field named by $params.k plus 1",
        "every nums is field named by k plus 1",
        "some nums is count of field named by $params.l",
        "count of nums plus 1 is field named by k",
        "x is 2 and v plus field named by k is 3",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        problems_with("field named by x.which plus 1 is 2", &["x"]),
        none()
    );
}

#[test]
fn field_named_by_reads_in_the_whose_of_a_count_of_or_a_sum_of_that_is_a_later_term_of_a_plus() {
    for line in [
        "v plus count of xs whose field named by $params.k is 1 is 2",
        "v plus count of xs whose n is field named by $params.k is 2",
        "v plus count of xs whose v is 1 and whose field named by pr.k is 1 is 2",
        "1 plus count of xs whose days elapsed from field named by k to y is 1 is 2",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        problems_with(
            "v plus count of xs whose field named by x.which is 1 is 2",
            &["x"]
        ),
        none()
    );
}

#[test]
fn field_named_by_reads_as_the_list_of_a_count_of_or_a_sum_of_on_the_left_of_a_whose() {
    for line in [
        "count of xs whose count of field named by $params.l is 2 is 1",
        "count of xs whose count of field named by k is 1 is 0",
        "count of xs whose count of field named by pc.l is 2 is 1",
        "count of xs whose count of distinct field named by $input.l is 1 is 0",
        "sum of n of xs whose sum of field named by k is 1 is 0",
        "every xs whose sum of field named by $params.l is 3, if any, exists",
        "some xs whose count of field named by k is 1 exists",
        "every v of xs whose count of field named by k is 1 is 2",
        "v plus count of xs whose count of field named by k is 1 is 2",
        "count of xs whose v is 1 and whose count of field named by k is 1 is 0",
        "count of xs whose count of field named by k is field named by j is 0",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    for line in [
        "every xs whose count of field named by $params.l is 2 as x",
        "every xs whose count of field named by k is 1 as r",
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), none(), "{line}");
    }
    assert_eq!(
        for_problems(
            &for_line("every ys as y, every xs whose sum of field named by y is 1, if any, as r"),
            &[]
        ),
        none()
    );
}

#[test]
fn field_named_by_reads_as_the_list_inside_the_whose_of_a_from_line() {
    for line in [
        "xs whose count of field named by $params.l is 2",
        "xs whose count of field named by k is field named by j",
        "xs whose sum of field named by $input.l is 1",
        "xs whose every field named by $params.l is 1",
        "xs whose some field named by k exists",
        "xs whose v is 1 and whose every field named by k is field named by j",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn field_named_by_stays_written_wrong_in_a_plus_or_a_list_on_the_right_inside_a_whose() {
    for line in [
        "count of xs whose v is field named by k plus 1 is 0",
        "count of xs whose v is count of field named by k is 0",
        "v plus count of xs that is field named by k is 2",
    ] {
        assert_eq!(problems(line), one(FIELD_NAMED_BY_NOT_YET), "{line}");
    }
}

#[test]
fn field_named_by_is_written_wrong_for_now_before_of() {
    assert_eq!(
        problems("every field named by $params.f of xs whose ok is true is 1"),
        one(FIELD_NAMED_BY_NOT_YET)
    );
}

#[test]
fn field_named_by_in_a_when_line_has_no_problem() {
    for line in [
        "field named by k becomes 1",
        "field named by $params.k goes missing",
        "every field named by $input.k becomes 1",
        "field named by p.which gets 1",
        "field named by item 2 of $params.ks appears as 1",
        "field named by k goes in reverse order",
        "author becomes field named by $params.k",
        "list gets field named by which",
    ] {
        assert_eq!(when_problems(&parse_when(line).unwrap()), none(), "{line}");
    }
}

#[test]
fn field_named_by_in_a_when_line_keeps_the_problems_of_its_key() {
    assert_eq!(
        when_problems(&parse_when("field named by $foo becomes 1").unwrap()),
        one("unknown name $foo")
    );
    assert_eq!(
        when_problems(&parse_when("x becomes field named by $params.a named by k").unwrap()),
        one(
            "named by $params.a named by k: a key can't hold another \"named by\": name the first lookup on a for line, like \"for: … named by … as x\""
        )
    );
}

#[test]
fn field_named_by_on_an_example_for_line_has_no_problem() {
    for line in [
        "every field named by k as x",
        "one of field named by $params.k as x",
        "first of field named by $input.k as x",
        "every ws as w, every field named by w.k as d",
    ] {
        assert_eq!(
            example_for_problems(&parse_example_for(line).unwrap()),
            none(),
            "{line}"
        );
    }
}

#[test]
fn field_named_by_reads_as_a_from_lines_path() {
    for line in [
        "field named by $params.f",
        "every field named by $input.f whose v is 1",
        "first of field named by $params.f",
        "field named by kind",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn field_named_by_reads_as_the_list_after_named_by_each_of() {
    for line in [
        "m named by each of field named by $params.k",
        "m named by each of field named by $input.k whose id is 1",
        "$input named by each of field named by $input.k",
    ] {
        assert_eq!(from_problems(&from(line)), none(), "{line}");
    }
}

#[test]
fn a_from_line_that_starts_with_field_named_by_and_goes_on_with_named_by_each_of_only_says_the_key_holds_another_named_by()
 {
    assert_eq!(
        from_problems(&from("field named by $params.f named by each of $params.l")),
        one(&format!(
            "named by $params.f named by each of $params.l{NESTED_FROM}"
        ))
    );
    assert_eq!(
        from_problems(&from(
            "field named by $params.f named by each of field named by $input.k"
        )),
        one(&format!(
            "named by $params.f named by each of field named by $input.k{NESTED_FROM}"
        ))
    );
}

#[test]
fn field_named_by_after_sorted_by_reads_the_field_of_each_item() {
    for line in [
        "first of xs sorted by field named by k as r",
        "last of xs sorted by field named by $params.s as r",
        "first of xs sorted by field named by $input.s alphabetically as r",
        "item 2 of xs sorted by field named by pc.k as r",
        "every ws as w, first of ys sorted by field named by w.k as r",
        "first of xs sorted by field named by $params.s alphabetically ignoring case as r",
    ] {
        assert_eq!(for_problems(&for_line(line), &[]), none(), "{line}");
    }
}

fn left_root(left: &str) -> String {
    format!(
        "{left} can't follow \"whose\", which reads a field of each item: put it on the right of the phrase, or write \"field named by {left}\" to read the field it names"
    )
}

fn left_root_on_the_right(left: &str) -> String {
    format!(
        "{left} can't follow \"whose\", which reads a field of each item: put it on the right of the phrase"
    )
}

#[test]
fn a_params_path_on_the_left_of_whose_is_written_wrong() {
    for (line, left) in [
        ("count of xs whose $params.q is 1 is 0", "$params.q"),
        ("count of xs whose $input.q is null is 0", "$input.q"),
        ("sum of xs.v whose $params.q exists is 0", "$params.q"),
        ("every xs whose $params.q is at most v exists", "$params.q"),
        (
            "some xs whose $input.a.b does not exist exists",
            "$input.a.b",
        ),
        (
            "every xs whose n is at least 1 and whose $input.q is at least z exists",
            "$input.q",
        ),
        (
            "count of xs whose $params.k is in $params.l ignoring case is 0",
            "$params.k",
        ),
        ("count of xs whose $params.l[0] is 1 is 0", "$params.l[0]"),
        (
            "count of xs whose first of $params.l is 1 is 0",
            "first of $params.l",
        ),
        (
            "count of xs whose item 2 of $params.l is 1 is 0",
            "item 2 of $params.l",
        ),
        (
            "count of xs whose $params.\"a b\" is 1 is 0",
            "$params.\"a b\"",
        ),
        (
            "count of ys plus count of xs whose $params.q is 1 is 0",
            "$params.q",
        ),
        (
            "count of xs whose $params[\"a b\"] is 1 is 0",
            "$params.\"a b\"",
        ),
    ] {
        assert_eq!(problems(line), one(&left_root(left)), "{line}");
    }
}

#[test]
fn a_root_on_the_left_of_whose_where_field_named_by_would_not_read_is_only_told_to_move() {
    for (line, left) in [
        (
            "count of xs whose $params.limits named by kind is 1 is 0",
            "$params.limits named by kind",
        ),
        (
            "count of xs whose $params.m named by $input.k is 1 is 0",
            "$params.m named by $input.k",
        ),
        ("count of xs whose $params.m[k] is 1 is 0", "$params.m[k]"),
        ("count of xs whose $params is 1 is 0", "$params"),
        ("count of xs whose $input exists is 0", "$input"),
        (
            "count of xs whose count of $params.l is 1 is 0",
            "$params.l",
        ),
        ("count of xs whose sum of $input.l is 1 is 0", "$input.l"),
        (
            "count of xs whose days elapsed from $params.a to t is at most 3 is 0",
            "$params.a",
        ),
        (
            "count of xs whose hours elapsed from t to $input.b is at most 3 is 0",
            "$input.b",
        ),
    ] {
        assert_eq!(problems(line), one(&left_root_on_the_right(left)), "{line}");
    }
    assert_eq!(
        problems("count of xs whose days elapsed from $params.a to $input.b is at most 3 is 0"),
        vec![
            left_root_on_the_right("$input.b"),
            left_root_on_the_right("$params.a")
        ]
    );
}

#[test]
fn a_root_on_the_left_of_the_whose_of_a_for_or_from_line_is_written_wrong() {
    assert_eq!(
        for_problems(
            &for_line("every xs whose $params.q is more than v as x"),
            &[]
        ),
        one(&left_root("$params.q"))
    );
    assert_eq!(
        for_problems(&for_line("first of xs whose $input.q is 1 as x"), &[]),
        one(&left_root("$input.q"))
    );
    assert_eq!(
        for_problems(
            &for_line("every xs whose $params.m named by key is 1, if any, as x"),
            &[]
        ),
        one(&left_root_on_the_right("$params.m named by key"))
    );
    assert_eq!(
        from_problems(&from("prs whose $params.q is 1")),
        one(&left_root("$params.q"))
    );
    assert_eq!(
        from_problems(&from("prs whose every $params.l is 1")),
        one(&left_root_on_the_right("$params.l"))
    );
    assert_eq!(
        from_problems(&from("prs whose some $input.l exists")),
        one(&left_root_on_the_right("$input.l"))
    );
}

#[test]
fn a_root_on_the_right_of_whose_or_after_that_is_not_moved() {
    for line in [
        "count of xs whose v is $params.q is 0",
        "count of xs whose field named by $params.q is 1 is 0",
        "count of xs that is $params.q is 0",
        "count of xs whose v is count of $params.l is 0",
        "count of xs whose days elapsed from t to u is at most $params.n is 0",
        "$params.q is 1",
        "count of $params.l whose v is 1 is 0",
    ] {
        assert_eq!(problems(line), none(), "{line}");
    }
    assert_eq!(
        from_problems(&from("$input.prs whose v is $params.q")),
        none()
    );
}

#[test]
fn a_from_line_whose_only_problems_are_roots_on_the_left_of_its_whose_reads_its_conditions() {
    for line in [
        "prs whose $params.q is 1",
        "prs whose last of $params.l is 1",
        "xs named by each of $params.l whose v is 1 and whose $input.q is 1",
        "prs whose v is 1",
    ] {
        assert!(from_conditions_read(&parse_from(line).unwrap()), "{line}");
    }
    for line in [
        "prs whose $params.q is 1 and whose $w is 1",
        "prs whose $w is 1",
    ] {
        assert!(!from_conditions_read(&parse_from(line).unwrap()), "{line}");
    }
}
