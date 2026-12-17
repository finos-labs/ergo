//! Reads YAML the way OPA 1.21 and later do: only `true` and `false` are booleans, so `yes`, `no`, `on` and `off` are strings, YAML 1.1 numbers like `010`, `<<` merge keys where a key written in the map wins, the last of a repeated key, only the first document while the others must still be valid, and most of the files OPA refuses. Numbers keep the digits they were written with, so `1e400` is a number here and the string `"1e400"` in OPA. CLI.md lists the other known differences: a few malformed files OPA refuses are read here, and a few files OPA reads are refused.

use crate::number::number;
use saphyr_parser::{Event, Parser, ScalarStyle, Span, Tag};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

type Events<'a> = Parser<'a, saphyr_parser::StrInput<'a>>;

/// Why a YAML file can't be read: the problem, and where reading stopped as [Error::at] gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The text isn't valid YAML.
    Invalid(String, Option<usize>),
    /// The YAML is valid, but JSON can't hold one of its values or keys.
    NotJson(String, Option<usize>),
    /// The YAML is valid, but OPA refuses it, so `ergo` does too.
    Refused(String, Option<usize>),
}

impl Error {
    /// Where reading stopped, in characters from the start of the text given to [parse], the same place the problem names: the control character, the line of a directive, the value or key JSON can't hold, or where the parser stopped. For `"a: 1\nb: .inf\n"` it is `Some(8)`, where `.inf` starts.
    pub fn at(&self) -> Option<usize> {
        match self {
            Error::Invalid(_, at) | Error::NotJson(_, at) | Error::Refused(_, at) => *at,
        }
    }

    fn placed(self, place: impl FnOnce(Option<usize>) -> Option<usize>) -> Error {
        match self {
            Error::Invalid(message, at) => Error::Invalid(message, place(at)),
            Error::NotJson(message, at) => Error::NotJson(message, place(at)),
            Error::Refused(message, at) => Error::Refused(message, place(at)),
        }
    }

    fn at_or(self, start: usize) -> Error {
        self.placed(|at| at.or(Some(start)))
    }
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into(), None)
}

fn not_json(message: impl Into<String>) -> Error {
    Error::NotJson(message.into(), None)
}

fn refused(message: impl Into<String>) -> Error {
    Error::Refused(message.into(), None)
}

const MAX_DEPTH: usize = 10_000;

/// Reads the first document of `text` as a JSON value. An empty file is `null`. It fails on a syntax error in any document, on `.inf` and `.nan`, on a core tag that doesn't fit its value, on a key that isn't a scalar, is `null` or is a `!!timestamp`, on the same alias used twice as a key of one mapping, on an alias with no anchor, on more than 10,000 levels of nesting, on more aliases than OPA reads, on control characters, on a directive other than `%YAML` and `%TAG`, and on a `%YAML` version other than 1.1.
pub fn parse(text: &str) -> Result<Value, Error> {
    Ok(parse_all(text, None)?.value)
}

/// Each key written more than once in the same mapping of the first document of `text`, as the path to it from the top: a key of a mapping as it is, an item of a list as `[n]` counting from 0, and the repeated key last. A key a merge key brings in isn't counted. It fails as [parse] does.
pub fn repeated_keys(text: &str) -> Result<Vec<Vec<String>>, Error> {
    Ok(parse_all(text, None)?.repeated)
}

/// Where the top-level `key` of the first document of `text` is written, as [parse] reads it, in characters from the start of `text`: from the key to the end of its value, or only the key when its value is a list or a mapping. The last of a repeated key counts, and a key a merge key brings in is the whole merge key, like `<<: *base`, unless the key is also written. It gives none when [parse] fails, when the document isn't a mapping or when it has no such key. For `"a: 1\nergo_spec: v0.8\n"` and `ergo_spec` it is `5..20`.
pub fn top_key(text: &str, key: &str) -> Option<Range<usize>> {
    parse_all(text, Some(key)).ok()?.key
}

/// Where the scalars of a YAML document are written, from [scalars].
pub struct Scalars {
    places: Vec<Place>,
}

enum Place {
    Leaf(Range<usize>),
    List(Vec<usize>),
    Map(HashMap<String, (usize, Option<Range<usize>>)>),
}

impl Scalars {
    fn place(&self, keys: &[&str]) -> Option<&Place> {
        let mut place = self.places.first()?;
        for key in keys {
            let below = match place {
                Place::Map(entries) => entries.get(*key)?.0,
                Place::List(items) => *items.get(key.parse::<usize>().ok()?)?,
                Place::Leaf(_) => return None,
            };
            place = self.places.get(below)?;
        }
        Some(place)
    }

    /// Where the scalar at `keys` is written, in characters from the start of the text given to [scalars]: from its first character, a quote or the `|` or `>` of a block, to the end of its closing quote or its last character. A key of a mapping is its name, and an item of a list its position from 0. A scalar an alias or a merge key brings in is where it is written first. It gives none when `keys` leads nowhere or to a list or a mapping. For `"r:\n  c: x is 1\n"` and `["r", "c"]` it is `8..14`.
    pub fn at(&self, keys: &[&str]) -> Option<Range<usize>> {
        match self.place(keys)? {
            Place::Leaf(span) => Some(span.clone()),
            _ => None,
        }
    }

    /// Where the last key of `keys` is written as a key of its mapping, in characters from the start of the text given to [scalars]: from its first character, a quote included, to its last. The keys before it lead to its mapping as in [Scalars::at]. It gives none when `keys` is empty or leads nowhere, when the last one is an item of a list, and for a key a merge key brings in or an alias written as a key. The last of a repeated key counts. For `"r:\n  c: x is 1\n"` and `["r", "c"]` it is `5..6`.
    pub fn key(&self, keys: &[&str]) -> Option<Range<usize>> {
        let (last, mapping) = keys.split_last()?;
        match self.place(mapping)? {
            Place::Map(entries) => entries.get(*last)?.1.clone(),
            _ => None,
        }
    }
}

fn places(root: &Rc<Tree>, padded: &Padded) -> Vec<Place> {
    let written =
        |span: &Range<usize>| as_written(padded, span.start)..as_written(padded, span.end);
    let mut places = vec![Place::List(Vec::new())];
    let mut todo: Vec<(usize, &Rc<Tree>)> = vec![(0, root)];
    while let Some((at, tree)) = todo.pop() {
        let mut below = |tree| {
            todo.push((places.len(), tree));
            places.push(Place::List(Vec::new()));
            places.len() - 1
        };
        let place = match &**tree {
            Tree::Leaf(_, span) => Place::Leaf(written(span)),
            Tree::List(items) => Place::List(items.iter().map(&mut below).collect()),
            Tree::Map(entries) => {
                let mut named = HashMap::new();
                for (name, tree, key) in entries {
                    if !named.contains_key(name) {
                        named.insert(name.clone(), (below(tree), key.as_ref().map(written)));
                    }
                }
                Place::Map(named)
            }
        };
        places[at] = place;
    }
    places
}

/// Where each scalar of the first document of `text` is written, as [parse] reads it, or none when [parse] fails.
pub fn scalars(text: &str) -> Option<Scalars> {
    let (read, padded) = parse_padded(text, None).ok()?;
    Some(Scalars {
        places: places(&read.root, &padded),
    })
}

struct Read {
    value: Value,
    repeated: Vec<Vec<String>>,
    key: Option<Range<usize>>,
    root: Rc<Tree>,
}

fn parse_all(text: &str, key: Option<&str>) -> Result<Read, Error> {
    parse_padded(text, key).map(|(read, _)| read)
}

type Padded = Vec<Vec<(usize, usize)>>;

fn parse_padded(text: &str, key: Option<&str>) -> Result<(Read, Padded), Error> {
    characters(text)?;
    version(text)?;
    let mut text = text.replace('\u{85}', "\n");
    let mut padded: Padded = Vec::new();
    loop {
        match read(&text, key) {
            Ok(read) => {
                let key = read
                    .key
                    .map(|span| as_written(&padded, span.start)..as_written(&padded, span.end));
                return Ok((Read { key, ..read }, padded));
            }
            Err(Stop::Error(error)) => {
                return Err(error.placed(|at| at.map(|at| as_written(&padded, at))));
            }
            Err(Stop::Quoted(start, error)) => match indent_quoted(&text, start) {
                Some((indented, pads)) => {
                    text = indented;
                    padded.push(pads);
                }
                None => return Err(error.placed(|at| at.map(|at| as_written(&padded, at)))),
            },
        }
    }
}

fn as_written(padded: &[Vec<(usize, usize)>], at: usize) -> usize {
    padded.iter().rev().fold(at, |at, pads| {
        at - pads
            .iter()
            .map(|&(start, count)| at.saturating_sub(start).min(count))
            .sum::<usize>()
    })
}

enum Stop {
    Error(Error),
    Quoted(usize, Error),
}

impl From<Error> for Stop {
    fn from(error: Error) -> Self {
        Stop::Error(error)
    }
}

fn read(text: &str, key: Option<&str>) -> Result<Read, Stop> {
    let mut events = Parser::new_from_str(text).keep_tags(true);
    loop {
        let (event, span) = spanned(&mut events)?;
        match event {
            Event::StreamStart | Event::Nothing => {}
            Event::StreamEnd => {
                return Ok(Read {
                    value: Value::Null,
                    repeated: Vec::new(),
                    key: None,
                    root: Rc::new(Tree::Leaf(Value::Null, 0..0)),
                });
            }
            Event::DocumentStart(_) => {
                let reader = Reader {
                    wanted: key.map(str::to_string),
                    ..Reader::default()
                };
                let read = reader.document(&mut events, text)?;
                rest(&mut events)?;
                return Ok(read);
            }
            _ => {
                return Err(invalid("unexpected content")
                    .at_or(span.start.index())
                    .into());
            }
        }
    }
}

fn rest(events: &mut Events) -> Result<(), Stop> {
    let mut depth = 0;
    loop {
        let (event, span) = spanned(events)?;
        match event {
            Event::StreamEnd => return Ok(()),
            Event::SequenceStart(..) | Event::MappingStart(..) => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err(refused("it nests more than 10,000 levels")
                        .at_or(span.start.index())
                        .into());
                }
            }
            Event::SequenceEnd | Event::MappingEnd => depth -= 1,
            _ => {}
        }
    }
}

fn indent_quoted(text: &str, start: usize) -> Option<(String, Vec<(usize, usize)>)> {
    let (at, quote) = text.char_indices().nth(start)?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let column = text[..at]
        .chars()
        .rev()
        .take_while(|c| *c != '\n' && *c != '\r')
        .count();
    let padding = " ".repeat(column + 1);
    let mut out = String::with_capacity(text.len() + 64);
    out.push_str(&text[..=at]);
    let mut pads = Vec::new();
    let mut written = start + 1;
    let mut rest = text[at + 1..].char_indices().peekable();
    while let Some((i, c)) = rest.next() {
        out.push(c);
        written += 1;
        match c {
            '\\' if quote == '"' => {
                if let Some((_, escaped)) = rest.next_if(|(_, e)| *e != '\n' && *e != '\r') {
                    out.push(escaped);
                    written += 1;
                }
            }
            '\'' if quote == '\'' && rest.peek().is_some_and(|(_, n)| *n == '\'') => {
                rest.next();
                out.push('\'');
                written += 1;
            }
            _ if c == quote => {
                out.push_str(&text[at + 1 + i + 1..]);
                return (!pads.is_empty()).then_some((out, pads));
            }
            '\n' | '\r' if !(c == '\r' && rest.peek().is_some_and(|(_, n)| *n == '\n')) => {
                let line = &text[at + 1 + i + 1..];
                let marker = (line.starts_with("---") || line.starts_with("..."))
                    && line[3..]
                        .chars()
                        .next()
                        .is_none_or(|n| " \t\r\n".contains(n));
                if !marker {
                    out.push_str(&padding);
                    pads.push((written, padding.len()));
                    written += padding.len();
                }
            }
            _ => {}
        }
    }
    None
}

fn characters(text: &str) -> Result<(), Error> {
    let allowed = |c: char| matches!(c, '\t' | '\n' | '\r' | ' '..='~' | '\u{85}' | '\u{a0}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..);
    match text.char_indices().find(|(_, c)| !allowed(*c)) {
        None => Ok(()),
        Some((at, c)) => Err(invalid(format!(
            "line {} holds the control character U+{:04X}, which YAML doesn't allow",
            text[..at].matches('\n').count() + 1,
            c as u32
        ))
        .at_or(text[..at].chars().count())),
    }
}

fn version(text: &str) -> Result<(), Error> {
    let first = text.len() - text.trim_start_matches('\u{feff}').len();
    directives(text, first)?;
    let mut start = first;
    for line in text[first..].split_inclusive('\n') {
        start += line.len();
        let marker = line
            .strip_prefix("...")
            .is_some_and(|after| after.chars().next().is_none_or(|c| " \t\r\n".contains(c)));
        if marker {
            directives(text, start)?;
        }
    }
    Ok(())
}

fn directives(text: &str, from: usize) -> Result<(), Error> {
    let mut start = from;
    for line in text[from..].split_inclusive('\n') {
        let at = start;
        start += line.len();
        let line = line
            .strip_suffix('\n')
            .map_or(line, |line| line.strip_suffix('\r').unwrap_or(line));
        let at_line = |error: Error| error.at_or(text[..at].chars().count());
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some(directive) = line.strip_prefix('%') else {
            return Ok(());
        };
        let mut words = directive.split_whitespace();
        match words.next() {
            Some("YAML") => {
                let version = words.next().unwrap_or("");
                let rest = words.next().is_none_or(|word| word.starts_with('#'));
                if !rest || !one_one(version) {
                    return Err(at_line(refused(format!(
                        "it says %YAML {version}, and only YAML 1.1 is read"
                    ))));
                }
            }
            Some("TAG") => {}
            name => {
                return Err(at_line(invalid(format!(
                    "the directive %{} isn't %YAML or %TAG",
                    name.unwrap_or("")
                ))));
            }
        }
    }
    Ok(())
}

fn one_one(version: &str) -> bool {
    let part = |digits: &str| {
        (1..=2).contains(&digits.len())
            && digits.bytes().all(|b| b.is_ascii_digit())
            && digits.parse() == Ok(1)
    };
    version
        .split_once('.')
        .is_some_and(|(major, minor)| part(major) && part(minor))
}

fn spanned<'a>(events: &mut Events<'a>) -> Result<(Event<'a>, Span), Stop> {
    match events.next_event() {
        Some(Ok(pair)) => Ok(pair),
        Some(Err(e)) if e.info() == "invalid indentation in quoted scalar" => {
            let at = e.marker().index();
            Err(Stop::Quoted(at, invalid(e.to_string()).at_or(at)))
        }
        Some(Err(e)) => Err(invalid(e.to_string()).at_or(e.marker().index()).into()),
        None => Err(invalid("unexpected end of the file").into()),
    }
}

type Entry = (String, Rc<Tree>, Option<Range<usize>>);

enum Tree {
    Leaf(Value, Range<usize>),
    List(Vec<Rc<Tree>>),
    Map(Vec<Entry>),
}

struct Node {
    value: Result<Rc<Tree>, Error>,
    key: Result<String, Error>,
    size: u64,
    alias: Option<String>,
}

struct Anchor {
    value: Result<Rc<Tree>, Error>,
    key: Result<String, Error>,
    size: u64,
}

#[derive(Default)]
enum Slot {
    #[default]
    Key,
    Value(String),
    Merge,
}

#[derive(Default)]
struct Entries {
    written: Vec<Entry>,
    key: Option<Range<usize>>,
    names: HashSet<String>,
    merged: Vec<Rc<Tree>>,
    alias_keys: HashSet<String>,
    slot: Slot,
}

enum Collection {
    List(Vec<Rc<Tree>>),
    Map(Entries),
}

struct Frame {
    collection: Collection,
    anchor: usize,
    start: usize,
    size: u64,
}

#[derive(Default)]
struct Reader {
    anchors: HashMap<usize, Anchor>,
    frames: Vec<Frame>,
    decoded: u64,
    aliased: u64,
    cursor: (usize, usize),
    repeated: Vec<Vec<String>>,
    wanted: Option<String>,
    top_key: Range<usize>,
    written: Option<Range<usize>>,
    merged: Option<Range<usize>>,
}

impl Reader {
    fn document<'a>(mut self, events: &mut Events<'a>, source: &str) -> Result<Read, Stop> {
        self.decoded = 1;
        loop {
            let (event, span) = spanned(events)?;
            let start = span.start.index();
            if let Some(read) = self
                .step(event, span, source)
                .map_err(|error| error.at_or(start))?
            {
                return Ok(read);
            }
        }
    }

    fn step(&mut self, event: Event, span: Span, source: &str) -> Result<Option<Read>, Error> {
        let top = self.frames.len() == 1 && self.expects_key();
        if top {
            self.top_key = span.start.index()..span.end.index();
        }
        let (node, end) = match event {
            Event::Scalar(text, style, anchor, tag) => {
                if self.expects_key() && merge_key(&text, style, tag.as_deref()) {
                    self.expect(Slot::Merge);
                    return Ok(None);
                }
                self.decoded += 1;
                let scalar = scalar(&text, style, tag.as_deref())?;
                let written = self.written(source, &span, style);
                let node = Node {
                    value: scalar.value(&text).map(|v| Rc::new(Tree::Leaf(v, written))),
                    key: scalar.key(&text),
                    size: 1,
                    alias: None,
                };
                self.remember(anchor, &node);
                let quote = match style {
                    ScalarStyle::DoubleQuoted => Some('"'),
                    ScalarStyle::SingleQuoted => Some('\''),
                    _ => None,
                };
                (node, Some((span, quote)))
            }
            Event::Alias(id) => {
                let anchor = self
                    .anchors
                    .get(&id)
                    .ok_or_else(|| invalid("an alias has no anchor"))?;
                self.decoded += 1 + anchor.size;
                self.aliased += anchor.size;
                if excessive(self.decoded, self.aliased) {
                    return Err(refused("it uses too many aliases"));
                }
                let node = Node {
                    value: anchor.value.clone(),
                    key: anchor.key.clone(),
                    size: 1 + anchor.size,
                    alias: None,
                };
                let start = self.byte(source, span.start.index());
                let end = self.byte(source, span.end.index());
                let node = Node {
                    alias: Some(source.get(start + 1..end).unwrap_or("").to_string()),
                    ..node
                };
                (node, Some((span, None)))
            }
            Event::SequenceStart(anchor, _) => {
                self.open(Collection::List(Vec::new()), anchor, span.start.index())?;
                return Ok(None);
            }
            Event::MappingStart(anchor, _) => {
                self.open(
                    Collection::Map(Entries::default()),
                    anchor,
                    span.start.index(),
                )?;
                return Ok(None);
            }
            Event::SequenceEnd | Event::MappingEnd => {
                let frame = self
                    .frames
                    .pop()
                    .ok_or_else(|| invalid("unexpected content"))?;
                let tree = match frame.collection {
                    Collection::List(items) => Tree::List(items),
                    Collection::Map(entries) => Tree::Map(entries.build()),
                };
                let node = Node {
                    value: Ok(Rc::new(tree)),
                    key: Err(Error::NotJson(
                        "a key is a list or a mapping".to_string(),
                        Some(frame.start),
                    )),
                    size: frame.size,
                    alias: None,
                };
                self.remember(frame.anchor, &node);
                (node, None)
            }
            _ => return Err(invalid("unexpected content")),
        };
        if let Some(path) = self.repeated_key(&node) {
            self.repeated.push(path);
        }
        if self.frames.len() == 1 && !top {
            self.wanted_key(&node, end, source);
        }
        match self.frames.last_mut() {
            None => {
                let root: Rc<Tree> = node.value?;
                Ok(Some(Read {
                    value: json(&root),
                    repeated: std::mem::take(&mut self.repeated),
                    key: self.written.take().or(self.merged.take()),
                    root,
                }))
            }
            Some(frame) => {
                frame.size += node.size;
                place(&mut frame.collection, node)?;
                Ok(None)
            }
        }
    }

    fn wanted_key(&mut self, node: &Node, end: Option<(Span, Option<char>)>, source: &str) {
        let Some(wanted) = &self.wanted else {
            return;
        };
        let Some(Frame {
            collection: Collection::Map(entries),
            ..
        }) = self.frames.last()
        else {
            return;
        };
        let merge = matches!(entries.slot, Slot::Merge);
        let found = match &entries.slot {
            Slot::Value(name) => name == wanted,
            Slot::Merge => {
                self.merged.is_none()
                    && node
                        .value
                        .as_ref()
                        .is_ok_and(|tree| merges_key(tree, wanted))
            }
            Slot::Key => false,
        };
        if !found {
            return;
        }
        let end = match end {
            Some((span, Some(quote))) => {
                let start = span.start.index();
                let from = self.byte(source, start);
                closing_quote(source, (from, start), span.end.index(), quote)
            }
            Some((span, None)) => span.end.index(),
            None => self.top_key.end,
        };
        let span = self.top_key.start..end;
        if merge {
            self.merged = Some(span);
        } else {
            self.written = Some(span);
        }
    }

    fn repeated_key(&self, node: &Node) -> Option<Vec<String>> {
        let (last, outer) = self.frames.split_last()?;
        let Collection::Map(entries) = &last.collection else {
            return None;
        };
        let name = node.key.as_ref().ok()?;
        if !matches!(entries.slot, Slot::Key) || !entries.names.contains(name) {
            return None;
        }
        let mut path: Vec<String> = outer
            .iter()
            .map(|frame| match &frame.collection {
                Collection::List(items) => format!("[{}]", items.len()),
                Collection::Map(Entries {
                    slot: Slot::Value(key),
                    ..
                }) => key.clone(),
                Collection::Map(_) => "<<".to_string(),
            })
            .collect();
        path.push(name.clone());
        Some(path)
    }

    fn expects_key(&self) -> bool {
        matches!(
            self.frames.last(),
            Some(Frame {
                collection: Collection::Map(Entries {
                    slot: Slot::Key,
                    ..
                }),
                ..
            })
        )
    }

    fn expect(&mut self, next: Slot) {
        if let Some(Frame {
            collection: Collection::Map(entries),
            ..
        }) = self.frames.last_mut()
        {
            entries.slot = next;
        }
    }

    fn open(&mut self, collection: Collection, anchor: usize, start: usize) -> Result<(), Error> {
        if self.frames.len() == MAX_DEPTH {
            return Err(refused("it nests more than 10,000 levels".to_string()));
        }
        self.decoded += 1;
        self.frames.push(Frame {
            collection,
            anchor,
            start,
            size: 1,
        });
        Ok(())
    }

    fn written(&mut self, source: &str, span: &Span, style: ScalarStyle) -> Range<usize> {
        let end = span.end.index();
        let start = self.after_properties(source, span.start.index(), end);
        let from = self.byte(source, start);
        match style {
            ScalarStyle::DoubleQuoted => start..closing_quote(source, (from, start), end, '"'),
            ScalarStyle::SingleQuoted => start..closing_quote(source, (from, start), end, '\''),
            ScalarStyle::Literal | ScalarStyle::Folded => {
                let from = self.byte(source, start);
                let to = self.byte(source, end);
                let trailing = source.get(from..to).map_or(0, |raw| {
                    raw.chars().count() - raw.trim_end().chars().count()
                });
                start..end - trailing
            }
            _ => start..end,
        }
    }

    fn after_properties(&mut self, source: &str, start: usize, end: usize) -> usize {
        let from = self.byte(source, start);
        let mut chars = source[from..].chars().peekable();
        let mut at = start;
        while at < end && chars.next_if(|c| *c == '&' || *c == '!').is_some() {
            at += 1;
            while chars.next_if(|c| !c.is_whitespace()).is_some() {
                at += 1;
            }
            while chars.next_if(|c| c.is_whitespace()).is_some() {
                at += 1;
            }
        }
        at.min(end)
    }

    fn byte(&mut self, source: &str, index: usize) -> usize {
        let (chars, bytes) = &mut self.cursor;
        if index < *chars {
            *chars = 0;
            *bytes = 0;
        }
        for c in source[*bytes..].chars().take(index - *chars) {
            *bytes += c.len_utf8();
            *chars += 1;
        }
        *bytes
    }

    fn remember(&mut self, anchor: usize, node: &Node) {
        if anchor != 0 {
            let remembered = Anchor {
                value: node.value.clone(),
                key: node.key.clone(),
                size: node.size,
            };
            self.anchors.insert(anchor, remembered);
        }
    }
}

fn merges_key(tree: &Tree, key: &str) -> bool {
    let has = |tree: &Tree| matches!(tree, Tree::Map(entries) if entries.iter().any(|(name, _, _)| name == key));
    match tree {
        Tree::List(items) => items.iter().any(|item| has(item)),
        _ => has(tree),
    }
}

fn closing_quote(text: &str, (from, start): (usize, usize), end: usize, quote: char) -> usize {
    let mut chars = text[from..]
        .chars()
        .zip(start..)
        .map(|(c, at)| (at, c))
        .skip(1);
    while let Some((at, c)) = chars.next() {
        if c == '\\' && quote == '"' {
            chars.next();
        } else if c == quote {
            if quote == '\'' && chars.clone().next().is_some_and(|(_, n)| n == quote) {
                chars.next();
            } else {
                return at + 1;
            }
        }
    }
    end
}

fn excessive(decoded: u64, aliased: u64) -> bool {
    let allowed = match decoded {
        ..=400_000 => 0.99,
        4_000_000.. => 0.10,
        _ => 0.99 - 0.89 * (decoded - 400_000) as f64 / 3_600_000.0,
    };
    aliased > 100 && decoded > 1000 && aliased as f64 / decoded as f64 > allowed
}

fn merge_key(text: &str, style: ScalarStyle, tag: Option<&Tag>) -> bool {
    text == "<<"
        && match tag.map(core) {
            None => style == ScalarStyle::Plain,
            Some(Some("merge")) => true,
            Some(_) => style == ScalarStyle::Plain && tag.is_some_and(non_specific),
        }
}

fn core(tag: &Tag) -> Option<&str> {
    if tag.handle == "!!" || tag.handle == "tag:yaml.org,2002:" {
        Some(tag.suffix.as_str())
    } else if tag.handle.is_empty() {
        tag.suffix.strip_prefix("tag:yaml.org,2002:")
    } else {
        None
    }
}

fn non_specific(tag: &Tag) -> bool {
    tag.handle.is_empty() && tag.suffix == "!"
}

fn place(collection: &mut Collection, node: Node) -> Result<(), Error> {
    match collection {
        Collection::List(items) => items.push(node.value?),
        Collection::Map(entries) => match std::mem::take(&mut entries.slot) {
            Slot::Key => {
                if let Some(name) = &node.alias
                    && !entries.alias_keys.insert(name.clone())
                {
                    return Err(refused(
                        "the same alias is a key twice in one mapping".to_string(),
                    ));
                }
                entries.key = match (&node.alias, &node.value) {
                    (None, Ok(leaf)) => match &**leaf {
                        Tree::Leaf(_, span) => Some(span.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                entries.slot = Slot::Value(node.key?);
            }
            Slot::Value(name) => {
                let value = node.value?;
                entries.names.insert(name.clone());
                let key = entries.key.take();
                entries.written.push((name, value, key));
            }
            Slot::Merge => {
                let source: Rc<Tree> = node.value?;
                merge(&mut entries.merged, &source, node.alias.is_some())?;
            }
        },
    }
    Ok(())
}

fn merge(into: &mut Vec<Rc<Tree>>, source: &Rc<Tree>, alias: bool) -> Result<(), Error> {
    match &**source {
        Tree::Map(_) => {
            into.push(Rc::clone(source));
            Ok(())
        }
        Tree::List(_) if alias => Err(refused(
            "a merge key takes an alias to a list, and only an alias to a mapping is merged"
                .to_string(),
        )),
        Tree::List(items) if items.iter().all(|item| matches!(**item, Tree::Map(_))) => {
            into.extend(items.iter().cloned());
            Ok(())
        }
        _ => Err(invalid("a merge key needs a mapping or a list of mappings")),
    }
}

impl Entries {
    fn build(self) -> Vec<Entry> {
        let mut at: HashMap<String, usize> = HashMap::new();
        let mut out: Vec<Entry> = Vec::with_capacity(self.written.len());
        for (name, value, key) in self.written {
            match at.get(&name) {
                Some(&i) => {
                    out[i].1 = value;
                    out[i].2 = key;
                }
                None => {
                    at.insert(name.clone(), out.len());
                    out.push((name, value, key));
                }
            }
        }
        for source in &self.merged {
            if let Tree::Map(entries) = &**source {
                for (name, value, _) in entries {
                    if !at.contains_key(name) {
                        at.insert(name.clone(), out.len());
                        out.push((name.clone(), Rc::clone(value), None));
                    }
                }
            }
        }
        out
    }
}

fn json(root: &Tree) -> Value {
    enum Step<'a> {
        Enter(&'a Tree),
        List(usize),
        Map(&'a [Entry]),
    }
    let mut steps = vec![Step::Enter(root)];
    let mut values = Vec::new();
    while let Some(step) = steps.pop() {
        match step {
            Step::Enter(Tree::Leaf(value, _)) => values.push(value.clone()),
            Step::Enter(Tree::List(items)) => {
                steps.push(Step::List(items.len()));
                steps.extend(items.iter().rev().map(|item| Step::Enter(item)));
            }
            Step::Enter(Tree::Map(entries)) => {
                steps.push(Step::Map(entries));
                steps.extend(entries.iter().rev().map(|(_, item, _)| Step::Enter(item)));
            }
            Step::List(count) => {
                let items = values.split_off(values.len() - count);
                values.push(Value::Array(items));
            }
            Step::Map(entries) => {
                let items = values.split_off(values.len() - entries.len());
                let map: Map<String, Value> = entries
                    .iter()
                    .map(|(name, _, _)| name.clone())
                    .zip(items)
                    .collect();
                values.push(Value::Object(map));
            }
        }
    }
    values.pop().unwrap_or(Value::Null)
}

enum Scalar {
    Null,
    Bool(bool),
    Int(String),
    Uint(String),
    Float(String),
    Special(&'static str),
    Str(String),
    Time(String),
}

impl Scalar {
    fn value(&self, text: &str) -> Result<Value, Error> {
        match self {
            Scalar::Null => Ok(Value::Null),
            Scalar::Bool(b) => Ok(Value::Bool(*b)),
            Scalar::Int(digits) | Scalar::Uint(digits) | Scalar::Float(digits) => {
                Ok(number(digits))
            }
            Scalar::Special(_) => Err(not_json(format!("{text} isn't a JSON number"))),
            Scalar::Str(s) | Scalar::Time(s) => Ok(Value::String(s.clone())),
        }
    }

    fn key(&self, text: &str) -> Result<String, Error> {
        match self {
            Scalar::Null => Err(not_json("a key is null".to_string())),
            Scalar::Bool(b) => Ok(b.to_string()),
            Scalar::Int(digits) | Scalar::Uint(digits) => Ok(digits.clone()),
            Scalar::Time(_) => Err(not_json(format!("the key {text} is a !!timestamp"))),
            Scalar::Float(digits) => Ok(match digits.parse::<f64>() {
                Ok(f) if f.is_finite() => shortest(f as f32),
                _ => text.to_string(),
            }),
            Scalar::Special(name) => Ok(name.to_string()),
            Scalar::Str(s) => Ok(s.clone()),
        }
    }
}

fn shortest(f: f32) -> String {
    if f.is_infinite() {
        return if f > 0.0 { ".inf" } else { "-.inf" }.to_string();
    }
    let scientific = format!("{f:e}");
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => ("-", m),
        None => ("", mantissa),
    };
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    if !(-4..6).contains(&exponent) {
        let fraction = if digits.len() > 1 {
            format!(".{}", &digits[1..])
        } else {
            String::new()
        };
        let exponent_sign = if exponent < 0 { '-' } else { '+' };
        return format!(
            "{sign}{}{fraction}e{exponent_sign}{:02}",
            &digits[..1],
            exponent.abs()
        );
    }
    let point = exponent + 1;
    if point <= 0 {
        return format!(
            "{sign}0.{}{digits}",
            "0".repeat(point.unsigned_abs() as usize)
        );
    }
    let point = point as usize;
    if digits.len() <= point {
        format!("{sign}{digits}{}", "0".repeat(point - digits.len()))
    } else {
        format!("{sign}{}.{}", &digits[..point], &digits[point..])
    }
}

fn scalar(text: &str, style: ScalarStyle, tag: Option<&Tag>) -> Result<Scalar, Error> {
    let Some(tag) = tag.filter(|tag| !non_specific(tag)) else {
        return Ok(if style == ScalarStyle::Plain {
            resolve(text)
        } else {
            Scalar::Str(text.to_string())
        });
    };
    let Some(suffix) = core(tag) else {
        return Ok(Scalar::Str(text.to_string()));
    };
    let resolved = resolve(text);
    let (fits, kind) = match suffix {
        "binary" => return base64(text).map(Scalar::Str),
        "timestamp" => match timestamp(text) {
            Some(written) => return written.map(Scalar::Time),
            None => (None, "a date or a time"),
        },
        "int" => (
            matches!(resolved, Scalar::Int(_) | Scalar::Uint(_)).then_some(resolved),
            "an integer",
        ),
        "float" => (
            match resolved {
                Scalar::Int(digits) => Some(Scalar::Float(digits)),
                Scalar::Float(_) | Scalar::Special(_) => Some(resolved),
                _ => None,
            },
            "a number",
        ),
        "bool" => (
            matches!(resolved, Scalar::Bool(_)).then_some(resolved),
            "true or false",
        ),
        "null" => (matches!(resolved, Scalar::Null).then_some(resolved), "null"),
        _ => return Ok(Scalar::Str(text.to_string())),
    };
    fits.ok_or_else(|| invalid(format!("!!{suffix} `{text}` isn't {kind}")))
}

fn resolve(text: &str) -> Scalar {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => Scalar::Null,
        "true" | "True" | "TRUE" => Scalar::Bool(true),
        "false" | "False" | "FALSE" => Scalar::Bool(false),
        ".nan" | ".NaN" | ".NAN" => Scalar::Special(".nan"),
        ".inf" | ".Inf" | ".INF" | "+.inf" | "+.Inf" | "+.INF" => Scalar::Special(".inf"),
        "-.inf" | "-.Inf" | "-.INF" => Scalar::Special("-.inf"),
        _ => numeric(text).unwrap_or_else(|| Scalar::Str(text.to_string())),
    }
}

fn numeric(text: &str) -> Option<Scalar> {
    if !text.starts_with(|c: char| matches!(c, '+' | '-' | '.' | '0'..='9')) {
        return None;
    }
    if text.starts_with('.') && !underscores_between_digits(text) {
        return None;
    }
    let plain: String = text.chars().filter(|c| *c != '_').collect();
    let (negative, body) = match plain.as_bytes().first() {
        Some(b'-') => (true, &plain[1..]),
        Some(b'+') => (false, &plain[1..]),
        _ => (false, plain.as_str()),
    };
    if let Some(scalar) = integer(negative, body) {
        return scalar;
    }
    float(negative, body).map(Scalar::Float)
}

fn underscores_between_digits(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.iter().enumerate().all(|(i, b)| {
        *b != b'_'
            || (i > 0
                && bytes[i - 1].is_ascii_digit()
                && bytes.get(i + 1).is_some_and(u8::is_ascii_digit))
    })
}

fn integer(negative: bool, body: &str) -> Option<Option<Scalar>> {
    let (radix, digits, prefixed) = match body.get(..2) {
        Some("0x" | "0X") => (16, &body[2..], true),
        Some("0b" | "0B") => (2, &body[2..], true),
        Some("0o" | "0O") => (8, &body[2..], true),
        _ if body.len() > 1
            && body.bytes().all(|b| (b'0'..=b'7').contains(&b))
            && body.starts_with('0') =>
        {
            (8, &body[1..], false)
        }
        _ if !body.is_empty()
            && body.bytes().all(|b| b.is_ascii_digit())
            && (body == "0" || !body.starts_with('0')) =>
        {
            (10, body, false)
        }
        _ => return None,
    };
    let magnitude = if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        None
    } else {
        u128::from_str_radix(digits, radix).ok()
    };
    let largest = if negative {
        1 << 63
    } else {
        u128::from(u64::MAX)
    };
    match magnitude {
        Some(m) if m <= largest => {
            let sign = if negative && m != 0 { "-" } else { "" };
            let digits = format!("{sign}{m}");
            Some(Some(if m > i64::MAX as u128 && !negative {
                Scalar::Uint(digits)
            } else {
                Scalar::Int(digits)
            }))
        }
        _ if prefixed => Some(None),
        _ => None,
    }
}

fn timestamp(text: &str) -> Option<Result<String, Error>> {
    let b = text.as_bytes();
    let mut i = 0;
    let year = number_at(b, &mut i, 4, 4)?;
    let month = after(b, &mut i, b'-', 2)?;
    let day = after(b, &mut i, b'-', 2)?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if day < 1 || day > days {
        return None;
    }
    let date = format!("{year:04}-{month:02}-{day:02}");
    if i == b.len() {
        return Some(Ok(format!("{date}T00:00:00Z")));
    }
    let zoned = match b[i] {
        b'T' | b't' => true,
        b' ' => false,
        _ => return None,
    };
    i += 1;
    while !zoned && b.get(i) == Some(&b' ') {
        i += 1;
    }
    let hour = number_at(b, &mut i, 1, 2)?;
    let minute = after(b, &mut i, b':', 2)?;
    let second = after(b, &mut i, b':', 2)?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let mut fraction = "";
    if matches!(b.get(i), Some(b'.' | b',')) && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        let start = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        fraction = text[start..i.min(start + 9)].trim_end_matches('0');
    }
    let point = if fraction.is_empty() { "" } else { "." };
    let clock = format!("{date}T{hour:02}:{minute:02}:{second:02}{point}{fraction}");
    if !zoned {
        return (i == b.len()).then(|| Ok(format!("{clock}Z")));
    }
    let minutes = match &b[i..] {
        [b'Z'] => 0,
        [sign @ (b'+' | b'-'), h1, h2, b':', m1, m2] => {
            let two = |a: u8, b: u8| {
                (a.is_ascii_digit() && b.is_ascii_digit())
                    .then(|| i32::from(a - b'0') * 10 + i32::from(b - b'0'))
            };
            let (h, m) = (two(*h1, *h2)?, two(*m1, *m2)?);
            if h > 24 || m > 60 {
                return None;
            }
            if *sign == b'-' {
                -(h * 60 + m)
            } else {
                h * 60 + m
            }
        }
        _ => return None,
    };
    Some(match minutes.abs() {
        0 => Ok(format!("{clock}Z")),
        1440.. => Err(not_json(format!(
            "!!timestamp `{text}` has a time zone of 24 hours or more, which OPA can't write"
        ))),
        offset => Ok(format!(
            "{clock}{}{:02}:{:02}",
            if minutes < 0 { '-' } else { '+' },
            offset / 60,
            offset % 60
        )),
    })
}

fn after(b: &[u8], i: &mut usize, separator: u8, most: usize) -> Option<u32> {
    if b.get(*i) != Some(&separator) {
        return None;
    }
    *i += 1;
    number_at(b, i, 1, most)
}

fn number_at(b: &[u8], i: &mut usize, least: usize, most: usize) -> Option<u32> {
    let start = *i;
    while *i - start < most && b.get(*i).is_some_and(u8::is_ascii_digit) {
        *i += 1;
    }
    if *i - start < least {
        return None;
    }
    std::str::from_utf8(&b[start..*i]).ok()?.parse().ok()
}

fn float(negative: bool, body: &str) -> Option<String> {
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let whole = &body[..i];
    let mut fraction = "";
    if bytes.get(i) == Some(&b'.') {
        let start = i + 1;
        i = start;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        fraction = &body[start..i];
    }
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let mut exponent = "";
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let start = i;
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let digits = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == digits {
            return None;
        }
        exponent = &body[start..i];
    }
    if i != bytes.len() {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let mut out = String::new();
    if negative {
        out.push('-');
    }
    out.push_str(if whole.is_empty() { "0" } else { whole });
    if !fraction.is_empty() {
        out.push('.');
        out.push_str(fraction);
    }
    out.push_str(exponent);
    Some(out)
}

fn base64(text: &str) -> Result<String, Error> {
    let mut bytes = Vec::new();
    let mut bits: u32 = 0;
    let mut count = 0;
    let mut padding = 0;
    for c in text.chars().filter(|c| !matches!(c, '\r' | '\n')) {
        let digit = match c {
            'A'..='Z' => c as u32 - 'A' as u32,
            'a'..='z' => c as u32 - 'a' as u32 + 26,
            '0'..='9' => c as u32 - '0' as u32 + 52,
            '+' => 62,
            '/' => 63,
            '=' => {
                padding += 1;
                continue;
            }
            _ => return Err(invalid("!!binary isn't base64")),
        };
        if padding > 0 {
            return Err(invalid("!!binary isn't base64"));
        }
        bits = bits << 6 | digit;
        count += 1;
        if count == 4 {
            bytes.extend([(bits >> 16) as u8, (bits >> 8) as u8, bits as u8]);
            bits = 0;
            count = 0;
        }
    }
    match (count, padding) {
        (0, 0) => {}
        (2, 2) => bytes.push((bits >> 4) as u8),
        (3, 1) => bytes.extend([(bits >> 10) as u8, (bits >> 2) as u8]),
        _ => return Err(invalid("!!binary isn't base64")),
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests;
