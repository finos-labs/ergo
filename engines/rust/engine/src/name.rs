use crate::path::{Path, Start, Step};
use std::collections::BTreeSet;

const WORDS: &[&str] = &[
    "a",
    "after",
    "alphabetically",
    "an",
    "and",
    "as",
    "at",
    "before",
    "between",
    "count",
    "days",
    "distinct",
    "each",
    "empty",
    "equal",
    "every",
    "false",
    "field",
    "first",
    "hours",
    "ignoring",
    "in",
    "item",
    "last",
    "less",
    "minutes",
    "more",
    "named",
    "not",
    "null",
    "of",
    "on",
    "one",
    "or",
    "plus",
    "seconds",
    "some",
    "sorted",
    "sum",
    "that",
    "to",
    "true",
    "weeks",
    "whose",
    "within",
];

pub fn is_word(key: &str) -> bool {
    WORDS.contains(&key)
}

fn is_bare(key: &str) -> bool {
    let mut bytes = key.bytes();
    match bytes.next() {
        Some(b) if b.is_ascii_alphabetic() || b == b'_' => {}
        _ => return false,
    }
    bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn key_text(key: &str) -> String {
    if is_bare(key) {
        key.to_string()
    } else {
        serde_json::to_string(key).unwrap_or_default()
    }
}

pub fn parent_key_text(key: &str) -> String {
    if is_word(key) {
        serde_json::to_string(key).unwrap_or_default()
    } else {
        key_text(key)
    }
}

fn after_root(rest: &str) -> String {
    let first: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let dot = if is_word(&first) { "." } else { "" };
    format!("{dot}{rest}")
}

pub(crate) fn without_root(name: &str, root: &str) -> String {
    let prefix = format!("{root}.");
    let bare = name
        .strip_prefix(&prefix)
        .map_or_else(|| name.to_string(), after_root);
    match bare.split_once(&format!(" of {prefix}")) {
        Some((before, rest)) => format!("{before} of {}", after_root(rest)),
        None => bare,
    }
}

pub fn name(path: &Path) -> String {
    render(path, None)
}

/// The name of the list `field named by` reads at the start of `path`, as
/// written, like `field named by $params.l`, or `None` when the path doesn't
/// start that way on the subject.
pub fn field_lookup_name(path: &Path) -> Option<String> {
    let first = path.steps.first()?;
    let on_subject = path.start == Start::Subject
        || (crate::path::is_root(&path.start) && !crate::path::is_root_own(&path.start));
    (on_subject && matches!(first, Step::Ref(_) | Step::Field(_))).then(|| {
        name(&Path {
            start: path.start.clone(),
            steps: vec![first.clone()],
        })
    })
}

pub fn marked_name(path: &Path, marks: &BTreeSet<usize>) -> String {
    render(path, Some(marks))
}

fn render(path: &Path, marks: Option<&BTreeSet<usize>>) -> String {
    if let Some((Step::Members, before)) = path.steps.split_last() {
        let object = Path {
            start: path.start.clone(),
            steps: before.to_vec(),
        };
        return render(&object, marks);
    }
    let mark = |out: &mut String, at: usize| {
        if marks.is_some_and(|marks| marks.contains(&at)) {
            if out.is_empty() {
                out.push_str("the subject");
            }
            out.push_str("[]");
        }
    };
    let mut out = match &path.start {
        Start::Subject | Start::Own => String::new(),
        Start::Alias(alias) if alias == crate::path::OUTER => String::new(),
        Start::Input => "$input".to_string(),
        Start::Params => "$params".to_string(),
        Start::Alias(alias) => parent_key_text(alias),
        Start::Part(_) if crate::path::is_root(&path.start) => String::new(),
        Start::Part(part) => part.name.clone(),
    };
    let last = path.steps.len().saturating_sub(1);
    for (at, step) in path.steps.iter().enumerate() {
        mark(&mut out, at);
        match step {
            Step::Key(key) => {
                if out.is_empty() {
                    if is_word(key)
                        || (at == 0
                            && (path.start == Start::Own || crate::path::is_root_own(&path.start)))
                    {
                        out.push('.');
                    }
                } else {
                    out.push('.');
                }
                out.push_str(&key_text(key));
            }
            Step::Index(index) => {
                if at == last && marks.is_none() {
                    let rest = if out.is_empty() { "the subject" } else { &out };
                    out = format!("item {} of {}", index.saturating_add(1), rest);
                } else {
                    if out.is_empty() && marks.is_some() {
                        out.push_str("the subject");
                    }
                    out.push_str(&format!("[{index}]"));
                }
            }
            Step::Members => {}
            Step::Ref(reference) | Step::Field(reference) => {
                let ref_name = name(reference);
                let lifted_after = at + 1 == last
                    && marks.is_none()
                    && matches!(path.steps.last(), Some(Step::Index(_)));
                if (at == last || lifted_after) && out.is_empty() && at == 0 {
                    out.push_str(&format!("field named by {ref_name}"));
                } else if (at == last || lifted_after) && !out.is_empty() {
                    out.push_str(&format!(" named by {ref_name}"));
                } else {
                    out.push_str(&format!("[{ref_name}]"));
                }
            }
        }
    }
    mark(&mut out, path.steps.len());
    if out.is_empty() {
        "the subject".to_string()
    } else {
        out
    }
}

#[cfg(test)]
mod tests;
