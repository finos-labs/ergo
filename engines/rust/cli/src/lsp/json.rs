use serde_json::value::RawValue;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

const SPACE: &[char] = &[' ', '\t', '\n', '\r'];

pub fn top_key(text: &str, name: &str) -> Option<Range<usize>> {
    key(text, &[name])
}

pub fn key(text: &str, keys: &[&str]) -> Option<Range<usize>> {
    keys.last()?;
    let value = value_at(text, keys)?;
    let name = text[..value.start]
        .trim_end_matches(SPACE)
        .strip_suffix(':')?
        .trim_end_matches(SPACE)
        .strip_suffix('"')?;
    let mut end = name.len();
    let opening = loop {
        let quote = name[..end].rfind('"')?;
        let escapes = name[..quote]
            .bytes()
            .rev()
            .take_while(|b| *b == b'\\')
            .count();
        if escapes % 2 == 0 {
            break quote;
        }
        end = quote;
    };
    if text[value.clone()].starts_with(['{', '[']) {
        Some(opening..name.len() + 1)
    } else {
        Some(opening..value.end)
    }
}

pub fn value_at(text: &str, keys: &[&str]) -> Option<Range<usize>> {
    let mut value: &RawValue = serde_json::from_str(text).ok()?;
    for key in keys {
        let written = value.get();
        value = if written.starts_with('{') {
            let members: BTreeMap<String, &RawValue> = serde_json::from_str(written).ok()?;
            *members.get(*key)?
        } else if written.starts_with('[') {
            let items: Vec<&RawValue> = serde_json::from_str(written).ok()?;
            *items.get(key.parse::<usize>().ok()?)?
        } else {
            return None;
        };
    }
    let start = value.get().as_ptr() as usize - text.as_ptr() as usize;
    Some(start..start + value.get().len())
}

pub fn values(text: &str) -> HashMap<String, Range<usize>> {
    let mut found = HashMap::new();
    if let Ok(root) = serde_json::from_str::<&RawValue>(text) {
        walk(text, root, String::new(), &mut found);
    }
    found
}

fn walk(text: &str, value: &RawValue, at: String, found: &mut HashMap<String, Range<usize>>) {
    let written = value.get();
    if written.starts_with('{') {
        let members: BTreeMap<String, &RawValue> =
            serde_json::from_str(written).unwrap_or_default();
        for (name, member) in members {
            let name = name.replace('~', "~0").replace('/', "~1");
            walk(text, member, format!("{at}/{name}"), found);
        }
    } else if written.starts_with('[') {
        let items: Vec<&RawValue> = serde_json::from_str(written).unwrap_or_default();
        for (index, item) in items.into_iter().enumerate() {
            walk(text, item, format!("{at}/{index}"), found);
        }
    } else {
        let start = written.as_ptr() as usize - text.as_ptr() as usize;
        found.insert(at, start..start + written.len());
    }
}

#[cfg(test)]
mod tests;
