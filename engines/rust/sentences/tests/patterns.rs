mod oracle;

use ergo_policy_sentences::*;
use support_text::matches_line;

mod support_text {
    pub fn matches_line(pattern: &str) -> String {
        let mut quoted = String::from("\"");
        for ch in pattern.chars() {
            match ch {
                '"' => quoted.push_str("\\\""),
                '\\' => quoted.push_str("\\\\"),
                '\n' => quoted.push_str("\\n"),
                ch => quoted.push(ch),
            }
        }
        quoted.push('"');
        format!("y matches {quoted}")
    }
}

#[test]
fn patterns_are_valid_as_re2_says() {
    assert!(oracle::checks::PATTERNS.len() > 50);
    for (pattern, valid) in oracle::checks::PATTERNS {
        let line = matches_line(pattern);
        let found = check_problems(&parse_check(&line).unwrap(), &[]);
        let invalid = found.iter().any(|m| m.starts_with("invalid pattern"));
        assert_eq!(!invalid, *valid, "{pattern:?}");
    }
}

#[test]
fn a_brace_that_is_not_a_repeat_is_a_literal() {
    for pattern in ["a{1", "x{,3}", "a{", "{", "a{b}", "a{1,2"] {
        let line = matches_line(pattern);
        assert!(
            check_problems(&parse_check(&line).unwrap(), &[]).is_empty(),
            "{pattern:?}"
        );
    }
}

#[test]
fn a_repeat_over_a_thousand_is_invalid_alone_or_nested() {
    for pattern in [
        "a{1001}",
        "a{1,1001}",
        "(a{1000}){2}",
        "(a{2}){501}",
        "(?:a{100}){11}",
    ] {
        let line = matches_line(pattern);
        let found = check_problems(&parse_check(&line).unwrap(), &[]);
        assert_eq!(found.len(), 1, "{pattern:?}");
    }
    for pattern in ["a{1000}", "(a{10}){100}", "(a{1000})", "a{1000,}"] {
        let line = matches_line(pattern);
        assert!(
            check_problems(&parse_check(&line).unwrap(), &[]).is_empty(),
            "{pattern:?}"
        );
    }
}

#[test]
fn a_repeat_of_a_repeat_is_invalid_unless_it_is_lazy() {
    for pattern in ["a**", "a++", "a?+", "a*+", "a{2}*", "a*??"] {
        let line = matches_line(pattern);
        assert_eq!(
            check_problems(&parse_check(&line).unwrap(), &[]).len(),
            1,
            "{pattern:?}"
        );
    }
    for pattern in ["a*?", "a+?", "a??", "a{2}?"] {
        let line = matches_line(pattern);
        assert!(
            check_problems(&parse_check(&line).unwrap(), &[]).is_empty(),
            "{pattern:?}"
        );
    }
}

#[test]
fn only_the_flags_re2_has_are_valid() {
    for pattern in [
        "(?i)a", "(?s).", "(?m)^a", "(?U)a", "(?i:a)", "(?-i)a", "(?im-s)a",
    ] {
        let line = matches_line(pattern);
        assert!(
            check_problems(&parse_check(&line).unwrap(), &[]).is_empty(),
            "{pattern:?}"
        );
    }
    for pattern in ["(?x)a", "(?u)a", "(?R)a", "(?x:a)"] {
        let line = matches_line(pattern);
        assert_eq!(
            check_problems(&parse_check(&line).unwrap(), &[]).len(),
            1,
            "{pattern:?}"
        );
    }
}

#[test]
fn quoted_text_and_class_ranges_are_read_as_re2_reads_them() {
    for pattern in [
        "\\Qa.b\\E",
        "\\Qa(",
        "[\\d-z]",
        "[a-z\\d]",
        "\\pL",
        "\\p{Greek}",
        "\\x{10FFFF}",
        "[[:alpha:]]",
    ] {
        let line = matches_line(pattern);
        assert!(
            check_problems(&parse_check(&line).unwrap(), &[]).is_empty(),
            "{pattern:?}"
        );
    }
    for pattern in [
        "\\C",
        "\\Z",
        "(?=a)",
        "\\1(a)",
        "[z-a]",
        "\\p{Nope}",
        "\\x{110000}",
    ] {
        let line = matches_line(pattern);
        assert_eq!(
            check_problems(&parse_check(&line).unwrap(), &[]).len(),
            1,
            "{pattern:?}"
        );
    }
}

#[test]
fn the_rust_text_of_a_pattern_keeps_re2s_ascii_classes() {
    assert_eq!(rust_pattern(r"^\d+$").as_deref(), Some("^[0-9]+$"));
    assert_eq!(rust_pattern(r"\D").as_deref(), Some("[^0-9]"));
    assert_eq!(rust_pattern(r"\w").as_deref(), Some("[0-9A-Za-z_]"));
    assert_eq!(rust_pattern(r"\W").as_deref(), Some("[^0-9A-Za-z_]"));
    assert_eq!(rust_pattern(r"\s").as_deref(), Some(r"[\t\n\x0C\r ]"));
    assert_eq!(rust_pattern(r"\S").as_deref(), Some(r"[^\t\n\x0C\r ]"));
    assert_eq!(rust_pattern(r"a\b").as_deref(), Some(r"a(?-u:\b)"));
    assert_eq!(rust_pattern(r"a\B").as_deref(), Some(r"a(?-u:\B)"));
}

#[test]
fn an_ascii_class_inside_brackets_is_a_nested_class() {
    assert_eq!(rust_pattern(r"[\d_]").as_deref(), Some("[[0-9]_]"));
    assert_eq!(rust_pattern(r"[^\s]").as_deref(), Some(r"[^[\t\n\x0C\r ]]"));
    assert_eq!(rust_pattern(r"[\d-z]").as_deref(), Some(r"[[0-9]\-z]"));
}

#[test]
fn a_pattern_re2_rejects_has_no_rust_text() {
    for pattern in [r"a\Z", "(", "a**", "(?<=a)b", r"\1"] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
}

fn matches(pattern: &str, text: &str) -> bool {
    let rust = rust_pattern(pattern).unwrap_or_else(|| panic!("{pattern:?} is valid RE2"));
    regex::Regex::new(&rust).unwrap().is_match(text)
}

#[test]
fn set_operations_in_a_class_are_characters_as_re2_reads_them() {
    assert!(matches("^[a-z&&b]$", "a"));
    assert!(matches("^[a-z&&b]$", "&"));
    assert!(matches("^[a-d--b]$", "b"));
    assert!(matches("^[a-d--b]$", "-"));
    assert!(!matches("^[a-d--b]$", "x"));
    assert!(matches("^[a-z~~m]$", "a"));
    assert!(matches("^[a-z~~m]$", "~"));
}

#[test]
fn a_bracket_inside_a_class_is_a_character_and_the_first_closing_bracket_ends_it() {
    assert!(matches("^[a-z&&[b-d]]$", "a]"));
    assert!(matches("^[a-z&&[b-d]]$", "[]"));
    assert!(!matches("[a-z&&[b-d]]", "c"));
    assert!(matches("^[[a-c]&&[b-d]]$", "a&&b]"));
    assert!(!matches("[[a-c]&&[b-d]]", "b"));
    assert!(matches("^[[:alpha:]&&[a-f]]$", "g]"));
    assert!(!matches("[[:alpha:]&&[a-f]]", "f"));
    assert!(!matches("[[:alpha:]--[g-z]]", "a"));
}

#[test]
fn an_octal_escape_of_up_to_three_digits_is_one_character() {
    assert!(matches("^\\101$", "A"));
    assert!(matches("^\\1012$", "A2"));
    assert!(matches("^\\0$", "\0"));
    assert!(matches("^\\12$", "\n"));
    assert!(matches("^[\\101-\\103]$", "B"));
    for pattern in ["\\1", "\\8", "\\18"] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
}

#[test]
fn a_surrogate_is_valid_and_matches_no_text() {
    for pattern in [
        "\\x{D800}",
        "\\x{DFFF}",
        "\\p{Cs}",
        "[\\x{D800}-\\x{DFFF}]",
        "[\\p{Cs}]",
    ] {
        assert!(
            !matches(pattern, "a\u{FFFD}\u{E000}\u{D7FF}"),
            "{pattern:?}"
        );
    }
    for pattern in [
        "^[^\\x{D800}]$",
        "^\\P{Cs}$",
        "^[\\x{D7FF}-\\x{E000}]$",
        "^[a\\x{D800}]$",
    ] {
        assert!(
            matches(pattern, "\u{E000}") || matches(pattern, "a"),
            "{pattern:?}"
        );
    }
    assert!(matches("^[\\x{D7FF}-\\x{E000}]$", "\u{D7FF}"));
    assert!(matches("^[\\x{D7FF}-\\x{E000}]$", "\u{E000}"));
}

#[test]
fn only_the_unicode_names_re2_lists_are_valid_as_written() {
    for pattern in [
        "\\u{41}",
        "\\u0041",
        "\\p{Emoji}",
        "\\p{Alphabetic}",
        "\\p{White_Space}",
        "\\p{IsGreek}",
        "\\p{sc=Greek}",
        "\\p{Script=Greek}",
        "\\p{scx=Greek}",
        "\\p{gc=Lu}",
        "\\p{general_category=Lu}",
        "\\P{IsGreek}",
        "\\p{^Greek}",
        "\\P{^Greek}",
        "\\p{greek}",
        "\\p{Letter}",
        "\\p{Any}",
        "\\p{ASCII}",
        "\\p{Cn}",
        "\\p{LC}",
        "\\p{Kirat_Rai}",
        "\\p{Tolong_Siki}",
        "\\pl",
        "\\pX",
        "[\\p{Emoji}]",
        "[\\p{^Greek}]",
    ] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
    for pattern in [
        "\\pL",
        "\\p{L}",
        "\\p{Lu}",
        "\\PN",
        "\\p{Greek}",
        "\\P{Greek}",
        "\\p{Kawi}",
        "\\p{Nag_Mundari}",
        "\\p{Common}",
        "\\p{Inherited}",
        "\\p{Zanabazar_Square}",
        "[\\p{Greek}a]",
        "[^\\P{Greek}]",
    ] {
        assert!(rust_pattern(pattern).is_some(), "{pattern:?}");
    }
}

#[test]
fn a_script_holds_the_characters_of_that_script_only() {
    assert!(matches("\\p{Greek}", "\u{3B1}"));
    assert!(!matches("\\p{Greek}", "\u{342}"));
    assert!(matches("\\p{Inherited}", "\u{342}"));
}

#[test]
fn an_escaped_punctuation_mark_is_that_character() {
    assert!(matches("^\\<a\\>$", "<a>"));
    assert!(!matches("\\<a", "a"));
    assert!(matches("^\\_$", "_"));
    for pattern in [
        "\\e", "\\cA", "\\N{x}", "\\K", "\\R", "\\X", "\\h", "\\G", "\\é",
    ] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
}

#[test]
fn group_names_and_flags_are_read_as_re2_reads_them() {
    assert!(matches("(?P<1a>x)", "x"));
    assert!(matches("(?P<a>x)(?<a>y)", "xy"));
    assert!(matches("(?ii)a", "A"));
    assert!(!matches("(?i-i)a", "A"));
    assert!(matches("^(?)a$", "a"));
    assert!(matches("^(?i:a)a$", "Aa"));
    assert!(!matches("^(?i:a)a$", "AA"));
    assert!(matches("^(a(?i)b)B$", "abB"));
    assert!(!matches("^(a(?i)b)B$", "abb"));
    for pattern in [
        "(?P<a.b>x)",
        "(?P<é>x)",
        "(?P<>x)",
        "(?-)a",
        "(?i-)a",
        "(?--i)a",
        "(?P=n)",
        "(?'n'a)",
    ] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
}

#[test]
fn a_repeat_after_a_flag_group_repeats_what_comes_before_the_group() {
    assert!(matches("^a(?i)*$", ""));
    assert!(matches("^a(?i)*$", "aa"));
    assert!(!matches("^a(?i)*$", "A"));
    assert!(matches("^a*(?i)*$", "aaa"));
    assert_eq!(
        regex::Regex::new(&rust_pattern("a(?U)+").unwrap())
            .unwrap()
            .find("aaa")
            .unwrap()
            .as_str(),
        "a"
    );
    for pattern in ["(?i)*", "\\Q\\E*", "{2}", "x|{2}", "({2})"] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
}

#[test]
fn a_brace_with_a_leading_zero_is_a_character() {
    assert!(matches("^a{01}$", "a{01}"));
    assert!(matches("^a{1,02}$", "a{1,02}"));
    assert_eq!(rust_pattern("a{99999999999}"), None);
}

#[test]
fn an_escape_inside_a_class_is_read_as_re2_reads_it() {
    assert!(matches("^[\\x41-\\x43]$", "B"));
    assert!(matches("^[\\-]$", "-"));
    for pattern in [
        "[\\Qa]",
        "[\\b]",
        "[\\A]",
        "[\\z]",
        "[[:foo:]]",
        "[[:a]b:]]",
        "[a-\\d]",
        "[]",
        "[^]",
    ] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
    assert!(matches("^[[:^alpha:]]$", "1"));
    assert!(matches("^[]a]$", "]"));
    assert!(matches("^[^]a]$", "b"));
}

#[test]
fn a_repeat_that_can_only_be_empty_does_not_count_toward_the_repeats_around_it() {
    for pattern in [
        "((a{600}){0}){2}",
        "((a{600}){0,0}){2}",
        "(?:(?:a{600}){0}b){2}",
        "(?:(?:a{500}){1,}){2}",
    ] {
        assert!(rust_pattern(pattern).is_some(), "{pattern:?}");
    }
    for pattern in [
        "((a{100}){100}){0}",
        "((a{600}){0,}){2}",
        "((a{600}){0,1}){2}",
        "(?:(?:a{501}){0,}){2}",
    ] {
        assert_eq!(rust_pattern(pattern), None, "{pattern:?}");
    }
}

fn nested(open: &str, inner: &str, close: &str, times: usize) -> String {
    format!("{}{inner}{}", open.repeat(times), close.repeat(times))
}

#[test]
fn a_pattern_nests_as_deep_as_go_reads_it_and_no_deeper() {
    for pattern in [
        nested("(", "a", ")", 999),
        nested("(a*", "", ")", 499),
        format!("{}a*{})", "(?:".repeat(999), ")*".repeat(998)),
        nested("(?:", "a", ")", 100_000),
    ] {
        assert!(rust_pattern(&pattern).is_some(), "{}", &pattern[..20]);
    }
    for pattern in [
        nested("(", "a", ")", 1000),
        nested("(a*", "", ")", 500),
        format!("{}a*{})", "(?:".repeat(1000), ")*".repeat(999)),
    ] {
        assert_eq!(rust_pattern(&pattern), None, "{}", &pattern[..20]);
    }
}

#[test]
fn a_pattern_go_finds_too_large_is_invalid() {
    assert!(rust_pattern(&"a{1000}".repeat(3355)).is_some());
    assert_eq!(rust_pattern(&"a{1000}".repeat(3356)), None);
    assert!(rust_pattern(&"(a{1000}){0}".repeat(4000)).is_some());
    assert!(rust_pattern(&format!("(?:{}){{0}}", "a{1000}".repeat(3355))).is_some());
    assert_eq!(
        rust_pattern(&format!("(?:{}){{0}}", "a{1000}".repeat(3356))),
        None
    );
}

#[test]
fn a_pattern_whose_classes_hold_too_many_characters_for_go_is_invalid() {
    assert!(rust_pattern(&"\\p{Greek}".repeat(466_033)).is_some());
    assert_eq!(rust_pattern(&"\\p{Greek}".repeat(466_034)), None);
}
