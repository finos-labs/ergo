use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub keys: Option<Vec<String>>,
    pub name: String,
    pub text: String,
}

pub fn of(_policy: &Value) -> Vec<Problem> {
    Vec::new()
}

fn keys(_name: &str, _requirement: &str, _policy: &Value) -> Option<Vec<String>> {
    None
}

#[cfg(test)]
mod tests;
