use super::{Server, Step};
use ergo_policy_engine::SPEC;
use serde_json::{Value, json};

fn send(server: &mut Server, message: Value) -> Step {
    server.handle(&serde_json::to_vec(&message).unwrap())
}

fn request(server: &mut Server, id: Value, method: &str, params: Value) -> Step {
    send(
        server,
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}),
    )
}

fn notify(server: &mut Server, method: &str, params: Value) -> Step {
    send(
        server,
        json!({"jsonrpc": "2.0", "method": method, "params": params}),
    )
}

fn started() -> Server {
    let mut server = Server::new();
    request(
        &mut server,
        json!(1),
        "initialize",
        json!({"capabilities": {}}),
    );
    notify(&mut server, "initialized", json!({}));
    server
}

fn only_reply(step: Step) -> Value {
    assert_eq!(step.replies.len(), 1, "{step:?}");
    assert_eq!(step.exit, None, "{step:?}");
    step.replies.into_iter().next().unwrap()
}

fn error_code(step: Step) -> Value {
    only_reply(step)["error"]["code"].clone()
}

fn open(server: &mut Server, uri: &str, text: &str) -> Step {
    notify(
        server,
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "languageId": "yaml", "version": 4, "text": text}}),
    )
}

#[test]
fn initialize_answers_with_the_spec_version_and_the_version_of_ergo() {
    let mut server = Server::new();
    let reply = only_reply(request(
        &mut server,
        json!(1),
        "initialize",
        json!({"capabilities": {}}),
    ));
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        reply,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "capabilities": {
                    "textDocumentSync": {"openClose": true, "change": 1},
                    "completionProvider": {"triggerCharacters": [" "]},
                    "hoverProvider": true,
                    "semanticTokensProvider": {
                        "legend": {
                            "tokenTypes": ["keyword", "variable", "property", "parameter", "number", "string"],
                            "tokenModifiers": []
                        },
                        "full": true
                    },
                    "experimental": {"ergo": {"spec": SPEC, "version": version}}
                },
                "serverInfo": {"name": "ergo", "version": version}
            }
        })
    );
}

#[test]
fn a_request_before_initialize_is_refused_as_not_initialized_with_its_id() {
    let mut server = Server::new();
    let reply = only_reply(request(&mut server, json!("a"), "shutdown", Value::Null));
    assert_eq!(reply["id"], "a");
    assert_eq!(reply["error"]["code"], -32002);
}

#[test]
fn a_notification_before_initialize_is_dropped() {
    let mut server = Server::new();
    assert_eq!(
        open(&mut server, "file:///a.ergo.yaml", "a: ["),
        Step::default()
    );
}

#[test]
fn exit_before_initialize_ends_with_code_1() {
    let mut server = Server::new();
    assert_eq!(notify(&mut server, "exit", Value::Null).exit, Some(1));
}

#[test]
fn a_second_initialize_is_an_invalid_request() {
    let mut server = started();
    let step = request(&mut server, json!(2), "initialize", json!({}));
    assert_eq!(error_code(step), -32600);
}

#[test]
fn an_unknown_request_is_method_not_found() {
    let mut server = started();
    let reply = only_reply(request(&mut server, json!(7), "ergo/unknown", json!({})));
    assert_eq!(reply["id"], 7);
    assert_eq!(reply["error"]["code"], -32601);
}

#[test]
fn an_unknown_notification_and_a_cancel_are_ignored() {
    let mut server = started();
    assert_eq!(notify(&mut server, "ergo/new", json!({})), Step::default());
    assert_eq!(
        notify(&mut server, "$/cancelRequest", json!({"id": 3})),
        Step::default()
    );
}

#[test]
fn shutdown_answers_null_then_refuses_requests_then_exit_ends_with_code_0() {
    let mut server = started();
    let reply = only_reply(request(&mut server, json!(2), "shutdown", Value::Null));
    assert_eq!(reply, json!({"jsonrpc": "2.0", "id": 2, "result": null}));
    let step = request(&mut server, json!(3), "ergo/unknown", json!({}));
    assert_eq!(error_code(step), -32600);
    assert_eq!(
        open(&mut server, "file:///a.ergo.yaml", "a: ["),
        Step::default()
    );
    assert_eq!(notify(&mut server, "exit", Value::Null).exit, Some(0));
}

#[test]
fn exit_without_shutdown_ends_with_code_1() {
    let mut server = started();
    assert_eq!(notify(&mut server, "exit", Value::Null).exit, Some(1));
}

#[test]
fn the_end_of_input_ends_with_code_0_only_after_shutdown() {
    let mut server = started();
    assert_eq!(server.code_at_end(), 1);
    request(&mut server, json!(2), "shutdown", Value::Null);
    assert_eq!(server.code_at_end(), 0);
}

#[test]
fn opening_a_policy_publishes_its_diagnostics_with_its_version() {
    let mut server = started();
    let reply = only_reply(open(
        &mut server,
        "file:///a.ergo.yaml",
        "ergo_spec: v0.8\nsubjects: {d: {from: every ds, identified_by: id}}\nrequirements: {r: {subject: d, checks: {c: it.a exists}}}\n",
    ));
    assert_eq!(
        reply,
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": {
                "uri": "file:///a.ergo.yaml",
                "version": 4,
                "diagnostics": [{
                    "range": {
                        "start": {"line": 0, "character": 0},
                        "end": {"line": 0, "character": 15}
                    },
                    "severity": 1,
                    "source": "ergo",
                    "message": format!("unsupported version v0.8, expected {SPEC}")
                }]
            }
        })
    );
}

#[test]
fn opening_a_file_that_is_not_a_policy_publishes_nothing() {
    let mut server = started();
    assert_eq!(open(&mut server, "file:///a.yaml", "a: ["), Step::default());
}

#[test]
fn a_change_publishes_the_diagnostics_of_the_last_full_text() {
    let mut server = started();
    let reply = only_reply(notify(
        &mut server,
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": "file:///a.ergo.json", "version": 9},
            "contentChanges": [{"text": "{"}, {"text": format!("{{\"ergo_spec\": \"{SPEC}\", \"subjects\": {{\"d\": {{\"from\": \"every ds\", \"identified_by\": \"id\"}}}}, \"requirements\": {{\"r\": {{\"subject\": \"d\", \"checks\": {{\"c\": \"it.a exists\"}}}}}}}}")}]
        }),
    ));
    assert_eq!(reply["params"]["uri"], "file:///a.ergo.json");
    assert_eq!(reply["params"]["version"], 9);
    assert_eq!(reply["params"]["diagnostics"], json!([]));
}

#[test]
fn closing_a_policy_publishes_no_diagnostics_and_closing_another_file_nothing() {
    let mut server = started();
    let reply = only_reply(notify(
        &mut server,
        "textDocument/didClose",
        json!({"textDocument": {"uri": "file:///a.ergo.yml"}}),
    ));
    assert_eq!(
        reply,
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": {"uri": "file:///a.ergo.yml", "diagnostics": []}
        })
    );
    assert_eq!(
        notify(
            &mut server,
            "textDocument/didClose",
            json!({"textDocument": {"uri": "file:///a.txt"}})
        ),
        Step::default()
    );
}

#[test]
fn closing_a_policy_publishes_no_version_even_when_the_editor_sends_one() {
    let mut server = started();
    let reply = only_reply(notify(
        &mut server,
        "textDocument/didClose",
        json!({"textDocument": {"uri": "file:///a.ergo.yml", "version": 7}}),
    ));
    assert_eq!(
        reply["params"],
        json!({"uri": "file:///a.ergo.yml", "diagnostics": []})
    );
}

#[test]
fn a_notification_with_params_it_cannot_read_is_logged_and_dropped() {
    let mut server = started();
    let step = notify(
        &mut server,
        "textDocument/didOpen",
        json!({"textDocument": {"uri": 7}}),
    );
    assert_eq!(step.replies, Vec::<Value>::new());
    assert_eq!(step.logs.len(), 1, "{step:?}");
}

#[test]
fn a_body_that_is_not_json_is_a_parse_error_with_a_null_id() {
    let mut server = started();
    let reply = only_reply(server.handle(b"hello"));
    assert_eq!(reply["id"], Value::Null);
    assert_eq!(reply["error"]["code"], -32700);
}

#[test]
fn json_that_is_not_a_request_is_an_invalid_request() {
    let mut server = started();
    let reply = only_reply(server.handle(b"[]"));
    assert_eq!(reply["id"], Value::Null);
    assert_eq!(reply["error"]["code"], -32600);
    let reply = only_reply(server.handle(br#"{"jsonrpc": "2.0", "id": 5}"#));
    assert_eq!(reply["id"], 5);
    assert_eq!(reply["error"]["code"], -32600);
    let reply = only_reply(server.handle(br#"{"jsonrpc": "2.0", "id": {}, "method": "shutdown"}"#));
    assert_eq!(reply["id"], Value::Null);
    assert_eq!(reply["error"]["code"], -32600);
}

#[test]
fn a_response_from_the_editor_is_ignored() {
    let mut server = started();
    assert_eq!(
        server.handle(br#"{"jsonrpc": "2.0", "id": 5, "result": null}"#),
        Step::default()
    );
}

const AGE: &str = "requirements:\n  r:\n    checks: {age: it.age is at le}\n";

fn complete(server: &mut Server, uri: &str, line: u32, character: u32) -> Value {
    only_reply(request(
        server,
        json!(8),
        "textDocument/completion",
        json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": character}}),
    ))
}

#[test]
fn completion_offers_the_words_of_the_sentence_at_the_cursor_of_an_open_policy() {
    let mut server = started();
    open(&mut server, "file:///a.ergo.yaml", AGE);
    let edit = |word: &str| {
        json!({
            "label": word,
            "kind": 14,
            "textEdit": {
                "range": {"start": {"line": 2, "character": 31}, "end": {"line": 2, "character": 31}},
                "newText": word
            }
        })
    };
    assert_eq!(
        complete(&mut server, "file:///a.ergo.yaml", 2, 31),
        json!({"jsonrpc": "2.0", "id": 8, "result": [edit("least"), edit("most")]})
    );
}

#[test]
fn completion_reads_the_last_full_text_of_a_change() {
    let mut server = started();
    open(&mut server, "file:///a.ergo.yaml", "requirements: {}\n");
    notify(
        &mut server,
        "textDocument/didChange",
        json!({"textDocument": {"uri": "file:///a.ergo.yaml", "version": 5}, "contentChanges": [{"text": AGE}]}),
    );
    let reply = complete(&mut server, "file:///a.ergo.yaml", 2, 33);
    assert_eq!(reply["result"][0]["label"], "least", "{reply}");
}

#[test]
fn completion_in_a_closed_file_a_file_never_opened_or_a_file_that_is_not_a_policy_offers_nothing() {
    let mut server = started();
    open(&mut server, "file:///a.ergo.yaml", AGE);
    notify(
        &mut server,
        "textDocument/didClose",
        json!({"textDocument": {"uri": "file:///a.ergo.yaml"}}),
    );
    open(&mut server, "file:///a.yaml", AGE);
    for uri in [
        "file:///a.ergo.yaml",
        "file:///b.ergo.yaml",
        "file:///a.yaml",
    ] {
        assert_eq!(
            complete(&mut server, uri, 2, 31)["result"],
            json!([]),
            "{uri}"
        );
    }
}

#[test]
fn completion_with_params_it_cannot_read_is_an_invalid_params_error() {
    let mut server = started();
    let reply = only_reply(request(
        &mut server,
        json!(3),
        "textDocument/completion",
        json!({"textDocument": {"uri": "file:///a.ergo.yaml"}}),
    ));
    assert_eq!(reply["id"], 3);
    assert_eq!(reply["error"]["code"], -32602);
}

fn colours(server: &mut Server, uri: &str) -> Value {
    only_reply(request(
        server,
        json!(9),
        "textDocument/semanticTokens/full",
        json!({"textDocument": {"uri": uri}}),
    ))
}

const TWO_CHECKS: &str =
    "requirements:\n  r:\n    checks:\n      c: x is 1\n      d: $params.y is \"🍵\"\n";

#[test]
fn each_word_is_sent_as_its_line_and_start_after_the_word_before_its_length_and_its_type() {
    let mut server = started();
    open(&mut server, "file:///a.ergo.yaml", TWO_CHECKS);
    assert_eq!(
        colours(&mut server, "file:///a.ergo.yaml"),
        json!({"jsonrpc": "2.0", "id": 9, "result": {"data": [
            3, 9, 1, 1, 0,
            0, 2, 2, 0, 0,
            0, 3, 1, 4, 0,
            1, 9, 7, 3, 0,
            0, 8, 1, 2, 0,
            0, 2, 2, 0, 0,
            0, 3, 4, 5, 0
        ]}})
    );
}

#[test]
fn a_closed_file_a_file_never_opened_or_a_file_that_is_not_a_policy_has_no_colour() {
    let mut server = started();
    open(&mut server, "file:///a.ergo.yaml", TWO_CHECKS);
    notify(
        &mut server,
        "textDocument/didClose",
        json!({"textDocument": {"uri": "file:///a.ergo.yaml"}}),
    );
    open(&mut server, "file:///a.yaml", TWO_CHECKS);
    for uri in [
        "file:///a.ergo.yaml",
        "file:///b.ergo.yaml",
        "file:///a.yaml",
    ] {
        assert_eq!(
            colours(&mut server, uri)["result"],
            json!({"data": []}),
            "{uri}"
        );
    }
}

#[test]
fn colours_with_params_it_cannot_read_is_an_invalid_params_error() {
    let mut server = started();
    let reply = only_reply(request(
        &mut server,
        json!(3),
        "textDocument/semanticTokens/full",
        json!({"textDocument": {}}),
    ));
    assert_eq!(reply["id"], 3);
    assert_eq!(reply["error"]["code"], -32602);
}
