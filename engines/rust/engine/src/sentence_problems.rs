use crate::parts::escaped;
use ergo_policy_sentences as s;
use s::LineKind;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

#[cfg(test)]
thread_local! {
    pub static FALLBACKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn fell_back() {
    #[cfg(test)]
    FALLBACKS.with(|count| count.set(count.get() + 1));
}

type Read<T> = Result<T, Vec<s::SyntaxError>>;

fn errors_of<T>(read: &Read<T>) -> Vec<s::SyntaxError> {
    read.as_ref().err().cloned().unwrap_or_default()
}

#[derive(Default)]
pub struct Parsed<'a> {
    checks: HashMap<&'a str, Read<s::Check>>,
    fors: HashMap<&'a str, Read<s::ForLine>>,
    problems: Vec<Value>,
}

impl<'a> Parsed<'a> {
    pub fn of(policy: &'a Value) -> Self {
        let mut parsed = Parsed::default();
        for (place, kind) in sentences(policy) {
            let Some(text) = policy.pointer(&place).and_then(Value::as_str) else {
                continue;
            };
            let errors = match kind {
                LineKind::Check => errors_of(
                    parsed
                        .checks
                        .entry(text)
                        .or_insert_with(|| s::parse_check(text)),
                ),
                LineKind::For => errors_of(
                    parsed
                        .fors
                        .entry(text)
                        .or_insert_with(|| s::parse_for(text)),
                ),
                LineKind::Id if crate::reading::id_form(text).is_some() => Vec::new(),
                LineKind::From => errors_of(&s::parse_from(text)),
                LineKind::Id | LineKind::Path => s::parse_from(text)
                    .err()
                    .map(|errors| s::stop_as(kind, text, errors))
                    .unwrap_or_default(),
                LineKind::When => errors_of(&s::parse_when(text)),
                LineKind::ExampleFor => errors_of(&s::parse_example_for(text)),
            };
            parsed.problems.extend(errors.into_iter().map(|error| {
                json!({
                    "place": &place,
                    "message": error.message,
                    "column": error.column,
                    "expected": error.expected,
                })
            }));
        }
        parsed
    }

    pub fn check(&self, text: &str) -> Read<s::Check> {
        self.checks
            .get(text)
            .cloned()
            .unwrap_or_else(|| {
                fell_back();
                s::parse_check(text)
            })
    }

    pub fn for_line(&self, text: &str) -> Read<s::ForLine> {
        self.fors
            .get(text)
            .cloned()
            .unwrap_or_else(|| {
                fell_back();
                s::parse_for(text)
            })
    }

    pub fn into_problems(self) -> Value {
        Value::Array(self.problems)
    }
}

fn sorted(value: &Value) -> Vec<(&String, &Value)> {
    let mut entries: Vec<(&String, &Value)> = value.as_object().into_iter().flatten().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    entries
}

struct Found {
    sentences: Vec<(String, LineKind)>,
}

impl Found {
    fn add(&mut self, keys: &[&str], value: &Value, kind: LineKind) {
        if !value.is_string() {
            return;
        }
        let place: String = keys
            .iter()
            .map(|key| format!("/{}", escaped(key)))
            .collect();
        self.sentences.push((place, kind));
    }

    fn add_lines(&mut self, keys: &[&str], value: &Value, kind: LineKind) {
        match value {
            Value::Array(lines) => {
                for (at, line) in lines.iter().enumerate() {
                    self.add(&[keys, &[&at.to_string()]].concat(), line, kind);
                }
            }
            other => self.add(keys, other, kind),
        }
    }

    fn field(&mut self, keys: &[&str], fields: &Map<String, Value>, name: &str, kind: LineKind) {
        if let Some(value) = fields.get(name) {
            self.add(&[keys, &[name]].concat(), value, kind);
        }
    }

    fn field_lines(
        &mut self,
        keys: &[&str],
        fields: &Map<String, Value>,
        name: &str,
        kind: LineKind,
    ) {
        if let Some(value) = fields.get(name) {
            self.add_lines(&[keys, &[name]].concat(), value, kind);
        }
    }
}

pub fn sentences(policy: &Value) -> Vec<(String, LineKind)> {
    let mut found = Found {
        sentences: Vec::new(),
    };
    for (requirement, entry) in sorted(&policy["requirements"]) {
        for (name, written) in sorted(&entry["checks"]) {
            let at = ["requirements", requirement, "checks", name];
            let Value::Object(fields) = written else {
                found.add(&at, written, LineKind::Check);
                continue;
            };
            found.field_lines(&at, fields, "assert", LineKind::Check);
            found.field(&at, fields, "for", LineKind::For);
            for (option, lines) in sorted(&written["any_of"]) {
                found.add_lines(
                    &[&at[..], &["any_of", option]].concat(),
                    lines,
                    LineKind::Check,
                );
            }
        }
    }
    for (subject, entry) in sorted(&policy["subjects"]) {
        let at = ["subjects", subject];
        let Value::Object(fields) = entry else {
            continue;
        };
        found.field(&at, fields, "from", LineKind::From);
        for (part, written) in sorted(&entry["has"]) {
            let at = ["subjects", subject, "has", part];
            match written {
                Value::Object(fields) => {
                    found.field(&at, fields, "from", LineKind::Path);
                    found.field(&at, fields, "identified_by", LineKind::Path);
                }
                other => found.add(&at, other, LineKind::Path),
            }
        }
        found.field(&at, fields, "identified_by", LineKind::Id);
    }
    let examples = policy["tests"]["examples"].as_array().into_iter().flatten();
    for (index, example) in examples.enumerate() {
        let Value::Object(fields) = example else {
            continue;
        };
        let index = index.to_string();
        let at = ["tests", "examples", &index];
        found.field(&at, fields, "for", LineKind::ExampleFor);
        found.field_lines(&at, fields, "when", LineKind::When);
    }
    found.sentences
}

pub fn of(policy: &Value) -> Value {
    Parsed::of(policy).into_problems()
}

#[cfg(test)]
mod tests;
