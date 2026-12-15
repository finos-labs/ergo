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

pub fn byte_of_char(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

pub fn byte_of_line_column(text: &str, line: usize, column: usize) -> usize {
    let start: usize = text
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum();
    let end = text[start..].find('\n').map_or(text.len(), |at| start + at);
    floor(text, (start + column.saturating_sub(1)).min(end))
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

#[cfg(test)]
mod tests;
