use super::{Start, serve, start};
use serde_json::{Value, json};
use std::io::Cursor;

fn arguments(given: &[&str]) -> Vec<String> {
    given.iter().map(|a| a.to_string()).collect()
}

fn framed(messages: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for message in messages {
        let body = serde_json::to_vec(message).unwrap();
        bytes.extend(format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes());
        bytes.extend(body);
    }
    bytes
}

fn run(input: Vec<u8>) -> (u8, String, String) {
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let code = serve(&mut Cursor::new(input), &mut output, &mut log);
    (
        code,
        String::from_utf8(output).unwrap(),
        String::from_utf8(log).unwrap(),
    )
}

#[test]
fn lsp_serves_with_no_argument_or_with_the_stdio_flag_editors_pass() {
    assert_eq!(start(&arguments(&[])), Ok(Start::Serve));
    assert_eq!(start(&arguments(&["--stdio"])), Ok(Start::Serve));
}

#[test]
fn lsp_with_help_prints_the_usage() {
    assert_eq!(start(&arguments(&["--help"])), Ok(Start::Help));
    assert_eq!(start(&arguments(&["--stdio", "-h"])), Ok(Start::Help));
}

#[test]
fn lsp_refuses_any_other_argument() {
    assert_eq!(
        start(&arguments(&["--port", "1"])),
        Err("lsp takes no argument but --stdio: '--port'".to_string())
    );
}

#[test]
fn serving_writes_only_framed_replies_on_the_output_and_ends_with_code_0_after_shutdown_and_exit() {
    let (code, output, log) = run(framed(&[
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "shutdown"}),
        json!({"jsonrpc": "2.0", "method": "exit"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "shutdown"}),
    ]));
    assert_eq!(code, 0);
    assert_eq!(log, "");
    let shutdown = r#"{"id":2,"jsonrpc":"2.0","result":null}"#;
    assert!(output.ends_with(&format!("\r\n\r\n{shutdown}")), "{output}");
    assert_eq!(output.matches("Content-Length: ").count(), 2, "{output}");
}

#[test]
fn serving_logs_a_message_without_a_length_and_goes_on() {
    let mut input = b"no header here\r\n\r\n".to_vec();
    input.extend(framed(&[json!({"jsonrpc": "2.0", "method": "exit"})]));
    let (code, output, log) = run(input);
    assert_eq!(code, 1);
    assert_eq!(output, "");
    assert_eq!(
        log,
        "ergo lsp: skipped a message without a Content-Length header\n"
    );
}

#[test]
fn serving_ends_with_code_1_when_the_input_ends_before_shutdown() {
    assert_eq!(run(Vec::new()).0, 1);
}
