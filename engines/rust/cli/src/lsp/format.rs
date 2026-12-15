#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Yaml,
    Json,
}

pub fn of_uri(_uri: &str) -> Option<Format> {
    None
}

#[cfg(test)]
mod tests;
