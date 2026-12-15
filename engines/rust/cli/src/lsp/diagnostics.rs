use super::format::Format;
use super::place::{Lines, Range};
use super::structure::{self, Problem};
use super::written::Scalars;
use ergo_policy_cli::files::read_text;
use ergo_policy_engine::sentence_problems;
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
        Ok(policy) => {
            let said = sentence_problems(&policy);
            let said = said.as_array().map_or(&[][..], Vec::as_slice);
            let unsaid = unsaid(structure::of(&policy), said);
            if unsaid.is_empty() && said.is_empty() {
                return Vec::new();
            }
            let scalars = Scalars::read(format, &lines);
            unsaid
                .iter()
                .map(|problem| placed(&lines, &scalars, problem))
                .chain(sentences(&lines, &scalars, &policy, said))
                .collect()
        }
    }
}

fn unsaid(problems: Vec<Problem>, said: &[Value]) -> Vec<Problem> {
    let mut left = problems;
    for sentence in said {
        let place = sentence["place"].as_str().unwrap_or_default();
        let message = sentence["message"].as_str().unwrap_or_default();
        let same = left.iter().position(|problem| {
            problem.keys.as_ref().is_some_and(|keys| {
                let pointer: String = keys
                    .iter()
                    .map(|key| format!("/{}", key.replace('~', "~0").replace('/', "~1")))
                    .collect();
                place == pointer || place.starts_with(&format!("{pointer}/"))
            }) && problem.text.ends_with(message)
        });
        if let Some(at) = same {
            left.remove(at);
        }
    }
    left
}

fn placed(lines: &Lines, scalars: &Scalars, problem: &Problem) -> Diagnostic {
    let keys = problem.keys.as_deref().unwrap_or_default();
    let found = (1..=keys.len())
        .rev()
        .find_map(|count| Some((count, scalars.key(&keys[..count])?)));
    let named = format!("{}: {}", problem.name, problem.text);
    match found {
        Some((count, (start, end))) => Diagnostic {
            range: lines.range(start, end),
            message: if count == keys.len() {
                problem.text.clone()
            } else {
                named
            },
        },
        None => Diagnostic {
            range: lines.rest_of_line(0),
            message: named,
        },
    }
}

fn sentences(lines: &Lines, scalars: &Scalars, policy: &Value, problems: &[Value]) -> Vec<Diagnostic> {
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

#[cfg(test)]
mod tests;
