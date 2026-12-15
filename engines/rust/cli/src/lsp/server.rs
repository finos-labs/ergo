use super::diagnostics;
use super::format;
use super::protocol::{
    self, Document, INVALID_REQUEST, METHOD_NOT_FOUND, PARSE_ERROR, SERVER_NOT_INITIALIZED, error,
    is_id, result,
};
use serde_json::Value;

#[derive(Debug, Default, PartialEq)]
pub struct Step {
    pub replies: Vec<Value>,
    pub logs: Vec<String>,
    pub exit: Option<u8>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum State {
    #[default]
    Waiting,
    Running,
    ShutDown,
}

#[derive(Debug, Default)]
pub struct Server {
    state: State,
}

impl Server {
    pub fn new() -> Server {
        Server::default()
    }

    pub fn handle(&mut self, body: &[u8]) -> Step {
        let message: Value = match serde_json::from_slice(body) {
            Ok(message) => message,
            Err(e) => return reply(error(Value::Null, PARSE_ERROR, &format!("not JSON: {e}"))),
        };
        let Some(object) = message.as_object() else {
            return reply(error(
                Value::Null,
                INVALID_REQUEST,
                "not a request or a notification",
            ));
        };
        let id = object.get("id");
        let method = object.get("method").and_then(Value::as_str);
        match (id, method) {
            (Some(id), Some(method)) if is_id(id) => self.request(id.clone(), method),
            (Some(_), Some(_)) => reply(error(
                Value::Null,
                INVALID_REQUEST,
                "an id is a number or a string",
            )),
            (None, Some(method)) => self.notification(method, object.get("params")),
            (Some(_), None) if object.contains_key("result") || object.contains_key("error") => {
                Step::default()
            }
            (id, None) => reply(error(
                id.filter(|id| is_id(id)).cloned().unwrap_or(Value::Null),
                INVALID_REQUEST,
                "not a request or a notification",
            )),
        }
    }

    pub fn code_at_end(&self) -> u8 {
        if self.state == State::ShutDown { 0 } else { 1 }
    }

    fn request(&mut self, id: Value, method: &str) -> Step {
        match (self.state, method) {
            (State::Waiting, "initialize") => {
                self.state = State::Running;
                reply(result(id, protocol::initialize_result()))
            }
            (State::Waiting, _) => reply(error(
                id,
                SERVER_NOT_INITIALIZED,
                "the server isn't initialized yet",
            )),
            (State::ShutDown, _) => reply(error(id, INVALID_REQUEST, "the server is shut down")),
            (State::Running, "initialize") => reply(error(
                id,
                INVALID_REQUEST,
                "the server is initialized already",
            )),
            (State::Running, "shutdown") => {
                self.state = State::ShutDown;
                reply(result(id, Value::Null))
            }
            (State::Running, _) => reply(error(
                id,
                METHOD_NOT_FOUND,
                &format!("unknown method {method}"),
            )),
        }
    }

    fn notification(&mut self, method: &str, params: Option<&Value>) -> Step {
        if method == "exit" {
            return Step {
                exit: Some(self.code_at_end()),
                ..Step::default()
            };
        }
        let watched = matches!(
            method,
            "textDocument/didOpen" | "textDocument/didChange" | "textDocument/didClose"
        );
        if self.state != State::Running || !watched {
            return Step::default();
        }
        match protocol::document(method, params) {
            Some(document) => publish(&document).map_or_else(Step::default, reply),
            None => Step {
                logs: vec![format!("ergo lsp: can't read the params of {method}")],
                ..Step::default()
            },
        }
    }
}

fn reply(message: Value) -> Step {
    Step {
        replies: vec![message],
        ..Step::default()
    }
}

fn publish(document: &Document) -> Option<Value> {
    let format = format::of_uri(document.uri)?;
    let found = document
        .text
        .map_or_else(Vec::new, |text| diagnostics::of_text(format, text));
    Some(protocol::published(document.uri, document.version, &found))
}

#[cfg(test)]
mod tests;
