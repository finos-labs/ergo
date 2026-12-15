use super::format::Format;
use super::place::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
}

pub fn of_text(_format: Format, _text: &str) -> Vec<Diagnostic> {
    Vec::new()
}

#[cfg(test)]
mod tests;
