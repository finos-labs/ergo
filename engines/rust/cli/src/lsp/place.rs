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

pub fn position(_text: &str, _byte: usize) -> Position {
    Position {
        line: 0,
        character: 0,
    }
}

pub fn byte_of_char(_text: &str, _index: usize) -> usize {
    0
}

pub fn byte_of_line_column(_text: &str, _line: usize, _column: usize) -> usize {
    0
}

pub fn line_end(_text: &str, _byte: usize) -> usize {
    0
}

pub fn range(text: &str, start: usize, end: usize) -> Range {
    Range {
        start: position(text, start),
        end: position(text, end),
    }
}

#[cfg(test)]
mod tests;
