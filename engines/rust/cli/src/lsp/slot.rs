#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot {
    Key {
        mapping: Vec<String>,
        written: Vec<String>,
        start: usize,
    },
    Value {
        path: Vec<String>,
        start: usize,
    },
}

pub fn at(_text: &str, _cursor: usize) -> Option<Slot> {
    None
}

#[cfg(test)]
mod tests;
