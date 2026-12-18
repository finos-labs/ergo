fn repeat_spec(chars: &[char], at: usize) -> Option<usize> {
    let mut i = at + 1;
    let first = i;
    while chars.get(i).is_some_and(char::is_ascii_digit) {
        i += 1;
    }
    if i == first {
        return None;
    }
    if chars.get(i) == Some(&',') {
        i += 1;
        while chars.get(i).is_some_and(char::is_ascii_digit) {
            i += 1;
        }
    }
    if chars.get(i) == Some(&'}') {
        Some(i + 1)
    } else {
        None
    }
}

fn ascii_class(letter: char, in_class: bool) -> Option<&'static str> {
    match letter {
        'd' => Some("[0-9]"),
        'D' => Some("[^0-9]"),
        'w' => Some("[0-9A-Za-z_]"),
        'W' => Some("[^0-9A-Za-z_]"),
        's' => Some("[\\t\\n\\x0C\\r ]"),
        'S' => Some("[^\\t\\n\\x0C\\r ]"),
        'b' if !in_class => Some("(?-u:\\b)"),
        'B' if !in_class => Some("(?-u:\\B)"),
        _ => None,
    }
}

fn prepare(pattern: &str) -> Option<String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut in_class = false;
    let mut class_start = 0;
    let mut repeated: Option<bool> = None;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' {
            repeated = None;
            let Some(&next) = chars.get(i + 1) else {
                out.push('\\');
                i += 1;
                continue;
            };
            if next == 'Q' {
                let mut literal = String::new();
                i += 2;
                while i < chars.len() {
                    if chars[i] == '\\' && chars.get(i + 1) == Some(&'E') {
                        i += 2;
                        break;
                    }
                    literal.push(chars[i]);
                    i += 1;
                }
                out.push_str(&regex_syntax::escape(&literal));
                continue;
            }
            match ascii_class(next, in_class) {
                Some(set) => out.push_str(set),
                None => {
                    out.push('\\');
                    out.push(next);
                }
            }
            i += 2;
            if "pPx".contains(next) && chars.get(i) == Some(&'{') {
                while i < chars.len() && chars[i - 1] != '}' {
                    out.push(chars[i]);
                    i += 1;
                }
                continue;
            }
            if "dDwWsS".contains(next)
                && chars.get(i) == Some(&'-')
                && chars.get(i + 1).is_some_and(|c| *c != ']')
            {
                out.push_str("\\-");
                i += 1;
            }
            continue;
        }
        if in_class {
            if ch == '[' && chars.get(i + 1) == Some(&':') {
                while i < chars.len() && !(chars[i] == ']' && chars[i - 1] == ':') {
                    out.push(chars[i]);
                    i += 1;
                }
                continue;
            }
            if ch == ']' && i > class_start {
                in_class = false;
            }
            out.push(ch);
            i += 1;
            continue;
        }
        match ch {
            '[' => {
                in_class = true;
                repeated = None;
                out.push(ch);
                i += 1;
                class_start = i;
                if chars.get(i) == Some(&'^') {
                    out.push('^');
                    i += 1;
                    class_start = i;
                }
                if chars.get(i) == Some(&']') {
                    out.push_str("\\]");
                    i += 1;
                }
            }
            '(' if chars.get(i + 1) == Some(&'?') => {
                repeated = None;
                let mut k = i + 2;
                while chars
                    .get(k)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '-')
                {
                    k += 1;
                }
                if k > i + 2
                    && matches!(chars.get(k), Some(')' | ':'))
                    && !chars[i + 2..k].iter().all(|c| "imsU-".contains(*c))
                {
                    return None;
                }
                out.push('(');
                i += 1;
            }
            '*' | '+' | '?' => {
                match repeated {
                    Some(false) if ch == '?' => repeated = Some(true),
                    Some(_) => return None,
                    None => repeated = Some(false),
                }
                out.push(ch);
                i += 1;
            }
            '{' => match repeat_spec(&chars, i) {
                Some(end) => {
                    if repeated.is_some() {
                        return None;
                    }
                    repeated = Some(false);
                    out.extend(&chars[i..end]);
                    i = end;
                }
                None => {
                    repeated = None;
                    out.push_str("\\{");
                    i += 1;
                }
            },
            _ => {
                repeated = None;
                out.push(ch);
                i += 1;
            }
        }
    }
    Some(out)
}

fn repeats_too_much(ast: &regex_syntax::ast::Ast, left: u32) -> bool {
    use regex_syntax::ast::{Ast, RepetitionKind, RepetitionRange};
    match ast {
        Ast::Repetition(r) => {
            let count = match &r.op.kind {
                RepetitionKind::Range(
                    RepetitionRange::Exactly(n) | RepetitionRange::AtLeast(n),
                ) => Some(*n),
                RepetitionKind::Range(RepetitionRange::Bounded(_, b)) => Some(*b),
                _ => None,
            };
            match count {
                Some(m) if m > left => true,
                Some(m) if m > 0 => repeats_too_much(&r.ast, left / m),
                _ => repeats_too_much(&r.ast, left),
            }
        }
        Ast::Group(g) => repeats_too_much(&g.ast, left),
        Ast::Concat(c) => c.asts.iter().any(|a| repeats_too_much(a, left)),
        Ast::Alternation(a) => a.asts.iter().any(|x| repeats_too_much(x, left)),
        _ => false,
    }
}

/// Gives a `matches` pattern as the `regex` crate should read it, or `None` when it is not valid.
///
/// Validity follows RE2, which `ergo.rego` uses. The result reads `\d`, `\w`, `\s` and `\b` as ASCII only, as RE2 does.
///
/// ```
/// use ergo_policy_sentences::rust_pattern;
///
/// assert!(rust_pattern("^v[0-9]+$").is_some());
/// assert_eq!(rust_pattern("("), None);
/// ```
pub fn rust_pattern(pattern: &str) -> Option<String> {
    let text = prepare(pattern)?;
    let ast = regex_syntax::ast::parse::Parser::new().parse(&text).ok()?;
    if repeats_too_much(&ast, 1000) || regex_syntax::Parser::new().parse(&text).is_err() {
        return None;
    }
    Some(text)
}

pub(crate) fn valid_pattern(pattern: &str) -> bool {
    rust_pattern(pattern).is_some()
}
