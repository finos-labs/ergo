use ergo_policy_engine::SPEC;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(30);

fn read_frame(reader: &mut impl BufRead) -> Result<Option<Value>, String> {
    let mut length = None;
    let mut started = false;
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if read == 0 {
            return if started {
                Err("stdout ended inside a header".to_string())
            } else {
                Ok(None)
            };
        }
        started = true;
        if line == "\r\n" {
            break;
        }
        let header = line
            .strip_suffix("\r\n")
            .ok_or_else(|| format!("stdout has a line that isn't a protocol header: {line:?}"))?;
        match header.split_once(": ") {
            Some(("Content-Length", n)) => {
                length = Some(n.parse::<usize>().map_err(|e| e.to_string())?)
            }
            Some(("Content-Type", _)) => {}
            _ => {
                return Err(format!(
                    "stdout has a line that isn't a protocol header: {line:?}"
                ));
            }
        }
    }
    let length = length.ok_or("a message without Content-Length")?;
    let mut body = vec![0; length];
    reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(|e| format!("a message that isn't JSON: {e}"))
}

struct Editor {
    child: Child,
    stdin: Option<ChildStdin>,
    messages: Receiver<Result<Value, String>>,
    pending: VecDeque<Value>,
    next_id: i64,
}

impl Editor {
    fn start() -> Editor {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ergo"))
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (sender, messages) = channel();
        thread::spawn(move || {
            loop {
                match read_frame(&mut stdout) {
                    Ok(Some(message)) => {
                        if sender.send(Ok(message)).is_err() {
                            return;
                        }
                    }
                    Ok(None) => return,
                    Err(problem) => {
                        let _ = sender.send(Err(problem));
                        return;
                    }
                }
            }
        });
        Editor {
            child,
            stdin,
            messages,
            pending: VecDeque::new(),
            next_id: 0,
        }
    }

    fn started() -> Editor {
        let mut editor = Editor::start();
        editor.initialize();
        editor
    }

    fn send_raw(&mut self, bytes: &[u8]) {
        let stdin = self.stdin.as_mut().unwrap();
        stdin.write_all(bytes).unwrap();
        stdin.flush().unwrap();
    }

    fn send(&mut self, message: Value) {
        let body = serde_json::to_vec(&message).unwrap();
        let mut bytes = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
        bytes.extend(body);
        self.send_raw(&bytes);
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = json!(self.next_id);
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        id
    }

    fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    fn receive(&mut self) -> Value {
        match self.messages.recv_timeout(WAIT) {
            Ok(Ok(message)) => message,
            Ok(Err(problem)) => panic!("{problem}"),
            Err(RecvTimeoutError::Disconnected) => panic!("the server closed its stdout"),
            Err(RecvTimeoutError::Timeout) => panic!("the server sent nothing within {WAIT:?}"),
        }
    }

    fn take(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        if let Some(at) = self.pending.iter().position(&wanted) {
            return self.pending.remove(at).unwrap();
        }
        loop {
            let message = self.receive();
            if wanted(&message) {
                return message;
            }
            self.pending.push_back(message);
        }
    }

    fn response(&mut self, id: &Value) -> Value {
        let id = id.clone();
        self.take(move |m| m.get("method").is_none() && m["id"] == id)
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let id = self.request(method, params);
        self.response(&id)
    }

    fn diagnostics(&mut self, uri: &str) -> Vec<Value> {
        let uri = uri.to_string();
        let message = self.take(move |m| {
            m["method"] == "textDocument/publishDiagnostics" && m["params"]["uri"] == uri
        });
        message["params"]["diagnostics"].as_array().unwrap().clone()
    }

    fn next_published(&mut self) -> Value {
        self.take(|m| m["method"] == "textDocument/publishDiagnostics")
    }

    fn initialize(&mut self) -> Value {
        let reply = self.call(
            "initialize",
            json!({"processId": null, "rootUri": null, "capabilities": {}}),
        );
        self.notify("initialized", json!({}));
        reply
    }

    fn open(&mut self, uri: &str, text: &str) {
        self.notify(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": uri, "languageId": "yaml", "version": 1, "text": text}}),
        );
    }

    fn change(&mut self, uri: &str, version: i64, text: &str) {
        self.notify(
            "textDocument/didChange",
            json!({"textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": text}]}),
        );
    }

    fn close(&mut self, uri: &str) {
        self.notify(
            "textDocument/didClose",
            json!({"textDocument": {"uri": uri}}),
        );
    }

    fn exit_code(&mut self) -> i32 {
        let until = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status.code().expect("the server was killed by a signal");
            }
            if Instant::now() > until {
                panic!("the server didn't exit within {WAIT:?}");
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn shut_down(mut self) -> i32 {
        let reply = self.call("shutdown", Value::Null);
        assert_eq!(reply["result"], Value::Null, "{reply}");
        assert!(reply.get("error").is_none(), "{reply}");
        self.notify("exit", Value::Null);
        self.exit_code()
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.stdin.take();
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn policy() -> String {
    format!(
        "ergo_spec: {SPEC}\nsubjects:\n  deployment:\n    from: deployments\n    identified_by: id\nrequirements:\n  approved:\n    subject: deployment\n    checks:\n      has_approver: approver is a non-empty string\n"
    )
}

fn start_of(diagnostic: &Value) -> (u64, u64) {
    let start = &diagnostic["range"]["start"];
    (
        start["line"].as_u64().unwrap(),
        start["character"].as_u64().unwrap(),
    )
}

const BROKEN_YAML: &str = "ergo_spec: v9.99-dev\nrequirements:\n  a: 1\n b: 2\n";
const BROKEN_YAML_MESSAGE: &str = "isn't valid YAML: while parsing a block mapping, did not find expected key at byte 43 line 4 column 2";

#[test]
fn initialize_says_the_spec_version_the_server_follows_and_the_version_of_ergo() {
    let mut editor = Editor::start();
    let reply = editor.initialize();
    let result = &reply["result"];
    assert_eq!(result["capabilities"]["experimental"]["ergo"]["spec"], SPEC);
    assert_eq!(
        result["capabilities"]["experimental"]["ergo"]["version"],
        env!("CARGO_PKG_VERSION")
    );
    assert_eq!(result["serverInfo"]["name"], "ergo");
    assert_eq!(result["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        result["capabilities"]["textDocumentSync"]["openClose"],
        true
    );
    assert_eq!(result["capabilities"]["textDocumentSync"]["change"], 1);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_valid_policy_gets_no_underline() {
    let mut editor = Editor::started();
    editor.open("file:///work/deploy.ergo.yaml", &policy());
    assert_eq!(
        editor.diagnostics("file:///work/deploy.ergo.yaml"),
        Vec::<Value>::new()
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_policy_for_another_spec_version_gets_the_engine_problem_on_its_ergo_spec_line() {
    let mut editor = Editor::started();
    let text = policy().replace(
        &format!("ergo_spec: {SPEC}"),
        "description: old\nergo_spec: v0.8",
    );
    editor.open("file:///work/old.ergo.yml", &text);
    let found = editor.diagnostics("file:///work/old.ergo.yml");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0]["message"],
        format!("unsupported version v0.8, expected {SPEC}")
    );
    assert_eq!(found[0]["severity"], 1);
    assert_eq!(start_of(&found[0]), (1, 0));
    assert_eq!(found[0]["range"]["end"]["line"], 1);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn yaml_that_does_not_parse_gets_one_underline_where_the_parser_stopped() {
    let mut editor = Editor::started();
    editor.open("file:///work/broken.ergo.yaml", BROKEN_YAML);
    let found = editor.diagnostics("file:///work/broken.ergo.yaml");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["message"], BROKEN_YAML_MESSAGE);
    assert_eq!(start_of(&found[0]), (3, 1));
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn json_that_does_not_parse_gets_one_underline_where_the_parser_stopped() {
    let mut editor = Editor::started();
    editor.open("file:///work/broken.ergo.json", "{\"d\": \"thé 🍵\", x}\n");
    let found = editor.diagnostics("file:///work/broken.ergo.json");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0]["message"],
        "isn't valid JSON: key must be a string at line 1 column 20"
    );
    assert_eq!(start_of(&found[0]), (0, 16));
    assert_eq!(editor.shut_down(), 0);
}

fn underline(editor: &mut Editor, uri: &str, text: &str) -> (String, (u64, u64), (u64, u64)) {
    editor.open(uri, text);
    let found = editor.diagnostics(uri);
    assert_eq!(found.len(), 1, "{found:?}");
    let end = &found[0]["range"]["end"];
    (
        found[0]["message"].as_str().unwrap().to_string(),
        start_of(&found[0]),
        (
            end["line"].as_u64().unwrap(),
            end["character"].as_u64().unwrap(),
        ),
    )
}

#[test]
fn a_control_character_is_underlined_on_the_line_its_message_names() {
    let mut editor = Editor::started();
    let text = format!("ergo_spec: {SPEC}\na: 1\nb: 2\nc: 3\nd: 4\ne: 5\nx: \"a\u{1}b\"\n");
    assert_eq!(
        underline(&mut editor, "file:///work/control.ergo.yaml", &text),
        (
            "isn't valid YAML: line 7 holds the control character U+0001, which YAML doesn't allow"
                .to_string(),
            (6, 5),
            (6, 8)
        )
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn an_ergo_spec_after_a_quoted_value_the_engine_indents_again_is_underlined_where_it_is_written() {
    let mut editor = Editor::started();
    let text = format!("x: \"a\nb\"\nergo_spec: v0.8\n{BODY}");
    let message = format!("unsupported version v0.8, expected {SPEC}");
    assert_eq!(
        underline_saying(
            &mut editor,
            "file:///work/quoted.ergo.yaml",
            &text,
            &message
        ),
        (message, (2, 0), (2, 15))
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn an_ergo_spec_after_a_json_key_with_an_escaped_emoji_is_underlined_on_its_member() {
    let mut editor = Editor::started();
    let text = format!(r#"{{"\ud83c\udf75": 1, "ergo_spec": "v0.8", {JSON_BODY}}}"#);
    let message = format!("unsupported version v0.8, expected {SPEC}");
    assert_eq!(
        underline_saying(
            &mut editor,
            "file:///work/escaped.ergo.json",
            &text,
            &message
        ),
        (message, (0, 20), (0, 39))
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn yaml_with_a_next_line_character_is_underlined_where_its_message_points() {
    let mut editor = Editor::started();
    let text = format!("ergo_spec: {SPEC}\nx: a\u{85}y: [\n");
    assert_eq!(
        underline(&mut editor, "file:///work/next-line.ergo.yaml", &text),
        (
            "isn't valid YAML: while parsing a node, did not find expected node content at byte 31 line 4 column 1"
                .to_string(),
            (2, 0),
            (2, 0)
        )
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn an_ergo_spec_a_merge_key_brings_in_is_underlined_on_that_merge_key() {
    let mut editor = Editor::started();
    let text = format!("{REQUIREMENT}base: &b\n  ergo_spec: v0.8\n<<: *b\n");
    let message = format!("unsupported version v0.8, expected {SPEC}");
    assert_eq!(
        underline_saying(&mut editor, "file:///work/merge.ergo.yaml", &text, &message),
        (message, (3, 0), (3, 6))
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_value_json_can_not_hold_is_underlined_where_it_is_written() {
    let mut editor = Editor::started();
    let text = format!("ergo_spec: {SPEC}\nlimit: .inf\n");
    assert_eq!(
        underline(&mut editor, "file:///work/inf.ergo.yaml", &text),
        (
            "is valid YAML that JSON can't hold: .inf isn't a JSON number".to_string(),
            (1, 7),
            (1, 11)
        )
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_quoted_ergo_spec_is_underlined_up_to_its_closing_quote_when_a_comment_holds_a_quote() {
    let mut editor = Editor::started();
    let text = format!("ergo_spec: \"v0.8\" # \"x\"\n{BODY}");
    assert_eq!(
        underline(&mut editor, "file:///work/comment.ergo.yaml", &text),
        (
            format!("unsupported version v0.8, expected {SPEC}"),
            (0, 0),
            (0, 17)
        )
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_key_that_is_a_list_is_underlined_where_it_starts() {
    let mut editor = Editor::started();
    let text = "? [1, 2]\n: x\n";
    assert_eq!(
        underline(&mut editor, "file:///work/list-key.ergo.yaml", text),
        (
            "is valid YAML that JSON can't hold: a key is a list or a mapping".to_string(),
            (0, 2),
            (0, 8)
        )
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_file_that_goes_from_broken_to_valid_and_back_gets_its_underlines_cleared_and_back() {
    let mut editor = Editor::started();
    let uri = "file:///work/edit.ergo.yaml";
    editor.open(uri, BROKEN_YAML);
    assert_eq!(editor.diagnostics(uri).len(), 1);
    editor.change(uri, 2, &policy());
    assert_eq!(editor.diagnostics(uri), Vec::<Value>::new());
    editor.change(uri, 3, BROKEN_YAML);
    let found = editor.diagnostics(uri);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["message"], BROKEN_YAML_MESSAGE);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn closing_a_file_clears_its_underlines() {
    let mut editor = Editor::started();
    let uri = "file:///work/closed.ergo.yaml";
    editor.open(uri, BROKEN_YAML);
    assert_eq!(editor.diagnostics(uri).len(), 1);
    editor.close(uri);
    assert_eq!(editor.diagnostics(uri), Vec::<Value>::new());
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_file_not_named_like_a_policy_gets_nothing() {
    let mut editor = Editor::started();
    editor.open("file:///work/notes.yaml", BROKEN_YAML);
    editor.open("file:///work/policy.json", "{");
    editor.open("file:///work/deploy.ergo.yaml", &policy());
    let first = editor.next_published();
    assert_eq!(first["params"]["uri"], "file:///work/deploy.ergo.yaml");
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn two_files_open_at_once_keep_their_own_underlines() {
    let mut editor = Editor::started();
    let old = "file:///work/old.ergo.yaml";
    let json = "file:///work/new.ergo.json";
    editor.open(old, &policy().replace(SPEC, "v0.8"));
    editor.open(json, &format!("{{\"ergo_spec\": \"{SPEC}\", {JSON_BODY}}}"));
    assert_eq!(editor.diagnostics(old).len(), 1);
    assert_eq!(editor.diagnostics(json), Vec::<Value>::new());
    editor.change(json, 2, "{\"ergo_spec\": ");
    assert_eq!(editor.diagnostics(json).len(), 1);
    editor.close(old);
    assert_eq!(editor.diagnostics(old), Vec::<Value>::new());
    editor.change(json, 3, &format!("{{\"ergo_spec\": \"{SPEC}\"}}"));
    assert_eq!(editor.next_published()["params"]["uri"], json);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_very_big_file_is_read() {
    let mut editor = Editor::started();
    let uri = "file:///work/big.ergo.yaml";
    let mut text = policy();
    while text.len() < 1_000_000 {
        text.push_str(&format!(
            "  r{}:\n    subject: deployment\n    checks:\n      c: approver is \"thé 🍵\"\n",
            text.len()
        ));
    }
    editor.open(uri, &text);
    assert_eq!(editor.diagnostics(uri), Vec::<Value>::new());
    text.push_str(" broken: [\n");
    editor.change(uri, 2, &text);
    assert_eq!(editor.diagnostics(uri).len(), 1);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_very_big_file_gets_the_words_of_its_last_sentence() {
    let mut editor = Editor::started();
    let uri = "file:///work/big-words.ergo.yaml";
    let mut text = policy();
    while text.len() < 1_000_000 {
        text.push_str(&format!(
            "  r{}:\n    subject: deployment\n    checks:\n      c: approver is \"thé 🍵\"\n",
            text.len()
        ));
    }
    text.push_str("  zz:\n    subject: deployment\n    checks:\n      c: approver is at \n");
    editor.open(uri, &text);
    assert_eq!(editor.diagnostics(uri).len(), 1);
    let line = text.lines().count() as u64 - 1;
    let started = Instant::now();
    assert_eq!(labels(&mut editor, uri, line, 24), ["least", "most"]);
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(editor.shut_down(), 0);
}

fn many_broken(uri: &str, text: &str) -> Duration {
    let mut editor = Editor::started();
    let started = Instant::now();
    editor.open(uri, text);
    let found = editor.diagnostics(uri);
    let took = started.elapsed();
    assert_eq!(found.len(), 4_000);
    assert_eq!(
        found[3_999]["message"],
        "doesn't parse: expected least, most"
    );
    assert_eq!(editor.shut_down(), 0);
    took
}

#[test]
fn a_big_yaml_file_with_many_broken_sentences_gets_its_underlines_in_time() {
    let mut checks = String::new();
    for n in 0..4_000 {
        checks.push_str(&format!(
            "      c{n:05}: \"it.name is \\\"thé 🍵\\\" and it.age is at lest {n}\"\n"
        ));
    }
    let text = with_checks(&checks);
    let took = many_broken("file:///work/many.ergo.yaml", &text);
    assert!(took < Duration::from_secs(15), "{took:?}");
}

#[test]
fn a_big_json_file_with_many_broken_sentences_gets_its_underlines_in_time() {
    let checks: Vec<String> = (0..4_000)
        .map(|n| format!("\"c{n:05}\": \"it.name is \\\"thé 🍵\\\" and it.age is at lest {n}\""))
        .collect();
    let text = format!(
        "{{\"ergo_spec\": \"{SPEC}\", \"subjects\": {{\"d\": {{\"from\": \"every ds\", \"identified_by\": \"id\"}}}}, \"requirements\": {{\"r\": {{\"subject\": \"d\", \"checks\": {{{}}}}}}}}}",
        checks.join(", ")
    );
    let took = many_broken("file:///work/many.ergo.json", &text);
    assert!(took < Duration::from_secs(15), "{took:?}");
}

#[test]
fn a_request_before_initialize_gets_server_not_initialized() {
    let mut editor = Editor::start();
    let reply = editor.call(
        "textDocument/hover",
        json!({"textDocument": {"uri": "file:///work/a.ergo.yaml"}, "position": {"line": 0, "character": 0}}),
    );
    assert_eq!(reply["error"]["code"], -32002, "{reply}");
    editor.open("file:///work/a.ergo.yaml", BROKEN_YAML);
    let reply = editor.initialize();
    assert_eq!(reply["result"]["serverInfo"]["name"], "ergo");
    assert!(editor.pending.is_empty(), "{:?}", editor.pending);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn an_unknown_request_gets_method_not_found_and_an_unknown_notification_nothing() {
    let mut editor = Editor::started();
    editor.notify("ergo/somethingNew", json!({}));
    let reply = editor.call("ergo/unknown", json!({}));
    assert_eq!(reply["error"]["code"], -32601, "{reply}");
    assert!(editor.pending.is_empty(), "{:?}", editor.pending);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn shutdown_then_exit_ends_with_code_0() {
    let editor = Editor::started();
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn exit_without_shutdown_ends_with_code_1() {
    let mut editor = Editor::started();
    editor.notify("exit", Value::Null);
    assert_eq!(editor.exit_code(), 1);
}

#[test]
fn a_request_after_shutdown_gets_invalid_request() {
    let mut editor = Editor::started();
    let reply = editor.call("shutdown", Value::Null);
    assert_eq!(reply["result"], Value::Null);
    let reply = editor.call("ergo/unknown", json!({}));
    assert_eq!(reply["error"]["code"], -32600, "{reply}");
    editor.notify("exit", Value::Null);
    assert_eq!(editor.exit_code(), 0);
}

#[test]
fn a_message_with_garbage_gets_an_error_and_the_server_keeps_going() {
    let mut editor = Editor::started();
    editor.send_raw(b"Content-Length: 5\r\n\r\nhello");
    let reply = editor.take(|m| m["id"].is_null() && m.get("error").is_some());
    assert_eq!(reply["error"]["code"], -32700, "{reply}");
    editor.send_raw(b"Content-Length: 2\r\n\r\n[]");
    let reply = editor.take(|m| m["id"].is_null() && m.get("error").is_some());
    assert_eq!(reply["error"]["code"], -32600, "{reply}");
    editor.send_raw(b"this is no header\r\n\r\n");
    editor.send(json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {"textDocument": {"uri": 7}}}));
    let reply = editor.call("ergo/unknown", json!({}));
    assert_eq!(reply["error"]["code"], -32601, "{reply}");
    assert!(editor.pending.is_empty(), "{:?}", editor.pending);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn stdin_closing_without_exit_ends_with_code_1() {
    let mut editor = Editor::started();
    editor.stdin.take();
    assert_eq!(editor.exit_code(), 1);
}

#[test]
fn ergo_lsp_takes_the_stdio_flag_editors_pass_and_refuses_other_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_ergo"))
        .args(["lsp", "--port", "1"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, b"");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "ergo: lsp takes no argument but --stdio: '--port'\n"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_ergo"))
        .args(["lsp", "--stdio"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
}

#[test]
fn help_lists_lsp_as_experimental_and_lsp_help_prints_it() {
    let usage = ergo_policy_cli::USAGE;
    for needle in [
        "\n       ergo lsp\n",
        "\n  lsp          experimental: a language server for editors, over stdio\n",
    ] {
        assert!(usage.contains(needle), "{usage}");
    }
    let output = Command::new(env!("CARGO_BIN_EXE_ergo"))
        .args(["lsp", "--help"])
        .env("LC_ALL", "en_US.UTF-8")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("ergo lsp\n"),
        "{output:?}"
    );
}

type Underline = (String, (u64, u64), (u64, u64));

fn underlines(editor: &mut Editor, uri: &str, text: &str) -> Vec<Underline> {
    editor.open(uri, text);
    editor
        .diagnostics(uri)
        .iter()
        .map(|found| {
            let end = &found["range"]["end"];
            (
                found["message"].as_str().unwrap().to_string(),
                start_of(found),
                (
                    end["line"].as_u64().unwrap(),
                    end["character"].as_u64().unwrap(),
                ),
            )
        })
        .collect()
}

fn with_checks(checks: &str) -> String {
    format!("ergo_spec: {SPEC}\nrequirements:\n  r:\n    checks:\n{checks}{SUBJECT}")
}

const SUBJECT: &str =
    "    subject: d\nsubjects:\n  d:\n    from: every ds\n    identified_by: id\n";

const REQUIREMENT: &str = "requirements: {r: {subject: d, checks: {c: it.a exists}}}\n";

const BODY: &str = "subjects: {d: {from: every ds, identified_by: id}}\nrequirements: {r: {subject: d, checks: {c: it.a exists}}}\n";

const JSON_BODY: &str = "\"subjects\": {\"d\": {\"from\": \"every ds\", \"identified_by\": \"id\"}}, \"requirements\": {\"r\": {\"subject\": \"d\", \"checks\": {\"c\": \"it.a exists\"}}}";

fn underline_saying(
    editor: &mut Editor,
    uri: &str,
    text: &str,
    message: &str,
) -> (String, (u64, u64), (u64, u64)) {
    let found: Vec<Underline> = underlines(editor, uri, text)
        .into_iter()
        .filter(|(said, _, _)| said == message)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].clone()
}

fn said(message: &str, start: (u64, u64), end: (u64, u64)) -> Underline {
    (message.to_string(), start, end)
}

#[test]
fn a_sentence_the_parser_rejects_is_underlined_on_the_word_it_stopped_at_with_the_words_it_expected()
 {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\nrequirements:\n  r:\n    checks: {{age: it.age is at lest}}\n{SUBJECT}"
    );
    assert_eq!(
        underline(&mut editor, "file:///work/age.ergo.yaml", &text),
        said("doesn't parse: expected least, most", (3, 31), (3, 35))
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn two_sentences_the_parser_rejects_get_one_underline_each() {
    let mut editor = Editor::started();
    let text = with_checks("      age: it.age is at lest\n      name: 'it.name is \"thé'\n");
    assert_eq!(
        underlines(&mut editor, "file:///work/two.ergo.yaml", &text),
        [
            said("doesn't parse: expected least, most", (4, 24), (4, 28)),
            said("unclosed quote at column 12", (5, 24), (5, 28)),
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

const AFTER_THE_TEA: &str = "doesn't parse: expected and, followed, ignoring, within";

#[test]
fn a_sentence_in_a_literal_block_is_underlined_where_it_is_written_after_an_accent_and_an_emoji() {
    let mut editor = Editor::started();
    let text = with_checks("      label: |\n        it.label is \"thé 🍵\" lest\n");
    assert_eq!(
        underlines(&mut editor, "file:///work/literal.ergo.yaml", &text),
        [said(AFTER_THE_TEA, (5, 29), (5, 33))]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_sentence_folded_over_two_lines_is_underlined_on_the_line_of_the_word() {
    let mut editor = Editor::started();
    let text = with_checks("      label: >-\n        it.label is \"thé 🍵\"\n        lest\n");
    assert_eq!(
        underlines(&mut editor, "file:///work/folded.ergo.yaml", &text),
        [said(AFTER_THE_TEA, (6, 8), (6, 12))]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_sentence_in_quotes_is_underlined_where_it_is_written_after_escapes_an_accent_and_an_emoji() {
    let mut editor = Editor::started();
    let text = with_checks(
        "      a: \"it.label is \\\"thé 🍵\\\" lest\"\n      b: 'it.label is ''thé 🍵'' lest'\n",
    );
    assert_eq!(
        underlines(&mut editor, "file:///work/quoted.ergo.yaml", &text),
        [
            said(AFTER_THE_TEA, (4, 33), (4, 37)),
            said(AFTER_THE_TEA, (5, 33), (5, 37)),
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_sentence_in_json_is_underlined_where_it_is_written_after_escapes_an_accent_and_an_emoji() {
    let mut editor = Editor::started();
    let text = format!(
        "{{\n  \"ergo_spec\": \"{SPEC}\",\n  \"requirements\": {{\"r\": {{\"subject\": \"d\", \"checks\": {{\n    \"label\": \"it.label is \\\"th\\u00e9 🍵\\\" lest\"\n  }}}}}},\n  \"subjects\": {{\"d\": {{\"from\": \"every ds\", \"identified_by\": \"id\"}}}}\n}}\n"
    );
    assert_eq!(
        underlines(&mut editor, "file:///work/label.ergo.json", &text),
        [said(AFTER_THE_TEA, (3, 42), (3, 46))]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_sentence_that_gets_fixed_has_its_underline_cleared() {
    let mut editor = Editor::started();
    let uri = "file:///work/fixed.ergo.yaml";
    let text = with_checks("      age: it.age is at lest 18\n");
    assert_eq!(underlines(&mut editor, uri, &text).len(), 1);
    editor.change(uri, 2, &text.replace("lest", "least"));
    assert_eq!(editor.diagnostics(uri), Vec::<Value>::new());
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn every_kind_of_sentence_is_underlined_where_the_parser_stopped() {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\nsubjects:\n  d:\n    from: every deployments whos x is 1\n    identified_by: id\n    has:\n      t: tests whos x is 1\nrequirements:\n  r:\n    subject: d\n    checks:\n      c:\n        for: every xs whos y is 1 as x\n        assert:\n          - x is at lest 1\n        any_of:\n          o: x is at mots 2\ntests:\n  examples:\n    - for: evry deployments as e\n      when: e.x becoms 1\n"
    );
    let found = underlines(&mut editor, "file:///work/kinds.ergo.yaml", &text);
    let starts: Vec<(u64, u64)> = found.iter().map(|(_, start, _)| *start).collect();
    assert_eq!(
        starts,
        [
            (11, 6),
            (14, 20),
            (12, 22),
            (16, 21),
            (3, 28),
            (6, 15),
            (19, 11),
            (20, 16)
        ],
        "{found:?}"
    );
    assert!(found.iter().all(|(message, _, _)| !message.is_empty()));
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_sentence_that_stops_at_its_end_is_underlined_on_its_last_word() {
    let mut editor = Editor::started();
    let text = with_checks("      age: it.age is at least\n");
    let found = underlines(&mut editor, "file:///work/end.ergo.yaml", &text);
    let ranges: Vec<_> = found.iter().map(|(_, start, end)| (*start, *end)).collect();
    assert_eq!(ranges, [((4, 24), (4, 29))], "{found:?}");
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_valid_sentence_of_every_kind_gets_no_underline() {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\nsubjects:\n  d:\n    from: every deployments\n    identified_by: id\nrequirements:\n  r:\n    subject: d\n    checks:\n      c:\n        for: every approvals as ap\n        assert:\n          - ap.by is a non-empty string\n      e: |\n        it.label is \"thé 🍵\"\n"
    );
    assert_eq!(
        underlines(&mut editor, "file:///work/valid.ergo.yaml", &text),
        []
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_subject_identified_by_a_form_gets_no_underline_and_its_words_are_offered_after_its() {
    let mut editor = Editor::started();
    let uri = "file:///work/ids.ergo.yaml";
    let subject = |name: &str, id: &str| {
        format!("  {name}:\n    from: every deployments\n    identified_by: {id}\n")
    };
    let text = format!(
        "ergo_spec: {SPEC}\nsubjects:\n{}{}{}{}requirements:\n  ra: {{subject: a, checks: {{c: it.x exists}}}}\n  rb: {{subject: b, checks: {{c: it.x exists}}}}\n  rc: {{subject: c, checks: {{c: it.x exists}}}}\n",
        subject("a", "its position"),
        subject("b", "its location"),
        subject("c", "its value"),
        subject("d", "its "),
    );
    assert_eq!(underlines(&mut editor, uri, &text), []);
    assert_eq!(
        labels(&mut editor, uri, 13, 23),
        ["location", "position", "value"]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_part_identified_by_a_form_is_underlined_because_a_part_takes_a_path() {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\nsubjects:\n  d:\n    from: every deployments\n    identified_by: id\n    has:\n      p:\n        from: approvals\n        identified_by: its position\n{REQUIREMENT}"
    );
    let found = underlines(&mut editor, "file:///work/part-id.ergo.yaml", &text);
    let starts: Vec<(u64, u64)> = found.iter().map(|(_, start, _)| *start).collect();
    assert_eq!(starts, [(8, 27)], "{found:?}");
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_part_offers_no_word_a_path_can_not_take() {
    let mut editor = Editor::started();
    let uri = "file:///work/part.ergo.yaml";
    editor.open(
        uri,
        &format!(
            "ergo_spec: {SPEC}\nsubjects:\n  d:\n    from: every deployments \n    identified_by: id \n    has:\n      p: approvals \n      q:\n        from: approvals \n        identified_by: id \n"
        ),
    );
    assert!(labels(&mut editor, uri, 3, 28).contains(&"whose".to_string()));
    assert_eq!(labels(&mut editor, uri, 4, 22), Vec::<String>::new());
    assert_eq!(labels(&mut editor, uri, 6, 19), Vec::<String>::new());
    assert_eq!(labels(&mut editor, uri, 8, 24), Vec::<String>::new());
    assert_eq!(labels(&mut editor, uri, 9, 26), Vec::<String>::new());
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn each_line_of_a_when_written_as_a_list_is_underlined_and_completed_as_a_when_line() {
    let mut editor = Editor::started();
    let uri = "file:///work/when.ergo.yaml";
    let text = format!(
        "ergo_spec: {SPEC}\ntests:\n  examples:\n    - name: a\n      input: {{}}\n      outcome: [compliant]\n      when: [d.x becomz 2, d.y ]\n    - name: b\n      input: {{}}\n      outcome: [compliant]\n      when:\n        - d.x becomes 2\n        - d.y becomz 3\n{BODY}"
    );
    let found = underlines(&mut editor, uri, &text);
    let starts: Vec<(u64, u64)> = found.iter().map(|(_, start, _)| *start).collect();
    assert_eq!(starts, [(6, 17), (6, 27), (12, 14)], "{found:?}");
    assert!(labels(&mut editor, uri, 6, 31).contains(&"becomes".to_string()));
    assert_eq!(editor.shut_down(), 0);
}

fn completion(editor: &mut Editor, uri: &str, line: u64, character: u64) -> Vec<Value> {
    let reply = editor.call(
        "textDocument/completion",
        json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": character}}),
    );
    assert!(reply.get("error").is_none(), "{reply}");
    reply["result"].as_array().cloned().unwrap_or_default()
}

fn labels(editor: &mut Editor, uri: &str, line: u64, character: u64) -> Vec<String> {
    completion(editor, uri, line, character)
        .iter()
        .map(|item| item["label"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn initialize_says_the_server_completes_words_and_asks_again_after_a_space() {
    let mut editor = Editor::start();
    let reply = editor.initialize();
    assert_eq!(
        reply["result"]["capabilities"]["completionProvider"]["triggerCharacters"],
        json!([" "])
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_words_the_parser_expected_where_it_stopped_are_offered_at_the_cursor() {
    let mut editor = Editor::started();
    let uri = "file:///work/age.ergo.yaml";
    editor.open(
        uri,
        &format!(
            "ergo_spec: {SPEC}\nrequirements:\n  r:\n    checks: {{age: it.age is at lest}}\n"
        ),
    );
    assert_eq!(labels(&mut editor, uri, 3, 31), ["least", "most"]);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_word_being_typed_in_the_middle_of_a_sentence_is_completed_in_place() {
    let mut editor = Editor::started();
    let uri = "file:///work/middle.ergo.yaml";
    editor.open(
        uri,
        &format!(
            "ergo_spec: {SPEC}\nrequirements:\n  r:\n    checks: {{age: it.age is at le 18}}\n"
        ),
    );
    let items = completion(&mut editor, uri, 3, 33);
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["label"], "least");
    assert_eq!(
        items[0]["textEdit"],
        json!({"range": {"start": {"line": 3, "character": 31}, "end": {"line": 3, "character": 33}}, "newText": "least"})
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_words_are_offered_at_the_end_of_a_line_after_a_space() {
    let mut editor = Editor::started();
    let uri = "file:///work/end.ergo.yaml";
    editor.open(uri, &with_checks("      age: x exists\n"));
    editor.change(uri, 2, &with_checks("      age: it.age is at \n"));
    assert_eq!(labels(&mut editor, uri, 4, 24), ["least", "most"]);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_words_are_offered_inside_quotes_after_escapes_an_accent_and_an_emoji() {
    let mut editor = Editor::started();
    let uri = "file:///work/quoted.ergo.yaml";
    editor.open(
        uri,
        &with_checks("      x: 'it.label is ''thé 🍵'' ignoring '\n"),
    );
    assert_eq!(labels(&mut editor, uri, 4, 42), ["case", "surrounding"]);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_words_are_offered_in_a_json_policy() {
    let mut editor = Editor::started();
    let uri = "file:///work/age.ergo.json";
    let text = format!(
        "{{\"ergo_spec\": \"{SPEC}\", \"requirements\": {{\"r\": {{\"checks\": {{\"age\": \"it.label is \\\"th\\u00e9 🍵\\\" ignoring \"}}}}}}}}"
    );
    editor.open(uri, &text);
    let cursor = text.find("ignoring ").unwrap() + 9;
    let character = text[..cursor].encode_utf16().count() as u64;
    assert_eq!(
        labels(&mut editor, uri, 0, character),
        ["case", "surrounding"]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn nothing_is_offered_outside_a_sentence() {
    let mut editor = Editor::started();
    let uri = "file:///work/deploy.ergo.yaml";
    editor.open(uri, &format!("description: it.age is at \n{}", policy()));
    assert_eq!(labels(&mut editor, uri, 0, 26), Vec::<String>::new());
    assert_eq!(labels(&mut editor, uri, 8, 16), Vec::<String>::new());
    assert_eq!(labels(&mut editor, uri, 10, 8), Vec::<String>::new());
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn nothing_is_offered_in_a_file_the_server_does_not_read() {
    let mut editor = Editor::started();
    let uri = "file:///work/notes.yaml";
    editor.open(
        uri,
        &format!(
            "ergo_spec: {SPEC}\nrequirements:\n  r:\n    checks: {{age: it.age is at lest}}\n"
        ),
    );
    assert_eq!(labels(&mut editor, uri, 3, 31), Vec::<String>::new());
    assert_eq!(
        labels(&mut editor, "file:///work/never-opened.ergo.yaml", 0, 0),
        Vec::<String>::new()
    );
    assert_eq!(editor.shut_down(), 0);
}

const PART_IS_A_PATH: &str = "a part is a path: \"whose\" and \"named by each of\" can't go in it";

#[test]
fn each_structure_problem_the_engine_gives_is_underlined_on_the_key_it_names() {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\npolicy tset: 1\nsubjects:\n  deployment:\n    from: deployments\n    identified_by: id\n    applies_to: x\nrequirements:\n  approved:\n    subject: deployment\n    checks:\n      has_approver: approver is a non-empty string\n      old:\n        op: eq\n        assert: x exists\n"
    );
    assert_eq!(
        underlines(&mut editor, "file:///work/fields.ergo.yaml", &text),
        [
            said("unknown field", (6, 4), (6, 17)),
            said("unknown field op", (12, 6), (12, 9)),
            said("unknown field", (1, 0), (1, 14)),
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_requirement_field_named_subjects_is_underlined_in_the_requirement_and_not_at_the_top() {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\nsubjects:\n  deployment:\n    from: deployments\n    identified_by: id\nrequirements:\n  approved:\n    subject: deployment\n    subjects: 1\n    checks:\n      has_approver: approver is a non-empty string\n"
    );
    assert_eq!(
        underlines(&mut editor, "file:///work/subjects.ergo.yaml", &text),
        [said("unknown field", (8, 4), (8, 15))]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_part_or_an_id_the_engine_refuses_is_underlined_on_its_key_once_for_every_requirement() {
    let mut editor = Editor::started();
    let text = format!(
        "ergo_spec: {SPEC}\nsubjects:\n  x:\n    from: every xs\n    identified_by: x.items named by k\n    has:\n      w: x.items whose k is 1\n      e: every x.items\n      d: distinct x.items\n      m: member of x\n      i: $input.x\n      n: x.items named by k\n      f:\n        from: every x.items\n        identified_by: distinct x.items\n  scans:\n    from: scans named by each of $params.k\n    identified_by: its position\nrequirements:\n  r:\n    subject: x\n    checks:\n      c: it.a exists\n  s:\n    subject: scans\n    checks:\n      c: it.a exists\n  t:\n    subject: x\n    checks:\n      c: it.b exists\n"
    );
    let from = format!("from: {PART_IS_A_PATH}");
    assert_eq!(
        underlines(&mut editor, "file:///work/parts.ergo.yaml", &text),
        [
            said(&from, (8, 6), (8, 25)),
            said(&from, (7, 6), (7, 22)),
            said(&from, (12, 6), (12, 7)),
            said(
                &format!("identified_by: {PART_IS_A_PATH}"),
                (12, 6),
                (12, 7)
            ),
            said(
                "from: a part reads inside its subject, so it can't start at $params or $input",
                (10, 6),
                (10, 17)
            ),
            said(&from, (9, 6), (9, 20)),
            said("from: unknown alias k", (11, 6), (11, 27)),
            said(&from, (6, 6), (6, 29)),
            said(
                "identified_by is a path, like \"id\" or \"build.number\", or \"its location\", \"its position\" or \"its value\"",
                (4, 4),
                (4, 37)
            ),
            said(
                "not allowed with \"named by each of\": the key is the id",
                (17, 4),
                (17, 31)
            ),
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_structure_problem_in_json_is_underlined_on_the_member_it_names() {
    let mut editor = Editor::started();
    let text = format!(
        "{{\n  \"ergo_spec\": \"{SPEC}\",\n  \"policy tset\": 1,\n  \"subjects\": {{\"d\": {{\"from\": \"every ds\", \"identified_by\": \"id\", \"of\": 1}}}},\n  \"requirements\": {{\"r\": {{\"subject\": \"d\", \"checks\": {{\"c\": \"it.a exists\"}}}}}}\n}}\n"
    );
    assert_eq!(
        underlines(&mut editor, "file:///work/fields.ergo.json", &text),
        [
            said("unknown field", (3, 64), (3, 71)),
            said("unknown field", (2, 2), (2, 18)),
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_structure_problem_about_a_key_that_is_not_written_is_underlined_on_the_nearest_key_with_its_name()
 {
    let mut editor = Editor::started();
    let text = "subjects:\n  d:\n    from: every ds\n    identified_by: id\nrequirements:\n  r:\n    subject: d\n";
    assert_eq!(
        underlines(&mut editor, "file:///work/missing.ergo.yaml", text),
        [
            said(
                "checks: missing: write at least one check, a name and then a sentence",
                (5, 2),
                (5, 3)
            ),
            said(
                &format!("policy ergo_spec: missing: write the spec version, like \"{SPEC}\""),
                (0, 0),
                (0, 9)
            ),
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_policy_with_no_requirements_is_underlined_on_its_first_line() {
    let mut editor = Editor::started();
    let text = format!("ergo_spec: {SPEC}\n");
    assert_eq!(
        underlines(&mut editor, "file:///work/empty.ergo.yaml", &text),
        [said(
            "requirements: missing: write at least one requirement, with its subject and its checks",
            (0, 0),
            (0, 11 + SPEC.len() as u64)
        )]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_structure_problem_that_gets_fixed_has_its_underline_cleared() {
    let mut editor = Editor::started();
    let uri = "file:///work/fixed-field.ergo.yaml";
    let text = policy().replace(
        "    identified_by: id\n",
        "    identified_by: id\n    of: x\n",
    );
    assert_eq!(
        underlines(&mut editor, uri, &text),
        [said("unknown field", (5, 4), (5, 9))]
    );
    editor.change(uri, 2, &policy());
    assert_eq!(editor.diagnostics(uri), Vec::<Value>::new());
    assert_eq!(editor.shut_down(), 0);
}

fn complete_policy(lines: &str) -> String {
    format!(
        "ergo_spec: {SPEC}\nsubjects:\n  d:\n    from: every ds\n    identified_by: id\nrequirements:\n  r:\n    subject: d\n    checks:\n      c: it.a exists\n{lines}"
    )
}

#[test]
fn the_keys_a_requirement_can_still_take_are_offered_where_a_key_is_typed() {
    let mut editor = Editor::started();
    let uri = "file:///work/keys.ergo.yaml";
    editor.open(uri, &complete_policy("    re"));
    let items = completion(&mut editor, uri, 10, 6);
    let labels: Vec<&str> = items
        .iter()
        .map(|item| item["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["description", "meta", "min_subjects", "require"]);
    assert_eq!(items[3]["kind"], 10);
    assert_eq!(
        items[3]["textEdit"],
        json!({"range": {"start": {"line": 10, "character": 4}, "end": {"line": 10, "character": 6}}, "newText": "require"})
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_keys_of_the_policy_a_subject_and_a_check_are_offered_on_an_empty_line() {
    let mut editor = Editor::started();
    let uri = "file:///work/places.ergo.yaml";
    editor.open(uri, &complete_policy(""));
    assert_eq!(
        labels(&mut editor, uri, 10, 0),
        ["description", "meta", "tests"]
    );
    editor.change(
        uri,
        2,
        &complete_policy("").replace("identified_by: id\n", "identified_by: id\n    \n"),
    );
    assert_eq!(labels(&mut editor, uri, 5, 4), ["description", "has"]);
    editor.change(uri, 3, &complete_policy("      e:\n        \n"));
    assert_eq!(
        labels(&mut editor, uri, 11, 8),
        ["any_of", "assert", "description", "for", "meta"]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_values_the_schema_lists_are_offered_after_their_key() {
    let mut editor = Editor::started();
    let uri = "file:///work/values.ergo.yaml";
    editor.open(uri, &complete_policy("    require: \n"));
    assert_eq!(labels(&mut editor, uri, 10, 13), ["every", "some"]);
    editor.change(
        uri,
        2,
        &complete_policy("").replace(&format!("ergo_spec: {SPEC}"), "ergo_spec: "),
    );
    assert_eq!(labels(&mut editor, uri, 0, 11), [SPEC]);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn no_key_is_offered_where_the_schema_names_none_or_the_place_of_the_key_can_not_be_told() {
    let mut editor = Editor::started();
    let uri = "file:///work/free.ergo.yaml";
    editor.open(uri, &complete_policy("      \n"));
    assert_eq!(labels(&mut editor, uri, 10, 6), Vec::<String>::new());
    editor.change(uri, 2, &complete_policy("    meta:\n      \n"));
    assert_eq!(labels(&mut editor, uri, 11, 6), Vec::<String>::new());
    editor.change(uri, 3, &complete_policy("    \nx: [1\n"));
    assert_eq!(labels(&mut editor, uri, 10, 4), Vec::<String>::new());
    assert_eq!(editor.shut_down(), 0);
}

fn hover(editor: &mut Editor, uri: &str, line: u64, character: u64) -> Value {
    let reply = editor.call(
        "textDocument/hover",
        json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": character}}),
    );
    assert!(reply.get("error").is_none(), "{reply}");
    reply["result"].clone()
}

const HOVER_POLICY: &str = "ergo_spec: v9.99-dev\nsubjects:\n  d:\n    from: deployments\n    identified_by: id\nrequirements:\n  r:\n    subject: d\n    require: every\n    checks:\n      c: approver is a non-empty string\n";

#[test]
fn initialize_says_the_server_hovers() {
    let mut editor = Editor::start();
    let reply = editor.initialize();
    assert_eq!(reply["result"]["capabilities"]["hoverProvider"], true);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn hovering_a_top_level_key_says_what_the_schema_says_of_it() {
    let mut editor = Editor::started();
    let uri = "file:///policy.ergo.yaml";
    editor.open(uri, HOVER_POLICY);
    let found = hover(&mut editor, uri, 0, 3);
    assert_eq!(found["contents"]["kind"], "markdown");
    let text = found["contents"]["value"].as_str().unwrap();
    assert!(
        text.starts_with("The version of the spec the policy is written for."),
        "{text}"
    );
    assert_eq!(
        found["range"],
        json!({"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 9}})
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn hovering_a_key_of_a_requirement_says_its_description_and_type() {
    let mut editor = Editor::started();
    let uri = "file:///policy.ergo.yaml";
    editor.open(uri, HOVER_POLICY);
    let found = hover(&mut editor, uri, 7, 6);
    assert_eq!(
        found["contents"]["value"],
        "The name of an entry in subjects.\n\nType: `string`"
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn hovering_a_value_from_a_list_says_the_allowed_values() {
    let mut editor = Editor::started();
    let uri = "file:///policy.ergo.yaml";
    editor.open(uri, HOVER_POLICY);
    let found = hover(&mut editor, uri, 8, 17);
    assert_eq!(
        found["contents"]["value"],
        "Whether every subject in scope must pass the checks, or some. Without it, every.\n\nAllowed values: `every`, `some`"
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn hovering_a_file_for_another_spec_version_still_says_what_the_schema_says() {
    let mut editor = Editor::started();
    let uri = "file:///policy.ergo.yaml";
    editor.open(uri, HOVER_POLICY);
    let found = hover(&mut editor, uri, 0, 14);
    assert!(
        found["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("Allowed values:"),
        "{found}"
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn hovering_a_sentence_a_name_blank_space_or_json_gets_null() {
    let mut editor = Editor::started();
    let uri = "file:///policy.ergo.yaml";
    editor.open(uri, HOVER_POLICY);
    for (line, character) in [(10, 20), (9, 0), (40, 0)] {
        assert_eq!(hover(&mut editor, uri, line, character), Value::Null);
    }
    let json = "file:///policy.ergo.json";
    editor.open(json, "{\"ergo_spec\": \"v9.99-dev\"}");
    assert_eq!(hover(&mut editor, json, 0, 4), Value::Null);
    assert_eq!(hover(&mut editor, "file:///other.txt", 0, 0), Value::Null);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn hovering_a_name_the_policy_chooses_gets_null_even_when_it_is_a_key_name() {
    let mut editor = Editor::started();
    let uri = "file:///policy.ergo.yaml";
    let policy = "subjects:\n  require:\n    from: items\nrequirements:\n  r:\n    subject: require\n    require: every\n    checks:\n      c: approver is a non-empty string\n";
    editor.open(uri, policy);
    for (line, character) in [(1, 4), (4, 3), (8, 7)] {
        assert_eq!(hover(&mut editor, uri, line, character), Value::Null);
    }
    assert!(hover(&mut editor, uri, 5, 6)["contents"]["value"].is_string());
    assert_eq!(editor.shut_down(), 0);
}

const LEGEND: [&str; 6] = [
    "keyword",
    "variable",
    "property",
    "parameter",
    "number",
    "string",
];

fn colours(editor: &mut Editor, uri: &str) -> Vec<(u64, u64, u64, String)> {
    let reply = editor.call(
        "textDocument/semanticTokens/full",
        json!({"textDocument": {"uri": uri}}),
    );
    assert!(reply.get("error").is_none(), "{reply}");
    let data: Vec<u64> = reply["result"]["data"]
        .as_array()
        .unwrap_or_else(|| panic!("{reply}"))
        .iter()
        .map(|n| n.as_u64().unwrap())
        .collect();
    assert_eq!(data.len() % 5, 0, "{data:?}");
    let (mut line, mut character) = (0, 0);
    data.chunks(5)
        .map(|token| {
            if token[0] > 0 {
                character = 0;
            }
            line += token[0];
            character += token[1];
            assert_eq!(token[4], 0, "{data:?}");
            (
                line,
                character,
                token[2],
                LEGEND[token[3] as usize].to_string(),
            )
        })
        .collect()
}

fn on_line(found: &[(u64, u64, u64, String)], line: u64) -> Vec<(u64, u64, &str)> {
    found
        .iter()
        .filter(|token| token.0 == line)
        .map(|(_, character, length, kind)| (*character, *length, kind.as_str()))
        .collect()
}

#[test]
fn initialize_says_the_server_colours_sentences_with_a_legend_of_standard_token_types() {
    let mut editor = Editor::start();
    let reply = editor.initialize();
    assert_eq!(
        reply["result"]["capabilities"]["semanticTokensProvider"],
        json!({"legend": {"tokenTypes": LEGEND, "tokenModifiers": []}, "full": true})
    );
    assert_eq!(editor.shut_down(), 0);
}

const COLOURED_POLICY: &str = "ergo_spec: v9.99-dev
subjects:
  d:
    from: deployments
    identified_by: id
requirements:
  r:
    subject: d
    checks:
      named: approver is \"ann\"
      walked:
        for: every approvals as p
        assert: p.by is at least $params.min
      flag: ok is true
      gone: note is null
      many: count of approvals is at least 2
";

#[test]
fn each_word_of_a_sentence_gets_the_token_type_of_its_class_and_nothing_else_is_coloured() {
    let mut editor = Editor::started();
    let uri = "file:///work/colours.ergo.yaml";
    editor.open(uri, COLOURED_POLICY);
    let found = colours(&mut editor, uri);
    let lines: Vec<u64> = found.iter().map(|token| token.0).collect();
    assert!(
        lines
            .iter()
            .all(|line| [3, 4, 9, 11, 12, 13, 14, 15].contains(line)),
        "{found:?}"
    );
    assert_eq!(on_line(&found, 3), [(10, 11, "variable")]);
    assert_eq!(on_line(&found, 4), [(19, 2, "variable")]);
    assert_eq!(
        on_line(&found, 9),
        [(13, 8, "variable"), (22, 2, "keyword"), (25, 5, "string")]
    );
    assert_eq!(
        on_line(&found, 11),
        [
            (13, 5, "keyword"),
            (19, 9, "variable"),
            (29, 2, "keyword"),
            (32, 1, "variable")
        ]
    );
    assert_eq!(
        on_line(&found, 12),
        [
            (16, 1, "variable"),
            (18, 2, "property"),
            (21, 2, "keyword"),
            (24, 2, "keyword"),
            (27, 5, "keyword"),
            (33, 7, "parameter"),
            (41, 3, "property")
        ]
    );
    assert_eq!(
        on_line(&found, 13),
        [(12, 2, "variable"), (15, 2, "keyword"), (18, 4, "keyword")]
    );
    assert_eq!(
        on_line(&found, 14),
        [(12, 4, "variable"), (17, 2, "keyword"), (20, 4, "keyword")]
    );
    assert_eq!(
        on_line(&found, 15),
        [
            (12, 5, "keyword"),
            (18, 2, "keyword"),
            (21, 9, "variable"),
            (31, 2, "keyword"),
            (34, 2, "keyword"),
            (37, 5, "keyword"),
            (43, 1, "number")
        ]
    );
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn the_words_of_a_quoted_folded_or_multi_line_sentence_are_coloured_where_they_are_written() {
    let mut editor = Editor::started();
    let uri = "file:///work/written.ergo.yaml";
    let text = "requirements:
  r:
    subject: d
    checks:
      tea🍵: \"\\x61ge is \\\"🍵\\\"\"
      single: 'name is ''a'''
      folded: >-
        count of xs is
        at least 2
      plain: count of xs   
        is at least 2
      joined: \"x is \\
        1\"
      split: \"x is \\\"a
        b\\\"\"
";
    editor.open(uri, text);
    let found = colours(&mut editor, uri);
    assert_eq!(
        on_line(&found, 4),
        [(14, 6, "variable"), (21, 2, "keyword"), (24, 6, "string")]
    );
    assert_eq!(
        on_line(&found, 5),
        [(15, 4, "variable"), (20, 2, "keyword"), (23, 5, "string")]
    );
    assert_eq!(
        on_line(&found, 7),
        [
            (8, 5, "keyword"),
            (14, 2, "keyword"),
            (17, 2, "variable"),
            (20, 2, "keyword")
        ]
    );
    assert_eq!(
        on_line(&found, 8),
        [(8, 2, "keyword"), (11, 5, "keyword"), (17, 1, "number")]
    );
    assert_eq!(
        on_line(&found, 9),
        [(13, 5, "keyword"), (19, 2, "keyword"), (22, 2, "variable")]
    );
    assert_eq!(
        on_line(&found, 10),
        [
            (8, 2, "keyword"),
            (11, 2, "keyword"),
            (14, 5, "keyword"),
            (20, 1, "number")
        ]
    );
    assert_eq!(
        on_line(&found, 11),
        [(15, 1, "variable"), (17, 2, "keyword")]
    );
    assert_eq!(on_line(&found, 12), [(8, 1, "number")]);
    assert_eq!(
        on_line(&found, 13),
        [(14, 1, "variable"), (16, 2, "keyword")]
    );
    assert_eq!(on_line(&found, 14), []);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn a_sentence_that_does_not_read_gets_no_colours_and_the_others_keep_theirs() {
    let mut editor = Editor::started();
    let uri = "file:///work/broken.ergo.yaml";
    let text = "requirements:\n  r:\n    subject: d\n    checks:\n      broken: it.age is at lest\n      fine: age is 1\n";
    editor.open(uri, text);
    let found = colours(&mut editor, uri);
    assert_eq!(on_line(&found, 4), []);
    assert_eq!(
        on_line(&found, 5),
        [(12, 3, "variable"), (16, 2, "keyword"), (19, 1, "number")]
    );
    editor.change(uri, 2, &text.replace("lest", "least 1"));
    assert_eq!(colours(&mut editor, uri).len(), 9);
    assert_eq!(editor.shut_down(), 0);
}

#[test]
fn an_empty_file_broken_yaml_json_a_file_that_is_not_a_policy_and_a_closed_file_get_no_colours() {
    let mut editor = Editor::started();
    let yaml = "file:///work/policy.ergo.yaml";
    for text in ["", BROKEN_YAML, "a: [1, 2]\n", "- x is 1\n"] {
        editor.open(yaml, text);
        assert_eq!(colours(&mut editor, yaml), [], "{text:?}");
    }
    editor.open(yaml, COLOURED_POLICY);
    assert!(!colours(&mut editor, yaml).is_empty());
    editor.close(yaml);
    assert_eq!(colours(&mut editor, yaml), []);
    let json = "file:///work/policy.ergo.json";
    editor.open(
        json,
        "{\"requirements\": {\"r\": {\"subject\": \"d\", \"checks\": {\"c\": \"x is 1\"}}}}",
    );
    assert_eq!(colours(&mut editor, json), []);
    assert_eq!(colours(&mut editor, "file:///work/never.ergo.yaml"), []);
    editor.open("file:///work/notes.txt", COLOURED_POLICY);
    assert_eq!(colours(&mut editor, "file:///work/notes.txt"), []);
    assert_eq!(editor.shut_down(), 0);
}
