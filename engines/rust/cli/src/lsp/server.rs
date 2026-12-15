use super::diagnostics::{self, Diagnostic};
use super::format;
use super::place::{Position, Range};
use ergo_policy_engine::SPEC;
use serde_json::{Map, Value, json};

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const SERVER_NOT_INITIALIZED: i64 = -32002;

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
                reply(result(id, initialize_result()))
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
        if self.state != State::Running {
            return Step::default();
        }
        let read = match method {
            "textDocument/didOpen" => opened(params),
            "textDocument/didChange" => changed(params),
            "textDocument/didClose" => closed(params),
            _ => return Step::default(),
        };
        match read {
            Some(Some(published)) => reply(published),
            Some(None) => Step::default(),
            None => Step {
                logs: vec![format!("ergo lsp: can't read the params of {method}")],
                ..Step::default()
            },
        }
    }
}

fn is_id(id: &Value) -> bool {
    id.is_number() || id.is_string()
}

fn reply(message: Value) -> Step {
    Step {
        replies: vec![message],
        ..Step::default()
    }
}

fn result(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn initialize_result() -> Value {
    let version = env!("CARGO_PKG_VERSION");
    json!({
        "capabilities": {
            "textDocumentSync": {"openClose": true, "change": 1},
            "experimental": {"ergo": {"spec": SPEC, "version": version}}
        },
        "serverInfo": {"name": "ergo", "version": version}
    })
}

fn text_document(params: Option<&Value>) -> Option<&Map<String, Value>> {
    params?.get("textDocument")?.as_object()
}

fn opened(params: Option<&Value>) -> Option<Option<Value>> {
    let document = text_document(params)?;
    let uri = document.get("uri")?.as_str()?;
    let text = document.get("text")?.as_str()?;
    Some(publish(uri, document.get("version"), text))
}

fn changed(params: Option<&Value>) -> Option<Option<Value>> {
    let document = text_document(params)?;
    let uri = document.get("uri")?.as_str()?;
    let changes = params?.get("contentChanges")?.as_array()?;
    let text = changes.last()?.get("text")?.as_str()?;
    Some(publish(uri, document.get("version"), text))
}

fn closed(params: Option<&Value>) -> Option<Option<Value>> {
    let uri = text_document(params)?.get("uri")?.as_str()?;
    Some(format::of_uri(uri).map(|_| published(uri, None, &[])))
}

fn publish(uri: &str, version: Option<&Value>, text: &str) -> Option<Value> {
    let format = format::of_uri(uri)?;
    Some(published(uri, version, &diagnostics::of_text(format, text)))
}

fn published(uri: &str, version: Option<&Value>, found: &[Diagnostic]) -> Value {
    let mut params = json!({
        "uri": uri,
        "diagnostics": found.iter().map(diagnostic).collect::<Vec<_>>()
    });
    if let Some(version) = version.filter(|v| v.is_i64() || v.is_u64()) {
        params["version"] = version.clone();
    }
    json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics", "params": params})
}

fn diagnostic(found: &Diagnostic) -> Value {
    json!({
        "range": range(found.range),
        "severity": 1,
        "source": "ergo",
        "message": found.message
    })
}

fn range(range: Range) -> Value {
    json!({"start": position(range.start), "end": position(range.end)})
}

fn position(position: Position) -> Value {
    json!({"line": position.line, "character": position.character})
}

#[cfg(test)]
mod tests;
