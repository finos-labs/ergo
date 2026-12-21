use crate::parse::{Parser, trim};
use crate::problems::stop;
use crate::{ForItem, parse_for};

/// How a line is read: as a check sentence, a `for` line, a `from` line, a subject's `identified_by`, the path of a part, an example's `when` line or an example's `for` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineKind {
    /// A check sentence, read as [`parse_check`](crate::parse_check) reads it.
    Check,
    /// A check's `for` line, read as [`parse_for`](crate::parse_for) reads it.
    For,
    /// A `from` line, read as [`parse_from`](crate::parse_from) reads it.
    From,
    /// A subject's `identified_by`: `its location`, `its position`, `its value` or a path, as the `identified-by` rule of `spec/sentences.abnf` reads it.
    Id,
    /// A path, as a part of a subject is written, its `from` and its `identified_by` too. [`suggest`] and [`stop_as`] stop where [`parse_path`](crate::parse_path) stops, so it takes no `its position` form.
    Path,
    /// An example's `when` line, read as [`parse_when`](crate::parse_when) reads it.
    When,
    /// An example's `for` line, read as [`parse_example_for`](crate::parse_example_for) reads it.
    ExampleFor,
}

/// What can be typed next in a line, from [`suggest`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Suggestions {
    /// Where the word being typed starts, in characters from the start of the text given to [`suggest`].
    pub start: usize,
    /// The words of the grammar that can go there.
    pub words: Vec<String>,
    /// What else can go there.
    pub kinds: Vec<String>,
}

/// What can be typed next at the end of `before`, the text of a line up to the cursor, as the parser says it.
///
/// It reads `before` without the word being typed, the letters, digits, `_` and `-` at its end, and when the reading gets to the end, the words the parser expected there are what can come next. `words` keeps those that start with the word being typed and aren't that word. `kinds` lists `a path`, `a number`, `a string` or `a name` where one of them can go, as [`SyntaxError::expected`](crate::SyntaxError::expected) names them, whatever is being typed. Both are empty when the reading stops before the end, and when the word being typed doesn't follow a space.
///
/// ```
/// use ergo_policy_sentences::{LineKind, suggest};
///
/// let found = suggest(LineKind::Check, "approvals is at le");
/// assert_eq!(found.words, ["least"]);
/// assert_eq!(found.start, 16);
/// assert!(suggest(LineKind::Check, "approvals iz at ").words.is_empty());
/// ```
pub fn suggest(kind: LineKind, before: &str) -> Suggestions {
    let line = Parser::probe(before);
    let start = line.word_start(line.len());
    let head = line.text(0, start);
    let mut found = Suggestions {
        start,
        ..Suggestions::default()
    };
    if !(head.ends_with(' ') || head.ends_with(',') || head.trim().is_empty()) {
        return found;
    }
    let typed = line.text(start, line.len());
    let mut next = next_words(kind, &head).unwrap_or_default();
    if kind == LineKind::For && ends_a_walk(&head) {
        next.retain(|word| word != "named");
    }
    if kind == LineKind::Check && trim(&head).ends_with("is not") {
        next.retain(|word| word != "null");
    }
    if trim(&head).ends_with(", if") && next_words(kind, &format!("{head}any,")).is_some() {
        next.push("any".to_string());
    }
    if head.ends_with(',') {
        next.retain(|word| {
            word.contains(' ') || next_words(kind, &format!("{head}{word}")).is_some()
        });
    }
    for word in next {
        if word.contains(' ') {
            found.kinds.push(word);
        } else if word.len() > typed.len() && word.starts_with(&typed) {
            found.words.push(word);
        }
    }
    found.words.sort();
    found.words.dedup();
    found
}

fn ends_a_walk(head: &str) -> bool {
    parse_for(&format!("{head}as zz"))
        .is_ok_and(|line| matches!(line.items.last(), Some(ForItem::Walk { .. })))
}

/// Sets the column, the place and the expected words of the `doesn't parse` error in `errors` to where `line` stops when it is read as `kind` is read, the reading [`suggest`] uses, so an underline and a suggestion for the same line never disagree.
///
/// Errors with another message are left as they are.
///
/// ```
/// use ergo_policy_sentences::{LineKind, parse_from, stop_as};
///
/// let errors = stop_as(LineKind::Id, "its x", parse_from("its x").unwrap_err());
/// assert_eq!(errors[0].expected, ["location", "named", "position", "value"]);
/// ```
pub fn stop_as(
    kind: LineKind,
    line: &str,
    errors: Vec<crate::SyntaxError>,
) -> Vec<crate::SyntaxError> {
    let text = trim(line);
    crate::problems::set_stop(errors, || Some(stop(kind, text)))
}

fn next_words(kind: LineKind, head: &str) -> Option<Vec<String>> {
    let text = trim(head);
    let spaced =
        if matches!(kind, LineKind::Check | LineKind::For | LineKind::From) && !text.is_empty() {
            format!("{text} ")
        } else {
            text.to_string()
        };
    let stop = stop(kind, &spaced);
    (stop.column == spaced.chars().count() + 1).then_some(stop.expected)
}
