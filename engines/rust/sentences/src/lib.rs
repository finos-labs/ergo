#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod error;
mod numbers;
mod parse;
mod patterns;
mod print;
mod problems;
mod rules;
mod suggest;
mod tokens;
mod tree;
mod words;

pub use error::SyntaxError;
pub use patterns::rust_pattern;
pub use print::{
    print_assertion, print_check, print_condition, print_for, print_for_item, print_from,
    print_from_condition, print_kept, print_left_term, print_path, print_path_as_written,
    print_term,
};
pub use rules::{
    FIELD_NAMED_BY_NOT_YET, SUBJECT_MARK, check_problems, check_self_problems,
    example_for_problems, for_problems, from_conditions_read, from_problems, from_self_problems,
    unread_aliases, when_problems,
};
pub use suggest::{LineKind, Suggestions, stop_as, suggest};
pub use tokens::{
    Token, TokenKind, check_tokens, example_for_tokens, for_tokens, from_tokens, path_tokens,
    when_tokens,
};
pub use tree::*;

use parse::{FromRead, Parser, trim};
use problems::{Kind, errors};

/// Reads a path, like `x.y[1]` or `item 2 of xs`.
///
/// Whitespace at both ends is dropped. It returns the `SyntaxError`s `ergo.rego` gives for the same line when the line is not a path, and when the path holds an unknown name, like `$foo`.
///
/// ```
/// use ergo_policy_sentences::parse_path;
///
/// assert!(parse_path("x.y[1]").is_ok());
/// assert!(parse_path("x.y[").is_err());
/// assert!(parse_path("$foo").is_err());
/// ```
pub fn parse_path(line: &str) -> Result<Path, Vec<SyntaxError>> {
    let text = trim(line);
    let path = read_path(text).ok_or_else(|| errors(text, Kind::Path))?;
    let names = unknown_names(&path);
    if names.is_empty() {
        Ok(path)
    } else {
        Err(names)
    }
}

fn read_path(text: &str) -> Option<Path> {
    let parser = Parser::new(text, false);
    parser.whole(parser.path(0, Side::Left))
}

fn unknown_names(path: &Path) -> Vec<SyntaxError> {
    rules::path_base(path)
        .into_iter()
        .filter(|problem| problem.starts_with("unknown name "))
        .map(SyntaxError::new)
        .collect()
}

pub(crate) fn read_known_path(text: &str) -> Option<Path> {
    read_path(text).filter(|path| unknown_names(path).is_empty())
}

/// Reads a `from` line, like `every items whose x is 1`.
///
/// It accepts what the `from-line` rule of `spec/sentences.abnf` accepts and nothing else. Whitespace at both ends is dropped. It returns the `SyntaxError`s `ergo.rego` gives for the same line when the line does not read.
///
/// ```
/// use ergo_policy_sentences::parse_from;
///
/// assert!(parse_from("every items whose x is 1").is_ok());
/// assert!(parse_from("every").is_err());
/// ```
pub fn parse_from(line: &str) -> Result<FromLine, Vec<SyntaxError>> {
    let text = trim(line);
    read_from(text).ok_or_else(|| errors(text, Kind::From))
}

pub(crate) fn read_from(text: &str) -> Option<FromLine> {
    let parser = Parser::new(text, false);
    parser.whole(parser.read_from_line(0)).map(FromRead::build)
}

/// Reads a check sentence, like `approvals is at least 2`.
///
/// It accepts what the `check` rule of `spec/sentences.abnf` accepts and nothing else. Whitespace at both ends is dropped. It returns the `SyntaxError`s `ergo.rego` gives for the same line when the line does not read.
///
/// ```
/// use ergo_policy_sentences::parse_check;
///
/// assert!(parse_check("approvals is at least 2").is_ok());
/// let errors = parse_check("x is \"a").unwrap_err();
/// assert_eq!(errors[0].message, "unclosed quote at column 6");
/// ```
pub fn parse_check(line: &str) -> Result<Check, Vec<SyntaxError>> {
    let text = trim(line);
    read_check(text).ok_or_else(|| errors(text, Kind::Check))
}

pub(crate) fn read_check(text: &str) -> Option<Check> {
    Parser::new(text, false)
        .read_check()
        .map(|(check, _)| check)
}

/// Reads an example's `when` line, like `every d.approvers becomes d.author`.
///
/// It accepts what the `when-line` rule of `spec/sentences.abnf` accepts and nothing else. Whitespace at both ends is dropped. When the line does not read, it returns why, with the messages a check gives where the same rule applies, and names a word a check takes but a `when` line refuses, like `some` or `whose`.
///
/// ```
/// use ergo_policy_sentences::parse_when;
///
/// assert!(parse_when("every d.approvers becomes d.author").is_ok());
/// let errors = parse_when("some d.approvers becomes d.author").unwrap_err();
/// assert_eq!(errors[0].message, "in a when line, write one of instead of some");
/// ```
pub fn parse_when(line: &str) -> Result<WhenLine, Vec<SyntaxError>> {
    let text = trim(line);
    read_when(text).ok_or_else(|| problems::when_errors(text))
}

pub(crate) fn read_when(text: &str) -> Option<WhenLine> {
    Parser::new(text, false).read_when()
}

/// Reads an example's `for` line, like `every deployments as d`.
///
/// It accepts what the `example-for-line` rule of `spec/sentences.abnf` accepts and nothing else. Whitespace at both ends is dropped. When the line does not read, it returns why, with the messages a check's `for` line gives where the same rule applies, and names a word a check's `for` line takes but an example's refuses, like `some`, `whose`, `distinct` or `sorted by`.
///
/// ```
/// use ergo_policy_sentences::parse_example_for;
///
/// assert!(parse_example_for("one of deployments as d").is_ok());
/// assert!(parse_example_for("some deployments as d").is_err());
/// ```
pub fn parse_example_for(line: &str) -> Result<ExampleForLine, Vec<SyntaxError>> {
    let text = trim(line);
    read_example_for(text).ok_or_else(|| problems::example_for_errors(text))
}

pub(crate) fn read_example_for(text: &str) -> Option<ExampleForLine> {
    Parser::new(text, false)
        .read_example_for(2)
        .map(|(line, _)| line)
}

/// Reads a `for` line, like `every xs as x, last of ys as y`.
///
/// It accepts what the `for-line` rule of `spec/sentences.abnf` accepts and nothing else. Whitespace at both ends is dropped. It returns the `SyntaxError`s `ergo.rego` gives for the same line when the line does not read.
///
/// ```
/// use ergo_policy_sentences::parse_for;
///
/// assert!(parse_for("every xs as x").is_ok());
/// assert!(parse_for("every xs").is_err());
/// ```
pub fn parse_for(line: &str) -> Result<ForLine, Vec<SyntaxError>> {
    let text = trim(line);
    read_for(text).ok_or_else(|| errors(text, Kind::For))
}

pub(crate) fn read_for(text: &str) -> Option<ForLine> {
    Parser::new(text, false).read_for(2).map(|(line, _)| line)
}
