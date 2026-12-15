use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::ops::Range;

const SPACE: &[char] = &[' ', '\t', '\n', '\r'];

pub fn top_key(text: &str, key: &str) -> Option<Range<usize>> {
    let members: BTreeMap<String, &RawValue> = serde_json::from_str(text).ok()?;
    let value = members.get(key)?.get();
    let start = value.as_ptr() as usize - text.as_ptr() as usize;
    let name = text[..start]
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
    if value.starts_with(['{', '[']) {
        Some(opening..name.len() + 1)
    } else {
        Some(opening..start + value.len())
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

#[cfg(test)]
mod tests;
