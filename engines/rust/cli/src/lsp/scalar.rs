#[derive(Debug, Default, PartialEq, Eq)]
pub struct Decoded {
    pub text: String,
    pub at: Vec<usize>,
    pub ends: Vec<usize>,
}

impl Decoded {
    fn push(&mut self, c: char, at: usize, end: usize) {
        self.text.push(c);
        self.at.push(at);
        self.ends.push(end);
    }

    fn drop_trailing_spaces(&mut self) {
        while self.text.ends_with([' ', '\t']) {
            self.text.pop();
            self.at.pop();
            self.ends.pop();
        }
    }
}

pub fn decoded(raw: &str) -> Option<Decoded> {
    let mut out = Decoded::default();
    let end = match raw.chars().next() {
        Some('"') => double(raw, &mut out)?,
        Some('\'') => single(raw, &mut out)?,
        Some('|') => block(raw, false, &mut out)?,
        Some('>') => block(raw, true, &mut out)?,
        _ => plain(raw, &mut out),
    };
    out.at.push(end);
    Some(out)
}

fn next(raw: &str, at: usize) -> Option<char> {
    raw.get(at..)?.chars().next()
}

fn is_break(c: char) -> bool {
    c == '\n' || c == '\r'
}

fn after_break(raw: &str, at: usize) -> usize {
    if raw[at..].starts_with("\r\n") {
        at + 2
    } else {
        at + 1
    }
}

fn after_spaces(raw: &str, mut at: usize) -> usize {
    while next(raw, at).is_some_and(|c| c == ' ' || c == '\t') {
        at += 1;
    }
    at
}

fn fold(raw: &str, at: usize, out: &mut Decoded) -> usize {
    out.drop_trailing_spaces();
    let mut breaks = vec![at];
    let mut at = after_spaces(raw, after_break(raw, at));
    while next(raw, at).is_some_and(is_break) {
        breaks.push(at);
        at = after_spaces(raw, after_break(raw, at));
    }
    match breaks.as_slice() {
        [one] => out.push(' ', *one, at),
        [_, empty @ ..] => empty.iter().for_each(|&from| out.push('\n', from, at)),
        [] => {}
    }
    at
}

fn plain(raw: &str, out: &mut Decoded) -> usize {
    let mut at = 0;
    while let Some(c) = next(raw, at) {
        if is_break(c) {
            at = fold(raw, at, out);
        } else {
            out.push(c, at, at + c.len_utf8());
            at += c.len_utf8();
        }
    }
    raw.len()
}

fn single(raw: &str, out: &mut Decoded) -> Option<usize> {
    let mut at = 1;
    loop {
        let c = next(raw, at)?;
        match c {
            '\'' if next(raw, at + 1) == Some('\'') => {
                out.push('\'', at, at + 2);
                at += 2;
            }
            '\'' => return Some(at),
            _ if is_break(c) => at = fold(raw, at, out),
            _ => {
                out.push(c, at, at + c.len_utf8());
                at += c.len_utf8();
            }
        }
    }
}

fn double(raw: &str, out: &mut Decoded) -> Option<usize> {
    let mut at = 1;
    loop {
        let c = next(raw, at)?;
        match c {
            '"' => return Some(at),
            '\\' => at = escape(raw, at, out)?,
            _ if is_break(c) => at = fold(raw, at, out),
            _ => {
                out.push(c, at, at + c.len_utf8());
                at += c.len_utf8();
            }
        }
    }
}

fn escape(raw: &str, at: usize, out: &mut Decoded) -> Option<usize> {
    let e = next(raw, at + 1)?;
    if is_break(e) {
        return Some(after_spaces(raw, after_break(raw, at + 1)));
    }
    let digits = match e {
        'x' => 2,
        'u' => 4,
        'U' => 8,
        _ => {
            let end = at + 1 + e.len_utf8();
            out.push(simple(e)?, at, end);
            return Some(end);
        }
    };
    let code = hex(raw, at + 2, digits)?;
    let end = at + 2 + digits;
    if (0xD800..0xDC00).contains(&code) {
        let low = raw[end..]
            .strip_prefix("\\u")
            .and_then(|_| hex(raw, end + 2, 4))
            .filter(|low| (0xDC00..0xE000).contains(low))?;
        out.push(
            char::from_u32(0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00))?,
            at,
            end + 6,
        );
        return Some(end + 6);
    }
    out.push(char::from_u32(code)?, at, end);
    Some(end)
}

fn hex(raw: &str, at: usize, digits: usize) -> Option<u32> {
    u32::from_str_radix(raw.get(at..at + digits)?, 16).ok()
}

fn simple(e: char) -> Option<char> {
    Some(match e {
        '0' => '\0',
        'a' => '\u{7}',
        'b' => '\u{8}',
        't' | '\t' => '\t',
        'n' => '\n',
        'v' => '\u{b}',
        'f' => '\u{c}',
        'r' => '\r',
        'e' => '\u{1b}',
        ' ' | '"' | '/' | '\\' => e,
        'N' => '\u{85}',
        '_' => '\u{a0}',
        'L' => '\u{2028}',
        'P' => '\u{2029}',
        _ => return None,
    })
}

fn block(raw: &str, folded: bool, out: &mut Decoded) -> Option<usize> {
    let start = raw.find('\n')? + 1;
    let mut lines = Vec::new();
    let mut at = start;
    for line in raw[start..].split('\n') {
        lines.push((at, line.strip_suffix('\r').unwrap_or(line)));
        at += line.len() + 1;
    }
    let indent = lines
        .iter()
        .find(|(_, line)| !line.trim().is_empty())
        .map_or(0, |(_, line)| {
            line.len() - line.trim_start_matches(' ').len()
        });
    let mut previous: Option<(usize, bool)> = None;
    let mut empty = Vec::new();
    for (at, line) in lines {
        if line.trim().is_empty() {
            empty.push(at + line.len());
            continue;
        }
        let cut = indent.min(line.len() - line.trim_start_matches(' ').len());
        let body = &line[cut..];
        let more = body.starts_with([' ', '\t']);
        match previous {
            Some((end, false)) if folded && !more && empty.is_empty() => {
                out.push(' ', end, end + 1)
            }
            Some((_, false)) if folded && !more => {}
            Some((end, _)) => out.push('\n', end, end + 1),
            None => {}
        }
        empty.drain(..).for_each(|at| out.push('\n', at, at + 1));
        for (k, c) in body.char_indices() {
            out.push(c, at + cut + k, at + cut + k + c.len_utf8());
        }
        previous = Some((at + line.len(), more));
    }
    Some(raw.len())
}

#[cfg(test)]
mod tests;
