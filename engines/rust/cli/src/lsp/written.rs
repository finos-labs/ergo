use super::format::Format;
use super::json;
use super::place::Lines;
use super::scalar;
use ergo_policy_engine::yaml;
use std::collections::HashMap;
use std::ops::Range;

enum Index {
    Yaml(Option<yaml::Scalars>),
    Json(HashMap<String, Range<usize>>),
}

pub struct Scalars<'a> {
    text: &'a str,
    lines: &'a Lines<'a>,
    index: Index,
}

impl<'a> Scalars<'a> {
    pub fn read(format: Format, lines: &'a Lines<'a>) -> Scalars<'a> {
        let text = lines.text();
        let index = match format {
            Format::Yaml => Index::Yaml(yaml::scalars(text)),
            Format::Json => Index::Json(json::values(text)),
        };
        Scalars { text, lines, index }
    }

    fn written(&self, place: &str) -> Option<Range<usize>> {
        match &self.index {
            Index::Yaml(scalars) => {
                let keys: Vec<String> = place
                    .split('/')
                    .skip(1)
                    .map(|key| key.replace("~1", "/").replace("~0", "~"))
                    .collect();
                let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
                scalars.as_ref()?.at(&keys)
            }
            Index::Json(values) => values.get(place).cloned(),
        }
    }

    pub fn unit(&self, byte: usize) -> usize {
        match self.index {
            Index::Yaml(_) => self.lines.char_of(byte),
            Index::Json(_) => byte,
        }
    }

    pub fn key(&self, keys: &[String]) -> Option<(usize, usize)> {
        let names: Vec<&str> = keys.iter().map(String::as_str).collect();
        match &self.index {
            Index::Yaml(scalars) => {
                let span = match names.as_slice() {
                    [name] => yaml::top_key(self.text, name)?,
                    _ => {
                        let scalars = scalars.as_ref()?;
                        let key = scalars.key(&names)?;
                        let end = scalars
                            .at(&names)
                            .filter(|value| self.after_a_colon(key.end, value.start))
                            .map_or(key.end, |value| value.end);
                        key.start..end
                    }
                };
                Some((
                    self.lines.byte_of_char(span.start),
                    self.lines.byte_of_char(span.end),
                ))
            }
            Index::Json(_) => json::key(self.text, &names).map(|span| (span.start, span.end)),
        }
    }

    fn after_a_colon(&self, key_end: usize, value_start: usize) -> bool {
        value_start >= key_end
            && self.text[self.lines.byte_of_char(key_end)..self.lines.byte_of_char(value_start)]
                .contains(':')
    }

    pub fn start(&self, place: &str) -> Option<usize> {
        self.written(place).map(|span| span.start)
    }

    fn span(&self, place: &str) -> Option<Range<usize>> {
        let span = self.written(place)?;
        match self.index {
            Index::Yaml(_) => {
                Some(self.lines.byte_of_char(span.start)..self.lines.byte_of_char(span.end))
            }
            Index::Json(_) => Some(span),
        }
    }

    pub fn sentence(&self, place: &str, sentence: &str) -> Sentence {
        let Some(span) = self.span(place) else {
            return Sentence::first(self.text, 0);
        };
        match scalar::decoded(&self.text[span.clone()]) {
            Some(decoded) if decoded.text.trim() == sentence.trim() => {
                let text = &decoded.text;
                let lead = text.chars().count() - text.trim_start().chars().count();
                let count = text.trim().chars().count();
                Sentence {
                    at: decoded.at[lead..=lead + count]
                        .iter()
                        .map(|at| span.start + at)
                        .collect(),
                    ends: decoded.ends[lead..lead + count]
                        .iter()
                        .map(|end| span.start + end)
                        .collect(),
                    ..Sentence::first(self.text, span.start)
                }
            }
            _ => Sentence::first(self.text, span.start),
        }
    }
}

pub struct Sentence {
    at: Vec<usize>,
    ends: Vec<usize>,
    first: (usize, usize),
}

impl Sentence {
    fn first(text: &str, start: usize) -> Sentence {
        let end = text[start..]
            .chars()
            .next()
            .map_or(start, |c| start + c.len_utf8());
        Sentence {
            at: Vec::new(),
            ends: Vec::new(),
            first: (start, end),
        }
    }

    pub fn head(&self, text: &str, sentence: &str, cursor: usize) -> Option<String> {
        let (&first, &end) = (self.at.first()?, self.at.last()?);
        if cursor < first {
            return None;
        }
        let words = sentence.trim().chars();
        if cursor <= end {
            let before = self.at.iter().take_while(|at| **at < cursor).count();
            return Some(words.take(before).collect());
        }
        let after = text.get(end..cursor)?;
        after
            .chars()
            .all(|c| c == ' ' || c == '\t')
            .then(|| words.collect::<String>() + after)
    }

    pub fn byte(&self, index: usize) -> Option<usize> {
        self.at.get(index).copied()
    }

    pub fn word(&self, from: usize, to: usize) -> Option<(usize, usize)> {
        let start = *self.at.get(from)?;
        let end = *self.ends.get(to.checked_sub(1)?)?;
        (from < to).then_some((start, end))
    }

    pub fn bytes(&self, from: usize, to: usize) -> (usize, usize) {
        match (self.at.get(from), self.at.get(to)) {
            (Some(&start), Some(&end)) if start <= end => (start, end),
            _ => self.first,
        }
    }
}

#[cfg(test)]
mod tests;
