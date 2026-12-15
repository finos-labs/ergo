use serde_json::Value;
use std::io::{self, BufRead, Read, Write};

const LINE_LIMIT: u64 = 8192;

#[derive(Debug, PartialEq, Eq)]
pub enum Frame {
    Body(Vec<u8>),
    NoLength,
    End,
}

enum Line {
    Header(Vec<u8>),
    Blank,
    End,
}

#[derive(Clone, Copy)]
enum Length {
    Missing,
    Given(usize),
    Wrong,
}

pub fn read(reader: &mut impl BufRead) -> io::Result<Frame> {
    let mut length = Length::Missing;
    loop {
        match line(reader)? {
            Line::End => return Ok(Frame::End),
            Line::Blank => break,
            Line::Header(header) => match (length, content_length(&header)) {
                (Length::Wrong, _) | (_, None) => {}
                (_, Some(Ok(n))) => length = Length::Given(n),
                (_, Some(Err(()))) => length = Length::Wrong,
            },
        }
    }
    let Length::Given(length) = length else {
        return Ok(Frame::NoLength);
    };
    let mut body = Vec::new();
    reader.take(length as u64).read_to_end(&mut body)?;
    Ok(if body.len() < length {
        Frame::End
    } else {
        Frame::Body(body)
    })
}

fn line(reader: &mut impl BufRead) -> io::Result<Line> {
    let mut line = Vec::new();
    let count = reader
        .by_ref()
        .take(LINE_LIMIT)
        .read_until(b'\n', &mut line)?;
    let Some(text) = line.strip_suffix(b"\n") else {
        return Ok(if (count as u64) < LINE_LIMIT {
            Line::End
        } else {
            Line::Header(line)
        });
    };
    let text = text.strip_suffix(b"\r").unwrap_or(text);
    Ok(if text.is_empty() {
        Line::Blank
    } else {
        Line::Header(text.to_vec())
    })
}

fn content_length(header: &[u8]) -> Option<Result<usize, ()>> {
    let (name, value) = std::str::from_utf8(header).ok()?.split_once(':')?;
    name.trim()
        .eq_ignore_ascii_case("content-length")
        .then(|| value.trim().parse().map_err(|_| ()))
}

pub fn write(writer: &mut impl Write, message: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(message)?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()
}

#[cfg(test)]
mod tests;
