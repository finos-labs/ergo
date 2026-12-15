use super::{Frame, read, write};
use serde_json::json;
use std::io::{BufReader, Cursor};

fn frames(bytes: &[u8]) -> Vec<Frame> {
    let mut reader = BufReader::new(Cursor::new(bytes.to_vec()));
    let mut found = Vec::new();
    loop {
        let frame = read(&mut reader).unwrap();
        let end = frame == Frame::End;
        found.push(frame);
        if end {
            return found;
        }
    }
}

fn body(text: &str) -> Frame {
    Frame::Body(text.as_bytes().to_vec())
}

#[test]
fn reads_the_body_its_content_length_says() {
    assert_eq!(
        frames(b"Content-Length: 2\r\n\r\n{}"),
        [body("{}"), Frame::End]
    );
}

#[test]
fn reads_messages_one_after_the_other() {
    assert_eq!(
        frames(b"Content-Length: 2\r\n\r\n{}Content-Length: 4\r\n\r\nnull"),
        [body("{}"), body("null"), Frame::End]
    );
}

#[test]
fn reads_header_names_in_any_case_and_skips_content_type() {
    assert_eq!(
        frames(
            b"content-length: 2\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n[]"
        ),
        [body("[]"), Frame::End]
    );
}

#[test]
fn reads_headers_ended_by_a_bare_line_feed() {
    assert_eq!(frames(b"Content-Length: 2\n\n{}"), [body("{}"), Frame::End]);
}

#[test]
fn a_header_block_without_a_content_length_is_skipped() {
    assert_eq!(
        frames(b"this is no header\r\n\r\nContent-Length: 2\r\n\r\n{}"),
        [Frame::NoLength, body("{}"), Frame::End]
    );
}

#[test]
fn a_content_length_that_is_not_a_number_is_skipped() {
    assert_eq!(
        frames(b"Content-Length: two\r\n\r\nContent-Length: 2\r\n\r\n{}"),
        [Frame::NoLength, body("{}"), Frame::End]
    );
}

#[test]
fn input_that_ends_inside_a_header_or_a_body_is_the_end() {
    assert_eq!(frames(b""), [Frame::End]);
    assert_eq!(frames(b"Content-Length: 2\r\n"), [Frame::End]);
    assert_eq!(frames(b"Content-Length: 9\r\n\r\n{}"), [Frame::End]);
}

#[test]
fn a_huge_content_length_with_a_short_body_is_the_end() {
    assert_eq!(
        frames(b"Content-Length: 18446744073709551615\r\n\r\n{}"),
        [Frame::End]
    );
}

#[test]
fn a_header_line_that_never_ends_is_skipped_in_pieces() {
    let mut bytes = vec![b'x'; 100_000];
    bytes.extend(b"\r\n\r\nContent-Length: 2\r\n\r\n{}");
    let found = frames(&bytes);
    assert_eq!(found.last(), Some(&Frame::End));
    assert_eq!(found[found.len() - 2], body("{}"));
    assert!(
        found[..found.len() - 2]
            .iter()
            .all(|f| *f == Frame::NoLength)
    );
}

#[test]
fn writes_the_length_of_the_body_in_bytes() {
    let mut out = Vec::new();
    write(&mut out, &json!({"m": "thé 🍵"})).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text, "Content-Length: 17\r\n\r\n{\"m\":\"thé 🍵\"}");
}
