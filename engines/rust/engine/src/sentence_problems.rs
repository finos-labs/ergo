use crate::parts::escaped;
use ergo_policy_sentences as s;
use s::LineKind;
use serde_json::{Map, Value, json};

fn read(kind: LineKind, text: &str) -> Result<(), Vec<s::SyntaxError>> {
    match kind {
        LineKind::Check => s::parse_check(text).map(|_| ()),
        LineKind::For => s::parse_for(text).map(|_| ()),
        LineKind::Id if crate::reading::id_form(text).is_some() => Ok(()),
        LineKind::From => s::parse_from(text).map(|_| ()),
        LineKind::Id | LineKind::Path => s::parse_from(text)
            .map(|_| ())
            .map_err(|errors| s::stop_as(kind, text, errors)),
        LineKind::When => s::parse_when(text).map(|_| ()),
        LineKind::ExampleFor => s::parse_example_for(text).map(|_| ()),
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
    let problems = sentences(policy)
        .into_iter()
        .flat_map(|(place, kind)| {
            let text = policy.pointer(&place).and_then(Value::as_str);
            let errors = text.and_then(|text| read(kind, text).err());
            errors.into_iter().flatten().map(move |error| {
                json!({
                    "place": &place,
                    "message": error.message,
                    "column": error.column,
                    "expected": error.expected,
                })
            })
        })
        .collect();
    Value::Array(problems)
}

#[cfg(test)]
mod tests;
