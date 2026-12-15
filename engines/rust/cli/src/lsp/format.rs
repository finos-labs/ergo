#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Yaml,
    Json,
}

const SUFFIXES: [(&str, Format); 3] = [
    (".ergo.yaml", Format::Yaml),
    (".ergo.yml", Format::Yaml),
    (".ergo.json", Format::Json),
];

pub fn of_uri(uri: &str) -> Option<Format> {
    let path = uri.split(['?', '#']).next()?.to_ascii_lowercase();
    SUFFIXES
        .iter()
        .find(|(suffix, _)| path.ends_with(suffix))
        .map(|(_, format)| *format)
}

#[cfg(test)]
mod tests;
