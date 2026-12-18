# ergo-policy-sentences

Part of [Ergo](https://github.com/finos-labs/ergo), which turns policy evaluation into a report that says what was checked, what failed and why. This crate is for tools that only need to read Ergo's sentences, like an editor or a linter.

Reads Ergo's check sentences, `for` lines, `from` lines, paths, and an example's `when` and `for` lines into a tree, and prints a tree back as a canonical sentence. It doesn't build reports, and its only dependency is `regex-syntax`, which it uses to check the patterns of `matches`, so an editor or a linter can use it without the engine. It builds for `wasm32-unknown-unknown`.

## What it gives

```rust,ignore
pub fn parse_check(line: &str) -> Result<Check, Vec<SyntaxError>>;
pub fn parse_for(line: &str) -> Result<ForLine, Vec<SyntaxError>>;
pub fn parse_from(line: &str) -> Result<FromLine, Vec<SyntaxError>>;
pub fn parse_path(line: &str) -> Result<Path, Vec<SyntaxError>>;
pub fn parse_when(line: &str) -> Result<WhenLine, Vec<SyntaxError>>;
pub fn parse_example_for(line: &str) -> Result<ExampleForLine, Vec<SyntaxError>>;

pub fn check_tokens(line: &str) -> Option<Vec<Token>>;
pub fn for_tokens(line: &str) -> Option<Vec<Token>>;
pub fn from_tokens(line: &str) -> Option<Vec<Token>>;
pub fn path_tokens(line: &str) -> Option<Vec<Token>>;
pub fn when_tokens(line: &str) -> Option<Vec<Token>>;
pub fn example_for_tokens(line: &str) -> Option<Vec<Token>>;

pub fn suggest(kind: LineKind, before: &str) -> Suggestions;

pub fn check_problems(check: &Check, aliases: &[&str]) -> Vec<String>;
pub fn check_self_problems(check: &Check, aliases: &[&str]) -> Vec<String>;
pub fn for_problems(line: &ForLine, aliases: &[&str]) -> Vec<String>;
pub fn from_problems(line: &FromLine) -> Vec<String>;
pub fn when_problems(line: &WhenLine) -> Vec<String>;
pub fn example_for_problems(line: &ExampleForLine) -> Vec<String>;
pub fn unread_aliases(line: &ExampleForLine, when: &[WhenLine]) -> Vec<String>;

pub fn print_check(check: &Check, aliases: &[&str]) -> String;
pub fn print_assertion(assertion: &Assertion, aliases: &[&str]) -> String;
pub fn print_for(line: &ForLine, aliases: &[&str]) -> String;
pub fn print_for_item(item: &ForItem, aliases: &[&str]) -> String;
pub fn print_from(line: &FromLine, aliases: &[&str], parents: &[&str]) -> String;
pub fn print_from_condition(condition: &FromCondition, aliases: &[&str], parents: &[&str]) -> String;
pub fn print_condition(condition: &Condition, aliases: &[&str]) -> String;
pub fn print_term(term: &Term, aliases: &[&str]) -> String;
pub fn print_left_term(term: &Term, aliases: &[&str], parents: &[&str]) -> String;
pub fn print_path(path: &Path, side: Side, aliases: &[&str]) -> String;

pub fn rust_pattern(pattern: &str) -> Option<String>;
```

## Using it

```rust
use ergo_policy_sentences::{check_problems, check_tokens, parse_check, print_check, Token, TokenKind};

let check = parse_check("approvals   is at least 2").unwrap();
assert!(check_problems(&check, &[]).is_empty());
assert_eq!(print_check(&check, &[]), "approvals is at least 2");

let wrong = parse_check("x is not null").unwrap();
assert_eq!(check_problems(&wrong, &[]), [r#""is not null" is written "exists""#]);

let errors = parse_check("x is \"a").unwrap_err();
assert_eq!(errors[0].message, "unclosed quote at column 6");
assert_eq!(errors[0].column, Some(6));

let stopped = parse_check("approved_by is a non empty string").unwrap_err();
assert_eq!(stopped[0].message, "doesn't parse");
assert_eq!(stopped[0].column, Some(18));
assert_eq!(stopped[0].expected, ["boolean", "date", "list", "non-empty", "number", "object", "string", "time"]);
assert_eq!(stopped[0].place.range(), Some(17..20));

let tokens = check_tokens("approvals is at least 2").unwrap();
assert_eq!(tokens[0], Token { start: 0, end: 9, kind: TokenKind::Start });
assert_eq!(tokens[4], Token { start: 22, end: 23, kind: TokenKind::Number });
```

An editor reads each line with the `parse_` function for its kind, shows the `SyntaxError`s of a line that doesn't read, and the `_problems` of one that does.

- `parse_check`, `parse_for`, `parse_from` and `parse_path` read what [`spec/sentences.abnf`](https://github.com/finos-labs/ergo/blob/main/spec/sentences.abnf) allows and nothing else. Whitespace at both ends is dropped: every character with Unicode's `White_Space` property, as [sentence.ends](https://github.com/finos-labs/ergo/blob/main/spec/syntax.md#the-grammar) lists them, which is what Rust's `str::trim` drops. Between words only spaces count, so a tab there doesn't read. A bare first key is never a word of the grammar: write `.empty` for a field called `empty`. A quoted first key, like `"empty"`, is read as `.empty`, and prints that way.
- When the grammar allows two readings, the tree is the one `ergo.rego` picks, and a line that the first choice can't finish is read the other way.
- A failed read gives the messages `ergo.rego` gives for the same line, in its order, as `SyntaxError { column, expected, message }`. `column` counts characters of the trimmed line from 1, and is set when the message names a column. For a `from` line the columns in a message count from the text after a leading `every`, as `ergo.rego` does.
- `doesn't parse` says nothing about where, so it also gets a hint that `ergo.rego` doesn't give: `column` is where the reading that got furthest stopped, and `expected` lists the words the line could have taken there, sorted, with `a path`, `a number`, `a string` or `a name` where one of those could go. They are the next words the reading could have taken at that point, which is not always what the author meant: `deployed_at is at most 7 days after built_at` stops at `days` and expects `and`, `followed`, `ignoring` or `plus`, but the author wants `days elapsed from built_at to deployed_at is at most 7`. The column counts in the trimmed line, for a `from` line too. A reading stops only between words, so `x isnt 1` stops at `isnt`, and when it reached the end of the line the column is one past the last character. `expected` is empty for every other message, and for `doesn't parse` when the line should have ended at the column, like `x becomes 1 plus 2`, where a `when` line ends after `1`.
- A `$<word>` other than `$params` and `$input` reads as the start of a path or of a key, as `Start::Unknown`, and the line is written wrong with `unknown name`. `parse_path` is the exception: it rejects a path that holds one. Keys and strings are decoded. Numbers, positions and bracket indexes keep their digits as written, so the caller decides what a number that is too big means.
- The printed sentence is canonical: one space between words, `equals` before a field and `is` before a value, `is in` before a path and `is one of` before values, numbers in plain decimal form, keys bare when they can be, strings in single quotes when they hold a backslash and nothing that needs escaping, and a bracket index that ends a path, or the key of a `named by`, as `item N of`. The key of a `named by` is everything written after it, so a `named by` ends its path, and a key in brackets prints after `named by`. A bracket index too big to be a list position, which is written wrong, prints as written.
- `aliases` are the names that shadow a field, like a `for` alias or a part. A field written with a dot and called like one of them keeps its dot when printed.
- `parents` are the names of a child subject's parents, for `print_from` and `print_from_condition`. On the left of a `whose`, a key named like a parent reads the item's own field, so it prints with a dot, like `b.kids whose .b.x equals v`. A `for` alias or a part named the same way doesn't get one there.

- A line that the grammar reads can still be written wrong. `check_problems`, `for_problems` and `from_problems` give the rules that need only the tree and, for the first two, the names in `aliases`, in `ergo.rego`'s words and sorted: `min above max`, `invalid pattern`, `<n> can't be a list position`, `number out of range: <n>`, `"is not null" is written "exists"`, the `takes a number`, `takes text` and `takes a time or a number` rules, the `within` rules, `unknown name $<word>` for a `$` name other than `$params` and `$input`, a misplaced `it`, `if any can't go with some`, a `for` alias that is a word or is given twice, `"sorted by"` reading an alias, and every `compared with itself`. `check_problems` and `for_problems` add `compared with itself`, for the names in `aliases` too, only when nothing else is wrong or every other problem is an `unknown name`, as `ergo.rego` does. Rules that need the policy's names, like an alias named like a subject, stay in the engine.
- When a line fails to read, the messages also hold the rules above that the loose reading of the line finds, as `ergo.rego` lists them.
- When a line is only a path, the message is what's wrong with the path, like `"and" is a word of the grammar: write ".and"`, or `nothing after the path at column N` when nothing is. A `from` line that reads as a `for` item says `an item starts with "every", "some" or a position`. Both are what `ergo.rego` says.
- `parse_when` and `parse_example_for` read an example's `when` and `for` lines, which `ergo.rego` doesn't read, with a check's messages where the same rule applies. They refuse `some`, `whose`, `that`, `distinct`, `sorted by` and `, if any,` with a message that names each, like `in a when line, write one of instead of some`. `when_problems` and `example_for_problems` give the rules that need only the tree, like `unknown name $foo`, `d is given twice` or `a when line changes the input, never $params`, and `unread_aliases` names each alias of a `for` line that neither its second item nor a `when` line reads.
- Reading takes time in proportion to the length of the line, so a long pasted line doesn't stall an editor.
- The parts of a tree that name something keep where they are written: a `Path` and each of its parts, in `places`, a field written in front of its list with `of`, each alias after `as`, and each written value and number. A `Place` counts characters of the trimmed line from 0, with the end left out, so a part that starts at `s` is at column `s + 1`. A character is a Unicode scalar value, a Rust `char`, and a position in the Language Server Protocol counts UTF-16 code units, so a language server converts between them. A place isn't part of what a line says: every place equals every other, hashes to nothing and is never serialized, so a tree compares, hashes and turns into JSON as if it had none. A tree built by hand or read from JSON has no places. A `doesn't parse` has a `place` too: the word the reading stopped at, up to the next space or to the end of a string that starts there, and empty when the reading stopped at the end of the line.
- The `_tokens` functions read a line with its `parse_` function and give its words in order, each as a `Token { start, end, kind }` with `start` and `end` counted like a place, or `None` when the line doesn't read. `kind` says what the word is: `Word` for a word of the grammar, `Start` for the first name of a path, `Key` for a later one and for every name of a field written in front of its list with `of`, and `Dollar`, `Alias`, `ValueName`, `Number`, `Text`, `Boolean` or `Null`. Every word of the line is in one token, and only spaces and the `.`, `,`, `[` and `]` between words are left out. The words of the grammar aren't kept in the tree: a token for one is a word between the parts the tree has places for.
- `suggest` says what can be typed next, for an editor's completion. It takes how the line is read, a `LineKind`, and the text of the line up to the cursor. It reads that text without the word being typed, and when the reading gets to the end, `words` holds the words the parser expected there that start with the word being typed, and `kinds` holds `a path`, `a number`, `a string` or `a name` where one of them can go, as `expected` names them. `start` is where the word being typed starts. After `approvals is at ` the words are `least` and `most`, and a line that stops reading before the cursor, like `approvals iz at `, gets none.
- `invalid pattern` follows RE2 syntax as the [RE2 syntax page](https://github.com/google/re2/wiki/Syntax) gives it and as Go's `regexp/syntax`, which `ergo.rego` uses, reads it. `rust_pattern` reads the pattern itself, the way Go does, and gives it as the `regex` crate should read it, with every flag spelled out, or `None` when RE2 rejects it. So `&&`, `--`, `~~` and a `[` inside a class are characters, octal escapes work, `\u{...}` doesn't, and `\p{...}` takes only the general categories and scripts that page lists, written as there. `\d`, `\w`, `\s` and `\b` are ASCII only, as in RE2. The engine matches with it.

## The tree

Every type derives `Debug`, `Clone`, `PartialEq`, `Eq` and `Hash`, but `Place`, `Places` and `PathPlaces` equal every other value of their type and hash to nothing, and `SyntaxError` is also a `std::error::Error` whose `Display` is its message. With the `serde` feature, which is off by default, they also derive `Serialize` and `Deserialize`, apart from the places and the tokens.

| Type             | ABNF rule                       | Example                                                      |
| ---------------- | ------------------------------- | ------------------------------------------------------------ |
| `Check`          | `check`                         | `a is 1 and b exists`                                        |
| `Assertion`      | `assertion`                     | `x is 1`, `every xs whose y is 1 exists`, `count of xs is 2` |
| `Quantifier`     | `quantifier`                    | `every`, `some`                                              |
| `Condition`      | `condition`                     | `y is 1`                                                     |
| `Left`           | `condition`                     | `y`, `count of ys`, `days elapsed from a to b`               |
| `Term`           | `term`                          | `y`, `1`, `count of ys`                                      |
| `Derived`        | `derived`, `derived-left`       | `sum of ys`, `count of ys whose z is 1`                      |
| `DerivedKind`    | `derived`                       | `count`, `sum`                                               |
| `Elapsed`        | `elapsed`                       | `hours elapsed from started to ended`                        |
| `Unit`           | `elapsed`                       | `seconds`, `minutes`, `hours`, `days`, `weeks`               |
| `Phrase`         | `phrase`                        | `is empty`, `is one of 1, 2`, `is 1 within 2`                |
| `Order`          | `order-phrase`                  | `is at least`, `is at most`, `is more than`, `is less than`  |
| `TimeOrder`      | `time-phrase`                   | `is before`, `is after`, `is on or after`, `is on or before` |
| `Type`           | `type`                          | `list`, `string`, `number`, `boolean`, `object`              |
| `Operand`        | `operand`                       | `1`, `y`, `y plus 1`                                         |
| `List`           | `list`                          | `1, 2`, `$params.allowed`                                    |
| `Value`          | `value`                         | `"a"`, `'a'`, `-1.5e3`, `true`, `false`, `null`              |
| `Path`           | `path`, `right-path`, `it-path` | `a.b[1]`, `item 2 of xs`, `.empty`                           |
| `Position`       | `position`                      | `item 3`, `item 2 from last`, `first`, `last`                |
| `Start`          | `start`, `plain-right`, `it`    | `it`, `$params`, `$input`, `name`, `.name`                   |
| `Step`           | `step`                          | `.key`, `named by k`, `[k]`, `["a b"]`, `[2]`                |
| `ForLine`        | `for-line`                      | `every xs as x, last of ys as y`                             |
| `ForItem`        | `for-item`                      | `some xs whose a is 1 as x`, `last of ys sorted by d as y`   |
| `SortedBy`       | `sorted-by`                     | `sorted by created alphabetically`                           |
| `FromLine`       | `from-line`                     | `every a.b named by each of $params.l whose c is 1`          |
| `FromCondition`  | `from-condition`                | `c is 1`, `some d.e, if any, exists`                         |
| `WhenLine`       | `when-line`                     | `every d.approvers becomes d.author`, `x goes missing`       |
| `WhenValue`      | `when-value`                    | `"ann"`, `null`, `d.author`, `the value author_approval`     |
| `Choices`        | `change-word`                   | `every`, `one of`                                            |
| `ExampleForLine` | `example-for-line`              | `every deployments as d, one of d.reviews as r`              |
| `ExampleForItem` | `example-for-item`              | `one of deployments as d`, `last of deployments as d`        |
| `Side`           | none                            | where a path is printed: left of a phrase, or right of it    |
| `SyntaxError`    | none                            | `unclosed quote at column 14`                                |
| `Place`          | none                            | where a part is written, like `0..3` for `x.y` in `x.y is 1` |
| `Places`         | none                            | where each of several parts is written                       |
| `PathPlaces`     | none                            | where a path, its start and each of its steps are written    |
| `Token`          | none                            | a word of a line, where it is written and what it is         |
| `TokenKind`      | none                            | `Word`, `Start`, `Key`, `Dollar`, `Number`, `Text`           |

The tree is not part of the spec and carries no promise of staying the same yet.

## Testing

`spec/check_grammar.py --rust <command>` reads thousands of sentences with this crate, `ergo.rego` and the ABNF, and fails when Rust and the ABNF disagree on whether a line reads, or when Rust and `ergo.rego` give a line different problems. `when` lines and an example's `for` lines are compared with the ABNF only, because `ergo.rego` doesn't read them. `<command>` runs `examples/read.rs`. `compared with itself` is left out of that comparison, because `ergo.rego` raises it later, from its check model. The tests in `tests/rules.rs` pin it instead.

Run the checks in [`engines/rust/README.md`](https://github.com/finos-labs/ergo/blob/main/engines/rust/README.md) from the root of the repo. They use `--all-features`, so the `serde` tests run too.

`tests/oracle/mod.rs` holds what `ergo.rego` printed or said for a few hundred `from` lines and paths, taken by running it.

`tests/oracle/checks.rs` holds the same for checks and `for` lines. `tests/oracle/validate.py` runs `ergo.rego` with the queries in `tests/oracle/oracle_test.rego` on every line in both files, and on every check, `for` line, `from` line and path in `spec/cases`. It fails when a row no longer matches what `ergo.rego` gives, and prints a row for each line of the cases that the oracle doesn't have yet. Run it from the root of the repo, with OPA 1.22.0, the version CI uses:

```sh
python3 engines/rust/sentences/tests/oracle/validate.py docker run --rm -i -v "$PWD":/src:ro -w /src openpolicyagent/opa:1.22.0
```

Without arguments it runs `opa`. Paste each printed row at the top of the table it names. A line `ergo.rego` rejects goes in `CHECK_ERRORS` or `FOR_ERRORS` when this crate fails to parse it, and in `CHECK_WRITTEN_WRONG` or `FOR_WRITTEN_WRONG` when it parses and its problems come from `check_problems` or `for_problems`. A `from` line it rejects goes in `FROM_ERRORS` when this crate fails to parse it, in `FROM_WRITTEN_WRONG` when it parses and its problems come from `from_problems`, and in `FROM_PARTIAL` when this crate's messages are only some of `ergo.rego`'s. A path goes in `PATH_OK` or `PATH_ERRORS`. A path counts as read when `ergo.rego` reads it as a `from` line that is only a path, whatever names it uses. Then run `cargo fmt`. The file's name ends in `_test.rego` because it calls rules of `ergo.rego` whose names start with `_`, which Regal only allows in test files.
