/// How a line is read: as a check sentence, a `for` line, a `from` line, an example's `when` line or an example's `for` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineKind {
    /// A check sentence, read as [`parse_check`](crate::parse_check) reads it.
    Check,
    /// A check's `for` line, read as [`parse_for`](crate::parse_for) reads it.
    For,
    /// A `from` line, read as [`parse_from`](crate::parse_from) reads it.
    From,
    /// An example's `when` line, read as [`parse_when`](crate::parse_when) reads it.
    When,
    /// An example's `for` line, read as [`parse_example_for`](crate::parse_example_for) reads it.
    ExampleFor,
}

/// What can be typed next in a line, from [`suggest`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Suggestions {
    /// Where the word being typed starts, in characters from the start of the text given to [`suggest`].
    pub start: usize,
    /// The words of the grammar that can go there.
    pub words: Vec<String>,
    /// What else can go there.
    pub kinds: Vec<String>,
}

/// What can be typed next at the end of `before`.
pub fn suggest(_kind: LineKind, _before: &str) -> Suggestions {
    Suggestions::default()
}
