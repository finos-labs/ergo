use super::colour;
use super::completion;
use super::diagnostics;
use super::format::{self, Format};
use super::hover;
use super::protocol::{
    self, Document, INVALID_PARAMS, INVALID_REQUEST, METHOD_NOT_FOUND, PARSE_ERROR,
    SERVER_NOT_INITIALIZED, error, is_id, result,
};
use serde_json::Value;
use std::collections::HashMap;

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
    documents: HashMap<String, String>,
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
            (Some(id), Some(method)) if is_id(id) => {
                self.request(id.clone(), method, object.get("params"))
            }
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

    fn request(&mut self, id: Value, method: &str, params: Option<&Value>) -> Step {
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
            (State::Running, "textDocument/completion") => self.complete(id, params),
            (State::Running, "textDocument/hover") => self.hover(id, params),
            (State::Running, "textDocument/semanticTokens/full") => self.colour(id, params),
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
            Some(document) => {
                self.keep(&document);
                publish(&document).map_or_else(Step::default, reply)
            }
            None => Step {
                logs: vec![format!("ergo lsp: can't read the params of {method}")],
                ..Step::default()
            },
        }
    }
}

impl Server {
    fn keep(&mut self, document: &Document) {
        if format::of_uri(document.uri).is_none() {
            return;
        }
        match document.text {
            Some(text) => self
                .documents
                .insert(document.uri.to_string(), text.to_string()),
            None => self.documents.remove(document.uri),
        };
    }

    fn kept(&self, uri: &str) -> Option<(Format, &str)> {
        format::of_uri(uri).zip(self.documents.get(uri).map(String::as_str))
    }

    fn complete(&self, id: Value, params: Option<&Value>) -> Step {
        let Some((uri, cursor)) = protocol::cursor(params) else {
            return reply(error(
                id,
                INVALID_PARAMS,
                "can't read the params of textDocument/completion",
            ));
        };
        let found = self.kept(uri).map_or_else(Vec::new, |(format, text)| {
            completion::at(format, text, cursor)
        });
        reply(result(id, protocol::items(&found)))
    }

    fn hover(&self, id: Value, params: Option<&Value>) -> Step {
        let Some((uri, cursor)) = protocol::cursor(params) else {
            return reply(error(
                id,
                INVALID_PARAMS,
                "can't read the params of textDocument/hover",
            ));
        };
        let found = self
            .kept(uri)
            .and_then(|(format, text)| hover::at(format, text, cursor));
        reply(result(
            id,
            found.as_ref().map_or(Value::Null, protocol::hover),
        ))
    }

    fn colour(&self, id: Value, params: Option<&Value>) -> Step {
        let Some(uri) = protocol::uri(params) else {
            return reply(error(
                id,
                INVALID_PARAMS,
                "can't read the params of textDocument/semanticTokens/full",
            ));
        };
        let found = self
            .kept(uri)
            .map_or_else(Vec::new, |(format, text)| colour::of_text(format, text));
        reply(result(id, protocol::colours(&found)))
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
