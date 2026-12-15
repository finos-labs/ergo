use serde_json::Value;
use std::io::{self, BufRead, Read, Write};

const LINE_LIMIT: u64 = 8192;

#[derive(Debug, PartialEq, Eq)]
pub enum Frame {
    Body(Vec<u8>),
    NoLength,
    End,
}

pub fn read(reader: &mut impl BufRead) -> io::Result<Frame> {
    let mut length = None;
    let mut wrong = false;
    loop {
        let mut line = Vec::new();
        let count = reader
            .by_ref()
            .take(LINE_LIMIT)
            .read_until(b'\n', &mut line)?;
        if count == 0 {
            return Ok(Frame::End);
        }
        let ended = line.ends_with(b"\n");
        if !ended && (count as u64) < LINE_LIMIT {
            return Ok(Frame::End);
        }
        let text = line
            .strip_suffix(b"\n")
            .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
            .unwrap_or(&line);
        if ended && text.is_empty() {
            break;
        }
        let Some((name, value)) = std::str::from_utf8(text)
            .ok()
            .and_then(|t| t.split_once(':'))
        else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            match value.trim().parse::<usize>() {
                Ok(n) => length = Some(n),
                Err(_) => wrong = true,
            }
        }
    }
    let Some(length) = length.filter(|_| !wrong) else {
        return Ok(Frame::NoLength);
    };
    let mut body = Vec::new();
    reader.take(length as u64).read_to_end(&mut body)?;
    if body.len() < length {
        return Ok(Frame::End);
    }
    Ok(Frame::Body(body))
}

pub fn write(writer: &mut impl Write, message: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(message)?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()
}

#[cfg(test)]
mod tests;
