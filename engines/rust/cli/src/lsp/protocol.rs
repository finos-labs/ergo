use super::colour::{self, Colour};
use super::completion::{Item, Kind};
use super::diagnostics::Diagnostic;
use super::hover::Hover;
use super::place::{Position, Range};
use ergo_policy_engine::SPEC;
use serde_json::{Value, json};

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const SERVER_NOT_INITIALIZED: i64 = -32002;

pub struct Document<'a> {
    pub uri: &'a str,
    pub version: Option<&'a Value>,
    pub text: Option<&'a str>,
}

pub fn is_id(id: &Value) -> bool {
    id.is_number() || id.is_string()
}

pub fn result(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

pub fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

pub fn initialize_result() -> Value {
    let version = env!("CARGO_PKG_VERSION");
    json!({
        "capabilities": {
            "textDocumentSync": {"openClose": true, "change": 1},
            "completionProvider": {"triggerCharacters": [" "]},
            "hoverProvider": true,
            "semanticTokensProvider": {
                "legend": {"tokenTypes": colour::TYPES, "tokenModifiers": []},
                "full": true
            },
            "experimental": {"ergo": {"spec": SPEC, "version": version}}
        },
        "serverInfo": {"name": "ergo", "version": version}
    })
}

pub fn document<'a>(method: &str, params: Option<&'a Value>) -> Option<Document<'a>> {
    let params = params?;
    let fields = params.get("textDocument")?.as_object()?;
    let uri = fields.get("uri")?.as_str()?;
    let (version, text) = match method {
        "textDocument/didOpen" => (fields.get("version"), Some(fields.get("text")?.as_str()?)),
        "textDocument/didChange" => (
            fields.get("version"),
            Some(
                params
                    .get("contentChanges")?
                    .as_array()?
                    .last()?
                    .get("text")?
                    .as_str()?,
            ),
        ),
        _ => (None, None),
    };
    Some(Document { uri, version, text })
}

pub fn uri(params: Option<&Value>) -> Option<&str> {
    params?.get("textDocument")?.get("uri")?.as_str()
}

pub fn cursor(params: Option<&Value>) -> Option<(&str, Position)> {
    let uri = uri(params)?;
    let position = params?.get("position")?;
    let number = |name: &str| u32::try_from(position.get(name)?.as_u64()?).ok();
    Some((
        uri,
        Position {
            line: number("line")?,
            character: number("character")?,
        },
    ))
}

pub fn items(found: &[Item]) -> Value {
    Value::Array(
        found
            .iter()
            .map(|item| {
                json!({
                    "label": item.word,
                    "kind": match item.kind {
                        Kind::Word => 14,
                        Kind::Key => 10,
                        Kind::Value => 12,
                    },
                    "textEdit": {"range": range(item.range), "newText": item.word}
                })
            })
            .collect(),
    )
}

pub fn hover(found: &Hover) -> Value {
    json!({
        "contents": {"kind": "markdown", "value": found.text},
        "range": range(found.range)
    })
}

pub fn colours(found: &[Colour]) -> Value {
    let mut data = Vec::with_capacity(found.len() * 5);
    let mut previous = Position {
        line: 0,
        character: 0,
    };
    for colour in found {
        let line = colour.start.line - previous.line;
        let character = if line == 0 {
            colour.start.character - previous.character
        } else {
            colour.start.character
        };
        data.extend([line, character, colour.length, colour.kind as u32, 0]);
        previous = colour.start;
    }
    json!({"data": data})
}

pub fn published(uri: &str, version: Option<&Value>, found: &[Diagnostic]) -> Value {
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
