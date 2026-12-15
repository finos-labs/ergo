use serde_json::Value;

#[derive(Debug, Default, PartialEq)]
pub struct Step {
    pub replies: Vec<Value>,
    pub logs: Vec<String>,
    pub exit: Option<u8>,
}

#[derive(Debug, Default)]
pub struct Server {}

impl Server {
    pub fn new() -> Server {
        Server {}
    }

    pub fn handle(&mut self, _body: &[u8]) -> Step {
        Step::default()
    }

    pub fn code_at_end(&self) -> u8 {
        0
    }
}

#[cfg(test)]
mod tests;
