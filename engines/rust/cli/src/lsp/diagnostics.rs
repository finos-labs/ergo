use super::format::Format;
use super::json;
use super::place::{self, Range};
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::{ergo_spec_problem, yaml};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
}

pub fn of_text(format: Format, text: &str) -> Vec<Diagnostic> {
    match read_text(text, format == Format::Yaml) {
        Err(unreadable) => vec![Diagnostic {
            range: place::rest_of_line(text, place::byte_of_char(text, unreadable.at.unwrap_or(0))),
            message: unreadable.problem,
        }],
        Ok(policy) => wrong_spec(format, text, &policy).into_iter().collect(),
    }
}

fn wrong_spec(format: Format, text: &str, policy: &Value) -> Option<Diagnostic> {
    let message = ergo_spec_problem(policy)?;
    policy.get("ergo_spec")?;
    let range = match format {
        Format::Yaml => yaml::top_key(text, "ergo_spec")
            .map(|span| place::char_range(text, span.start, span.end)),
        Format::Json => {
            json::top_key(text, "ergo_spec").map(|span| place::range(text, span.start, span.end))
        }
    };
    Some(Diagnostic {
        range: range.unwrap_or_else(|| place::rest_of_line(text, 0)),
        message,
    })
}

#[cfg(test)]
mod tests;
