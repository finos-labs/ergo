use super::format::Format;
use super::place::{self, Range};
use super::yaml;
use ergo_policy_cli::files::read_text;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
}

pub fn of_text(format: Format, text: &str) -> Vec<Diagnostic> {
    match read_text(text, format == Format::Yaml) {
        Ok(_) => Vec::new(),
        Err(message) => {
            let start = stop(format, text).unwrap_or(0);
            vec![Diagnostic {
                range: place::range(text, start, place::line_end(text, start)),
                message,
            }]
        }
    }
}

fn stop(format: Format, text: &str) -> Option<usize> {
    match format {
        Format::Yaml => yaml::stop(text).map(|index| place::byte_of_char(text, index)),
        Format::Json => serde_json::from_str::<Value>(text)
            .err()
            .map(|error| place::byte_of_line_column(text, error.line(), error.column())),
    }
}

#[cfg(test)]
mod tests;
