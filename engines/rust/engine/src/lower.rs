use crate::ops::walk::{Quantifier, Walk};
use crate::ops::{Check, present::Present, tally};
use crate::path::{self, OUTER, PartStart, Start, Step};
use crate::value::Decimal;
use ergo_policy_sentences as s;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const UNSUPPORTED_SUFFIX: &str = " isn't supported by this engine yet";
pub const MAX_POSITION: u64 = 9_007_199_254_740_991;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartDef {
    pub steps: Vec<Step>,
    pub id: Option<Vec<Step>>,
}

pub fn in_place(place: &str, problem: &str) -> String {
    if !problem.contains(FOLLOW_MARK) {
        return format!("{place}{problem}");
    }
    let kept = match place.rfind("line ") {
        Some(at)
            if place[at + 5..]
                .strip_suffix(": ")
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) =>
        {
            &place[..at]
        }
        _ => place,
    };
    let kept = kept.strip_suffix("for: ").unwrap_or(kept);
    format!("{kept}{problem}")
}

const FOLLOW_MARK: &str = ", which means the subject: for a field called ";

/// Which kinds of name a path may start from when it is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lookup {
    /// Start from a parent field.
    pub parents: bool,
    /// Start from a named part.
    pub parts: bool,
    /// Start from an alias.
    pub aliases: bool,
}

impl Lookup {
    /// Every kind of name may start a path.
    pub const ALL: Lookup = Lookup {
        parents: true,
        parts: true,
        aliases: true,
    };
    /// No kind of name may start a path.
    pub const NONE: Lookup = Lookup {
        parents: false,
        parts: false,
        aliases: false,
    };
}

#[derive(Debug, Clone, Default)]
pub struct Scope {
    left_reads_parents: bool,
    as_left: bool,
    item: bool,
    from_line: bool,
    parts: BTreeMap<String, PartDef>,
    parents: BTreeMap<String, BTreeMap<String, PartDef>>,
    for_aliases: BTreeSet<String>,
    pending: BTreeSet<String>,
    subject: Option<String>,
    rooted: bool,
    sort_key: bool,
    shadowed_subject: Option<String>,
}

fn not_a_position(number: &str) -> Vec<String> {
    vec![format!("{number} can't be a list position")]
}

fn position_of(number: &str) -> Result<u64, Vec<String>> {
    match number.parse::<u64>() {
        Ok(at) if (1..=MAX_POSITION).contains(&at) => Ok(at - 1),
        _ => Err(not_a_position(number)),
    }
}

fn index_of(number: &str) -> Result<u64, Vec<String>> {
    match number.parse::<u64>() {
        Ok(at) if at <= MAX_POSITION => Ok(at),
        _ => Err(not_a_position(number)),
    }
}

fn last_unsupported() -> Vec<String> {
    vec![
        "\"last of\" isn't supported yet here: pick the item on a for line, like \"for: last of commits as commit\""
            .to_string(),
    ]
}

pub const UNKNOWN_NAME: &str = "unknown name ";

fn key_steps(key: &s::Path) -> Result<Vec<Step>, Vec<String>> {
    let mut steps = Vec::new();
    let mut problems = Vec::new();
    for step in &key.steps {
        match step {
            s::Step::Key(name) | s::Step::BracketKey(name) => steps.push(Step::Key(name.clone())),
            s::Step::Index(number) => match index_of(number) {
                Ok(at) => steps.push(Step::Index(at)),
                Err(found) => problems.extend(found),
            },
            s::Step::NamedBy(_) | s::Step::Brackets(_) => return Err(Vec::new()),
        }
    }
    if problems.is_empty() {
        Ok(steps)
    } else {
        Err(problems)
    }
}

fn rooted_key(key: &s::Path) -> Option<Result<path::Path, Vec<String>>> {
    let start = match &key.start {
        s::Start::Params => Start::Params,
        s::Start::Input => Start::Input,
        _ => return None,
    };
    Some(key_steps(key).and_then(|mut steps| {
        steps.extend(position_step(&key.position)?);
        Ok(path::Path { start, steps })
    }))
}

fn position_step(position: &Option<s::Position>) -> Result<Option<Step>, Vec<String>> {
    match position {
        None => Ok(None),
        Some(s::Position::First) => Ok(Some(Step::Index(0))),
        Some(s::Position::Item {
            number,
            from_last: false,
            ..
        }) => position_of(number).map(|at| Some(Step::Index(at))),
        Some(_) => Err(last_unsupported()),
    }
}

fn key_names(key: &s::Path) -> usize {
    key.steps.len() + usize::from(key.position.is_some())
}

fn ancestor_key(key: &s::Path, ancestors: &[String]) -> Option<Result<Step, Vec<String>>> {
    let s::Start::Field {
        key: name,
        dot: false,
    } = &key.start
    else {
        return None;
    };
    if !ancestors.contains(name) {
        return None;
    }
    Some(key_steps(key).and_then(|mut steps| {
        steps.extend(position_step(&key.position)?);
        Ok(Step::Field(Box::new(path::Path {
            start: Start::Alias(name.clone()),
            steps,
        })))
    }))
}

pub fn keyed_steps(path: &s::Path, ancestors: &[String]) -> Result<Vec<Step>, Vec<String>> {
    let mut steps = Vec::new();
    let mut problems = Vec::new();
    for step in &path.steps {
        match step {
            s::Step::Key(key) | s::Step::BracketKey(key) => steps.push(Step::Key(key.clone())),
            s::Step::Index(number) => match index_of(number) {
                Ok(at) => steps.push(Step::Index(at)),
                Err(found) => problems.extend(found),
            },
            s::Step::NamedBy(key) | s::Step::Brackets(key) => match rooted_key(key) {
                Some(Ok(key)) => steps.push(Step::Ref(Box::new(key))),
                Some(Err(found)) => problems.extend(found),
                None => match (ancestor_key(key, ancestors), &key.start) {
                    (Some(Ok(step)), _) => steps.push(step),
                    (Some(Err(found)), _) => problems.extend(found),
                    (None, s::Start::Unknown(name)) => {
                        problems.push(format!("{UNKNOWN_NAME}{name}"))
                    }
                    (
                        None,
                        s::Start::Field {
                            key: name,
                            dot: false,
                        },
                    ) => problems.push(format!("unknown alias {name}")),
                    (None, _) => problems.push(format!(
                        "unknown alias {}",
                        key.bare_name().unwrap_or_default()
                    )),
                },
            },
        }
    }
    match position_step(&path.position) {
        Ok(Some(step)) => steps.push(step),
        Ok(None) => {}
        Err(found) => problems.extend(found),
    }
    if problems.is_empty() {
        Ok(steps)
    } else {
        Err(problems)
    }
}

pub fn part_steps(path: &s::Path) -> Result<Vec<Step>, Vec<String>> {
    let first = match &path.start {
        s::Start::Field { key, .. } | s::Start::Quoted(key) => Step::Key(key.clone()),
        s::Start::Params | s::Start::Input => {
            return Err(vec![
                "a part reads inside its subject, so it can't start at $params or $input"
                    .to_string(),
            ]);
        }
        s::Start::That => {
            return Err(vec![
                "that can only start a condition: write that first, like that is not empty"
                    .to_string(),
            ]);
        }
        s::Start::Unknown(name) => return Err(vec![format!("{UNKNOWN_NAME}{name}")]),
        s::Start::FieldNamedBy(_) => return from_line_steps(path, &[]),
    };
    let mut steps = vec![first];
    steps.extend(keyed_steps(path, &[])?);
    Ok(steps)
}

pub fn from_line_steps(path: &s::Path, ancestors: &[String]) -> Result<Vec<Step>, Vec<String>> {
    match &path.start {
        s::Start::FieldNamedBy(key) => keyed_steps(
            &s::Path {
                position: path.position.clone(),
                start: s::Start::Input,
                steps: vec![s::Step::NamedBy(key.clone())],
                places: s::PathPlaces::default(),
            },
            &[],
        ),
        _ => keyed_steps(path, ancestors),
    }
}

impl Scope {
    pub fn new() -> Scope {
        Scope::default()
    }

    pub fn with_part(mut self, alias: &str, part: PartDef) -> Scope {
        self.parts.insert(alias.to_string(), part);
        self
    }

    pub fn with_parent(mut self, name: &str, parts: BTreeMap<String, PartDef>) -> Scope {
        self.parents.insert(name.to_string(), parts);
        self
    }

    pub fn without_parent(mut self, name: &str) -> Scope {
        self.parents.remove(name);
        self
    }

    pub fn with_pending<'a>(mut self, names: impl IntoIterator<Item = &'a str>) -> Scope {
        self.pending = names.into_iter().map(str::to_string).collect();
        self
    }

    pub fn with_subject(mut self, name: &str) -> Scope {
        self.subject = Some(name.to_string());
        self
    }

    pub fn whose_left(&self, condition: &s::Condition) -> s::Condition {
        match &self.subject {
            Some(name) if self.item || self.from_line => left_dotted(condition, name),
            _ => condition.clone(),
        }
    }

    pub fn left_print_names(&self) -> Vec<String> {
        let mut names = self.parent_names();
        if self.from_line {
            names.extend(self.subject.iter().cloned());
        }
        names
    }

    pub fn for_from_line(mut self) -> Scope {
        self.from_line = true;
        self
    }

    pub fn item_scope_for_sort_key(&self, written: &s::Path) -> Scope {
        let named_like_subject = match &written.start {
            s::Start::Field { key, dot: false } | s::Start::Quoted(key) => {
                self.subject.as_deref() == Some(key.as_str())
            }
            _ => false,
        };
        let mut scope = self.clone();
        scope.sort_key = true;
        if named_like_subject {
            scope.shadowed_subject = scope.subject.take();
        }
        scope
    }

    pub fn sort_key_path(&self, written: &s::Path) -> s::Path {
        match &written.start {
            s::Start::Field { key, dot: false } | s::Start::Quoted(key)
                if self.parents.contains_key(key) || self.parts.contains_key(key) =>
            {
                name_dotted(written, key)
            }
            _ => written.clone(),
        }
    }

    pub fn with_for_alias(mut self, alias: &str) -> Scope {
        self.for_aliases.insert(alias.to_string());
        self
    }

    #[cfg(test)]
    pub fn parts(&self) -> &BTreeMap<String, PartDef> {
        &self.parts
    }

    pub fn parent_names(&self) -> Vec<String> {
        self.parents.keys().cloned().collect()
    }

    pub fn aliases(&self) -> Vec<String> {
        let mut names: BTreeSet<String> = self.parts.keys().cloned().collect();
        names.extend(self.parents.keys().cloned());
        names.extend(self.for_aliases.iter().cloned());
        names.extend(self.subject.iter().cloned());
        names.into_iter().collect()
    }

    fn step(&self, step: &s::Step) -> Result<Step, Vec<String>> {
        match step {
            s::Step::Key(key) | s::Step::BracketKey(key) => Ok(Step::Key(key.clone())),
            s::Step::Index(number) => index_of(number).map(Step::Index),
            s::Step::NamedBy(key) | s::Step::Brackets(key) => self.key_step(key),
        }
    }

    fn key_step(&self, key: &s::Path) -> Result<Step, Vec<String>> {
        if let Some(rooted) = rooted_key(key) {
            return rooted.map(|key| Step::Ref(Box::new(key)));
        }
        let name = match &key.start {
            s::Start::Unknown(name) => return Err(vec![format!("{UNKNOWN_NAME}{name}")]),
            s::Start::Field {
                key: name,
                dot: false,
            } => name,
            _ => return Err(Vec::new()),
        };
        let rest = key_steps(key)?;
        let names = key_names(key);
        if self.subject.as_ref().or(self.shadowed_subject.as_ref()) == Some(name) {
            let in_clause = self.item && !self.rooted && !self.from_line && !self.sort_key;
            if (in_clause || self.from_line) && names > 0 {
                let whole = PartDef {
                    steps: Vec::new(),
                    id: None,
                };
                let mut steps = rest;
                steps.extend(position_step(&key.position)?);
                let base = if self.from_line && self.item {
                    path::root(false)
                } else {
                    self.base()
                };
                return Ok(Step::Field(Box::new(path::Path {
                    start: part_start(name, base, &whole),
                    steps,
                })));
            }
            return Err(vec![format!(
                "named by {name}: {name} is the whole subject, so it can't name a key"
            )]);
        }
        if self.pending.contains(name) {
            return Err(vec![format!("unknown alias {name}")]);
        }
        if let Some(part) = self.parts.get(name) {
            if names == 0 {
                return Err(vec![format!(
                    "{} reads a part, which isn't supported yet",
                    crate::ops::message::quoted(&format!("named by {name}"))
                )]);
            }
            if part.steps.iter().any(|step| matches!(step, Step::Ref(_))) {
                return Err(vec![format!(
                    "{} reads a part, which isn't supported yet",
                    crate::ops::message::quoted(&format!(
                        "named by {}",
                        s::print_path(key, s::Side::Left, &[])
                    ))
                )]);
            }
            let mut steps = rest;
            steps.extend(position_step(&key.position)?);
            return Ok(Step::Field(Box::new(path::Path {
                start: part_start(name, self.base(), part),
                steps,
            })));
        }
        if let Some(parts) = self.parents.get(name)
            && names > 0
        {
            let mut steps = rest;
            steps.extend(position_step(&key.position)?);
            let start = match steps.first() {
                Some(Step::Key(next)) if parts.contains_key(next) => {
                    let part = &parts[next];
                    let named = format!(
                        "{}.{}",
                        crate::name::parent_key_text(name),
                        crate::name::key_text(next)
                    );
                    steps.remove(0);
                    part_start(&named, Start::Alias(name.clone()), part)
                }
                _ => Start::Alias(name.clone()),
            };
            return Ok(Step::Field(Box::new(path::Path { start, steps })));
        }
        if self.for_aliases.contains(name) || self.parents.contains_key(name) {
            let mut steps = rest;
            steps.extend(position_step(&key.position)?);
            return Ok(Step::Ref(Box::new(path::Path {
                start: Start::Alias(name.clone()),
                steps,
            })));
        }
        let mut steps = vec![Step::Key(name.clone())];
        steps.extend(rest);
        steps.extend(position_step(&key.position)?);
        Ok(Step::Field(Box::new(path::Path {
            start: if self.rooted {
                path::root(false)
            } else {
                Start::Subject
            },
            steps,
        })))
    }

    pub fn path(&self, path: &s::Path) -> Result<path::Path, Vec<String>> {
        self.read_path(path, Lookup::ALL)
    }

    pub fn counted_path(&self, path: &s::Path) -> Result<path::Path, Vec<String>> {
        if self.item && self.as_left {
            self.read_path(path, Lookup::NONE)
        } else if self.item {
            self.read_path(path, Lookup::ALL)
        } else if self.as_left {
            self.left_path(path)
        } else {
            self.path(path)
        }
    }

    pub fn term_path(&self, path: &s::Path) -> Result<path::Path, Vec<String>> {
        if self.as_left {
            self.left_path(path)
        } else {
            self.path(path)
        }
    }

    pub fn prints_left(&self) -> bool {
        self.as_left && !self.left_reads_parents && !self.item
    }

    pub fn as_left(&self) -> Scope {
        Scope {
            as_left: true,
            ..self.clone()
        }
    }

    pub fn left_path(&self, path: &s::Path) -> Result<path::Path, Vec<String>> {
        if self.item {
            self.read_path(path, Lookup::NONE)
        } else {
            self.read_path(
                path,
                Lookup {
                    parents: self.left_reads_parents,
                    parts: true,
                    aliases: self.left_reads_parents,
                },
            )
        }
    }

    pub fn in_item(&self) -> Scope {
        Scope {
            item: true,
            ..self.clone()
        }
    }

    pub fn rooted(&self) -> Scope {
        Scope {
            rooted: true,
            ..self.clone()
        }
    }

    pub fn in_tally_item(&self) -> Scope {
        Scope {
            item: true,
            as_left: false,
            ..self.clone()
        }
    }

    fn base(&self) -> Start {
        if self.item {
            Start::Alias(OUTER.to_string())
        } else {
            Start::Subject
        }
    }

    pub fn on_subject(&self) -> Scope {
        Scope {
            left_reads_parents: true,
            ..self.clone()
        }
    }

    fn follow_problem(&self, written: &s::Path, parts: bool) -> Option<String> {
        if self.from_line || (self.item && !self.rooted) {
            return None;
        }
        let subject = self.subject.as_deref()?;
        let key = match &written.start {
            s::Start::Field { key, dot: false } | s::Start::Quoted(key) if key == subject => key,
            _ => return None,
        };
        if !parts || written.steps.is_empty() {
            return None;
        }
        let mut names: Vec<&str> = self.aliases_ref();
        names.push(subject);
        let text = s::print_path_as_written(written, s::Side::Left, &names);
        let field = s::print_path_as_written(
            &s::Path {
                position: None,
                start: s::Start::Field {
                    key: key.clone(),
                    dot: true,
                },
                steps: written.steps.clone(),
                places: s::PathPlaces::default(),
            },
            s::Side::Left,
            &names,
        );
        Some(format!(
            "{text}: nothing can follow {subject}{FOLLOW_MARK}{subject}, write {}",
            crate::ops::message::quoted(&field)
        ))
    }

    fn aliases_ref(&self) -> Vec<&str> {
        let mut names: BTreeSet<&str> = self.parts.keys().map(String::as_str).collect();
        names.extend(self.parents.keys().map(String::as_str));
        names.extend(self.for_aliases.iter().map(String::as_str));
        names.into_iter().collect()
    }

    fn read_path(&self, written: &s::Path, lookup: Lookup) -> Result<path::Path, Vec<String>> {
        let mut problems = Vec::new();
        let mut steps = Vec::new();
        problems.extend(self.follow_problem(written, lookup.parts));
        for step in &written.steps {
            match self.step(step) {
                Ok(step) => steps.push(step),
                Err(found) => problems.extend(found),
            }
        }
        match position_step(&written.position) {
            Ok(Some(step)) => steps.push(step),
            Ok(None) => {}
            Err(found) => problems.extend(found),
        }
        if !problems.is_empty() {
            return Err(problems);
        }
        let (start, steps) = match &written.start {
            s::Start::That => (Start::Subject, steps),
            s::Start::Params => (Start::Params, steps),
            s::Start::Input => (Start::Input, steps),
            s::Start::Unknown(name) => return Err(vec![format!("{UNKNOWN_NAME}{name}")]),
            s::Start::Field { key, dot } => self.field_start(key, *dot, lookup, steps),
            s::Start::Quoted(key) => self.field_start(key, false, lookup, steps),
            s::Start::FieldNamedBy(key) if self.reads_field_named_by(key) => {
                (self.field_root(Start::Subject, false), {
                    let mut lookup = vec![self.key_step(key)?];
                    lookup.extend(steps);
                    lookup
                })
            }
            s::Start::FieldNamedBy(_) => return Err(vec![s::FIELD_NAMED_BY_NOT_YET.to_string()]),
        };
        Ok(path::Path { start, steps })
    }

    fn field_start(
        &self,
        key: &str,
        dot: bool,
        lookup: Lookup,
        mut steps: Vec<Step>,
    ) -> (Start, Vec<Step>) {
        if !dot {
            if lookup.parts && self.subject.as_deref() == Some(key) {
                let whole = PartDef {
                    steps: Vec::new(),
                    id: None,
                };
                return (part_start(key, self.base(), &whole), steps);
            }
            if lookup.parts
                && let Some(part) = self.parts.get(key)
            {
                return (part_start(key, self.base(), part), steps);
            }
            if lookup.parents
                && let Some(found) = self.parents.get(key)
            {
                if let Some(Step::Key(next)) = steps.first()
                    && let Some(part) = found.get(next)
                {
                    let name = format!(
                        "{}.{}",
                        crate::name::parent_key_text(key),
                        crate::name::key_text(next)
                    );
                    let start = part_start(&name, Start::Alias(key.to_string()), part);
                    steps.remove(0);
                    return (start, steps);
                }
                return (Start::Alias(key.to_string()), steps);
            }
            if lookup.aliases && self.for_aliases.contains(key) {
                return (Start::Alias(key.to_string()), steps);
            }
        }
        if self.parents.contains_key(key)
            || self.parts.contains_key(key)
            || self.for_aliases.contains(key)
            || ((dot || !lookup.parts) && self.subject.as_deref() == Some(key))
        {
            steps.insert(0, Step::Key(key.to_string()));
            return (self.field_root(Start::Own, true), steps);
        }
        steps.insert(0, Step::Key(key.to_string()));
        (self.field_root(Start::Subject, false), steps)
    }

    fn reads_field_named_by(&self, key: &s::Path) -> bool {
        self.item || self.from_line || !self.reads_a_for_alias(key)
    }

    fn reads_a_for_alias(&self, key: &s::Path) -> bool {
        matches!(&key.start, s::Start::Field { key: name, dot: false } if self.for_aliases.contains(name))
    }

    fn field_root(&self, start: Start, own: bool) -> Start {
        if self.rooted { path::root(own) } else { start }
    }

    pub fn value(&self, value: &s::Value) -> Result<Value, Vec<String>> {
        match value {
            s::Value::String(text) => Ok(Value::String(text.clone())),
            s::Value::True => Ok(Value::Bool(true)),
            s::Value::False => Ok(Value::Bool(false)),
            s::Value::Null => Ok(Value::Null),
            s::Value::Number(text) => number(text),
        }
    }
}

fn part_start(name: &str, base: Start, part: &PartDef) -> Start {
    Start::Part(Box::new(PartStart {
        name: name.to_string(),
        base,
        steps: part.steps.clone(),
        id: part.id.clone(),
    }))
}

fn number(text: &str) -> Result<Value, Vec<String>> {
    let out_of_range = || vec![format!("number out of range: {text}")];
    let decimal = Decimal::parse(text).ok_or_else(out_of_range)?;
    let float: f64 = text.parse().map_err(|_| out_of_range())?;
    if !float.is_finite() {
        return Err(out_of_range());
    }
    if decimal.is_zero() {
        if float != 0.0 {
            return Err(out_of_range());
        }
    } else if float.abs() < f64::MIN_POSITIVE {
        return Err(out_of_range());
    }
    if decimal.parts().1.len() > 15 {
        return Err(vec![format!(
            "number with more than 15 significant digits: {text}"
        )]);
    }
    serde_json::from_str::<Value>(text).map_err(|_| out_of_range())
}

const AFTER_QUANTIFIER: &str =
    "\"count of\", \"sum of\" and \"plus\" after \"every\" or \"some\" aren't supported yet";

fn phrase_terms(phrase: &s::Phrase) -> &[s::Term] {
    let phrase = phrase.bare();
    match phrase {
        s::Phrase::Is { operand, .. }
        | s::Phrase::Order { operand, .. }
        | s::Phrase::Contains { operand, .. }
        | s::Phrase::StartsWith(operand)
        | s::Phrase::EndsWith(operand)
        | s::Phrase::NotStartsWith(operand)
        | s::Phrase::NotEndsWith(operand)
        | s::Phrase::Alphabetically { operand, .. }
        | s::Phrase::Time { operand, .. } => match operand {
            s::Operand::Field(terms) => terms,
            s::Operand::Value(..) | s::Operand::Joined(_) => &[],
        },
        _ => &[],
    }
}

fn one_path(terms: &[s::Term]) -> bool {
    matches!(terms, [s::Term::Path(_)])
}

fn phrase_words(phrase: &s::Phrase) -> &'static str {
    let phrase = phrase.bare();
    match phrase {
        s::Phrase::Contains { not: false, .. } => "contains",
        s::Phrase::Contains { not: true, .. } => "does not contain",
        s::Phrase::StartsWith(_) => "starts with",
        s::Phrase::EndsWith(_) => "ends with",
        s::Phrase::NotStartsWith(_) => "does not start with",
        s::Phrase::NotEndsWith(_) => "does not end with",
        s::Phrase::Alphabetically {
            after: false,
            or_equal: false,
            ..
        } => "is alphabetically before",
        s::Phrase::Alphabetically {
            after: true,
            or_equal: false,
            ..
        } => "is alphabetically after",
        s::Phrase::Alphabetically {
            after: false,
            or_equal: true,
            ..
        } => "is alphabetically on or before",
        s::Phrase::Alphabetically {
            after: true,
            or_equal: true,
            ..
        } => "is alphabetically on or after",
        s::Phrase::Time { time, .. } => match time {
            s::TimeOrder::Before => "is before",
            s::TimeOrder::After => "is after",
            s::TimeOrder::OnOrAfter => "is on or after",
            s::TimeOrder::OnOrBefore => "is on or before",
        },
        s::Phrase::Is { not: false, .. } => "equals",
        s::Phrase::Is { not: true, .. } => "does not equal",
        s::Phrase::Order { order, .. } => match order {
            s::Order::AtLeast => "is at least",
            s::Order::AtMost => "is at most",
            s::Order::MoreThan => "is more than",
            s::Order::LessThan => "is less than",
        },
        _ => "",
    }
}

fn argument_problems(phrase: &s::Phrase) -> Vec<String> {
    let phrase = phrase.bare();
    let terms = phrase_terms(phrase);
    if terms.is_empty()
        || one_path(terms)
        || matches!(phrase, s::Phrase::Is { .. } | s::Phrase::Order { .. })
    {
        return Vec::new();
    }
    vec![format!(
        "\"{}\" can't take a \"count of\", a \"sum of\" or a \"plus\"",
        phrase_words(phrase)
    )]
}

const JOINED_AFTER_QUANTIFIER: &str =
    "\"followed by\" isn't supported yet after \"every\" or \"some\", or in a \"whose\"";

fn joined_problems(phrase: &s::Phrase) -> Vec<String> {
    let phrase = phrase.bare();
    let joined = matches!(
        phrase,
        s::Phrase::Is {
            operand: s::Operand::Joined(_),
            ..
        } | s::Phrase::Contains {
            operand: s::Operand::Joined(_),
            ..
        } | s::Phrase::StartsWith(s::Operand::Joined(_))
            | s::Phrase::EndsWith(s::Operand::Joined(_))
            | s::Phrase::NotStartsWith(s::Operand::Joined(_))
            | s::Phrase::NotEndsWith(s::Operand::Joined(_))
            | s::Phrase::Alphabetically {
                operand: s::Operand::Joined(_),
                ..
            }
    );
    if joined {
        vec![JOINED_AFTER_QUANTIFIER.to_string()]
    } else {
        Vec::new()
    }
}

fn after_quantifier_problems(phrase: &s::Phrase) -> Vec<String> {
    let terms = phrase_terms(phrase);
    if terms.is_empty() || one_path(terms) {
        return Vec::new();
    }
    vec![AFTER_QUANTIFIER.to_string()]
}

pub const ELAPSED_AFTER_QUANTIFIER: &str =
    "an elapsed time isn't supported yet after \"every\" or \"some\", or in a from line";

fn has_elapsed(terms: &[s::Term]) -> bool {
    terms.iter().any(|term| match term {
        s::Term::Elapsed(_) => true,
        s::Term::Derived(derived) => derived.whose.iter().any(|condition| {
            matches!(condition.left, s::Left::Elapsed(_))
                || has_elapsed(phrase_terms(&condition.phrase))
        }),
        _ => false,
    })
}

pub fn in_from_line(found: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for problem in found {
        let argument = problem.ends_with(" can't take a \"count of\", a \"sum of\" or a \"plus\"");
        if problem == ELAPSED_AFTER_QUANTIFIER {
            out.push(problem.clone());
        }
        if argument || problem == AFTER_QUANTIFIER || problem == ELAPSED_AFTER_QUANTIFIER {
            out.push(format!("whose: {problem}"));
        } else {
            out.push(problem);
        }
    }
    out
}

pub fn condition_elapsed_problems(condition: &s::Condition) -> Vec<String> {
    if matches!(condition.left, s::Left::Elapsed(_)) {
        return vec![ELAPSED_AFTER_QUANTIFIER.to_string()];
    }
    elapsed_after_quantifier_problems(&condition.phrase)
}

fn elapsed_after_quantifier_problems(phrase: &s::Phrase) -> Vec<String> {
    if has_elapsed(phrase_terms(phrase)) {
        vec![ELAPSED_AFTER_QUANTIFIER.to_string()]
    } else {
        Vec::new()
    }
}

pub fn name_dotted(path: &s::Path, name: &str) -> s::Path {
    match &path.start {
        s::Start::Field { key, dot: false } | s::Start::Quoted(key) if key == name => s::Path {
            start: s::Start::Field {
                key: key.clone(),
                dot: true,
            },
            ..path.clone()
        },
        _ => path.clone(),
    }
}

pub fn quoted_name_dotted(path: &s::Path, name: &str) -> s::Path {
    match &path.start {
        s::Start::Quoted(key) if key == name => name_dotted(path, name),
        _ => path.clone(),
    }
}

pub fn quoted_name_dotted_condition(condition: &s::FromCondition, name: &str) -> s::FromCondition {
    match condition {
        s::FromCondition::Condition(inner) => {
            s::FromCondition::Condition(left_mapped(inner, |path| quoted_name_dotted(path, name)))
        }
        s::FromCondition::Quantified {
            quantifier,
            path,
            options,
            phrase,
        } => s::FromCondition::Quantified {
            quantifier: *quantifier,
            path: quoted_name_dotted(path, name),
            options: *options,
            phrase: phrase.clone(),
        },
    }
}

pub fn left_dotted(condition: &s::Condition, name: &str) -> s::Condition {
    left_mapped(condition, |path| name_dotted(path, name))
}

fn left_mapped(condition: &s::Condition, map: impl Fn(&s::Path) -> s::Path) -> s::Condition {
    let left = match &condition.left {
        s::Left::Path(path) => s::Left::Path(map(path)),
        s::Left::Derived(derived) => s::Left::Derived(s::Derived {
            path: map(&derived.path),
            ..derived.clone()
        }),
        s::Left::Elapsed(elapsed) => s::Left::Elapsed(s::Elapsed {
            from: map(&elapsed.from),
            to: map(&elapsed.to),
            ..elapsed.clone()
        }),
    };
    s::Condition {
        left,
        ..condition.clone()
    }
}

fn with_problems(
    lowered: Result<Check, Vec<String>>,
    extra: Vec<String>,
) -> Result<Check, Vec<String>> {
    if extra.is_empty() {
        return lowered;
    }
    Err(lowered
        .err()
        .into_iter()
        .flatten()
        .filter(|problem| !problem.ends_with(UNSUPPORTED_SUFFIX))
        .chain(extra)
        .collect())
}

pub fn lower_condition(condition: &s::Condition, scope: &Scope) -> Result<Check, Vec<String>> {
    let condition = &scope.whose_left(condition);
    with_problems(
        lower_condition_phrase(condition, scope),
        argument_problems(&condition.phrase)
            .into_iter()
            .chain(joined_problems(&condition.phrase))
            .collect(),
    )
}

fn lower_condition_phrase(condition: &s::Condition, scope: &Scope) -> Result<Check, Vec<String>> {
    let aliases = scope.aliases();
    let names: Vec<&str> = aliases.iter().map(String::as_str).collect();
    if let Some(lowered) = tally::lower_condition(&condition.left, &condition.phrase, scope) {
        return match lowered {
            Ok(Some(check)) => Ok(check),
            Ok(None) => Err(unsupported(condition, &names)),
            Err(found) => Err(found),
        };
    }
    let s::Left::Path(left) = &condition.left else {
        return Err(unsupported(condition, &names));
    };
    if let s::Phrase::Exists { not } = &condition.phrase {
        return Ok(Check::Present(Present {
            path: scope.left_path(left)?,
            missing: *not,
        }));
    }
    match lower_with_operator_modules(left, &condition.phrase, scope) {
        Some(lowered) => lowered,
        None => Err(unsupported(condition, &names)),
    }
}

pub fn lower_assertion(assertion: &s::Assertion, scope: &Scope) -> Result<Check, Vec<String>> {
    let extra = match assertion {
        s::Assertion::Plain { phrase, .. } | s::Assertion::Derived { phrase, .. } => {
            argument_problems(phrase)
        }
        s::Assertion::Quantified { .. } => Vec::new(),
    };
    with_problems(lower_assertion_phrase(assertion, scope), extra)
}

fn lower_assertion_phrase(assertion: &s::Assertion, scope: &Scope) -> Result<Check, Vec<String>> {
    let scope = scope.on_subject();
    match assertion {
        s::Assertion::Plain { path, phrase } => match phrase {
            s::Phrase::Exists { not } => Ok(Check::Present(Present {
                path: scope.left_path(path)?,
                missing: *not,
            })),
            other => match tally::lower_assertion(assertion, &scope)
                .or_else(|| lower_with_operator_modules(path, other, &scope))
            {
                Some(lowered) => lowered,
                None => Err(unsupported_assertion(assertion, &scope)),
            },
        },
        s::Assertion::Quantified {
            quantifier,
            path,
            options,
            whose,
            field,
            phrase,
        } => lower_quantified(
            *quantifier,
            path,
            *options,
            &kept_whose(whose, field.as_ref()),
            field.as_ref(),
            phrase,
            &scope,
        ),
        s::Assertion::Derived { .. } => tally::lower_assertion(assertion, &scope)
            .unwrap_or_else(|| Err(unsupported_assertion(assertion, &scope))),
    }
}

fn unsupported_assertion(assertion: &s::Assertion, scope: &Scope) -> Vec<String> {
    let aliases = scope.aliases();
    let names: Vec<&str> = aliases.iter().map(String::as_str).collect();
    vec![format!(
        "{}{UNSUPPORTED_SUFFIX}",
        s::print_assertion(assertion, &names)
    )]
}

pub fn lower_for(
    line: &s::ForLine,
    assertions: &[s::Assertion],
    places: &[String],
    scope: &Scope,
) -> Result<Check, Vec<String>> {
    crate::ops::for_line::lower_for(line, assertions, places, scope)
}

pub const MOST_WALK_STEPS: usize = 10;

pub fn walk_steps(path: &path::Path) -> usize {
    let start = match &path.start {
        Start::Subject | Start::Own | Start::Input | Start::Params => 0,
        Start::Alias(_) => 1,
        Start::Part(part) => part.steps.len(),
    };
    start + path.steps.len()
}

pub fn with_members(mut path: path::Path, member: bool) -> path::Path {
    if member {
        path.steps.push(Step::Members);
    }
    path
}

pub fn walk_too_long(path: &path::Path) -> Option<String> {
    walk_too_long_before(path, None)
}

pub(crate) fn walk_too_long_before(
    path: &path::Path,
    field: Option<&s::FieldOf>,
) -> Option<String> {
    let field_steps = field.map_or(0, |field| 1 + field.path.steps.len());
    (walk_steps(path) + field_steps > MOST_WALK_STEPS)
        .then(|| "\"every\" and \"some\" over more than ten steps aren't supported yet".to_string())
}

pub(crate) fn names_a_for_alias(field: &s::FieldOf, scope: &Scope) -> bool {
    matches!(&field.path.start, s::Start::Field { key, dot: false } if scope.aliases().contains(key))
}

pub(crate) fn field_path(field: &s::FieldOf) -> s::Path {
    let start = match &field.path.start {
        s::Start::Field { key, .. } | s::Start::Quoted(key) | s::Start::Unknown(key) => {
            s::Start::Field {
                key: key.clone(),
                dot: false,
            }
        }
        other => other.clone(),
    };
    s::Path {
        position: None,
        start,
        steps: field.path.steps.clone(),
        places: s::PathPlaces::default(),
    }
}

fn kept_whose(whose: &[s::Condition], field: Option<&s::FieldOf>) -> Vec<s::Condition> {
    let mut all = whose.to_vec();
    all.extend(
        field
            .into_iter()
            .flat_map(|field| field.that.iter().cloned()),
    );
    all
}

pub fn lower_quantified(
    quantifier: s::Quantifier,
    path: &s::Path,
    options: s::ListOptions,
    whose: &[s::Condition],
    field: Option<&s::FieldOf>,
    phrase: &s::Phrase,
    scope: &Scope,
) -> Result<Check, Vec<String>> {
    let s::ListOptions {
        distinct,
        member,
        if_any,
    } = options;
    let mut problems = argument_problems(phrase);
    problems.extend(after_quantifier_problems(phrase));
    problems.extend(elapsed_after_quantifier_problems(phrase));
    problems.extend(joined_problems(phrase));
    let walk_path = match scope.left_path(path) {
        Ok(found) => {
            problems.extend(walk_too_long_before(&found, field));
            Some(with_members(found, member))
        }
        Err(found) => {
            problems.extend(found);
            None
        }
    };
    let item = scope.in_item();
    let mut conditions = Vec::new();
    for condition in whose {
        match lower_condition(condition, &item) {
            Ok(check) => conditions.push(check),
            Err(found) => problems.extend(found),
        }
    }
    let on_item = s::Path {
        position: None,
        start: s::Start::That,
        steps: Vec::new(),
        places: s::PathPlaces::default(),
    };
    let field = match field {
        Some(written) => match if names_a_for_alias(written, scope) {
            scope.left_path(&written.path)
        } else {
            item.left_path(&field_path(written))
        } {
            Ok(read) => {
                if let Err(found) = scope.left_path(&field_path(written)) {
                    problems.extend(found);
                }
                let aliases = scope.aliases();
                let names: Vec<&str> = aliases.iter().map(String::as_str).collect();
                let list_whose = &whose[..whose.len() - written.that.len()];
                Some(crate::ops::walk::Field {
                    name: s::print_kept(written, path, list_whose, &names),
                    path: read,
                    that: written.that.len(),
                })
            }
            Err(found) => {
                problems.extend(found);
                None
            }
        },
        None => None,
    };
    let check = match phrase {
        s::Phrase::Exists { not } => match item.left_path(&on_item) {
            Ok(path) => Some(Check::Present(Present {
                path,
                missing: *not,
            })),
            Err(found) => {
                problems.extend(found);
                None
            }
        },
        other => match lower_with_operator_modules(&on_item, other, &item.rooted()) {
            Some(Ok(check)) => Some(check),
            Some(Err(found)) => {
                problems.extend(found);
                None
            }
            None => None,
        },
    };
    if !problems.is_empty() {
        return Err(problems);
    }
    match (walk_path, check) {
        (Some(path), Some(check)) => Ok(Check::Walk(Box::new(Walk {
            quantifier: match quantifier {
                s::Quantifier::Every => Quantifier::Every,
                s::Quantifier::Some => Quantifier::Some,
            },
            path,
            distinct,
            whose: conditions,
            if_any,
            check: Box::new(check),
            for_aliases: item.for_aliases.iter().cloned().collect(),
            field,
        }))),
        _ => Err(vec![format!("every or some{UNSUPPORTED_SUFFIX}")]),
    }
}

fn unsupported(condition: &s::Condition, names: &[&str]) -> Vec<String> {
    vec![format!(
        "{}{UNSUPPORTED_SUFFIX}",
        s::print_condition(condition, names)
    )]
}

pub fn lower_with_operator_modules(
    path: &s::Path,
    phrase: &s::Phrase,
    scope: &Scope,
) -> Option<Result<Check, Vec<String>>> {
    crate::ops::compare::lower_phrase(path, phrase, scope)
        .or_else(|| crate::ops::lists::lower_phrase(path, phrase, scope))
}

#[cfg(test)]
mod tests;
