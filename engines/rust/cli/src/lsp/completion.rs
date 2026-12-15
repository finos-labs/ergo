use super::format::Format;
use super::place::{Position, Range};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub word: String,
    pub range: Range,
}

pub fn at(_format: Format, _text: &str, _cursor: Position) -> Vec<Item> {
    Vec::new()
}

#[cfg(test)]
mod tests;
