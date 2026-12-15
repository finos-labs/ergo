use super::format::Format;
use super::place::{self, Position, Range};
use super::written::Scalars;
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::sentences;
use ergo_policy_sentences::suggest;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub word: String,
    pub range: Range,
}

pub fn at(format: Format, text: &str, cursor: Position) -> Vec<Item> {
    let Ok(policy) = read_text(text, format == Format::Yaml) else {
        return Vec::new();
    };
    let byte = place::byte_of(text, cursor);
    let scalars = Scalars::read(format, text);
    for (at, kind) in sentences(&policy) {
        let Some(sentence) = policy.pointer(&at).and_then(Value::as_str) else {
            continue;
        };
        let written = scalars.sentence(&at, sentence);
        let Some(head) = written.head(text, sentence, byte) else {
            continue;
        };
        let found = suggest(kind, &head);
        let start = if found.start < head.chars().count() {
            written.byte(found.start).unwrap_or(byte)
        } else {
            byte
        };
        return found
            .words
            .into_iter()
            .map(|word| Item {
                word,
                range: place::range(text, start, byte),
            })
            .collect();
    }
    Vec::new()
}

#[cfg(test)]
mod tests;
