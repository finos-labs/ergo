use super::format::Format;
use super::json;
use super::place::byte_of_char;
use super::scalar;
use ergo_policy_engine::yaml;
use std::ops::Range;

pub struct Scalars<'a> {
    format: Format,
    text: &'a str,
    yaml: Option<yaml::Scalars>,
}

impl<'a> Scalars<'a> {
    pub fn read(format: Format, text: &'a str) -> Scalars<'a> {
        let yaml = match format {
            Format::Yaml => yaml::scalars(text),
            Format::Json => None,
        };
        Scalars { format, text, yaml }
    }

    fn span(&self, keys: &[&str]) -> Option<Range<usize>> {
        match self.format {
            Format::Yaml => {
                let span = self.yaml.as_ref()?.at(keys)?;
                Some(byte_of_char(self.text, span.start)..byte_of_char(self.text, span.end))
            }
            Format::Json => json::value_at(self.text, keys),
        }
    }

    pub fn sentence(&self, place: &str, sentence: &str) -> Sentence {
        let keys: Vec<String> = place
            .split('/')
            .skip(1)
            .map(|key| key.replace("~1", "/").replace("~0", "~"))
            .collect();
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let Some(span) = self.span(&keys) else {
            return Sentence::first(self.text, 0);
        };
        match scalar::decoded(&self.text[span.clone()]) {
            Some((decoded, at)) if decoded.trim() == sentence.trim() => {
                let lead = decoded.chars().count() - decoded.trim_start().chars().count();
                let count = decoded.trim().chars().count();
                Sentence {
                    at: at[lead..=lead + count]
                        .iter()
                        .map(|at| span.start + at)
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

    pub fn bytes(&self, from: usize, to: usize) -> (usize, usize) {
        match (self.at.get(from), self.at.get(to)) {
            (Some(&start), Some(&end)) if start <= end => (start, end),
            _ => self.first,
        }
    }
}

#[cfg(test)]
mod tests;
