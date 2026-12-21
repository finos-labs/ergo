use super::format::Format;
use super::place::{Lines, Position};
use super::written::Scalars;
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::sentences;
use ergo_policy_sentences::{
    LineKind, Token, TokenKind, check_tokens, example_for_tokens, for_tokens, from_tokens,
    when_tokens,
};
use serde_json::Value;
use std::panic::{self, AssertUnwindSafe};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Keyword,
    Variable,
    Property,
    Parameter,
    Number,
    String,
}

pub const TYPES: [&str; 6] = [
    "keyword",
    "variable",
    "property",
    "parameter",
    "number",
    "string",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colour {
    pub start: Position,
    pub length: u32,
    pub kind: Type,
}

pub fn of_text(format: Format, text: &str) -> Vec<Colour> {
    if format != Format::Yaml {
        return Vec::new();
    }
    let Ok(policy) = read_text(text, true) else {
        return Vec::new();
    };
    let _ = (policy, of_policy, panic::catch_unwind::<fn(), ()>, AssertUnwindSafe(()));
    Vec::new()
}

fn of_policy(text: &str, policy: &Value) -> Vec<Colour> {
    let lines = Lines::new(text);
    let scalars = Scalars::read(Format::Yaml, &lines);
    let mut found = Vec::new();
    for (at, kind) in sentences(policy) {
        let Some(sentence) = policy.pointer(&at).and_then(Value::as_str) else {
            continue;
        };
        let Some(words) = tokens(kind, sentence) else {
            continue;
        };
        let written = scalars.sentence(&at, sentence);
        found.extend(words.iter().filter_map(|word| {
            let (start, end) = written.word(word.start, word.end)?;
            on_one_line(&lines, start, end, type_of(word.kind)?)
        }));
    }
    found.sort_by_key(|colour| (colour.start.line, colour.start.character));
    let mut end = Position {
        line: 0,
        character: 0,
    };
    found.retain(|colour| {
        let after = colour.start.line > end.line || colour.start.character >= end.character;
        if after {
            end = Position {
                character: colour.start.character + colour.length,
                ..colour.start
            };
        }
        after
    });
    found
}

fn tokens(kind: LineKind, sentence: &str) -> Option<Vec<Token>> {
    match kind {
        LineKind::Check => check_tokens(sentence),
        LineKind::For => for_tokens(sentence),
        LineKind::From | LineKind::Id | LineKind::Path => from_tokens(sentence),
        LineKind::When => when_tokens(sentence),
        LineKind::ExampleFor => example_for_tokens(sentence),
    }
}

fn type_of(kind: TokenKind) -> Option<Type> {
    Some(match kind {
        TokenKind::Word | TokenKind::Boolean | TokenKind::Null => Type::Keyword,
        TokenKind::Start | TokenKind::Alias | TokenKind::ValueName => Type::Variable,
        TokenKind::Key => Type::Property,
        TokenKind::Dollar => Type::Parameter,
        TokenKind::Number => Type::Number,
        TokenKind::Text => Type::String,
        _ => return None,
    })
}

fn on_one_line(lines: &Lines, start: usize, end: usize, kind: Type) -> Option<Colour> {
    let range = lines.range(start, end);
    (range.start.line == range.end.line && range.start.character < range.end.character).then(|| {
        Colour {
            start: range.start,
            length: range.end.character - range.start.character,
            kind,
        }
    })
}

#[cfg(test)]
mod tests;
