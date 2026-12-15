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

pub struct Lines<'a> {
    text: &'a str,
    chars: Vec<usize>,
    units: Vec<usize>,
    starts: Vec<usize>,
}

fn breaks_after(previous: Option<char>, next: Option<char>) -> bool {
    previous == Some('\n') || (previous == Some('\r') && next != Some('\n'))
}

impl<'a> Lines<'a> {
    pub fn new(text: &'a str) -> Lines<'a> {
        let mut lines = Lines {
            text,
            chars: Vec::new(),
            units: Vec::new(),
            starts: vec![0],
        };
        let mut units = 0;
        let mut previous = None;
        for (at, c) in text.char_indices() {
            if breaks_after(previous, Some(c)) {
                lines.starts.push(lines.chars.len());
            }
            lines.chars.push(at);
            lines.units.push(units);
            units += c.len_utf16();
            previous = Some(c);
        }
        if breaks_after(previous, None) {
            lines.starts.push(lines.chars.len());
        }
        lines.chars.push(text.len());
        lines.units.push(units);
        lines
    }

    pub fn text(&self) -> &'a str {
        self.text
    }

    pub fn char_of(&self, byte: usize) -> usize {
        self.chars.partition_point(|&at| at <= byte) - 1
    }

    pub fn position(&self, byte: usize) -> Position {
        let index = self.char_of(byte);
        let line = self.starts.partition_point(|&start| start <= index) - 1;
        Position {
            line: line as u32,
            character: (self.units[index] - self.units[self.starts[line]]) as u32,
        }
    }

    pub fn byte_of_char(&self, index: usize) -> usize {
        self.chars[index.min(self.chars.len() - 1)]
    }

    pub fn byte_of(&self, position: Position) -> usize {
        let Some(&first) = self.starts.get(position.line as usize) else {
            return self.text.len();
        };
        let start = self.chars[first];
        let end = line_end(self.text, start);
        let mut units = 0;
        for (at, c) in self.text[start..end].char_indices() {
            units += c.len_utf16() as u32;
            if units > position.character {
                return start + at;
            }
        }
        end
    }

    pub fn range(&self, start: usize, end: usize) -> Range {
        Range {
            start: self.position(start),
            end: self.position(end),
        }
    }

    pub fn char_range(&self, start: usize, end: usize) -> Range {
        self.range(self.byte_of_char(start), self.byte_of_char(end))
    }

    pub fn rest_of_line(&self, start: usize) -> Range {
        self.range(start, line_end(self.text, start))
    }
}

#[cfg(test)]
mod tests;
