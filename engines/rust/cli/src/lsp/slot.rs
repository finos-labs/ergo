use super::place::line_end;
use ergo_policy_cli::files::read_text;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot {
    Key {
        mapping: Vec<String>,
        written: Vec<String>,
        start: usize,
    },
    Value {
        path: Vec<String>,
        start: usize,
    },
}

const MARK: char = '\u{E000}';

pub fn in_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '$')
}

pub fn at(text: &str, cursor: usize) -> Option<Slot> {
    let line_start = text.get(..cursor)?.rfind('\n').map_or(0, |at| at + 1);
    let end = line_end(text, cursor);
    let before = &text[line_start..cursor];
    let after = &text[cursor..end];
    let mut head = before;
    while let Some(rest) = head.trim_start_matches(' ').strip_prefix("- ") {
        head = rest;
    }
    let typing_key = !head.contains(": ") && !head.trim_end().ends_with(':');
    let colon = if typing_key && !after.contains(':') {
        ":"
    } else {
        ""
    };
    let probe = format!("{}{MARK}{after}{colon}{}", &text[..cursor], &text[end..]);
    let policy = read_text(&probe, true).ok()?;
    let word = before
        .chars()
        .rev()
        .take_while(|c| in_word(*c))
        .map(char::len_utf8)
        .sum::<usize>();
    let start = cursor - word;
    let mut path = Vec::new();
    found(&policy, &mut path, start)
}

fn found(value: &Value, path: &mut Vec<String>, start: usize) -> Option<Slot> {
    match value {
        Value::Object(fields) => {
            if fields.keys().any(|key| key.contains(MARK)) {
                return Some(Slot::Key {
                    mapping: path.clone(),
                    written: fields
                        .keys()
                        .filter(|key| !key.contains(MARK))
                        .cloned()
                        .collect(),
                    start,
                });
            }
            fields.iter().find_map(|(key, below)| {
                path.push(key.clone());
                let slot = found(below, path, start);
                path.pop();
                slot
            })
        }
        Value::Array(items) => items.iter().enumerate().find_map(|(index, below)| {
            path.push(index.to_string());
            let slot = found(below, path, start);
            path.pop();
            slot
        }),
        Value::String(written) if written.contains(MARK) => Some(Slot::Value {
            path: path.clone(),
            start,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
