use crate::numbers::{
    Decimal, above_list_position, out_of_range, too_long, unusable_number, written_time,
};
use crate::patterns::valid_pattern;
use crate::print::{
    increment, json_string, key_as_written, number_text, one_line, path_with_brackets, print_path,
    print_path_as_written,
};
use crate::tree::*;
use crate::words::is_word;
use std::cmp::Ordering;
use std::collections::BTreeSet;

const UNKNOWN_NAME: &str = "unknown name ";

/// Lists what is written wrong in a check that was read.
///
/// The messages are in `ergo.rego`'s words and sorted. It only reads the tree and the names in `aliases`. Rules that need the policy's names, like an alias named like a subject, are left to the engine. The list is empty when nothing is wrong.
///
/// ```
/// use ergo_policy_sentences::{check_problems, parse_check};
///
/// let check = parse_check("x is not null").unwrap();
/// assert_eq!(check_problems(&check, &[]), [r#""is not null" is written "exists""#]);
/// ```
pub fn check_problems(check: &Check, aliases: &[&str]) -> Vec<String> {
    let mut found = check_base(check, &[]);
    if found.iter().all(|m| m.starts_with(UNKNOWN_NAME)) {
        found.extend(check_self(check, aliases));
    }
    found.into_iter().collect()
}

/// Lists the `whose` conditions of a `from` line that compare a field with itself, when the line has no other problem.
///
/// ```
/// use ergo_policy_sentences::{from_self_problems, parse_from};
///
/// let line = parse_from("things whose x is x").unwrap();
/// assert_eq!(from_self_problems(&line, &[]), ["whose: x is compared with itself"]);
/// ```
pub fn from_self_problems(line: &FromLine, aliases: &[&str]) -> Vec<String> {
    if !from_base(line).is_empty() {
        return Vec::new();
    }
    let mut out = BTreeSet::new();
    for condition in &line.whose {
        let FromCondition::Condition(condition) = condition else {
            continue;
        };
        if condition.that {
            continue;
        }
        let Left::Path(path) = &condition.left else {
            continue;
        };
        if let Some(term) = self_term(&condition.phrase)
            && same_path(path, term, aliases, true)
        {
            out.insert(format!(
                "whose: {} is compared with itself",
                print_path(term, Side::Left, aliases)
            ));
        }
    }
    out.into_iter().collect()
}

/// Lists only the problems of a check that come from a field compared with itself.
///
/// It gives what [`check_problems`] gives when the check has no other problem, and an empty list otherwise.
///
/// ```
/// use ergo_policy_sentences::{check_self_problems, parse_check};
///
/// let check = parse_check("x equals x").unwrap();
/// assert_eq!(check_self_problems(&check, &[]), ["x is compared with itself"]);
/// ```
pub fn check_self_problems(check: &Check, aliases: &[&str]) -> Vec<String> {
    if check_base(check, &[]).is_empty() {
        check_self(check, aliases).into_iter().collect()
    } else {
        Vec::new()
    }
}

/// Lists what is written wrong in a `for` line that was read.
///
/// The messages are in `ergo.rego`'s words and sorted. It only reads the tree and the names in `aliases`. Rules that need the policy's names, like an alias named like a subject, are left to the engine. The list is empty when nothing is wrong.
pub fn for_problems(line: &ForLine, aliases: &[&str]) -> Vec<String> {
    let mut found = for_base(line, &[]);
    if found.iter().all(|m| m.starts_with(UNKNOWN_NAME)) {
        found.extend(for_self(line, aliases));
    }
    found.into_iter().collect()
}

/// Lists what is written wrong in a `from` line that was read.
///
/// The messages are in `ergo.rego`'s words and sorted. Rules that need the policy's names are left to the engine. The list is empty when nothing is wrong.
pub fn from_problems(line: &FromLine) -> Vec<String> {
    from_base(line).into_iter().collect()
}

/// Tells whether the engine reads the conditions of a `from` line that was read: when nothing is wrong, or only a root on the left of a `whose`.
///
/// ```
/// use ergo_policy_sentences::{from_conditions_read, parse_from};
///
/// assert!(from_conditions_read(&parse_from("prs whose $params.q is 1").unwrap()));
/// assert!(!from_conditions_read(&parse_from("prs whose $w is 1").unwrap()));
/// ```
pub fn from_conditions_read(line: &FromLine) -> bool {
    let walk = from_walk(line);
    walk.out.is_subset(&walk.roots)
}

/// Lists what is written wrong in an example's `when` line that was read.
///
/// The messages are the ones a check gives for the same rule, like `unknown name $foo` or `number out of range: 1e400`, and the ones only a `when` line gives, like `a when line changes the input, never $params`, sorted. The list is empty when nothing is wrong.
///
/// ```
/// use ergo_policy_sentences::{parse_when, when_problems};
///
/// let line = parse_when("$foo becomes 1").unwrap();
/// assert_eq!(when_problems(&line), ["unknown name $foo"]);
/// ```
pub fn when_problems(line: &WhenLine) -> Vec<String> {
    when_base(line).into_iter().collect()
}

const WALK_TOO_LONG: &str = "every and one of over more than ten steps aren't supported yet";
const MOST_WALK_STEPS: usize = 10;
const WHEN_PARAMS: &str = "a when line changes the input, never $params";
const EXAMPLE_FOR_PARAMS: &str = "an example's for line reads the input, never $params";
pub(crate) const WHEN_POSITION: &str =
    "in a when line, a position takes the place of every and one of";
const EXAMPLE_FOR_POSITION: &str =
    "in an example's for line, a position takes the place of every and one of";
const WHEN_WHOLE_INPUT: &str = "a when line changes a part of the input, not the whole of it";
const EXAMPLE_FOR_WHOLE_INPUT: &str =
    "an example's for line takes a list inside the input, not the whole of it";

fn whole_input(path: &Path) -> bool {
    path.start == Start::Input && path.steps.is_empty() && path.position.is_none()
}

pub(crate) fn when_base(line: &WhenLine) -> BTreeSet<String> {
    let mut walk = Walk::default();
    let (choices, path, value) = match line {
        WhenLine::Becomes {
            choices,
            path,
            value,
            ..
        } => (*choices, path, Some(value)),
        WhenLine::GoesMissing { choices, path, .. } => (*choices, path, None),
        WhenLine::Gets { path, value } | WhenLine::AppearsAs { path, value } => {
            (None, path, Some(value))
        }
        WhenLine::GoesInReverseOrder { path } => (None, path, None),
    };
    walk.subject_path(path);
    if path.start == Start::Params {
        walk.out.insert(WHEN_PARAMS.to_string());
    }
    if whole_input(path) {
        walk.out.insert(WHEN_WHOLE_INPUT.to_string());
    }
    if choices.is_some() && path.position.is_some() {
        walk.out.insert(WHEN_POSITION.to_string());
    }
    if choices.is_some() && written_steps(path) > MOST_WALK_STEPS {
        walk.out.insert(WALK_TOO_LONG.to_string());
    }
    match value {
        Some(WhenValue::Value(value, _)) => walk.value(value),
        Some(WhenValue::Path(path)) => walk.subject_path(path),
        Some(WhenValue::Named(name, _)) if bad_name(name) => {
            walk.out.insert(format!("{name} can't name a value"));
        }
        Some(WhenValue::Named(..)) | None => {}
    }
    walk.finish()
}

/// Lists what is written wrong in an example's `for` line that was read.
///
/// The messages are the ones a check's `for` line gives for the same rule, like `x is given twice`, and the ones only an example's `for` line gives, like `an example's for line reads the input, never $params`, sorted. The list is empty when nothing is wrong.
pub fn example_for_problems(line: &ExampleForLine) -> Vec<String> {
    example_for_base(line).into_iter().collect()
}

fn example_alias(item: &ExampleForItem) -> &str {
    match item {
        ExampleForItem::Walk { alias, .. } | ExampleForItem::Pick { alias, .. } => alias,
    }
}

fn example_path(item: &ExampleForItem) -> &Path {
    match item {
        ExampleForItem::Walk { path, .. } | ExampleForItem::Pick { path, .. } => path,
    }
}

pub(crate) fn example_for_base(line: &ExampleForLine) -> BTreeSet<String> {
    let mut walk = Walk::default();
    let aliases: Vec<&str> = line.items.iter().map(example_alias).collect();
    for (n, item) in line.items.iter().enumerate() {
        let alias = aliases[n];
        if aliases[..n].contains(&alias) {
            walk.out.insert(format!("{alias} is given twice"));
        }
        if bad_name(alias) {
            walk.out.insert(format!("{alias} can't be an alias"));
        }
        if let ExampleForItem::Pick {
            position: Position::Item { number, .. },
            ..
        } = item
        {
            walk.index(number);
        }
        let path = example_path(item);
        if matches!(item, ExampleForItem::Walk { .. }) && path.position.is_some() {
            walk.out.insert(EXAMPLE_FOR_POSITION.to_string());
        }
        walk.subject_path(path);
        if path.start == Start::Params {
            walk.out.insert(EXAMPLE_FOR_PARAMS.to_string());
        }
        if matches!(item, ExampleForItem::Walk { .. }) && whole_input(path) {
            walk.out.insert(EXAMPLE_FOR_WHOLE_INPUT.to_string());
        }
        if written_steps(path) > MOST_WALK_STEPS {
            walk.out.insert(WALK_TOO_LONG.to_string());
        }
    }
    walk.finish()
}

fn reads_alias(path: &Path, alias: &str) -> bool {
    let start = match &path.start {
        Start::Field { key, dot: false } => key == alias,
        Start::FieldNamedBy(key) => reads_alias(key, alias),
        _ => false,
    };
    start
        || path.steps.iter().any(|step| {
            matches!(step, Step::NamedBy(key) | Step::Brackets(key) if reads_alias(key, alias))
        })
}

fn when_paths(line: &WhenLine) -> Vec<&Path> {
    let (path, value) = match line {
        WhenLine::Becomes { path, value, .. }
        | WhenLine::Gets { path, value }
        | WhenLine::AppearsAs { path, value } => (path, Some(value)),
        WhenLine::GoesMissing { path, .. } | WhenLine::GoesInReverseOrder { path } => (path, None),
    };
    let mut paths = vec![path];
    if let Some(WhenValue::Path(value)) = value {
        paths.push(value);
    }
    paths
}

/// Names each alias of an example's `for` line that neither a later item nor any of the example's `when` lines reads, like `nothing reads the alias d`.
///
/// A path reads an alias when it starts with it, bare, or names a key with it after `named by` or `field named by`, or in brackets. A path that starts with a dot, like `.d`, reads the field.
///
/// ```
/// use ergo_policy_sentences::{parse_example_for, parse_when, unread_aliases};
///
/// let line = parse_example_for("every deployments as d").unwrap();
/// let when = parse_when("every deployments.approvers becomes null").unwrap();
/// assert_eq!(unread_aliases(&line, &[when]), ["nothing reads the alias d"]);
/// ```
pub fn unread_aliases(line: &ExampleForLine, when: &[WhenLine]) -> Vec<String> {
    let in_when: Vec<&Path> = when.iter().flat_map(when_paths).collect();
    line.items
        .iter()
        .enumerate()
        .map(|(n, item)| (n, example_alias(item)))
        .filter(|(n, alias)| {
            let later = line.items[n + 1..]
                .iter()
                .any(|item| reads_alias(example_path(item), alias));
            !later && !in_when.iter().any(|path| reads_alias(path, alias))
        })
        .map(|(_, alias)| format!("nothing reads the alias {alias}"))
        .collect()
}

pub(crate) fn check_base(check: &Check, hidden: &[Condition]) -> BTreeSet<String> {
    let mut walk = Walk::default();
    for condition in hidden {
        walk.condition(condition);
    }
    for assertion in &check.assertions {
        walk.assertion(assertion);
    }
    walk.finish()
}

pub(crate) fn for_base(line: &ForLine, hidden: &[Condition]) -> BTreeSet<String> {
    let mut walk = Walk::default();
    for condition in hidden {
        walk.condition(condition);
    }
    let aliases: Vec<&str> = line.items.iter().map(alias_of).collect();
    for (n, item) in line.items.iter().enumerate() {
        if aliases[..n].contains(&aliases[n]) {
            walk.out.insert(format!("{} is given twice", aliases[n]));
        }
        walk.item(item, &aliases);
    }
    walk.finish()
}

pub(crate) fn sorted_base(sorted: &SortedBy) -> BTreeSet<String> {
    let mut walk = Walk::default();
    walk.path(&sorted.path);
    walk.sorted_ignoring(sorted);
    walk.finish()
}

pub(crate) fn path_base(path: &Path) -> BTreeSet<String> {
    let mut walk = Walk::default();
    walk.path(path);
    walk.finish()
}

pub(crate) fn lone_when_base(path: &Path) -> BTreeSet<String> {
    let mut walk = Walk::default();
    walk.subject_path(path);
    walk.finish()
}

pub(crate) fn from_base(line: &FromLine) -> BTreeSet<String> {
    from_walk(line).finish()
}

fn from_walk(line: &FromLine) -> Walk {
    let mut walk = Walk {
        from_line: true,
        ..Walk::default()
    };
    match &line.named_by_each_of {
        Some(each) => {
            walk.subject_path_with_tail(
                &line.path,
                &format!(" named by each of {}", print_path(each, Side::Right, &[])),
            );
            walk.subject_path(each);
        }
        None => walk.subject_path(&line.path),
    }
    for condition in &line.whose {
        match condition {
            FromCondition::Condition(condition) => {
                walk.condition_reading(condition, true);
            }
            FromCondition::Quantified {
                quantifier,
                path,
                options,
                phrase,
            } => {
                walk.if_any_with_some(*quantifier, options.if_any);
                walk.member_with_distinct(options.distinct, options.member);
                walk.left_root(path, false);
                walk.subject_path(path);
                walk.subject_operand = true;
                walk.phrase(phrase, true);
                walk.subject_operand = false;
            }
        }
    }
    walk
}

fn alias_of(item: &ForItem) -> &str {
    item.alias()
}

fn bad_name(name: &str) -> bool {
    is_word(name) || name == "params" || name == "input"
}

fn op_name(phrase: &Phrase) -> &'static str {
    match phrase {
        Phrase::Is { not: false, .. } => "is",
        Phrase::Is { not: true, .. } => "is not",
        Phrase::Order { order, .. } => match order {
            Order::AtLeast => "is at least",
            Order::AtMost => "is at most",
            Order::MoreThan => "is more than",
            Order::LessThan => "is less than",
        },
        Phrase::Between { not: false, .. } => "is between",
        Phrase::Between { not: true, .. } => "is not between",
        Phrase::OneOf { not: true, .. } => "is not one of",
        Phrase::OneOf { not: false, .. } => "is one of",
        Phrase::NonEmptyString => "is a non-empty string",
        Phrase::NotNonEmptyString => "is not a non-empty string",
        Phrase::Type(_) => "is a",
        Phrase::NotType(_) => "is not a",
        Phrase::DateTime(_) => "is a",
        Phrase::NotDateTime(_) => "is not a",
        Phrase::Empty { not: true } => "is not empty",
        Phrase::Empty { not: false } => "is empty",
        Phrase::Exists { not: true } => "does not exist",
        Phrase::Exists { not: false } => "exists",
        Phrase::ContainsAll(_) => "contains all of",
        Phrase::ContainsNone(_) => "contains none of",
        Phrase::ContainsSome(_) => "contains some of",
        Phrase::NotContainsAll(_) => "does not contain all of",
        Phrase::Contains { not: true, .. } => "does not contain",
        Phrase::Contains { not: false, .. } => "contains",
        Phrase::Matches { not: true, .. } => "does not match",
        Phrase::Matches { not: false, .. } => "matches",
        Phrase::StartsWith(_) => "starts with",
        Phrase::EndsWith(_) => "ends with",
        Phrase::NotStartsWith(_) => "does not start with",
        Phrase::NotEndsWith(_) => "does not end with",
        Phrase::Alphabetically {
            after: false,
            or_equal: false,
            ..
        } => "is alphabetically before",
        Phrase::Alphabetically {
            after: true,
            or_equal: false,
            ..
        } => "is alphabetically after",
        Phrase::Alphabetically {
            after: false,
            or_equal: true,
            ..
        } => "is alphabetically on or before",
        Phrase::Alphabetically {
            after: true,
            or_equal: true,
            ..
        } => "is alphabetically on or after",
        Phrase::Time { time, .. } => match time {
            TimeOrder::Before => "is before",
            TimeOrder::After => "is after",
            TimeOrder::OnOrAfter => "is on or after",
            TimeOrder::OnOrBefore => "is on or before",
        },
        Phrase::Ignoring { phrase, .. } => op_name(phrase),
    }
}

fn takes_ignoring(phrase: &Phrase) -> bool {
    matches!(
        phrase,
        Phrase::Is { within: None, .. }
            | Phrase::OneOf { .. }
            | Phrase::Contains { .. }
            | Phrase::ContainsAll(_)
            | Phrase::ContainsNone(_)
            | Phrase::ContainsSome(_)
            | Phrase::NotContainsAll(_)
            | Phrase::StartsWith(_)
            | Phrase::EndsWith(_)
            | Phrase::NotStartsWith(_)
            | Phrase::NotEndsWith(_)
            | Phrase::Alphabetically { .. }
    )
}

fn walked_list(phrase: &Phrase) -> Option<(&Path, &'static str)> {
    match phrase {
        Phrase::OneOf {
            not,
            list: List::Path(path),
        } => Some((path, if *not { "is not in" } else { "is in" })),
        Phrase::ContainsAll(List::Path(path))
        | Phrase::ContainsNone(List::Path(path))
        | Phrase::ContainsSome(List::Path(path))
        | Phrase::NotContainsAll(List::Path(path)) => Some((path, op_name(phrase))),
        _ => None,
    }
}

fn compared_operand(phrase: &Phrase) -> Option<&Operand> {
    match phrase {
        Phrase::Is { operand, .. }
        | Phrase::Contains { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => Some(operand),
        _ => None,
    }
}

fn compared_values(phrase: &Phrase) -> Option<&[Value]> {
    match phrase {
        Phrase::OneOf {
            list: List::Values(values, _),
            ..
        }
        | Phrase::ContainsAll(List::Values(values, _))
        | Phrase::ContainsNone(List::Values(values, _))
        | Phrase::ContainsSome(List::Values(values, _))
        | Phrase::NotContainsAll(List::Values(values, _)) => Some(values),
        _ => None,
    }
}

fn comparable(phrase: &Phrase) -> bool {
    matches!(
        phrase.bare(),
        Phrase::Is { .. } | Phrase::Order { .. } | Phrase::Between { .. }
    )
}

fn in_range_number(value: &Value) -> bool {
    matches!(value, Value::Number(n) if !unusable_number(n))
}

#[derive(Default)]
struct Walk {
    out: BTreeSet<String>,
    roots: BTreeSet<String>,
    counted: bool,
    from_line: bool,
    subject_operand: bool,
    subject_terms: bool,
}

impl Walk {
    fn finish(self) -> BTreeSet<String> {
        self.out
    }

    fn member_with_distinct(&mut self, distinct: bool, member: bool) {
        if distinct && member {
            self.out
                .insert("\"distinct\" can't go with \"every member of\"".to_string());
        }
    }

    fn if_any_with_some(&mut self, quantifier: Quantifier, if_any: bool) {
        if quantifier == Quantifier::Some && if_any {
            self.out
                .insert("\"if any\" can't go with \"some\"".to_string());
        }
    }

    fn index(&mut self, digits: &str) {
        if above_list_position(digits) {
            self.out
                .insert(format!("{digits} can't be a list position"));
        }
    }

    fn path(&mut self, path: &Path) {
        self.path_with_tail(path, "");
    }

    fn subject_path(&mut self, path: &Path) {
        self.subject_path_with_tail(path, "");
    }

    fn subject_path_with_tail(&mut self, path: &Path, tail: &str) {
        match &path.start {
            Start::FieldNamedBy(key) => {
                if let Some(Position::Item { number, .. }) = &path.position {
                    self.index(number);
                }
                self.key(key, tail);
            }
            _ => self.path_with_tail(path, tail),
        }
    }

    fn path_with_tail(&mut self, path: &Path, tail: &str) {
        if let Some(Position::Item { number, .. }) = &path.position {
            self.index(number);
        }
        match &path.start {
            Start::Field { key, dot: false } if is_word(key) => {
                self.out.insert(format!(
                    "\"{key}\" is a word of the grammar: write \".{key}\""
                ));
            }
            Start::Unknown(name) => {
                self.out.insert(format!("unknown name {name}"));
            }
            Start::FieldNamedBy(key) => {
                self.out.insert(FIELD_NAMED_BY_NOT_YET.to_string());
                self.key(key, tail);
            }
            _ => {}
        }
        let last = path
            .steps
            .iter()
            .rposition(|step| !matches!(step, Step::Index(_)))
            .unwrap_or(0);
        for (at, step) in path.steps.iter().enumerate() {
            let tail = if at == last { tail } else { "" };
            match step {
                Step::Index(digits) => self.index(digits),
                Step::NamedBy(key) => self.key(key, tail),
                Step::Brackets(key) => {
                    self.key(key, tail);
                    if at + 1 < path.steps.len() {
                        self.out.insert(format!(
                            "{}: nothing can follow [{}], which looks up a key: name the lookup as a part or on a for line",
                            path_with_brackets(path),
                            key_as_written(key)
                        ));
                    }
                }
                _ => {}
            }
        }
    }

    fn key(&mut self, key: &Path, tail: &str) {
        let nested = key
            .steps
            .iter()
            .any(|step| matches!(step, Step::NamedBy(_) | Step::Brackets(_)));
        if nested || !tail.is_empty() {
            let fix = if self.from_line {
                "name the first lookup as a subject, and start this line at its name"
            } else {
                "name the first lookup on a for line, like \"for: … named by … as x\""
            };
            self.out.insert(format!(
                "named by {}{tail}: a key can't hold another \"named by\": {fix}",
                key_as_written(key)
            ));
            if let Start::Unknown(name) = &key.start {
                self.out.insert(format!("unknown name {name}"));
            }
            self.inner_keys(key);
            return;
        }
        self.key_names(key);
    }

    fn key_names(&mut self, key: &Path) {
        match &key.start {
            Start::Unknown(name) => {
                self.out.insert(format!("unknown name {name}"));
            }
            Start::Field { key: name, .. } if bad_name(name) => {
                self.out.insert(format!("{name} can't be an alias"));
            }
            _ => {}
        }
        for step in &key.steps {
            if let Step::Index(digits) = step {
                self.index(digits);
            }
        }
        self.inner_keys(key);
    }

    fn inner_keys(&mut self, key: &Path) {
        for step in &key.steps {
            if let Step::NamedBy(inner) | Step::Brackets(inner) = step {
                self.key_names(inner);
            }
        }
    }

    fn number(&mut self, text: &str) {
        if out_of_range(text) {
            self.out.insert(format!("number out of range: {text}"));
        } else if too_long(text) {
            self.out.insert(format!(
                "number with more than 15 significant digits: {text}"
            ));
        }
    }

    fn value(&mut self, value: &Value) {
        if let Value::Number(text) = value {
            self.number(text);
        }
    }

    fn derived(&mut self, derived: &Derived) {
        self.derived_reading(derived, Self::path, false);
    }

    fn derived_reading(&mut self, derived: &Derived, list: fn(&mut Self, &Path), item: bool) {
        self.member_with_distinct(derived.distinct, derived.member);
        list(self, &derived.path);
        for condition in &derived.whose {
            self.condition_reading(condition, item);
        }
    }

    fn elapsed(&mut self, elapsed: &Elapsed) {
        self.path(&elapsed.from);
        self.path(&elapsed.to);
    }

    fn subject_elapsed(&mut self, elapsed: &Elapsed) {
        self.subject_path(&elapsed.from);
        self.subject_path(&elapsed.to);
    }

    fn term(&mut self, term: &Term) {
        match term {
            Term::Path(path) => self.path(path),
            Term::Number(text, _) => self.number(text),
            Term::Derived(derived) => self.derived(derived),
            Term::Elapsed(elapsed) => self.elapsed(elapsed),
        }
    }

    fn subject_term(&mut self, term: &Term) {
        match term {
            Term::Path(path) => self.subject_path(path),
            Term::Derived(derived) => self.derived_reading(derived, Self::subject_path, true),
            other => self.term(other),
        }
    }

    fn operand(&mut self, operand: &Operand) {
        let subject = std::mem::take(&mut self.subject_operand);
        let terms_on_the_subject = std::mem::take(&mut self.subject_terms) && subject;
        match operand {
            Operand::Value(value, _) => self.value(value),
            Operand::Field(terms) => match terms.as_slice() {
                [Term::Path(path)] if subject => self.subject_path(path),
                [Term::Elapsed(elapsed)] if subject => self.subject_elapsed(elapsed),
                _ if terms_on_the_subject => terms.iter().for_each(|t| self.subject_term(t)),
                _ => terms.iter().for_each(|t| self.term(t)),
            },
            Operand::Joined(pieces) => pieces.iter().for_each(|piece| {
                self.subject_operand = subject;
                self.operand(piece);
            }),
        }
    }

    fn joined(&mut self, operand: &Operand, within: bool) {
        let Operand::Joined(pieces) = operand else {
            return;
        };
        if within {
            self.out
                .insert("\"within\" can't take \"followed by\"".to_string());
        }
        for piece in pieces {
            match piece {
                Operand::Value(value, _) if !matches!(value, Value::String(_)) => {
                    self.out.insert("\"followed by\" takes text".to_string());
                }
                Operand::Field(terms) if !matches!(terms.as_slice(), [Term::Path(_)]) => {
                    self.out.insert(
                        "\"followed by\" can't take a \"count of\", a \"sum of\" or a \"plus\""
                            .to_string(),
                    );
                }
                _ => {}
            }
        }
    }

    fn list(&mut self, list: &List) {
        let subject = std::mem::take(&mut self.subject_operand);
        match list {
            List::Values(values, _) => values.iter().for_each(|v| self.value(v)),
            List::Path(path) if subject => self.subject_path(path),
            List::Path(path) => self.path(path),
        }
    }

    fn phrase(&mut self, phrase: &Phrase, quantified: bool) {
        let op = op_name(phrase);
        if quantified
            && matches!(
                phrase,
                Phrase::Contains { .. }
                    | Phrase::ContainsAll(_)
                    | Phrase::ContainsNone(_)
                    | Phrase::ContainsSome(_)
                    | Phrase::NotContainsAll(_)
            )
        {
            self.out.insert(format!(
                "\"{op}\" after \"every\" or \"some\" would check each item of the last list, not the list: put the walk on a for line"
            ));
        }
        match phrase {
            Phrase::Is {
                not,
                operand,
                within,
                ..
            } => {
                if *not && matches!(operand, Operand::Value(Value::Null, _)) {
                    self.out
                        .insert("\"is not null\" is written \"exists\"".to_string());
                }
                if let Some(within) = within {
                    if let Operand::Value(value, _) = operand
                        && !in_range_number(value)
                    {
                        self.out
                            .insert("\"within\" only compares numbers".to_string());
                    }
                    if let Some(decimal) = Decimal::read(within)
                        && !decimal.unusable()
                        && decimal.is_negative()
                    {
                        self.out
                            .insert("\"within\" needs a number of 0 or more".to_string());
                    }
                    self.number(within);
                }
                self.joined(operand, within.is_some());
                self.operand(operand);
            }
            Phrase::Order { operand, .. } => {
                if matches!(operand, Operand::Joined(_)) {
                    self.out
                        .insert(format!("\"{op}\" can't take \"followed by\""));
                }
                self.joined(operand, false);
                if let Operand::Value(value, _) = operand
                    && !matches!(value, Value::Number(_))
                {
                    self.out.insert(format!("\"{op}\" takes a number"));
                }
                self.operand(operand);
            }
            Phrase::Time { operand, .. } => {
                if matches!(operand, Operand::Joined(_)) {
                    self.out
                        .insert(format!("\"{op}\" can't take \"followed by\""));
                }
                self.joined(operand, false);
                if let Operand::Value(value, _) = operand {
                    let fine = match value {
                        Value::Number(_) => true,
                        Value::String(text) => written_time(text),
                        _ => false,
                    };
                    if !fine {
                        self.out
                            .insert(format!("\"{op}\" takes a time or a number"));
                    }
                }
                self.operand(operand);
            }
            Phrase::StartsWith(operand)
            | Phrase::EndsWith(operand)
            | Phrase::NotStartsWith(operand)
            | Phrase::NotEndsWith(operand)
            | Phrase::Alphabetically { operand, .. } => {
                if let Operand::Value(value, _) = operand
                    && !matches!(value, Value::String(_))
                {
                    self.out.insert(format!("\"{op}\" takes text"));
                }
                self.joined(operand, false);
                self.operand(operand);
            }
            Phrase::Contains { operand, .. } => {
                self.joined(operand, false);
                self.operand(operand);
            }
            Phrase::Between { min, max, .. } => {
                self.number(min);
                self.number(max);
                if let (Some(low), Some(high)) = (Decimal::read(min), Decimal::read(max))
                    && !low.unusable()
                    && !high.unusable()
                    && low.compare(&high) == Ordering::Greater
                {
                    self.out.insert("min above max".to_string());
                }
            }
            Phrase::OneOf { list, .. }
            | Phrase::ContainsAll(list)
            | Phrase::ContainsNone(list)
            | Phrase::ContainsSome(list)
            | Phrase::NotContainsAll(list) => {
                self.list(list);
            }
            Phrase::Matches { list, .. } => {
                if let List::Values(values, _) = list {
                    for value in values {
                        let text = match value {
                            Value::String(text) if valid_pattern(text) => continue,
                            Value::String(text) => json_string(text),
                            Value::Number(text) if unusable_number(text) => continue,
                            Value::Number(text) => number_text(text),
                            Value::True => "true".to_string(),
                            Value::False => "false".to_string(),
                            Value::Null => "null".to_string(),
                        };
                        self.out.insert(format!("invalid pattern {text}"));
                    }
                }
                self.list(list);
            }
            Phrase::Exists { .. }
            | Phrase::Empty { .. }
            | Phrase::NonEmptyString
            | Phrase::NotNonEmptyString
            | Phrase::Type(_)
            | Phrase::NotType(_)
            | Phrase::DateTime(_)
            | Phrase::NotDateTime(_) => {}
            Phrase::Ignoring { phrase, ignoring } => {
                let counted = std::mem::take(&mut self.counted);
                self.phrase(phrase, quantified);
                self.ignoring(phrase, *ignoring, counted);
            }
        }
        self.counted = false;
    }

    fn sorted_ignoring(&mut self, sorted: &SortedBy) {
        let Some(ignoring) = sorted.ignoring else {
            return;
        };
        let words = ignoring.words();
        if ignoring == Ignoring::SurroundingSpacesAndCase {
            self.out.insert(format!(
                "\"{words}\" is written \"{}\"",
                Ignoring::CaseAndSurroundingSpaces.words()
            ));
        }
        if !sorted.alphabetically {
            let field = print_path_as_written(&sorted.path, Side::Left, &[]);
            let field = match &sorted.path.start {
                Start::Field { dot: true, .. } if !field.starts_with('.') => format!(".{field}"),
                _ => field,
            };
            self.out.insert(format!(
                "\"sorted by\" can't take \"{words}\": to put text in order, write \"sorted by {field} alphabetically {words}\""
            ));
        }
    }

    fn ignoring(&mut self, phrase: &Phrase, ignoring: Ignoring, counted: bool) {
        let words = ignoring.words();
        if ignoring == Ignoring::SurroundingSpacesAndCase {
            self.out.insert(format!(
                "\"{words}\" is written \"{}\"",
                Ignoring::CaseAndSurroundingSpaces.words()
            ));
        }
        if let Some((path, op)) = walked_list(phrase)
            && written_steps(path) > 1
        {
            self.out
                .insert(format!("\"{op}\" can't take \"{words}\" yet"));
            return;
        }
        if !takes_ignoring(phrase) {
            let op = match phrase {
                Phrase::Is {
                    within: Some(_), ..
                } => "within",
                other => op_name(other),
            };
            self.out.insert(format!("\"{op}\" can't take \"{words}\""));
            return;
        }
        if counted {
            self.out.insert(format!(
                "\"{words}\" can't follow a \"count of\", a \"sum of\" or a \"plus\""
            ));
            return;
        }
        let text = |value: &Value| matches!(value, Value::String(_));
        let takes_text = match (compared_operand(phrase), compared_values(phrase)) {
            (Some(Operand::Value(value, _)), _) => text(value),
            (_, Some(values)) => values.iter().all(text),
            _ => true,
        };
        if !takes_text {
            self.out.insert(format!("\"{words}\" takes text"));
        }
        if let Some(Operand::Field(terms)) = compared_operand(phrase)
            && !matches!(terms.as_slice(), [Term::Path(_)])
        {
            self.out.insert(format!(
                "\"{words}\" can't take a \"count of\", a \"sum of\" or a \"plus\""
            ));
        }
    }

    fn after_terms(&mut self, terms: &[Term], phrase: &Phrase) {
        self.counted = true;
        if let Phrase::Is {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::Contains {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::StartsWith(Operand::Joined(_))
        | Phrase::EndsWith(Operand::Joined(_))
        | Phrase::NotStartsWith(Operand::Joined(_))
        | Phrase::NotEndsWith(Operand::Joined(_))
        | Phrase::Alphabetically {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::Order {
            operand: Operand::Joined(_),
            ..
        }
        | Phrase::Time {
            operand: Operand::Joined(_),
            ..
        } = phrase.bare()
        {
            self.out.insert(
                "\"followed by\" can't follow a \"count of\", a \"sum of\" or a \"plus\""
                    .to_string(),
            );
        }
        if !comparable(phrase) {
            self.out.insert(format!(
                "\"{}\" can't follow a \"count of\", a \"sum of\" or a \"plus\"",
                op_name(phrase)
            ));
        }
        if let [Term::Number(text, _)] = terms
            && !unusable_number(text)
        {
            self.out
                .insert("a number can't start a sentence".to_string());
        }
    }

    fn condition(&mut self, condition: &Condition) {
        self.condition_reading(condition, false);
    }

    fn condition_reading(&mut self, condition: &Condition, item: bool) {
        if condition.that {
            self.phrase(&condition.phrase, false);
            return;
        }
        match &condition.left {
            Left::Path(path) => self.left_root(path, true),
            Left::Derived(derived) => self.left_root(&derived.path, false),
            Left::Elapsed(elapsed) => {
                self.left_root(&elapsed.from, false);
                self.left_root(&elapsed.to, false);
            }
        }
        match &condition.left {
            Left::Path(path) if item => self.subject_path(path),
            Left::Path(path) => self.path(path),
            Left::Derived(derived) if item => {
                self.derived_reading(derived, Self::subject_path, false);
                self.after_terms(&[], &condition.phrase);
            }
            Left::Derived(derived) => {
                self.derived(derived);
                self.after_terms(&[], &condition.phrase);
            }
            Left::Elapsed(elapsed) if item => {
                self.subject_elapsed(elapsed);
                self.after_terms(&[], &condition.phrase);
            }
            Left::Elapsed(elapsed) => {
                self.elapsed(elapsed);
                self.after_terms(&[], &condition.phrase);
            }
        }
        self.item_phrase(&condition.phrase, item);
    }

    fn left_root(&mut self, path: &Path, in_place: bool) {
        if !matches!(path.start, Start::Params | Start::Input) {
            return;
        }
        let left = path_with_brackets(path);
        let field_named_by = if in_place && reads_as_key(path) {
            format!(", or write \"field named by {left}\" to read the field it names")
        } else {
            String::new()
        };
        let problem = format!(
            "{left} can't follow \"whose\", which reads a field of each item: put it on the right of the phrase{field_named_by}"
        );
        self.roots.insert(problem.clone());
        self.out.insert(problem);
    }

    fn item_phrase(&mut self, phrase: &Phrase, item: bool) {
        self.subject_operand = item;
        self.phrase(phrase, false);
        self.subject_operand = false;
    }

    fn field_of(&mut self, field: &Option<FieldOf>) {
        let Some(field) = field else { return };
        if field.path.position.is_some() {
            self.out.insert(PICK_PLACE.to_string());
        }
        self.path(&field.path);
        for condition in &field.that {
            self.condition(condition);
        }
        if field
            .that
            .iter()
            .any(|condition| holds_of(&condition.phrase))
        {
            self.out.insert(THAT_OF.to_string());
        }
    }

    fn assertion(&mut self, assertion: &Assertion) {
        match assertion {
            Assertion::Plain { path, phrase } => {
                self.subject_path(path);
                self.subject_phrase(phrase, true, false);
            }
            Assertion::Quantified {
                quantifier,
                path,
                options,
                whose,
                phrase,
                field,
            } => {
                self.if_any_with_some(*quantifier, options.if_any);
                self.member_with_distinct(options.distinct, options.member);
                self.field_of(field);
                match field {
                    None => self.subject_path(path),
                    Some(_) => self.path(path),
                }
                for condition in whose {
                    self.condition_reading(condition, true);
                }
                self.subject_phrase(phrase, field.is_none() || whose.is_empty(), true);
            }
            Assertion::Derived {
                terms,
                phrase,
                field,
            } => {
                self.field_of(field);
                match (terms.as_slice(), field) {
                    ([Term::Derived(derived)], None) => {
                        self.derived_reading(derived, Self::subject_path, true);
                    }
                    ([Term::Derived(derived)], Some(_)) => {
                        self.derived_reading(derived, Self::path, true);
                    }
                    ([Term::Elapsed(elapsed)], None) => self.subject_elapsed(elapsed),
                    (_, None) => terms.iter().for_each(|term| self.subject_term(term)),
                    _ => terms.iter().for_each(|term| self.term(term)),
                }
                self.after_terms(terms, phrase);
                let subject = match terms.as_slice() {
                    [Term::Derived(derived)] => field.is_none() || derived.whose.is_empty(),
                    [Term::Elapsed(_)] | [_, _, ..] => field.is_none(),
                    _ => false,
                };
                self.subject_phrase(phrase, subject, false);
            }
        }
    }

    fn subject_phrase(&mut self, phrase: &Phrase, subject: bool, quantified: bool) {
        self.subject_operand = subject;
        self.subject_terms = subject;
        self.phrase(phrase, quantified);
        self.subject_operand = false;
        self.subject_terms = false;
    }

    fn item(&mut self, item: &ForItem, aliases: &[&str]) {
        let alias = alias_of(item);
        if bad_name(alias) {
            self.out.insert(format!("{alias} can't be an alias"));
        }
        match item {
            ForItem::Walk {
                quantifier,
                path,
                whose,
                if_any,
                distinct,
                member,
                ..
            } => {
                self.if_any_with_some(*quantifier, *if_any);
                self.member_with_distinct(*distinct, *member);
                self.subject_path(path);
                for condition in whose {
                    self.condition_reading(condition, true);
                }
            }
            ForItem::Pick {
                position,
                path,
                whose,
                sorted_by,
                ..
            } => {
                if let Position::Item { number, .. } = position {
                    self.index(number);
                }
                self.subject_path(path);
                for condition in whose {
                    self.condition_reading(condition, true);
                }
                if let Some(sorted) = sorted_by {
                    self.subject_path(&sorted.path);
                    self.sorted_ignoring(sorted);
                    if sorted.path.position.is_some()
                        || matches!(
                            sorted.path.start,
                            Start::Params | Start::Input | Start::Unknown(_)
                        )
                    {
                        self.out
                            .insert("\"sorted by\" reads a field of each item".to_string());
                    } else {
                        let name = match &sorted.path.start {
                            Start::Field { key, dot: false } => Some(key.as_str()),
                            _ => None,
                        };
                        if let Some(name) = name
                            && aliases.contains(&name)
                        {
                            self.out.insert(format!(
                                "\"sorted by\" reads a field of the item, not {name}: write \".{name}\""
                            ));
                        }
                    }
                }
            }
            ForItem::Lookup { path, .. } => self.subject_path(path),
        }
    }
}

#[derive(PartialEq)]
enum Kind {
    That,
    Params,
    Input,
    Unknown(String),
    Field(String),
    FieldNamedBy(Box<Path>),
}

fn reads_as_key(path: &Path) -> bool {
    !path.steps.is_empty()
        && matches!(
            path.position,
            None | Some(Position::First)
                | Some(Position::Item {
                    from_last: false,
                    ..
                })
        )
        && path
            .steps
            .iter()
            .all(|step| matches!(step, Step::Key(_) | Step::BracketKey(_) | Step::Index(_)))
}

fn normal_step(step: &Step) -> Step {
    match step {
        Step::BracketKey(key) => Step::Key(key.clone()),
        Step::Brackets(reference) => Step::NamedBy(reference.clone()),
        other => other.clone(),
    }
}

fn lifted(path: &Path) -> (Option<Position>, Vec<Step>) {
    match (&path.position, &path.start, path.steps.last()) {
        (None, _, Some(Step::Index(number))) => (
            Some(Position::Item {
                number: increment(number),
                from_last: false,
                place: Place::default(),
            }),
            path.steps[..path.steps.len() - 1]
                .iter()
                .map(normal_step)
                .collect(),
        ),
        _ => (
            path.position.clone(),
            path.steps.iter().map(normal_step).collect(),
        ),
    }
}

fn kind_of(path: &Path) -> Kind {
    match &path.start {
        Start::That => Kind::That,
        Start::Params => Kind::Params,
        Start::Input => Kind::Input,
        Start::Unknown(name) => Kind::Unknown(name.clone()),
        Start::Field { key, .. } | Start::Quoted(key) => Kind::Field(key.clone()),
        Start::FieldNamedBy(key) => Kind::FieldNamedBy(key.clone()),
    }
}

fn dot_of(path: &Path) -> bool {
    matches!(path.start, Start::Field { dot: true, .. })
}

fn first_key(path: &Path) -> Option<&str> {
    match &path.start {
        Start::Field { key, .. } | Start::Quoted(key) => Some(key),
        _ => None,
    }
}

fn same_path(left: &Path, right: &Path, aliases: &[&str], left_own: bool) -> bool {
    if kind_of(left) != kind_of(right) || lifted(left) != lifted(right) {
        return false;
    }
    match first_key(left) {
        Some(key) if aliases.contains(&key) => {
            if left_own {
                dot_of(right)
            } else {
                dot_of(left) == dot_of(right)
            }
        }
        _ => true,
    }
}

fn self_term(phrase: &Phrase) -> Option<&Path> {
    let operand = match phrase.bare() {
        Phrase::Is { operand, .. }
        | Phrase::Order { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => operand,
        _ => return None,
    };
    match operand {
        Operand::Field(terms) => match terms.as_slice() {
            [Term::Path(path)] => Some(path),
            _ => None,
        },
        _ => None,
    }
}

/// The problem of a path that starts with `field named by`, which no place reads yet.
pub const FIELD_NAMED_BY_NOT_YET: &str = "\"field named by\" isn't supported yet here";

/// Stands for the subject's name in a problem, and the engine writes the name in its place.
pub const SUBJECT_MARK: char = '\u{1}';

fn marked_example(path: &str) -> String {
    let quoted = one_line(&json_string(&format!(".{path}")));
    format!("\"{SUBJECT_MARK}{}", quoted.trim_start_matches('"'))
}

fn phrase_operand_terms(phrase: &Phrase) -> &[Term] {
    match phrase.bare() {
        Phrase::Is { operand, .. }
        | Phrase::Order { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::Contains { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => match operand {
            Operand::Field(terms) => terms,
            _ => &[],
        },
        _ => &[],
    }
}

fn phrase_list_path(phrase: &Phrase) -> Option<&Path> {
    match phrase.bare() {
        Phrase::OneOf { list, .. }
        | Phrase::Matches { list, .. }
        | Phrase::ContainsAll(list)
        | Phrase::ContainsNone(list)
        | Phrase::ContainsSome(list)
        | Phrase::NotContainsAll(list) => match list {
            List::Path(path) => Some(path),
            List::Values(..) => None,
        },
        _ => None,
    }
}

pub(crate) const PICK_PLACE: &str =
    r#"a pick goes on a for line, like "for: first of items whose ok is true as x""#;

pub(crate) const THAT_OF: &str = "a \"that\" in front of the list can't have \"of\" on its right side: put the list on a for line";

fn index_in_words(path: &Path) -> bool {
    let Some(Step::Index(_)) = path.steps.last() else {
        return false;
    };
    let Some(place) = path.places.steps.0.get(path.steps.len() - 1) else {
        return false;
    };
    match (place.range(), path.places.start.range()) {
        (None, _) => true,
        (Some(index), Some(start)) => index.start < start.start,
        (Some(_), None) => false,
    }
}

fn path_holds_of(path: &Path) -> bool {
    path.position.is_some()
        || index_in_words(path)
        || matches!(&path.start, Start::FieldNamedBy(key) if path_holds_of(key))
        || path.steps.iter().any(|step| match step {
            Step::NamedBy(key) | Step::Brackets(key) => path_holds_of(key),
            _ => false,
        })
}

fn term_holds_of(term: &Term) -> bool {
    match term {
        Term::Path(path) => path_holds_of(path),
        Term::Derived(_) => true,
        Term::Elapsed(elapsed) => path_holds_of(&elapsed.from) || path_holds_of(&elapsed.to),
        Term::Number(..) => false,
    }
}

fn operand_holds_of(operand: &Operand) -> bool {
    match operand {
        Operand::Value(..) => false,
        Operand::Field(terms) => terms.iter().any(term_holds_of),
        Operand::Joined(pieces) => pieces.iter().any(operand_holds_of),
    }
}

pub(crate) fn holds_of(phrase: &Phrase) -> bool {
    let operand = match phrase.bare() {
        Phrase::Is { operand, .. }
        | Phrase::Order { operand, .. }
        | Phrase::Time { operand, .. }
        | Phrase::Contains { operand, .. }
        | Phrase::StartsWith(operand)
        | Phrase::EndsWith(operand)
        | Phrase::NotStartsWith(operand)
        | Phrase::NotEndsWith(operand)
        | Phrase::Alphabetically { operand, .. } => operand_holds_of(operand),
        _ => false,
    };
    operand || phrase_list_path(phrase).is_some_and(path_holds_of)
}

fn term_paths(term: &Term) -> Vec<&Path> {
    match term {
        Term::Derived(derived) => vec![&derived.path],
        Term::Elapsed(elapsed) => vec![&elapsed.from, &elapsed.to],
        _ => Vec::new(),
    }
}

fn rooted_start(path: &Path) -> bool {
    matches!(
        path.start,
        Start::Params | Start::Input | Start::Unknown(_) | Start::That
    )
}

fn focus_names(condition: &Condition, aliases: &[&str]) -> Vec<String> {
    let text = |path: &Path| print_path(path, Side::Left, &[]);
    let mut names = Vec::new();
    match &condition.left {
        Left::Path(path) if !condition.that && !rooted_start(path) => names.push(text(path)),
        Left::Derived(derived) if !rooted_start(&derived.path) => names.push(text(&derived.path)),
        Left::Elapsed(elapsed) => {
            for path in [&elapsed.from, &elapsed.to] {
                if !rooted_start(path) {
                    names.push(text(path));
                }
            }
        }
        _ => {}
    }
    let terms = phrase_operand_terms(&condition.phrase);
    let mut right: Vec<&Path> = terms
        .iter()
        .filter_map(|term| match term {
            Term::Path(path) => Some(path),
            _ => None,
        })
        .collect();
    right.extend(terms.iter().flat_map(term_paths));
    right.extend(phrase_list_path(&condition.phrase));
    for path in &right {
        let named = first_key(path).is_some_and(|key| aliases.contains(&key)) && !dot_of(path);
        if !rooted_start(path) && !named {
            names.push(text(path));
        }
    }
    let mut every_path: Vec<&Path> = match &condition.left {
        Left::Path(path) => vec![path],
        Left::Derived(derived) => vec![&derived.path],
        Left::Elapsed(elapsed) => vec![&elapsed.from, &elapsed.to],
    };
    every_path.extend(right);
    for path in every_path {
        for step in &path.steps {
            if let Step::NamedBy(key) | Step::Brackets(key) = step
                && let Some(name) = key.bare_name()
                && !aliases.contains(&name)
            {
                names.push(name.to_string());
            }
        }
    }
    names
}

fn sum_whose(whose: &[Condition], aliases: &[&str]) -> Vec<String> {
    let first = |that: bool| {
        whose
            .iter()
            .filter(|condition| condition.that == that)
            .flat_map(|condition| focus_names(condition, aliases))
            .next()
    };
    let mut out = Vec::new();
    if let Some(name) = first(false) {
        out.push(format!(
            "whose {name}: \"sum of\" adds up numbers, which have no fields: to keep numbers by their value, write \"that\" instead of \"whose\""
        ));
    }
    if let Some(name) = first(true) {
        out.push(format!(
            "that {name}: \"sum of\" adds up numbers, which have no fields, so {name} can't be read from one: to read the subject's {name}, write {}",
            marked_example(&name)
        ));
    }
    out
}

fn whose_self(whose: &[Condition], aliases: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for condition in whose {
        if condition.that {
            continue;
        }
        let Left::Path(path) = &condition.left else {
            continue;
        };
        let Some(term) = self_term(&condition.phrase) else {
            continue;
        };
        if same_path(path, term, aliases, true) {
            let text = print_path(path, Side::Left, &[]);
            out.insert(format!(
                "{text} is compared with itself, because in a \"whose\" it's read from the item: to read the subject's {text}, write {}",
                marked_example(&text)
            ));
        }
    }
    out
}

fn check_self(check: &Check, aliases: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for assertion in &check.assertions {
        match assertion {
            Assertion::Plain { path, phrase } => {
                if let Some(term) = self_term(phrase)
                    && same_path(path, term, aliases, false)
                {
                    out.insert(format!(
                        "{} is compared with itself",
                        print_path(path, Side::Left, aliases)
                    ));
                }
            }
            Assertion::Quantified { whose, .. } => {
                out.extend(whose_self(whose, aliases));
            }
            Assertion::Derived { terms, field, .. } => {
                if let Some(Term::Derived(derived)) = terms.last() {
                    out.extend(whose_self(&derived.whose, aliases));
                    if derived.kind == DerivedKind::Sum {
                        let kept = field.as_ref().map_or(&derived.whose, |field| &field.that);
                        out.extend(sum_whose(kept, aliases));
                    }
                }
            }
        }
    }
    out
}

fn for_self(line: &ForLine, aliases: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (n, item) in line.items.iter().enumerate() {
        let names: Vec<&str> = aliases
            .iter()
            .copied()
            .chain(line.items[..n].iter().map(alias_of))
            .collect();
        let whose = match item {
            ForItem::Walk { whose, .. } | ForItem::Pick { whose, .. } => whose.as_slice(),
            ForItem::Lookup { .. } => &[],
        };
        out.extend(whose_self(whose, &names));
    }
    out
}

fn written_steps(path: &Path) -> usize {
    let start = match path.start {
        Start::Field { .. } | Start::Quoted(_) | Start::FieldNamedBy(_) => 1,
        Start::That | Start::Params | Start::Input | Start::Unknown(_) => 0,
    };
    start + path.steps.len() + usize::from(path.position.is_some())
}
