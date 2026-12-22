const CATEGORIES: &[&str] = &[
    "C", "Cc", "Cf", "Co", "Cs", "L", "Ll", "Lm", "Lo", "Lt", "Lu", "M", "Mc", "Me", "Mn", "N",
    "Nd", "Nl", "No", "P", "Pc", "Pd", "Pe", "Pf", "Pi", "Po", "Ps", "S", "Sc", "Sk", "Sm", "So",
    "Z", "Zl", "Zp", "Zs",
];

const SCRIPTS: &[&str] = &[
    "Adlam",
    "Ahom",
    "Anatolian_Hieroglyphs",
    "Arabic",
    "Armenian",
    "Avestan",
    "Balinese",
    "Bamum",
    "Bassa_Vah",
    "Batak",
    "Bengali",
    "Bhaiksuki",
    "Bopomofo",
    "Brahmi",
    "Braille",
    "Buginese",
    "Buhid",
    "Canadian_Aboriginal",
    "Carian",
    "Caucasian_Albanian",
    "Chakma",
    "Cham",
    "Cherokee",
    "Chorasmian",
    "Common",
    "Coptic",
    "Cuneiform",
    "Cypriot",
    "Cypro_Minoan",
    "Cyrillic",
    "Deseret",
    "Devanagari",
    "Dives_Akuru",
    "Dogra",
    "Duployan",
    "Egyptian_Hieroglyphs",
    "Elbasan",
    "Elymaic",
    "Ethiopic",
    "Georgian",
    "Glagolitic",
    "Gothic",
    "Grantha",
    "Greek",
    "Gujarati",
    "Gunjala_Gondi",
    "Gurmukhi",
    "Han",
    "Hangul",
    "Hanifi_Rohingya",
    "Hanunoo",
    "Hatran",
    "Hebrew",
    "Hiragana",
    "Imperial_Aramaic",
    "Inherited",
    "Inscriptional_Pahlavi",
    "Inscriptional_Parthian",
    "Javanese",
    "Kaithi",
    "Kannada",
    "Katakana",
    "Kawi",
    "Kayah_Li",
    "Kharoshthi",
    "Khitan_Small_Script",
    "Khmer",
    "Khojki",
    "Khudawadi",
    "Lao",
    "Latin",
    "Lepcha",
    "Limbu",
    "Linear_A",
    "Linear_B",
    "Lisu",
    "Lycian",
    "Lydian",
    "Mahajani",
    "Makasar",
    "Malayalam",
    "Mandaic",
    "Manichaean",
    "Marchen",
    "Masaram_Gondi",
    "Medefaidrin",
    "Meetei_Mayek",
    "Mende_Kikakui",
    "Meroitic_Cursive",
    "Meroitic_Hieroglyphs",
    "Miao",
    "Modi",
    "Mongolian",
    "Mro",
    "Multani",
    "Myanmar",
    "Nabataean",
    "Nag_Mundari",
    "Nandinagari",
    "New_Tai_Lue",
    "Newa",
    "Nko",
    "Nushu",
    "Nyiakeng_Puachue_Hmong",
    "Ogham",
    "Ol_Chiki",
    "Old_Hungarian",
    "Old_Italic",
    "Old_North_Arabian",
    "Old_Permic",
    "Old_Persian",
    "Old_Sogdian",
    "Old_South_Arabian",
    "Old_Turkic",
    "Old_Uyghur",
    "Oriya",
    "Osage",
    "Osmanya",
    "Pahawh_Hmong",
    "Palmyrene",
    "Pau_Cin_Hau",
    "Phags_Pa",
    "Phoenician",
    "Psalter_Pahlavi",
    "Rejang",
    "Runic",
    "Samaritan",
    "Saurashtra",
    "Sharada",
    "Shavian",
    "Siddham",
    "SignWriting",
    "Sinhala",
    "Sogdian",
    "Sora_Sompeng",
    "Soyombo",
    "Sundanese",
    "Syloti_Nagri",
    "Syriac",
    "Tagalog",
    "Tagbanwa",
    "Tai_Le",
    "Tai_Tham",
    "Tai_Viet",
    "Takri",
    "Tamil",
    "Tangsa",
    "Tangut",
    "Telugu",
    "Thaana",
    "Thai",
    "Tibetan",
    "Tifinagh",
    "Tirhuta",
    "Toto",
    "Ugaritic",
    "Vai",
    "Vithkuqi",
    "Wancho",
    "Warang_Citi",
    "Yezidi",
    "Yi",
    "Zanabazar_Square",
];

const POSIX: &[&str] = &[
    "alnum", "alpha", "ascii", "blank", "cntrl", "digit", "graph", "lower", "print", "punct",
    "space", "upper", "word", "xdigit",
];

const NOTHING: &str = "[^\\x{0}-\\x{10FFFF}]";
const ANYTHING: &str = "\\x{0}-\\x{10FFFF}";
const MAX_REPEAT: u32 = 1000;
const NEST_LIMIT: usize = 999;
const NESTED_HIR_LIMIT: u32 = 250;

#[derive(Clone, Copy, Default)]
struct Flags {
    fold: bool,
    lines: bool,
    dot_newline: bool,
    lazy: bool,
}

struct Item {
    text: String,
    whole: bool,
}

struct Group {
    outer: Flags,
    branches: Vec<String>,
    items: Vec<Item>,
}

fn joined(items: &[Item]) -> String {
    items.iter().map(|item| item.text.as_str()).collect()
}

fn whole(text: impl Into<String>) -> Item {
    Item {
        text: text.into(),
        whole: true,
    }
}

fn surrogate(c: u32) -> bool {
    (0xD800..=0xDFFF).contains(&c)
}

fn hex(c: char) -> Option<u32> {
    c.to_digit(16)
}

fn octal(c: Option<&char>) -> Option<u32> {
    c.and_then(|c| c.to_digit(8))
}

fn character(c: u32) -> String {
    char::from_u32(c).map_or_else(String::new, |c| regex_syntax::escape(&c.to_string()))
}

fn range(lo: u32, hi: u32) -> String {
    let mut out = String::new();
    for (from, to) in [(lo, hi.min(0xD7FF)), (lo.max(0xE000), hi)] {
        if from > to {
            continue;
        }
        if from == to {
            out.push_str(&character(from));
        } else {
            out.push_str(&format!("\\x{{{from:X}}}-\\x{{{to:X}}}"));
        }
    }
    out
}

fn perl_class(letter: char) -> Option<&'static str> {
    match letter {
        'd' => Some("[0-9]"),
        'D' => Some("[^0-9]"),
        'w' => Some("[0-9A-Za-z_]"),
        'W' => Some("[^0-9A-Za-z_]"),
        's' => Some("[\\t\\n\\x0C\\r ]"),
        'S' => Some("[^\\t\\n\\x0C\\r ]"),
        _ => None,
    }
}

enum Unicode {
    Set(String),
    Nothing,
    Anything,
}

fn unicode_name(name: &str, negated: bool) -> Option<Unicode> {
    let sign = if negated { 'P' } else { 'p' };
    if name == "Cs" {
        return Some(if negated {
            Unicode::Anything
        } else {
            Unicode::Nothing
        });
    }
    if CATEGORIES.contains(&name) {
        return Some(Unicode::Set(format!("\\{sign}{{gc={name}}}")));
    }
    if SCRIPTS.contains(&name) {
        return Some(Unicode::Set(format!("\\{sign}{{sc={name}}}")));
    }
    None
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    flags: Flags,
    groups: Vec<Group>,
    last_repeat: bool,
}

impl Reader {
    fn new(pattern: &str) -> Reader {
        Reader {
            chars: pattern.chars().collect(),
            at: 0,
            flags: Flags::default(),
            groups: vec![Group {
                outer: Flags::default(),
                branches: Vec::new(),
                items: Vec::new(),
            }],
            last_repeat: false,
        }
    }

    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn group(&mut self) -> &mut Group {
        self.groups
            .last_mut()
            .expect("the outer group is never closed")
    }

    fn push(&mut self, text: impl Into<String>) {
        let folded = self.flags.fold;
        let text = text.into();
        let text = if folded { format!("(?i:{text})") } else { text };
        self.group().items.push(whole(text));
    }

    fn push_char(&mut self, c: u32) {
        if surrogate(c) {
            self.group().items.push(whole(NOTHING));
        } else {
            self.push(character(c));
        }
    }

    fn push_unicode(&mut self, set: Unicode) {
        match set {
            Unicode::Set(text) => self.push(text),
            Unicode::Nothing => self.group().items.push(whole(NOTHING)),
            Unicode::Anything => self.group().items.push(whole(format!("[{ANYTHING}]"))),
        }
    }

    fn read(mut self) -> Option<String> {
        while self.at < self.chars.len() {
            let repeated = self.token()?;
            self.last_repeat = repeated;
        }
        if self.groups.len() != 1 {
            return None;
        }
        let mut outer = self.groups.pop()?;
        outer.branches.push(joined(&outer.items));
        Some(outer.branches.join("|"))
    }

    fn token(&mut self) -> Option<bool> {
        let c = self.chars[self.at];
        match c {
            '(' if self.peek(1) == Some('?') => self.open_special()?,
            '(' => {
                self.at += 1;
                self.open(self.flags)?;
            }
            '|' => {
                self.at += 1;
                let group = self.group();
                let branch = joined(&group.items);
                group.branches.push(branch);
                group.items.clear();
            }
            ')' => {
                self.at += 1;
                if self.groups.len() == 1 {
                    return None;
                }
                let mut group = self.groups.pop()?;
                group.branches.push(joined(&group.items));
                self.flags = group.outer;
                let text = format!("(?:{})", group.branches.join("|"));
                self.group().items.push(whole(text));
            }
            '^' | '$' => {
                self.at += 1;
                let text = if self.flags.lines {
                    format!("(?m:{c})")
                } else {
                    c.to_string()
                };
                self.group().items.push(Item { text, whole: false });
            }
            '.' => {
                self.at += 1;
                let text = if self.flags.dot_newline {
                    "(?s:.)"
                } else {
                    "."
                };
                self.group().items.push(whole(text));
            }
            '[' => {
                let class = self.class()?;
                self.push_class(class);
            }
            '*' | '+' | '?' => {
                self.at += 1;
                self.repeat(c.to_string())?;
                return Some(true);
            }
            '{' => match self.repeat_count()? {
                Some(count) => {
                    self.repeat(count)?;
                    return Some(true);
                }
                None => {
                    self.at += 1;
                    self.push_char('{' as u32);
                }
            },
            '\\' => self.escape()?,
            _ => {
                self.at += 1;
                self.push_char(c as u32);
            }
        }
        Some(false)
    }

    fn open(&mut self, outer: Flags) -> Option<()> {
        if self.groups.len() > NEST_LIMIT {
            return None;
        }
        self.groups.push(Group {
            outer,
            branches: Vec::new(),
            items: Vec::new(),
        });
        Some(())
    }

    fn open_special(&mut self) -> Option<()> {
        let rest = &self.chars[self.at..];
        if rest.len() > 4 && rest[2] == 'P' && rest[3] == '=' {
            return None;
        }
        let named = (rest.len() > 4 && rest[2] == 'P' && rest[3] == '<')
            || (rest.len() > 3 && rest[2] == '<');
        if named {
            let begin = if rest[2] == 'P' { 4 } else { 3 };
            let end = rest.iter().position(|c| *c == '>')?;
            let name = &rest[begin..end];
            if name.is_empty() || !name.iter().all(|c| *c == '_' || c.is_ascii_alphanumeric()) {
                return None;
            }
            self.at += end + 1;
            return self.open(self.flags);
        }
        let mut flags = self.flags;
        let mut on = true;
        let mut seen = false;
        let mut i = 2;
        loop {
            let c = *rest.get(i)?;
            i += 1;
            match c {
                'i' => flags.fold = on,
                'm' => flags.lines = on,
                's' => flags.dot_newline = on,
                'U' => flags.lazy = on,
                '-' if on => {
                    on = false;
                    seen = false;
                    continue;
                }
                ':' | ')' => {
                    if !on && !seen {
                        return None;
                    }
                    self.at += i;
                    if c == ':' {
                        self.open(self.flags)?;
                    }
                    self.flags = flags;
                    return Some(());
                }
                _ => return None,
            }
            seen = true;
        }
    }

    fn repeat(&mut self, op: String) -> Option<()> {
        let mut lazy = false;
        if self.peek(0) == Some('?') {
            self.at += 1;
            lazy = true;
        }
        if self.last_repeat {
            return None;
        }
        let lazy = lazy != self.flags.lazy;
        let item = self.group().items.pop()?;
        let base = if item.whole {
            item.text
        } else {
            format!("(?:{})", item.text)
        };
        let mark = if lazy { "?" } else { "" };
        self.group().items.push(Item {
            text: format!("{base}{op}{mark}"),
            whole: false,
        });
        Some(())
    }

    fn number(&self, at: &mut usize) -> Option<Option<u32>> {
        let first = *at;
        if !self.chars.get(first).is_some_and(char::is_ascii_digit) {
            return None;
        }
        if self.chars[first] == '0' && self.chars.get(first + 1).is_some_and(char::is_ascii_digit) {
            return None;
        }
        let mut value: Option<u32> = Some(0);
        while let Some(d) = self.chars.get(*at).and_then(|c| c.to_digit(10)) {
            value = value.filter(|v| *v < 100_000_000).map(|v| v * 10 + d);
            *at += 1;
        }
        Some(value)
    }

    fn repeat_count(&mut self) -> Option<Option<String>> {
        let mut at = self.at + 1;
        let Some(min) = self.number(&mut at) else {
            return Some(None);
        };
        let max = match self.chars.get(at) {
            Some(',') => {
                at += 1;
                match self.chars.get(at) {
                    Some('}') => None,
                    _ => match self.number(&mut at) {
                        Some(max) => Some(max),
                        None => return Some(None),
                    },
                }
            }
            _ => Some(min),
        };
        if self.chars.get(at) != Some(&'}') {
            return Some(None);
        }
        self.at = at + 1;
        let min = min?;
        let max = match max {
            Some(max) => Some(max?),
            None => None,
        };
        if min > MAX_REPEAT || max.is_some_and(|m| m > MAX_REPEAT || m < min) {
            return None;
        }
        Some(Some(match max {
            None => format!("{{{min},}}"),
            Some(max) if max == min => format!("{{{min}}}"),
            Some(max) => format!("{{{min},{max}}}"),
        }))
    }

    fn escape(&mut self) -> Option<()> {
        let next = self.peek(1)?;
        match next {
            'A' | 'z' => {
                self.at += 2;
                self.group().items.push(Item {
                    text: format!("\\{next}"),
                    whole: false,
                });
            }
            'b' | 'B' => {
                self.at += 2;
                self.group().items.push(Item {
                    text: format!("(?-u:\\{next})"),
                    whole: false,
                });
            }
            'C' => return None,
            'Q' => {
                self.at += 2;
                while self.at < self.chars.len() {
                    if self.chars[self.at] == '\\' && self.peek(1) == Some('E') {
                        self.at += 2;
                        break;
                    }
                    let c = self.chars[self.at];
                    self.at += 1;
                    self.push_char(c as u32);
                }
            }
            'p' | 'P' => {
                let set = self.unicode()?;
                self.push_unicode(set);
            }
            _ => match perl_class(next) {
                Some(set) => {
                    self.at += 2;
                    self.push(set);
                }
                None => {
                    let c = self.escaped()?;
                    self.push_char(c);
                }
            },
        }
        Some(())
    }

    fn escaped(&mut self) -> Option<u32> {
        let c = self.peek(1)?;
        self.at += 2;
        match c {
            '1'..='7' if octal(self.chars.get(self.at)).is_none() => None,
            '0'..='7' => {
                let mut value = c.to_digit(8)?;
                for _ in 0..2 {
                    match octal(self.chars.get(self.at)) {
                        Some(d) => {
                            value = value * 8 + d;
                            self.at += 1;
                        }
                        None => break,
                    }
                }
                Some(value)
            }
            'x' => {
                let first = self.peek(0)?;
                self.at += 1;
                if first != '{' {
                    let second = hex(self.peek(0)?)?;
                    self.at += 1;
                    return Some(hex(first)? * 16 + second);
                }
                let mut value = 0;
                let mut digits = 0;
                loop {
                    let c = self.peek(0)?;
                    self.at += 1;
                    if c == '}' {
                        break;
                    }
                    value = value * 16 + hex(c)?;
                    if value > 0x10FFFF {
                        return None;
                    }
                    digits += 1;
                }
                (digits > 0).then_some(value)
            }
            'a' => Some(7),
            'f' => Some(12),
            'n' => Some(10),
            'r' => Some(13),
            't' => Some(9),
            'v' => Some(11),
            c if c.is_ascii() && !c.is_ascii_alphanumeric() => Some(c as u32),
            _ => None,
        }
    }

    fn unicode(&mut self) -> Option<Unicode> {
        let negated = self.peek(1)? == 'P';
        self.at += 2;
        let first = self.peek(0)?;
        let name: String = if first == '{' {
            let end = self.chars[self.at..].iter().position(|c| *c == '}')?;
            let name = self.chars[self.at + 1..self.at + end].iter().collect();
            self.at += end + 1;
            name
        } else {
            self.at += 1;
            first.to_string()
        };
        unicode_name(&name, negated)
    }

    fn class_char(&mut self) -> Option<u32> {
        let c = self.peek(0)?;
        if c == '\\' {
            return self.escaped();
        }
        self.at += 1;
        Some(c as u32)
    }

    fn posix(&mut self) -> Option<Option<String>> {
        if self.peek(0) != Some('[') || self.peek(1) != Some(':') {
            return Some(None);
        }
        let rest = &self.chars[self.at + 2..];
        let Some(end) = rest.windows(2).position(|w| w == [':', ']']) else {
            return Some(None);
        };
        let inner: String = rest[..end].iter().collect();
        let name = inner.strip_prefix('^').unwrap_or(&inner);
        if !POSIX.contains(&name) {
            return None;
        }
        self.at += end + 4;
        Some(Some(format!("[:{inner}:]")))
    }

    fn class(&mut self) -> Option<String> {
        self.at += 1;
        let negated = self.peek(0) == Some('^');
        if negated {
            self.at += 1;
        }
        let mut parts = String::new();
        let mut first = true;
        loop {
            let c = self.peek(0)?;
            if c == ']' && !first {
                break;
            }
            first = false;
            if let Some(posix) = self.posix()? {
                parts.push_str(&format!("[{posix}]"));
                continue;
            }
            if c == '\\' && matches!(self.peek(1), Some('p' | 'P')) {
                match self.unicode()? {
                    Unicode::Set(set) => parts.push_str(&set),
                    Unicode::Nothing => {}
                    Unicode::Anything => parts.push_str(ANYTHING),
                }
                continue;
            }
            if c == '\\'
                && let Some(set) = self.peek(1).and_then(perl_class)
            {
                self.at += 2;
                parts.push_str(set);
                continue;
            }
            let lo = self.class_char()?;
            let mut hi = lo;
            if self.peek(0) == Some('-') && self.peek(1).is_some_and(|c| c != ']') {
                self.at += 1;
                hi = self.class_char()?;
                if hi < lo {
                    return None;
                }
            }
            parts.push_str(&range(lo, hi));
        }
        self.at += 1;
        Some(match (parts.is_empty(), negated) {
            (true, false) => NOTHING.to_string(),
            (true, true) => format!("[{ANYTHING}]"),
            (false, false) => format!("[{parts}]"),
            (false, true) => format!("[^{parts}]"),
        })
    }

    fn push_class(&mut self, class: String) {
        if class == NOTHING {
            self.group().items.push(whole(NOTHING));
        } else {
            self.push(class);
        }
    }
}

fn bounds(r: &regex_syntax::ast::Repetition) -> Option<(u32, Option<u32>)> {
    use regex_syntax::ast::{RepetitionKind, RepetitionRange};
    match &r.op.kind {
        RepetitionKind::Range(RepetitionRange::Exactly(n)) => Some((*n, Some(*n))),
        RepetitionKind::Range(RepetitionRange::AtLeast(n)) => Some((*n, None)),
        RepetitionKind::Range(RepetitionRange::Bounded(a, b)) => Some((*a, Some(*b))),
        _ => None,
    }
}

fn repeat_fits(ast: &regex_syntax::ast::Ast, left: u32) -> bool {
    use regex_syntax::ast::Ast;
    match ast {
        Ast::Repetition(r) => match bounds(r) {
            Some((_, Some(0))) => true,
            Some((min, max)) => {
                let m = max.unwrap_or(min);
                m <= left && repeat_fits(&r.ast, left.checked_div(m).unwrap_or(left))
            }
            None => repeat_fits(&r.ast, left),
        },
        Ast::Group(g) => repeat_fits(&g.ast, left),
        Ast::Concat(c) => c.asts.iter().all(|a| repeat_fits(a, left)),
        Ast::Alternation(a) => a.asts.iter().all(|x| repeat_fits(x, left)),
        _ => true,
    }
}

fn repeats_too_much(ast: &regex_syntax::ast::Ast) -> bool {
    use regex_syntax::ast::Ast;
    match ast {
        Ast::Repetition(r) => {
            let checked =
                bounds(r).is_some_and(|(min, max)| min >= 2 || max.is_some_and(|m| m >= 2));
            (checked && !repeat_fits(ast, MAX_REPEAT)) || repeats_too_much(&r.ast)
        }
        Ast::Group(g) => repeats_too_much(&g.ast),
        Ast::Concat(c) => c.asts.iter().any(repeats_too_much),
        Ast::Alternation(a) => a.asts.iter().any(repeats_too_much),
        _ => false,
    }
}

/// Gives a `matches` pattern as the `regex` crate should read it, or `None` when it is not valid.
///
/// A pattern is read as RE2 syntax, as the RE2 syntax page documents it and as Go's `regexp/syntax` reads it, which `ergo.rego` uses. A Unicode class must use a name that page lists, written as it is there. A pattern nested more than 999 levels deep, as the `regex` crate counts the pattern as written, isn't valid, and neither is one with more than 250 repeats, alternations and sequences inside one another once it is read. The result reads `\d`, `\w`, `\s` and `\b` as ASCII only, as RE2 does, and spells out every flag, so it doesn't depend on how the `regex` crate reads a form RE2 doesn't have.
///
/// ```
/// use ergo_policy_sentences::rust_pattern;
///
/// assert!(rust_pattern("^v[0-9]+$").is_some());
/// assert_eq!(rust_pattern("("), None);
/// assert_eq!(rust_pattern("\\p{^Greek}"), None);
/// ```
pub fn rust_pattern(pattern: &str) -> Option<String> {
    let text = Reader::new(pattern).read()?;
    let limit = nest_limit(pattern)?;
    let ast = regex_syntax::ast::parse::ParserBuilder::new()
        .nest_limit(limit)
        .build()
        .parse(&text)
        .ok()?;
    let read = regex_syntax::ParserBuilder::new()
        .nest_limit(limit)
        .build()
        .parse(&text);
    if repeats_too_much(&ast) || !read.is_ok_and(|hir| nested_hir_fits(&hir)) {
        return None;
    }
    Some(text)
}

struct NestedHir {
    now: u32,
}

impl regex_syntax::hir::Visitor for NestedHir {
    type Output = ();
    type Err = ();

    fn finish(self) -> Result<(), ()> {
        Ok(())
    }

    fn visit_pre(&mut self, hir: &regex_syntax::hir::Hir) -> Result<(), ()> {
        if holds_others(hir) {
            self.now += 1;
        }
        if self.now > NESTED_HIR_LIMIT {
            return Err(());
        }
        Ok(())
    }

    fn visit_post(&mut self, hir: &regex_syntax::hir::Hir) -> Result<(), ()> {
        if holds_others(hir) {
            self.now -= 1;
        }
        Ok(())
    }
}

fn holds_others(hir: &regex_syntax::hir::Hir) -> bool {
    use regex_syntax::hir::HirKind;
    matches!(
        hir.kind(),
        HirKind::Repetition(_) | HirKind::Capture(_) | HirKind::Concat(_) | HirKind::Alternation(_)
    )
}

fn nested_hir_fits(hir: &regex_syntax::hir::Hir) -> bool {
    regex_syntax::hir::visit(hir, NestedHir { now: 0 }).is_ok()
}

fn nest_limit(pattern: &str) -> Option<u32> {
    use regex_syntax::ast::ErrorKind;
    match regex_syntax::ast::parse::ParserBuilder::new()
        .nest_limit(NEST_LIMIT as u32)
        .build()
        .parse(pattern)
    {
        Ok(_) => Some(u32::MAX),
        Err(e) if matches!(e.kind(), ErrorKind::NestLimitExceeded(_)) => None,
        Err(_) => Some(NEST_LIMIT as u32),
    }
}

pub(crate) fn valid_pattern(pattern: &str) -> bool {
    rust_pattern(pattern).is_some()
}
