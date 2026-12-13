use crate::parse::trim;
use crate::tree::*;

#[cfg(test)]
mod tests;

/// What a word of a sentence is, for an editor that colours it.
///
/// New kinds may appear in a later version, so a `match` on a kind needs a `_` arm:
///
/// ```compile_fail
/// use ergo_policy_sentences::TokenKind;
///
/// fn colour(kind: TokenKind) -> &'static str {
///     match kind {
///         TokenKind::Word => "keyword",
///         TokenKind::Start | TokenKind::Key | TokenKind::Alias | TokenKind::ValueName => "variable",
///         TokenKind::Dollar => "parameter",
///         TokenKind::Number => "number",
///         TokenKind::Text => "string",
///         TokenKind::Boolean | TokenKind::Null => "constant",
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TokenKind {
    /// A word of the grammar, like `every`, `is` or `named`.
    Word,
    /// The first name of a path, like `pr` in `pr.approvals` or `status` in `whose status is "ok"`: a field, or a subject or an alias the path starts from, which only the policy tells apart.
    Start,
    /// A key after the start of a path, like `approvals` in `pr.approvals`, `"a b"` in `x["a b"]` or `k` in `$params.k`, and every name of a field written in front of its list with `of`, like `commits` and `sha` in `count of commits.sha of prs`, whatever follows the list.
    Key,
    /// A name that starts with `$`, like `$params`, `$input` or the unknown `$foo`.
    Dollar,
    /// An alias: the name after `as` on a `for` line, like `d` in `every deployments as d`, or a bare name after `named by` or in brackets, like `k` in `x named by k`.
    Alias,
    /// The name of a value in the policy's `tests.values`, after `the value` on a `when` line.
    ValueName,
    /// A number, like `2`, `-1.5e3`, or `2` in `item 2 of xs` and `x[2]`.
    Number,
    /// A string, with its quotes, like `"a"` or `'a'`.
    Text,
    /// `true` or `false`.
    Boolean,
    /// `null`.
    Null,
}

/// One word of a sentence, with where it is written and what it is.
///
/// `start` and `end` count characters of the line without the whitespace at its ends, from 0, with `end` left out, like a [`Place`]. A word that starts at `start` is at the column `start + 1` that a `SyntaxError` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    /// The first character of the word.
    pub start: usize,
    /// The character after the last one of the word.
    pub end: usize,
    /// What the word is.
    pub kind: TokenKind,
}

/// The words of a check sentence, in order, or `None` when the sentence doesn't read, as [`parse_check`](crate::parse_check) says.
///
/// Every word of the sentence is in one token, and tokens leave out only spaces and the `.`, `,`, `[` and `]` between words. The names, values and numbers come from the places of the parse tree, and every other word is a word of the grammar.
///
/// ```
/// use ergo_policy_sentences::{check_tokens, Token, TokenKind};
///
/// let tokens = check_tokens("x is 1").unwrap();
/// assert_eq!(
///     tokens,
///     [
///         Token { start: 0, end: 1, kind: TokenKind::Start },
///         Token { start: 2, end: 4, kind: TokenKind::Word },
///         Token { start: 5, end: 6, kind: TokenKind::Number },
///     ]
/// );
/// assert_eq!(check_tokens("x is"), None);
/// ```
#[must_use]
pub fn check_tokens(line: &str) -> Option<Vec<Token>> {
    let text = trim(line);
    let check = crate::read_check(text)?;
    let mut named = Vec::new();
    for assertion in &check.assertions {
        assertion_tokens(assertion, &mut named);
    }
    Some(with_words(text, named))
}

/// The words of a `for` line, in order, or `None` when the line doesn't read, as [`parse_for`](crate::parse_for) says. They are found as [`check_tokens`] finds them.
///
/// ```
/// use ergo_policy_sentences::{for_tokens, TokenKind};
///
/// let tokens = for_tokens("every xs as x").unwrap();
/// assert_eq!(tokens[3].kind, TokenKind::Alias);
/// ```
#[must_use]
pub fn for_tokens(line: &str) -> Option<Vec<Token>> {
    let text = trim(line);
    let read = crate::read_for(text)?;
    let mut named = Vec::new();
    for item in &read.items {
        for_item_tokens(item, &mut named);
    }
    Some(with_words(text, named))
}

/// The words of a `from` line, in order, or `None` when the line doesn't read, as [`parse_from`](crate::parse_from) says. They are found as [`check_tokens`] finds them.
///
/// ```
/// use ergo_policy_sentences::{from_tokens, TokenKind};
///
/// let tokens = from_tokens("every scans named by each of $params.k").unwrap();
/// assert_eq!(tokens[6].kind, TokenKind::Dollar);
/// ```
#[must_use]
pub fn from_tokens(line: &str) -> Option<Vec<Token>> {
    let text = trim(line);
    let read = crate::read_from(text)?;
    let mut named = Vec::new();
    path_tokens_of(&read.path, &mut named);
    if let Some(each) = &read.named_by_each_of {
        path_tokens_of(each, &mut named);
    }
    for condition in &read.whose {
        match condition {
            FromCondition::Condition(condition) => condition_tokens(condition, &mut named),
            FromCondition::Quantified { path, phrase, .. } => {
                path_tokens_of(path, &mut named);
                phrase_tokens(phrase, &mut named);
            }
        }
    }
    Some(with_words(text, named))
}

/// The words of a path, in order, or `None` when the path doesn't read, as [`parse_path`](crate::parse_path) says. They are found as [`check_tokens`] finds them.
///
/// ```
/// use ergo_policy_sentences::{path_tokens, TokenKind};
///
/// let kinds: Vec<TokenKind> = path_tokens("$params.k").unwrap().iter().map(|t| t.kind).collect();
/// assert_eq!(kinds, [TokenKind::Dollar, TokenKind::Key]);
/// ```
#[must_use]
pub fn path_tokens(line: &str) -> Option<Vec<Token>> {
    let text = trim(line);
    let path = crate::read_known_path(text)?;
    let mut named = Vec::new();
    path_tokens_of(&path, &mut named);
    Some(with_words(text, named))
}

/// The words of an example's `when` line, in order, or `None` when the line doesn't read, as [`parse_when`](crate::parse_when) says. They are found as [`check_tokens`] finds them.
///
/// ```
/// use ergo_policy_sentences::{when_tokens, TokenKind};
///
/// let tokens = when_tokens("d.x becomes the value v").unwrap();
/// assert_eq!(tokens[5].kind, TokenKind::ValueName);
/// ```
#[must_use]
pub fn when_tokens(line: &str) -> Option<Vec<Token>> {
    let text = trim(line);
    let read = crate::read_when(text)?;
    let mut named = Vec::new();
    match &read {
        WhenLine::Becomes { path, value, .. }
        | WhenLine::Gets { path, value }
        | WhenLine::AppearsAs { path, value } => {
            path_tokens_of(path, &mut named);
            match value {
                WhenValue::Value(value, place) => value_token(value, place, &mut named),
                WhenValue::Path(path) => path_tokens_of(path, &mut named),
                WhenValue::Named(_, place) => push(&mut named, place, TokenKind::ValueName),
            }
        }
        WhenLine::GoesMissing { path, .. } | WhenLine::GoesInReverseOrder { path } => {
            path_tokens_of(path, &mut named);
        }
    }
    Some(with_words(text, named))
}

/// The words of an example's `for` line, in order, or `None` when the line doesn't read, as [`parse_example_for`](crate::parse_example_for) says. They are found as [`check_tokens`] finds them.
///
/// ```
/// use ergo_policy_sentences::{example_for_tokens, TokenKind};
///
/// let tokens = example_for_tokens("one of xs as x").unwrap();
/// assert_eq!(tokens[4].kind, TokenKind::Alias);
/// ```
#[must_use]
pub fn example_for_tokens(line: &str) -> Option<Vec<Token>> {
    let text = trim(line);
    let read = crate::read_example_for(text)?;
    let mut named = Vec::new();
    for item in &read.items {
        match item {
            ExampleForItem::Walk {
                path, alias_place, ..
            } => {
                path_tokens_of(path, &mut named);
                push(&mut named, alias_place, TokenKind::Alias);
            }
            ExampleForItem::Pick {
                position,
                path,
                alias_place,
                ..
            } => {
                position_tokens(position, &mut named);
                path_tokens_of(path, &mut named);
                push(&mut named, alias_place, TokenKind::Alias);
            }
        }
    }
    Some(with_words(text, named))
}

fn push(out: &mut Vec<Token>, place: &Place, kind: TokenKind) {
    if let Some(range) = place.range() {
        out.push(Token {
            start: range.start,
            end: range.end,
            kind,
        });
    }
}

fn with_words(text: &str, mut named: Vec<Token>) -> Vec<Token> {
    named.sort_by_key(|token| token.start);
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    for token in named {
        let start = token.start.clamp(at, chars.len());
        let end = token.end.clamp(start, chars.len());
        if start == end && token.start < token.end {
            continue;
        }
        words_between(&chars, at, start, &mut out);
        at = end;
        out.push(Token {
            start,
            end,
            ..token
        });
    }
    words_between(&chars, at, chars.len(), &mut out);
    out
}

fn words_between(chars: &[char], from: usize, to: usize, out: &mut Vec<Token>) {
    let mut start = None;
    let ends = chars[from..to]
        .iter()
        .map(|&ch| Some(ch))
        .chain([None])
        .enumerate();
    for (n, ch) in ends {
        let i = from + n;
        let in_word = ch.is_some_and(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_');
        match (start, in_word) {
            (None, true) => start = Some(i),
            (Some(first), false) => {
                out.push(Token {
                    start: first,
                    end: i,
                    kind: TokenKind::Word,
                });
                start = None;
            }
            _ => {}
        }
    }
}

fn assertion_tokens(assertion: &Assertion, out: &mut Vec<Token>) {
    match assertion {
        Assertion::Plain { path, phrase } => {
            path_tokens_of(path, out);
            phrase_tokens(phrase, out);
        }
        Assertion::Quantified {
            path,
            whose,
            field,
            phrase,
            ..
        } => {
            path_tokens_of(path, out);
            for condition in whose {
                condition_tokens(condition, out);
            }
            if let Some(field) = field {
                field_tokens(field, out);
            }
            phrase_tokens(phrase, out);
        }
        Assertion::Derived {
            terms,
            field,
            phrase,
        } => {
            for term in terms {
                term_tokens(term, out);
            }
            if let Some(field) = field {
                field_tokens(field, out);
            }
            phrase_tokens(phrase, out);
        }
    }
}

fn field_tokens(field: &FieldOf, out: &mut Vec<Token>) {
    path_tokens_from(&field.path, TokenKind::Key, out);
    for condition in &field.that {
        condition_tokens(condition, out);
    }
}

fn for_item_tokens(item: &ForItem, out: &mut Vec<Token>) {
    match item {
        ForItem::Walk {
            path,
            whose,
            alias_place,
            ..
        } => {
            path_tokens_of(path, out);
            for condition in whose {
                condition_tokens(condition, out);
            }
            push(out, alias_place, TokenKind::Alias);
        }
        ForItem::Pick {
            position,
            path,
            whose,
            sorted_by,
            alias_place,
            ..
        } => {
            position_tokens(position, out);
            path_tokens_of(path, out);
            for condition in whose {
                condition_tokens(condition, out);
            }
            if let Some(sorted) = sorted_by {
                path_tokens_of(&sorted.path, out);
            }
            push(out, alias_place, TokenKind::Alias);
        }
    }
}

fn condition_tokens(condition: &Condition, out: &mut Vec<Token>) {
    match &condition.left {
        Left::Path(path) => path_tokens_of(path, out),
        Left::Derived(derived) => derived_tokens(derived, out),
        Left::Elapsed(elapsed) => elapsed_tokens(elapsed, out),
    }
    phrase_tokens(&condition.phrase, out);
}

fn derived_tokens(derived: &Derived, out: &mut Vec<Token>) {
    path_tokens_of(&derived.path, out);
    for condition in &derived.whose {
        condition_tokens(condition, out);
    }
}

fn elapsed_tokens(elapsed: &Elapsed, out: &mut Vec<Token>) {
    path_tokens_of(&elapsed.from, out);
    path_tokens_of(&elapsed.to, out);
}

fn term_tokens(term: &Term, out: &mut Vec<Token>) {
    match term {
        Term::Path(path) => path_tokens_of(path, out),
        Term::Number(_, place) => push(out, place, TokenKind::Number),
        Term::Derived(derived) => derived_tokens(derived, out),
        Term::Elapsed(elapsed) => elapsed_tokens(elapsed, out),
    }
}

fn phrase_tokens(phrase: &Phrase, out: &mut Vec<Token>) {
    match phrase {
        Phrase::Is {
            operand,
            within_place,
            ..
        } => {
            operand_tokens(operand, out);
            push(out, within_place, TokenKind::Number);
        }
        Phrase::Between {
            min_place,
            max_place,
            ..
        } => {
            push(out, min_place, TokenKind::Number);
            push(out, max_place, TokenKind::Number);
        }
        Phrase::Order { operand, .. }
        | Phrase::Contains { operand, .. }
        | Phrase::Alphabetically { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand) => operand_tokens(operand, out),
        Phrase::OneOf { list, .. }
        | Phrase::Matches { list, .. }
        | Phrase::ContainsAll(list)
        | Phrase::ContainsNone(list)
        | Phrase::ContainsSome(list)
        | Phrase::NotContainsAll(list) => list_tokens(list, out),
        Phrase::Ignoring { phrase, .. } => phrase_tokens(phrase, out),
        Phrase::Exists { .. }
        | Phrase::Empty { .. }
        | Phrase::NonEmptyString
        | Phrase::NotNonEmptyString
        | Phrase::Type(_)
        | Phrase::NotType(_)
        | Phrase::DateTime(_)
        | Phrase::NotDateTime(_) => {}
    }
}

fn operand_tokens(operand: &Operand, out: &mut Vec<Token>) {
    match operand {
        Operand::Value(value, place) => value_token(value, place, out),
        Operand::Field(terms) => {
            for term in terms {
                term_tokens(term, out);
            }
        }
        Operand::Joined(pieces) => {
            for piece in pieces {
                operand_tokens(piece, out);
            }
        }
    }
}

fn list_tokens(list: &List, out: &mut Vec<Token>) {
    match list {
        List::Values(values, places) => {
            for (value, place) in values.iter().zip(&places.0) {
                value_token(value, place, out);
            }
        }
        List::Path(path) => path_tokens_of(path, out),
    }
}

fn value_token(value: &Value, place: &Place, out: &mut Vec<Token>) {
    let kind = match value {
        Value::String(_) => TokenKind::Text,
        Value::Number(_) => TokenKind::Number,
        Value::True | Value::False => TokenKind::Boolean,
        Value::Null => TokenKind::Null,
    };
    push(out, place, kind);
}

fn position_tokens(position: &Position, out: &mut Vec<Token>) {
    if let Position::Item { place, .. } = position {
        push(out, place, TokenKind::Number);
    }
}

fn path_tokens_of(path: &Path, out: &mut Vec<Token>) {
    path_tokens_from(path, TokenKind::Start, out);
}

fn path_tokens_from(path: &Path, first: TokenKind, out: &mut Vec<Token>) {
    if let Some(position) = &path.position {
        position_tokens(position, out);
    }
    let start = match path.start {
        Start::That => None,
        Start::Params | Start::Input | Start::Unknown(_) => Some(TokenKind::Dollar),
        Start::Quoted(_) | Start::Field { .. } => Some(first),
    };
    if let Some(kind) = start {
        push(out, &path.places.start, kind);
    }
    for (step, place) in path.steps.iter().zip(&path.places.steps.0) {
        match step {
            Step::Key(_) | Step::BracketKey(_) => push(out, place, TokenKind::Key),
            Step::Index(_) => push(out, place, TokenKind::Number),
            Step::NamedBy(reference) | Step::Brackets(reference) => {
                reference_tokens(reference, place, out);
            }
        }
    }
}

fn reference_tokens(reference: &Reference, place: &Place, out: &mut Vec<Token>) {
    let Some(range) = place.range() else {
        return;
    };
    let name = match reference {
        Reference::Params(_) => "$params".len(),
        Reference::Input(_) => "$input".len(),
        Reference::Unknown { name, .. } => name.chars().count(),
        Reference::Name(_) => {
            push(out, place, TokenKind::Alias);
            return;
        }
    };
    let dollar = range.start + name;
    push(out, &Place::new(range.start, dollar), TokenKind::Dollar);
    if dollar < range.end {
        push(out, &Place::new(dollar + 1, range.end), TokenKind::Key);
    }
}
