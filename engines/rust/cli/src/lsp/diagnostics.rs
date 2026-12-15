use super::format::Format;
use super::json;
use super::place::{Lines, Range};
use super::written::Scalars;
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::{ergo_spec_problem, sentence_problems, yaml};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub range: Range,
    pub message: String,
}

pub fn of_text(format: Format, text: &str) -> Vec<Diagnostic> {
    let lines = Lines::new(text);
    match read_text(text, format == Format::Yaml) {
        Err(unreadable) => vec![Diagnostic {
            range: lines.rest_of_line(lines.byte_of_char(unreadable.at.unwrap_or(0))),
            message: unreadable.problem,
        }],
        Ok(policy) => wrong_spec(format, &lines, &policy)
            .into_iter()
            .chain(sentences(format, &lines, &policy))
            .collect(),
    }
}

fn sentences(format: Format, lines: &Lines, policy: &Value) -> Vec<Diagnostic> {
    let problems = sentence_problems(policy);
    let problems = problems.as_array().map_or(&[][..], Vec::as_slice);
    if problems.is_empty() {
        return Vec::new();
    }
    let scalars = Scalars::read(format, lines);
    problems
        .iter()
        .map(|problem| {
            let place = problem["place"].as_str().unwrap_or_default();
            let sentence = policy
                .pointer(place)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let (from, to) = stretch(sentence.trim(), problem["column"].as_u64());
            let (start, end) = scalars.sentence(place, sentence).bytes(from, to);
            Diagnostic {
                range: lines.range(start, end),
                message: said(problem),
            }
        })
        .collect()
}

fn stretch(sentence: &str, column: Option<u64>) -> (usize, usize) {
    let chars: Vec<char> = sentence.chars().collect();
    let Some(column) = column.and_then(|column| usize::try_from(column).ok()) else {
        return (0, chars.len());
    };
    let start = column.saturating_sub(1).min(chars.len());
    if start == chars.len() {
        let last = chars.iter().rposition(|c| *c == ' ').map_or(0, |at| at + 1);
        return (last, chars.len());
    }
    let end = match chars.get(start) {
        Some(&quote) if quote == '"' || quote == '\'' => closing(&chars, start, quote),
        _ => chars[start..]
            .iter()
            .position(|c| *c == ' ')
            .map_or(chars.len(), |at| start + at),
    };
    (start, end)
}

fn closing(chars: &[char], start: usize, quote: char) -> usize {
    let mut at = start + 1;
    while let Some(&c) = chars.get(at) {
        match c {
            '\\' if quote == '"' => at += 2,
            '\'' if quote == '\'' && chars.get(at + 1) == Some(&'\'') => at += 2,
            _ if c == quote => return at + 1,
            _ => at += 1,
        }
    }
    chars.len()
}

fn said(problem: &Value) -> String {
    let message = problem["message"].as_str().unwrap_or_default();
    let expected: Vec<&str> = problem["expected"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if expected.is_empty() {
        message.to_string()
    } else {
        format!("{message}: expected {}", expected.join(", "))
    }
}

fn wrong_spec(format: Format, lines: &Lines, policy: &Value) -> Option<Diagnostic> {
    let message = ergo_spec_problem(policy)?;
    policy.get("ergo_spec")?;
    let text = lines.text();
    let range = match format {
        Format::Yaml => {
            yaml::top_key(text, "ergo_spec").map(|span| lines.char_range(span.start, span.end))
        }
        Format::Json => {
            json::top_key(text, "ergo_spec").map(|span| lines.range(span.start, span.end))
        }
    };
    Some(Diagnostic {
        range: range.unwrap_or_else(|| lines.rest_of_line(0)),
        message,
    })
}

#[cfg(test)]
mod tests;
