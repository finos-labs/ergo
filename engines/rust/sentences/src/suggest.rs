use crate::parse::{Parser, Stop, is_key_char, trim};

/// How a line is read: as a check sentence, a `for` line, a `from` line, an example's `when` line or an example's `for` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineKind {
    /// A check sentence, read as [`parse_check`](crate::parse_check) reads it.
    Check,
    /// A check's `for` line, read as [`parse_for`](crate::parse_for) reads it.
    For,
    /// A `from` line, read as [`parse_from`](crate::parse_from) reads it.
    From,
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
    let chars: Vec<char> = before.chars().collect();
    let typed = chars.iter().rev().take_while(|c| is_key_char(**c)).count();
    let start = chars.len() - typed;
    let partial: String = chars[start..].iter().collect();
    let head: String = chars[..start].iter().collect();
    let none = Suggestions {
        start,
        ..Suggestions::default()
    };
    if !head.trim().is_empty() && !head.ends_with(' ') {
        return none;
    }
    let text = trim(&head);
    let stop = stop(kind, text);
    if stop.column != text.chars().count() + 1 {
        return none;
    }
    let (kinds, mut words): (Vec<String>, Vec<String>) = stop
        .expected
        .into_iter()
        .partition(|word| word.contains(' '));
    words.retain(|word| word.starts_with(&partial) && *word != partial);
    Suggestions {
        start,
        words,
        kinds,
    }
}

fn stop(kind: LineKind, text: &str) -> Stop {
    let parser = Parser::probe(text);
    match kind {
        LineKind::Check => drop(parser.read_check()),
        LineKind::For => drop(parser.read_for(2)),
        LineKind::From => drop(parser.whole(parser.read_from_line(0))),
        LineKind::When => drop(parser.read_when()),
        LineKind::ExampleFor => drop(parser.read_example_for(2)),
    }
    parser.stop()
}
