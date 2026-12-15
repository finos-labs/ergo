use super::format::Format;
use super::place::{self, Range};
use super::yaml;
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::ergo_spec_problem;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
}

pub fn of_text(format: Format, text: &str) -> Vec<Diagnostic> {
    match read_text(text, format == Format::Yaml) {
        Err(message) => vec![unreadable(format, text, message)],
        Ok(policy) => wrong_spec(text, &policy).into_iter().collect(),
    }
}

fn unreadable(format: Format, text: &str, message: String) -> Diagnostic {
    Diagnostic {
        range: place::rest_of_line(text, stop(format, text).unwrap_or(0)),
        message,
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

fn wrong_spec(text: &str, policy: &Value) -> Option<Diagnostic> {
    let message = ergo_spec_problem(policy)?;
    policy.get("ergo_spec")?;
    let range = match yaml::top_key(text, "ergo_spec") {
        Some((start, end)) => place::range(
            text,
            place::byte_of_char(text, start),
            place::byte_of_char(text, end),
        ),
        None => place::rest_of_line(text, 0),
    };
    Some(Diagnostic { range, message })
}

#[cfg(test)]
mod tests;
