/// The `check` rule: one or more assertions joined by `and`.
///
/// ```text
/// a is 1 and b exists
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Check {
    /// The assertions, in the order written.
    pub assertions: Vec<Assertion>,
}

/// The `assertion` rule: one statement a check makes.
///
/// ```text
/// x is 1
/// every xs whose y is 1 exists
/// count of xs is 2
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Assertion {
    /// A path followed by a phrase, like `x is 1`.
    Plain {
        /// The path being checked.
        path: Path,
        /// What is said about it.
        phrase: Phrase,
    },
    /// A walk over a list, like `every xs whose y is 1 exists`.
    Quantified {
        /// `every` or `some`.
        quantifier: Quantifier,
        /// The list walked.
        path: Path,
        /// The `distinct` and `if any` words.
        #[cfg_attr(feature = "serde", serde(flatten))]
        options: ListOptions,
        /// The `whose` conditions that pick items.
        whose: Vec<Condition>,
        /// The field read on each item the `whose` keeps, when it is written in front of the list with `of`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        field: Option<FieldOf>,
        /// What must hold for the items.
        phrase: Phrase,
    },
    /// A value worked out from a list, like `count of xs is 2`.
    Derived {
        /// The terms that make up the left side.
        terms: Vec<Term>,
        /// The field read on each item the `whose` of its one term keeps, when it is written in front of the list with `of`.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        field: Option<FieldOf>,
        /// What is said about the result.
        phrase: Phrase,
    },
}

/// The `field-of` rule: the field read on each item a `whose` keeps, written in front of the list with `of`.
///
/// ```text
/// status of
/// status that is not "skipped" of
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FieldOf {
    /// The field, read on each kept item.
    pub path: Path,
    /// The `that` conditions written between the field and `of`, which keep the field's values.
    pub that: Vec<Condition>,
    /// Where the field, its `that` conditions and the `of` are written.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub place: Place,
}

/// The `quantifier` rule: how many items must match.
///
/// ```text
/// every
/// some
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Quantifier {
    /// `every`.
    Every,
    /// `some`.
    Some,
}

/// The `condition` rule: a left side and a phrase, written after `whose`, or after `that` when it speaks of the item itself.
///
/// ```text
/// y is 1
/// that starts with "b"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Condition {
    /// What the condition looks at. For a condition written with `that`, the item itself.
    pub left: Left,
    /// What is said about it.
    pub phrase: Phrase,
    /// True when the condition is written `that <phrase>` and not `whose <left> <phrase>`.
    pub that: bool,
}

/// The left side of a condition.
///
/// ```text
/// y
/// count of ys
/// days elapsed from a to b
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Left {
    /// A path.
    Path(Path),
    /// A `count` or `sum`.
    Derived(Derived),
    /// A time between two paths.
    Elapsed(Elapsed),
}

/// The `term` rule: one part of a left side or an operand.
///
/// ```text
/// y
/// 1
/// count of ys
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Term {
    /// A path.
    Path(Path),
    /// A number, with its digits as written, and where it is written.
    #[cfg_attr(
        feature = "serde",
        serde(serialize_with = "without_place", deserialize_with = "with_no_place")
    )]
    Number(String, Place),
    /// A `count` or `sum`.
    Derived(Derived),
    /// A time between two paths.
    Elapsed(Elapsed),
}

/// The `derived` and `derived-left` rules: a `count` or `sum` of a list.
///
/// ```text
/// sum of ys
/// count of ys whose z is 1
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Derived {
    /// `count` or `sum`.
    pub kind: DerivedKind,
    /// The list.
    pub path: Path,
    /// True when `distinct` is written before the path, so that values exactly the same count once.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub distinct: bool,
    /// True when `member of` is written before the path, so that each member of the object at its end is an item.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub member: bool,
    /// The `whose` conditions that pick items.
    pub whose: Vec<Condition>,
}

/// The `derived` rule's choice of word.
///
/// ```text
/// count
/// sum
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DerivedKind {
    /// `count`.
    Count,
    /// `sum`.
    Sum,
}

/// The `elapsed` rule: the time between two paths.
///
/// ```text
/// hours elapsed from started to ended
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Elapsed {
    /// The unit of time.
    pub unit: Unit,
    /// The path for the start.
    pub from: Path,
    /// The path for the end.
    pub to: Path,
}

/// The `elapsed` rule's unit of time.
///
/// ```text
/// seconds
/// minutes
/// hours
/// days
/// weeks
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Unit {
    /// `seconds`.
    Seconds,
    /// `minutes`.
    Minutes,
    /// `hours`.
    Hours,
    /// `days`.
    Days,
    /// `weeks`.
    Weeks,
}

/// The `phrase` rule: what a check says about a value.
///
/// ```text
/// is empty
/// is one of 1, 2
/// is 1 within 2
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Phrase {
    /// `is` or `is not` a value, with an optional `within`.
    Is {
        /// True for `is not`.
        not: bool,
        /// The value compared with.
        operand: Operand,
        /// The `within` number, with its digits as written.
        within: Option<String>,
        /// Where the `within` number is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        within_place: Place,
    },
    /// `is at least`, `is at most`, `is more than` or `is less than`.
    Order {
        /// Which comparison.
        order: Order,
        /// The value compared with.
        operand: Operand,
    },
    /// `is between` or `is not between` two numbers.
    Between {
        /// True for `is not between`.
        not: bool,
        /// The lower number, with its digits as written.
        min: String,
        /// The upper number, with its digits as written.
        max: String,
        /// Where the lower number is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        min_place: Place,
        /// Where the upper number is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        max_place: Place,
    },
    /// `is one of` or `is not one of` a list.
    OneOf {
        /// True for `is not one of`.
        not: bool,
        /// The list of choices.
        list: List,
    },
    /// `exists` or `does not exist`.
    Exists {
        /// True for `does not exist`.
        not: bool,
    },
    /// `is empty` or `is not empty`.
    Empty {
        /// True for `is not empty`.
        not: bool,
    },
    /// `is a non-empty string`.
    NonEmptyString,
    /// `is not a non-empty string`.
    NotNonEmptyString,
    /// `is a` followed by a type, like `is a list`.
    Type(Type),
    /// `is not a` followed by a type, like `is not a list`.
    NotType(Type),
    /// `is a date`, `is a time` or `is a date or time`.
    DateTime(DateTime),
    /// `is not a date`, `is not a time` or `is not a date or time`.
    NotDateTime(DateTime),
    /// `contains` or `does not contain` a value.
    Contains {
        /// True for `does not contain`.
        not: bool,
        /// The value looked for.
        operand: Operand,
    },
    /// `contains all of` a list.
    ContainsAll(List),
    /// `contains none of` a list.
    ContainsNone(List),
    /// `contains some of` a list.
    ContainsSome(List),
    /// `does not contain all of` a list.
    NotContainsAll(List),
    /// `matches` or `does not match` one or more patterns.
    Matches {
        /// True for `does not match`.
        not: bool,
        /// The patterns.
        list: List,
    },
    /// `starts with` a value.
    StartsWith(Operand),
    /// `ends with` a value.
    EndsWith(Operand),
    /// `does not start with` a value.
    NotStartsWith(Operand),
    /// `does not end with` a value.
    NotEndsWith(Operand),
    /// `is alphabetically before`, `is alphabetically after`, `is alphabetically on or before` or `is alphabetically on or after` a value.
    Alphabetically {
        /// True for `after`, false for `before`.
        after: bool,
        /// True for `on or before` and `on or after`.
        or_equal: bool,
        /// The value compared with.
        operand: Operand,
    },
    /// A time comparison, like `is before`.
    Time {
        /// Which comparison.
        time: TimeOrder,
        /// The value compared with.
        operand: Operand,
    },
    /// A phrase followed by `ignoring` words, like `is "a" ignoring case`.
    Ignoring {
        /// The phrase the words follow.
        phrase: Box<Phrase>,
        /// Which words.
        ignoring: Ignoring,
    },
}

/// The `ignoring` rule: what a comparison of text leaves out.
///
/// ```text
/// ignoring case
/// ignoring surrounding spaces
/// ignoring case and surrounding spaces
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ignoring {
    /// `ignoring case`.
    Case,
    /// `ignoring surrounding spaces`.
    SurroundingSpaces,
    /// `ignoring case and surrounding spaces`.
    CaseAndSurroundingSpaces,
    /// `ignoring surrounding spaces and case`, which is read only to say it is written wrong.
    SurroundingSpacesAndCase,
}

impl Ignoring {
    /// The words as written, like `ignoring case`.
    ///
    /// ```
    /// use ergo_policy_sentences::Ignoring;
    ///
    /// assert_eq!(Ignoring::Case.words(), "ignoring case");
    /// ```
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Ignoring::Case => "ignoring case",
            Ignoring::SurroundingSpaces => "ignoring surrounding spaces",
            Ignoring::CaseAndSurroundingSpaces => "ignoring case and surrounding spaces",
            Ignoring::SurroundingSpacesAndCase => "ignoring surrounding spaces and case",
        }
    }
}

impl Phrase {
    /// The phrase without its `ignoring` words.
    ///
    /// ```
    /// use ergo_policy_sentences::{Ignoring, Phrase};
    ///
    /// let phrase = Phrase::Ignoring {
    ///     phrase: Box::new(Phrase::Exists { not: false }),
    ///     ignoring: Ignoring::Case,
    /// };
    /// assert_eq!(phrase.bare(), &Phrase::Exists { not: false });
    /// ```
    #[must_use]
    pub fn bare(&self) -> &Phrase {
        match self {
            Phrase::Ignoring { phrase, .. } => phrase,
            other => other,
        }
    }
}

/// The `order-phrase` rule: a comparison of numbers.
///
/// ```text
/// is at least
/// is at most
/// is more than
/// is less than
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Order {
    /// `is at least`.
    AtLeast,
    /// `is at most`.
    AtMost,
    /// `is more than`.
    MoreThan,
    /// `is less than`.
    LessThan,
}

/// The `time-phrase` rule: a comparison of times.
///
/// ```text
/// is before
/// is after
/// is on or after
/// is on or before
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeOrder {
    /// `is before`.
    Before,
    /// `is after`.
    After,
    /// `is on or after`.
    OnOrAfter,
    /// `is on or before`.
    OnOrBefore,
}

/// The `type` rule: a kind of value.
///
/// ```text
/// list
/// string
/// number
/// boolean
/// object
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Type {
    /// `list`.
    List,
    /// `string`.
    String,
    /// `number`.
    Number,
    /// `boolean`.
    Boolean,
    /// `object`.
    Object,
}

/// The words after `is a` in a date or time phrase.
///
/// ```text
/// date
/// time
/// date or time
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DateTime {
    /// `date`.
    Date,
    /// `time`.
    Time,
    /// `date or time`.
    DateOrTime,
}

/// The `operand` rule: what a phrase compares with.
///
/// ```text
/// 1
/// y
/// y plus 1
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Operand {
    /// A written value, and where it is written.
    #[cfg_attr(
        feature = "serde",
        serde(serialize_with = "without_place", deserialize_with = "with_no_place")
    )]
    Value(Value, Place),
    /// A field, or fields added with `plus`.
    Field(Vec<Term>),
    /// Pieces joined with `followed by`, each a written value or a field.
    Joined(Vec<Operand>),
}

/// The `list` rule: values written out, or a path to a list.
///
/// ```text
/// 1, 2
/// $params.allowed
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum List {
    /// Values written out, and where each is written.
    #[cfg_attr(
        feature = "serde",
        serde(serialize_with = "without_place", deserialize_with = "with_no_place")
    )]
    Values(Vec<Value>, Places),
    /// A path to a list.
    Path(Path),
}

/// The `value` rule: a written value.
///
/// ```text
/// "a"
/// 'a'
/// -1.5e3
/// true
/// null
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Value {
    /// A string, decoded.
    String(String),
    /// A number, with its digits as written.
    Number(String),
    /// `true`.
    True,
    /// `false`.
    False,
    /// `null`.
    Null,
}

/// The `path`, `right-path` and `it-path` rules: where to find a value.
///
/// ```text
/// a.b[1]
/// item 2 of xs
/// .empty
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Path {
    /// The `item N of`, `first of` or `last of` part, if any.
    pub position: Option<Position>,
    /// Where the path starts.
    pub start: Start,
    /// The steps after the start.
    pub steps: Vec<Step>,
    /// Where the path and its parts are written.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub places: PathPlaces,
}

impl Path {
    /// The bare name the path starts with, without a leading dot, like `k` in the key of `named by k.v`.
    ///
    /// ```
    /// use ergo_policy_sentences::{Step, parse_path};
    ///
    /// let path = parse_path("x named by k.v").unwrap();
    /// let Step::NamedBy(key) = &path.steps[0] else { panic!() };
    /// assert_eq!(key.bare_name(), Some("k"));
    /// ```
    pub fn bare_name(&self) -> Option<&str> {
        match &self.start {
            Start::Field { key, dot: false } => Some(key),
            _ => None,
        }
    }
}

/// The `position` rule: which item of a list.
///
/// ```text
/// item 3
/// item 2 from last
/// first
/// last
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Position {
    /// `item N` or `item N from last`.
    Item {
        /// The number, with its digits as written.
        number: String,
        /// True for `from last`.
        from_last: bool,
        /// Where the number is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        place: Place,
    },
    /// `first`.
    First,
    /// `last`.
    Last,
}

/// The `start`, `plain-right` and `it` rules: the first word of a path.
///
/// ```text
/// it
/// $params
/// $input
/// $other
/// name
/// .name
/// field named by k
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Start {
    /// The item a `that` condition reads. It has no spelling in a path.
    That,
    /// `$params`.
    Params,
    /// `$input`.
    Input,
    /// Any other `$` name, like `$foo`, kept with its `$`. It reads by the grammar and is written wrong, as an unknown name.
    Unknown(String),
    /// A word of the grammar written in quotes, like `"empty"`. It reads a parent subject called so, and otherwise the field.
    Quoted(String),
    /// A field name.
    Field {
        /// The name, decoded.
        key: String,
        /// True when written with a leading dot, like `.name`.
        dot: bool,
    },
    /// `field named by` a key: the field of the root whose name the key holds, like `field named by $params.f`. The key is everything written after `named by`, so the path has no steps after it.
    FieldNamedBy(Box<Path>),
}

/// The `step` rule: one move along a path.
///
/// ```text
/// .key
/// named by k
/// named by $params.a.b
/// [k]
/// [$params.a.b]
/// ["a b"]
/// [2]
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Step {
    /// `.key`.
    Key(String),
    /// `named by` a key: the path whose value names the key, which is everything written after `named by`. It starts at `$params`, at `$input`, at another `$` name, which is written wrong, or at a bare name.
    NamedBy(Box<Path>),
    /// A key in brackets, like `[k]` or `[$params.a.b]`, read as `named by` reads it.
    Brackets(Box<Path>),
    /// A quoted key in brackets, like `["a b"]`.
    BracketKey(String),
    /// A list index in brackets, like `[2]`, with its digits as written.
    Index(String),
}

/// The `for-line` rule: the items a check is run for.
///
/// ```text
/// every xs as x, last of ys as y
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ForLine {
    /// The items, in the order written.
    pub items: Vec<ForItem>,
}

/// The `for-item` rule: one item of a `for` line.
///
/// ```text
/// some xs whose a is 1 as x
/// last of ys sorted by d as y
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ForItem {
    /// `every` or `some` of a list.
    Walk {
        /// `every` or `some`.
        quantifier: Quantifier,
        /// The list walked.
        path: Path,
        /// True when `distinct` is written before the path, so that items exactly the same count once.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        distinct: bool,
        /// True when `member of` is written before the path, so that each member of the object at its end is an item.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// The `whose` conditions that pick items.
        whose: Vec<Condition>,
        /// True when `if any` is written.
        if_any: bool,
        /// The name given with `as`.
        alias: String,
        /// Where the name given with `as` is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        alias_place: Place,
    },
    /// One item at a position, like `last of ys`.
    Pick {
        /// Which item.
        position: Position,
        /// The list.
        path: Path,
        /// The `whose` conditions that pick items.
        whose: Vec<Condition>,
        /// The sort order, if written.
        sorted_by: Option<SortedBy>,
        /// The name given with `as`.
        alias: String,
        /// Where the name given with `as` is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        alias_place: Place,
    },
    /// One value named by a lookup, like `$params.limits named by f.severity as limit`.
    Lookup {
        /// The path, which ends with `named by` and its key.
        path: Path,
        /// The name given with `as`.
        alias: String,
        /// Where the name given with `as` is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        alias_place: Place,
    },
}

impl ForItem {
    /// The name given with `as`.
    ///
    /// ```
    /// use ergo_policy_sentences::parse_for;
    ///
    /// let line = parse_for("every xs as x, $params.m named by x.k as m").unwrap();
    /// assert_eq!(line.items[1].alias(), "m");
    /// ```
    pub fn alias(&self) -> &str {
        match self {
            ForItem::Walk { alias, .. }
            | ForItem::Pick { alias, .. }
            | ForItem::Lookup { alias, .. } => alias,
        }
    }

    /// The path the item reads.
    pub fn path(&self) -> &Path {
        match self {
            ForItem::Walk { path, .. }
            | ForItem::Pick { path, .. }
            | ForItem::Lookup { path, .. } => path,
        }
    }
}

/// The `sorted-by` rule: how a list is ordered before an item is picked.
///
/// ```text
/// sorted by created alphabetically
/// sorted by name alphabetically ignoring case
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SortedBy {
    /// The path to sort on.
    pub path: Path,
    /// True when `alphabetically` is written.
    pub alphabetically: bool,
    /// The `ignoring` words written after the field or after `alphabetically`, if any.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub ignoring: Option<Ignoring>,
}

/// The `from-line` rule: where a subject's items come from.
///
/// ```text
/// every a.b named by each of $params.l whose c is 1
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FromLine {
    /// True when the line starts with `every`.
    pub every: bool,
    /// True when `distinct` is written before the path, so that items exactly the same make one subject.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub distinct: bool,
    /// True when `member of` is written before the path, so that each member of the object at its end is an item.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub member: bool,
    /// The path to the items.
    pub path: Path,
    /// The path of the names, if `named by each of` is written.
    pub named_by_each_of: Option<Path>,
    /// The `whose` conditions.
    pub whose: Vec<FromCondition>,
}

/// The `from-condition` rule: one `whose` condition of a `from` line.
///
/// ```text
/// c is 1
/// some d.e, if any, exists
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FromCondition {
    /// A plain condition.
    Condition(Condition),
    /// A condition on some or every item of a list.
    Quantified {
        /// `every` or `some`.
        quantifier: Quantifier,
        /// The list.
        path: Path,
        /// The `distinct` and `if any` words.
        #[cfg_attr(feature = "serde", serde(flatten))]
        options: ListOptions,
        /// What must hold.
        phrase: Phrase,
    },
}

/// The words that change how a list is walked: `distinct` and `member of` before the path and `if any` after it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ListOptions {
    /// True when `distinct` is written before the path, so that items exactly the same count once.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub distinct: bool,
    /// True when `member of` is written before the path, so that each member of the object at its end is an item.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
    pub member: bool,
    /// True when `if any` is written.
    #[cfg_attr(feature = "serde", serde(default))]
    pub if_any: bool,
}

impl ListOptions {
    /// None of the words is written.
    pub const PLAIN: ListOptions = ListOptions {
        distinct: false,
        member: false,
        if_any: false,
    };
}

#[cfg(feature = "serde")]
fn is_false(value: &bool) -> bool {
    !*value
}

#[cfg(feature = "serde")]
fn without_place<T: serde::Serialize, P, S: serde::Serializer>(
    value: &T,
    _: &P,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    value.serialize(serializer)
}

#[cfg(feature = "serde")]
fn with_no_place<'de, T: serde::Deserialize<'de>, P: Default, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<(T, P), D::Error> {
    T::deserialize(deserializer).map(|value| (value, P::default()))
}

/// Where a part of a sentence is written: its start and its end, counted in characters of the line without the whitespace at its ends, from 0, with the end left out. A part that starts at `s` is at the column `s + 1` that a `SyntaxError` names.
///
/// A character is a Unicode scalar value, a Rust `char`, and a position in the Language Server Protocol counts UTF-16 code units, so a language server converts between them.
///
/// A place isn't part of what a sentence says. Every place equals every other and hashes to nothing, so two parts that read the same are equal wherever they are written, and no place is serialized. A part that wasn't read from a line, like one built by hand or read from JSON, has no place.
///
/// ```
/// use ergo_policy_sentences::parse_check;
///
/// let check = parse_check("approvals is at least 2").unwrap();
/// let again = parse_check("approvals   is at least 2").unwrap();
/// assert_eq!(check, again);
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Place(Option<(u32, u32)>);

impl Place {
    pub(crate) fn new(start: usize, end: usize) -> Place {
        Place(u32::try_from(start).ok().zip(u32::try_from(end).ok()))
    }

    pub(crate) fn starting_at(self, start: usize) -> Place {
        self.range()
            .map_or(self, |range| Place::new(start, range.end))
    }

    pub(crate) fn joined(self, other: Place) -> Place {
        match (self.range(), other.range()) {
            (Some(a), Some(b)) => Place::new(a.start.min(b.start), a.end.max(b.end)),
            (Some(_), None) => self,
            (None, _) => other,
        }
    }

    /// The characters the part is written in, or `None` when it wasn't read from a line or ends past the 4,294,967,295th character.
    #[must_use]
    pub fn range(&self) -> Option<std::ops::Range<usize>> {
        self.0.map(|(start, end)| start as usize..end as usize)
    }
}

impl PartialEq for Place {
    fn eq(&self, _: &Place) -> bool {
        true
    }
}

impl Eq for Place {}

impl std::hash::Hash for Place {
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}

/// Where each of several parts is written, in their order, like the values of a list. Like a [`Place`], it is never compared, hashed or serialized.
#[derive(Debug, Clone, Default)]
pub struct Places(pub Vec<Place>);

impl PartialEq for Places {
    fn eq(&self, _: &Places) -> bool {
        true
    }
}

impl Eq for Places {}

impl std::hash::Hash for Places {
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}

/// Where a path and its parts are written. Like a [`Place`], it is never compared, hashed or serialized.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct PathPlaces {
    /// The whole path, with its position, like `item 2 of xs`, and its leading dot.
    pub whole: Place,
    /// The start, like `pr`, `$params` or `"empty"`, without a leading dot.
    pub start: Place,
    /// Each step's name, in the order of the steps: the key of `.key`, the key of `named by k`, and what is between the brackets of `[k]`, `["a b"]` and `[2]`.
    pub steps: Places,
}

/// The `change-word` rule: `every` or `one of`, in an example's `when` line or `for` line.
///
/// ```text
/// every
/// one of
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Choices {
    /// `every`: every item it reaches, all at once.
    Every,
    /// `one of`: one item at a time.
    OneOf,
}

/// The `when-line` rule: how an example's input changes.
///
/// ```text
/// every d.approvers becomes d.author
/// d.approvers gets "ann"
/// d.approved_at goes missing
/// pr.commits goes in reverse order
/// d.approved_at appears as "2026-01-01"
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WhenLine {
    /// `<path> becomes <value>`, with `every` or `one of` in front or on its own.
    Becomes {
        /// `every` or `one of`, if written.
        choices: Option<Choices>,
        /// True when `member of` is written before the path.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// Where the value is set.
        path: Path,
        /// The new value.
        value: WhenValue,
    },
    /// `<path> goes missing`, with `every` or `one of` in front or on its own.
    GoesMissing {
        /// `every` or `one of`, if written.
        choices: Option<Choices>,
        /// True when `member of` is written before the path.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// What is removed.
        path: Path,
    },
    /// `<list> gets <value>`.
    Gets {
        /// The list the value is added to.
        path: Path,
        /// The value added.
        value: WhenValue,
    },
    /// `<list> goes in reverse order`.
    GoesInReverseOrder {
        /// The list whose items are put in reverse order.
        path: Path,
    },
    /// `<path> appears as <value>`: a field that isn't there is added.
    AppearsAs {
        /// The field added, in an object that is there.
        path: Path,
        /// The value of the field.
        value: WhenValue,
    },
}

/// The `when-value` rule: a value as the right side of a check reads it, or a value of `tests.values` named after `the value`.
///
/// ```text
/// "ann"
/// null
/// d.author
/// the value author_approval
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum WhenValue {
    /// A written value, and where it is written.
    #[cfg_attr(
        feature = "serde",
        serde(serialize_with = "without_place", deserialize_with = "with_no_place")
    )]
    Value(Value, Place),
    /// A path, read on the input as written.
    Path(Path),
    /// `the value <name>`: the value of that name in the policy's `tests.values`, and where the name is written.
    #[cfg_attr(
        feature = "serde",
        serde(serialize_with = "without_place", deserialize_with = "with_no_place")
    )]
    Named(String, Place),
}

/// The `example-for-line` rule: the items an example's `when` line changes, each with an alias.
///
/// ```text
/// every deployments as d, one of d.reviews as r
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ExampleForLine {
    /// The items, in the order written.
    pub items: Vec<ExampleForItem>,
}

/// The `example-for-item` rule: one item of an example's `for` line.
///
/// ```text
/// one of deployments as d
/// last of deployments as d
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ExampleForItem {
    /// `every` or `one of` a list.
    Walk {
        /// `every` or `one of`.
        choices: Choices,
        /// True when `member of` is written before the path.
        #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
        member: bool,
        /// The list walked.
        path: Path,
        /// The name given with `as`.
        alias: String,
        /// Where the name given with `as` is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        alias_place: Place,
    },
    /// One item at a position, like `last of deployments`.
    Pick {
        /// Which item.
        position: Position,
        /// The list.
        path: Path,
        /// The name given with `as`.
        alias: String,
        /// Where the name given with `as` is written.
        #[cfg_attr(feature = "serde", serde(skip))]
        alias_place: Place,
    },
}

/// Where a path is printed. It has no ABNF rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Side {
    /// On the left of a phrase.
    Left,
    /// On the right of a phrase.
    Right,
}
