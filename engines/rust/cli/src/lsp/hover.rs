use super::format::Format;
use super::place::{Position, Range};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub text: String,
    pub range: Range,
}

pub fn at(_format: Format, _text: &str, _cursor: Position) -> Option<Hover> {
    None
}

#[cfg(test)]
mod tests;
