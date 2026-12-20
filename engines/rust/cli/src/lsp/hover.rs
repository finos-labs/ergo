use super::format::Format;
use super::place::{Lines, Position, Range};
use super::schema;
use super::slot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub text: String,
    pub range: Range,
}

pub fn at(format: Format, text: &str, cursor: Position) -> Option<Hover> {
    if format != Format::Yaml {
        return None;
    }
    let lines = Lines::new(text);
    let word = slot::word_at(text, lines.byte_of(cursor))?;
    if !word.is_key && schema::values(&word.path).is_empty() {
        return None;
    }
    Some(Hover {
        text: schema::about(&word.path)?,
        range: lines.range(word.start, word.end),
    })
}

#[cfg(test)]
mod tests;
