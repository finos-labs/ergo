#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: u32,
    pub character: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

pub fn position(text: &str, byte: usize) -> Position {
    let byte = floor(text, byte);
    let bytes = text.as_bytes();
    let (mut line, mut start) = (0, 0);
    for (at, b) in bytes[..byte].iter().enumerate() {
        let ends_line = *b == b'\n' || (*b == b'\r' && bytes.get(at + 1) != Some(&b'\n'));
        if ends_line {
            line += 1;
            start = at + 1;
        }
    }
    Position {
        line,
        character: text[start..byte].encode_utf16().count() as u32,
    }
}

pub fn byte_of(text: &str, position: Position) -> usize {
    let mut start = 0;
    for _ in 0..position.line {
        let Some(at) = text[start..].find(['\r', '\n']) else {
            return text.len();
        };
        let ends = start + at;
        start = if text[ends..].starts_with("\r\n") {
            ends + 2
        } else {
            ends + 1
        };
    }
    let end = line_end(text, start);
    let mut units = 0;
    for (at, c) in text[start..end].char_indices() {
        units += c.len_utf16() as u32;
        if units > position.character {
            return start + at;
        }
    }
    end
}

pub fn byte_of_char(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

pub fn char_range(text: &str, start: usize, end: usize) -> Range {
    range(text, byte_of_char(text, start), byte_of_char(text, end))
}

pub fn rest_of_line(text: &str, start: usize) -> Range {
    range(text, start, line_end(text, start))
}

pub fn line_end(text: &str, byte: usize) -> usize {
    let byte = floor(text, byte);
    text[byte..]
        .find(['\r', '\n'])
        .map_or(text.len(), |at| byte + at)
}

fn floor(text: &str, byte: usize) -> usize {
    let mut byte = byte.min(text.len());
    while !text.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}

pub fn range(text: &str, start: usize, end: usize) -> Range {
    Range {
        start: position(text, start),
        end: position(text, end),
    }
}

pub struct Lines<'a> {
    text: &'a str,
}

impl<'a> Lines<'a> {
    pub fn new(text: &'a str) -> Lines<'a> {
        Lines { text }
    }

    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn position(&self, _byte: usize) -> Position {
        Position {
            line: 0,
            character: 0,
        }
    }

    pub fn byte_of_char(&self, _index: usize) -> usize {
        0
    }

    pub fn range(&self, start: usize, end: usize) -> Range {
        Range {
            start: self.position(start),
            end: self.position(end),
        }
    }
}

#[cfg(test)]
mod tests;
