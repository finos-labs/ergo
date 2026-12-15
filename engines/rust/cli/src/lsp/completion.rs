use super::format::Format;
use super::place::{Lines, Position, Range};
use super::written::Scalars;
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::sentences;
use ergo_policy_sentences::suggest;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub word: String,
    pub range: Range,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Word,
    Key,
    Value,
}

pub fn at(format: Format, text: &str, cursor: Position) -> Vec<Item> {
    let Ok(policy) = read_text(text, format == Format::Yaml) else {
        return Vec::new();
    };
    let lines = Lines::new(text);
    let scalars = Scalars::read(format, &lines);
    let byte = lines.byte_of(cursor);
    let unit = scalars.unit(byte);
    let nearest = sentences(&policy)
        .into_iter()
        .filter_map(|(at, kind)| Some((scalars.start(&at)?, at, kind)))
        .filter(|(start, _, _)| *start <= unit)
        .max_by_key(|(start, _, _)| *start);
    let Some((_, at, kind)) = nearest else {
        return Vec::new();
    };
    let sentence = policy
        .pointer(&at)
        .and_then(Value::as_str)
        .unwrap_or_default();
    let written = scalars.sentence(&at, sentence);
    let Some(head) = written.head(text, sentence, byte) else {
        return Vec::new();
    };
    let found = suggest(kind, &head);
    let start = if found.start < head.chars().count() {
        written.byte(found.start).unwrap_or(byte)
    } else {
        byte
    };
    found
        .words
        .into_iter()
        .map(|word| Item {
            word,
            range: lines.range(start, byte),
            kind: Kind::Word,
        })
        .collect()
}

#[cfg(test)]
mod tests;
