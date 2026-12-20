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
    Some(match locate(&policy, &mut Vec::new())? {
        Located::Key {
            mapping, written, ..
        } => Slot::Key {
            mapping,
            written,
            start,
        },
        Located::Value { path } => Slot::Value { path, start },
    })
}

enum Located {
    Key {
        mapping: Vec<String>,
        written: Vec<String>,
        name: String,
    },
    Value {
        path: Vec<String>,
    },
}

fn locate(value: &Value, path: &mut Vec<String>) -> Option<Located> {
    match value {
        Value::Object(fields) => {
            if let Some(marked) = fields.keys().find(|key| key.contains(MARK)) {
                return Some(Located::Key {
                    mapping: path.clone(),
                    written: fields
                        .keys()
                        .filter(|key| !key.contains(MARK))
                        .cloned()
                        .collect(),
                    name: marked.replace(MARK, ""),
                });
            }
            fields.iter().find_map(|(key, below)| {
                path.push(key.clone());
                let found = locate(below, path);
                path.pop();
                found
            })
        }
        Value::Array(items) => items.iter().enumerate().find_map(|(index, below)| {
            path.push(index.to_string());
            let found = locate(below, path);
            path.pop();
            found
        }),
        Value::String(written) if written.contains(MARK) => {
            Some(Located::Value { path: path.clone() })
        }
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub path: Vec<String>,
    pub is_key: bool,
    pub start: usize,
    pub end: usize,
}

pub fn word_at(text: &str, cursor: usize) -> Option<Word> {
    let touches = text[..cursor].chars().next_back().is_some_and(in_word)
        || text[cursor..].chars().next().is_some_and(in_word);
    if !touches {
        return None;
    }
    let probe = format!("{}{MARK}{}", &text[..cursor], &text[cursor..]);
    let policy = read_text(&probe, true).ok()?;
    let start = cursor
        - text[..cursor]
            .chars()
            .rev()
            .take_while(|c| in_word(*c))
            .map(char::len_utf8)
            .sum::<usize>();
    let end = cursor
        + text[cursor..]
            .chars()
            .take_while(|c| in_word(*c))
            .map(char::len_utf8)
            .sum::<usize>();
    let (path, is_key) = match locate(&policy, &mut Vec::new())? {
        Located::Key { mapping, name, .. } => ([mapping, vec![name]].concat(), true),
        Located::Value { path } => (path, false),
    };
    Some(Word {
        path,
        is_key,
        start,
        end,
    })
}

#[cfg(test)]
mod tests;
