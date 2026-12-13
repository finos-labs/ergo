mod oracle;

use ergo_policy_sentences::*;
use std::collections::BTreeSet;

fn words(line: &str, tokens: &[Token]) -> Vec<(String, TokenKind)> {
    let chars: Vec<char> = line.trim().chars().collect();
    tokens
        .iter()
        .map(|token| (chars[token.start..token.end].iter().collect(), token.kind))
        .collect()
}

fn read(line: &str, tokens: Option<Vec<Token>>) -> Vec<(String, TokenKind)> {
    let tokens = tokens.unwrap_or_else(|| panic!("{line:?} has no tokens"));
    words(line, &tokens)
}

fn shown(pairs: &[(&str, TokenKind)]) -> Vec<(String, TokenKind)> {
    pairs
        .iter()
        .map(|(text, kind)| ((*text).to_string(), *kind))
        .collect()
}

use TokenKind::*;

#[test]
fn a_token_gives_the_characters_of_the_trimmed_line_it_covers() {
    assert_eq!(
        check_tokens("  x is 1  "),
        Some(vec![
            Token {
                start: 0,
                end: 1,
                kind: Start
            },
            Token {
                start: 2,
                end: 4,
                kind: Word
            },
            Token {
                start: 5,
                end: 6,
                kind: Number
            },
        ])
    );
}

#[test]
fn the_tokens_of_a_check_say_what_each_word_is() {
    let line = "count of tests named by $params.suite whose status is \"passed\" is at least 2";
    assert_eq!(
        read(line, check_tokens(line)),
        shown(&[
            ("count", Word),
            ("of", Word),
            ("tests", Start),
            ("named", Word),
            ("by", Word),
            ("$params", Dollar),
            ("suite", Key),
            ("whose", Word),
            ("status", Start),
            ("is", Word),
            ("\"passed\"", Text),
            ("is", Word),
            ("at", Word),
            ("least", Word),
            ("2", Number),
        ])
    );
}

#[test]
fn the_tokens_of_a_path_name_each_of_its_parts() {
    let line = "item 2 from last of .p[\"a b\"][3][k] named by $input.\"c\"";
    assert_eq!(
        read(line, path_tokens(line)),
        shown(&[
            ("item", Word),
            ("2", Number),
            ("from", Word),
            ("last", Word),
            ("of", Word),
            ("p", Start),
            ("\"a b\"", Key),
            ("3", Number),
            ("k", Alias),
            ("named", Word),
            ("by", Word),
            ("$input", Dollar),
            ("\"c\"", Key),
        ])
    );
}

#[test]
fn an_unknown_dollar_name_is_a_token_of_its_own() {
    let line = "$foo named by $bar.d named by $baz is 1";
    assert_eq!(
        read(line, check_tokens(line)),
        shown(&[
            ("$foo", Dollar),
            ("named", Word),
            ("by", Word),
            ("$bar", Dollar),
            ("d", Key),
            ("named", Word),
            ("by", Word),
            ("$baz", Dollar),
            ("is", Word),
            ("1", Number),
        ])
    );
}

#[test]
fn the_tokens_of_values_say_which_kind_of_value_they_are() {
    let line = "x is one of 'a', -1.5e3, true, false, null and y is between 1 and 2 and z is w plus 3 within 0.5 ignoring case";
    let kinds: Vec<(String, TokenKind)> = read(line, check_tokens(line))
        .into_iter()
        .filter(|(_, kind)| *kind != Word)
        .collect();
    assert_eq!(
        kinds,
        shown(&[
            ("x", Start),
            ("'a'", Text),
            ("-1.5e3", Number),
            ("true", Boolean),
            ("false", Boolean),
            ("null", Null),
            ("y", Start),
            ("1", Number),
            ("2", Number),
            ("z", Start),
            ("w", Start),
            ("3", Number),
            ("0.5", Number),
        ])
    );
}

#[test]
fn a_field_written_in_front_of_its_list_is_named_where_it_is_written() {
    let line = "count of commits.sha of prs is 2";
    assert_eq!(
        read(line, check_tokens(line)),
        shown(&[
            ("count", Word),
            ("of", Word),
            ("commits", Key),
            ("sha", Key),
            ("of", Word),
            ("prs", Start),
            ("is", Word),
            ("2", Number),
        ])
    );
    let line = "every status that is not \"skipped\" of tests whose kind is \"unit\" is \"ok\"";
    assert_eq!(
        read(line, check_tokens(line))[..7],
        shown(&[
            ("every", Word),
            ("status", Key),
            ("that", Word),
            ("is", Word),
            ("not", Word),
            ("\"skipped\"", Text),
            ("of", Word),
        ])
    );
}

#[test]
fn the_first_name_of_a_field_written_in_front_of_its_list_is_a_key_with_or_without_whose() {
    let lines = [
        ("count of status of tests is 3", "status"),
        ("every status of tests is \"ok\"", "status"),
        ("count of distinct status of tests is 3", "status"),
        ("sum of commits.sha of prs is 2", "commits"),
        ("every x[0] of y is 1", "x"),
        (
            "last of status of tests whose kind is \"unit\" is \"ok\"",
            "status",
        ),
        (
            "item 2 of status of tests whose kind is \"unit\" is \"ok\"",
            "status",
        ),
        (
            "count of distinct status of tests whose kind is \"unit\" is 2",
            "status",
        ),
        (
            "every commits.sha that is \"abc\" of prs whose merged is true is \"abc\"",
            "commits",
        ),
        (
            "every \"a b\" of tests whose kind is \"unit\" is \"ok\"",
            "\"a b\"",
        ),
    ];
    for (line, field) in lines {
        let first = read(line, check_tokens(line))
            .into_iter()
            .find(|(text, _)| text == field);
        assert_eq!(first, Some((field.to_string(), Key)), "{line:?}");
    }
}

#[test]
fn the_tokens_of_a_for_line_name_its_aliases() {
    let line = "every deployments as d, last of d.reviews whose ok is true sorted by created alphabetically as r";
    assert_eq!(
        read(line, for_tokens(line)),
        shown(&[
            ("every", Word),
            ("deployments", Start),
            ("as", Word),
            ("d", Alias),
            ("last", Word),
            ("of", Word),
            ("d", Start),
            ("reviews", Key),
            ("whose", Word),
            ("ok", Start),
            ("is", Word),
            ("true", Boolean),
            ("sorted", Word),
            ("by", Word),
            ("created", Start),
            ("alphabetically", Word),
            ("as", Word),
            ("r", Alias),
        ])
    );
}

#[test]
fn the_tokens_of_a_from_line_cover_its_conditions() {
    let line = "every distinct scans named by each of $params.k whose some xs, if any, is null";
    assert_eq!(
        read(line, from_tokens(line)),
        shown(&[
            ("every", Word),
            ("distinct", Word),
            ("scans", Start),
            ("named", Word),
            ("by", Word),
            ("each", Word),
            ("of", Word),
            ("$params", Dollar),
            ("k", Key),
            ("whose", Word),
            ("some", Word),
            ("xs", Start),
            ("if", Word),
            ("any", Word),
            ("is", Word),
            ("null", Null),
        ])
    );
}

#[test]
fn the_tokens_of_an_example_name_its_values_and_aliases() {
    let line = "every d.approvers becomes the value lead";
    assert_eq!(
        read(line, when_tokens(line)),
        shown(&[
            ("every", Word),
            ("d", Start),
            ("approvers", Key),
            ("becomes", Word),
            ("the", Word),
            ("value", Word),
            ("lead", ValueName),
        ])
    );
    let line = "d.approvers gets \"ann\"";
    assert_eq!(
        read(line, when_tokens(line)),
        shown(&[
            ("d", Start),
            ("approvers", Key),
            ("gets", Word),
            ("\"ann\"", Text),
        ])
    );
    let line = "one of deployments as d, item 2 of d.reviews as r";
    assert_eq!(
        read(line, example_for_tokens(line)),
        shown(&[
            ("one", Word),
            ("of", Word),
            ("deployments", Start),
            ("as", Word),
            ("d", Alias),
            ("item", Word),
            ("2", Number),
            ("of", Word),
            ("d", Start),
            ("reviews", Key),
            ("as", Word),
            ("r", Alias),
        ])
    );
}

#[test]
fn a_line_that_does_not_read_has_no_tokens() {
    assert_eq!(check_tokens("x is"), None);
    assert_eq!(for_tokens("every xs"), None);
    assert_eq!(from_tokens("every"), None);
    assert_eq!(path_tokens("x["), None);
    assert_eq!(when_tokens("x becomes"), None);
    assert_eq!(example_for_tokens("some xs as x"), None);
}

fn grammar_words() -> BTreeSet<String> {
    let abnf = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../spec/sentences.abnf"),
    )
    .unwrap();
    abnf.split('"')
        .skip(1)
        .step_by(2)
        .flat_map(|literal| literal.split(' '))
        .map(|word| word.trim_end_matches(',').to_lowercase())
        .filter(|word| word == "a" || word.len() > 1)
        .filter(|word| word.chars().all(|ch| ch.is_ascii_lowercase() || ch == '-'))
        .collect()
}

fn quoted(text: &str) -> bool {
    let mut ends = text.chars();
    match (ends.next(), ends.next_back()) {
        (Some(first), Some(last)) => (first == '"' || first == '\'') && last == first,
        _ => false,
    }
}

fn a_name(text: &str) -> bool {
    let starts = text
        .chars()
        .next()
        .is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-');
    let ends = text
        .chars()
        .next_back()
        .is_some_and(|ch| !ch.is_whitespace() && !".,[]".contains(ch));
    (starts && ends) || quoted(text)
}

fn covers_its_kind(text: &str, kind: TokenKind) -> bool {
    match kind {
        Word => true,
        Number => text.parse::<f64>().is_ok(),
        Text => quoted(text),
        Dollar => text.starts_with('$') && a_name(&text[1..]),
        Boolean => text == "true" || text == "false",
        Null => text == "null",
        Start | Key | Alias | ValueName => a_name(text),
        _ => false,
    }
}

#[test]
fn the_sweep_knows_what_each_kind_of_token_covers() {
    assert!(covers_its_kind("-1.5e3", Number));
    assert!(!covers_its_kind("x", Number));
    assert!(covers_its_kind("'a'", Text));
    assert!(!covers_its_kind("\"a'", Text));
    assert!(!covers_its_kind("\"", Text));
    assert!(covers_its_kind("$params", Dollar));
    assert!(!covers_its_kind("params", Dollar));
    assert!(covers_its_kind("false", Boolean));
    assert!(!covers_its_kind("null", Boolean));
    assert!(covers_its_kind("null", Null));
    assert!(covers_its_kind("a_b", Key));
    assert!(covers_its_kind("\"a b\"", Start));
    assert!(!covers_its_kind(".key", Key));
    assert!(!covers_its_kind("[k", Alias));
    assert!(!covers_its_kind("k]", Alias));
    assert!(!covers_its_kind("k.", Start));
    assert!(!covers_its_kind("k,", Start));
    assert!(!covers_its_kind(" k", Key));
    assert!(!covers_its_kind("k ", Key));
}

fn assert_covers(line: &str, tokens: Option<Vec<Token>>, grammar: &BTreeSet<String>) {
    let tokens = tokens.unwrap_or_else(|| panic!("{line:?} reads but has no tokens"));
    let chars: Vec<char> = line.trim().chars().collect();
    let mut at = 0;
    for token in &tokens {
        assert!(
            at <= token.start && token.start < token.end && token.end <= chars.len(),
            "{line:?}: {token:?} after {at}"
        );
        let skipped: String = chars[at..token.start].iter().collect();
        assert!(
            skipped.chars().all(|ch| " .,[]".contains(ch)),
            "{line:?}: {skipped:?} is in no token"
        );
        let text: String = chars[token.start..token.end].iter().collect();
        if token.kind == Word {
            assert!(
                grammar.contains(&text),
                "{line:?}: {text:?} isn't a word of the grammar"
            );
        }
        assert!(
            covers_its_kind(&text, token.kind),
            "{line:?}: {text:?} isn't a {:?}",
            token.kind
        );
        at = token.end;
    }
    let rest: String = chars[at..].iter().collect();
    assert!(
        rest.chars().all(|ch| " .,[]".contains(ch)),
        "{line:?}: {rest:?} is in no token"
    );
}

#[test]
fn every_line_of_the_oracle_that_reads_has_a_token_for_each_word_in_order_and_no_other_line_has_tokens()
 {
    let grammar = grammar_words();
    let mut checks: Vec<&str> = oracle::checks::CHECK_OK.iter().map(|row| row.0).collect();
    checks.extend(oracle::checks::CHECK_ERRORS.iter().map(|row| row.0));
    checks.extend(oracle::checks::CHECK_WRITTEN_WRONG.iter().map(|row| row.0));
    let mut fors: Vec<&str> = oracle::checks::FOR_OK.iter().map(|row| row.0).collect();
    fors.extend(oracle::checks::FOR_ERRORS.iter().map(|row| row.0));
    fors.extend(oracle::checks::FOR_WRITTEN_WRONG.iter().map(|row| row.0));
    let mut froms: Vec<&str> = oracle::FROM_OK.iter().map(|row| row.0).collect();
    froms.extend(oracle::FROM_ERRORS.iter().map(|row| row.0));
    froms.extend(oracle::FROM_WRITTEN_WRONG.iter().map(|row| row.0));
    froms.extend(oracle::FROM_PARTIAL.iter().map(|row| row.0));
    let mut paths: Vec<&str> = oracle::PATH_OK.iter().map(|row| row.0).collect();
    paths.extend(oracle::PATH_ERRORS.iter().copied());
    let mut read = 0;
    for line in checks {
        if parse_check(line).is_ok() {
            assert_covers(line, check_tokens(line), &grammar);
            read += 1;
        } else {
            assert_eq!(check_tokens(line), None, "{line:?}");
        }
    }
    for line in fors {
        if parse_for(line).is_ok() {
            assert_covers(line, for_tokens(line), &grammar);
            read += 1;
        } else {
            assert_eq!(for_tokens(line), None, "{line:?}");
        }
    }
    for line in froms {
        if parse_from(line).is_ok() {
            assert_covers(line, from_tokens(line), &grammar);
            read += 1;
        } else {
            assert_eq!(from_tokens(line), None, "{line:?}");
        }
    }
    for line in paths {
        if parse_path(line).is_ok() {
            assert_covers(line, path_tokens(line), &grammar);
            read += 1;
        } else {
            assert_eq!(path_tokens(line), None, "{line:?}");
        }
    }
    assert!(read > 3000, "only {read} lines read");
}
