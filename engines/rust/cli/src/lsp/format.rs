#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Yaml,
    Json,
}

pub fn of_uri(uri: &str) -> Option<Format> {
    let path = uri
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if path.ends_with(".ergo.yaml") || path.ends_with(".ergo.yml") {
        Some(Format::Yaml)
    } else if path.ends_with(".ergo.json") {
        Some(Format::Json)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
