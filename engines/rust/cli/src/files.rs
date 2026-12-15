//! Reads a policy, an input or params from a JSON or YAML file.

use crate::Failure;
use crate::args::StdinFormat;
use ergo_policy_engine::yaml;
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::Path;

/// How a message names where `what` was read from: `the policy file policy.yaml`, or `the policy on standard input` for the path `-`.
pub fn name(what: &str, path: &str) -> String {
    if path == "-" && what == "params" {
        "standard input as params".to_string()
    } else if path == "-" {
        format!("the {what} on standard input")
    } else {
        format!("the {what} file {path}")
    }
}

/// The keys written twice in one mapping of the YAML `text`, as [yaml::repeated_keys] gives them, and none for text that isn't valid YAML.
pub fn repeated_keys_in(text: &str) -> Vec<Vec<String>> {
    yaml::repeated_keys(text).unwrap_or_default()
}

/// Reads all of standard input, from `reader`, as text, and refuses it when `is_terminal` says nobody is piping anything in. `what` is `policy`, `input` or `params` and goes into the error message.
pub fn read_stdin_from(
    what: &str,
    is_terminal: bool,
    reader: &mut dyn Read,
) -> Result<String, Failure> {
    if is_terminal {
        return Err(Failure::File(
            "standard input is a terminal; pipe the input in".to_string(),
        ));
    }
    let mut text = String::new();
    reader
        .read_to_string(&mut text)
        .map_err(|e| Failure::File(format!("can't read the {what} on standard input: {e}")))?;
    Ok(text)
}

/// Reads `text`, which came from standard input, as JSON or YAML as `format` says.
pub fn parse_stdin(what: &str, text: &str, format: StdinFormat) -> Result<Value, Failure> {
    parse_text(&name(what, "-"), text, matches!(format, StdinFormat::Yaml))
}

/// The keys written twice in one mapping of the YAML file at `path`, as [yaml::repeated_keys] gives them, and none for a JSON file or a file that can't be read.
pub fn repeated_keys(path: &str) -> Vec<Vec<String>> {
    let yaml = Path::new(path).extension().is_some_and(|e| {
        matches!(
            e.to_string_lossy().to_ascii_lowercase().as_str(),
            "yaml" | "yml"
        )
    });
    if !yaml {
        return Vec::new();
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|text| yaml::repeated_keys(&text).ok())
        .unwrap_or_default()
}

/// Reads the file at `path` as JSON or YAML, by its extension. `what` is `policy`, `input` or `params` and goes into the error message.
pub fn load(what: &str, path: &str) -> Result<Value, Failure> {
    let extension = Path::new(path)
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    let is_yaml = match extension.as_deref() {
        Some("json") => false,
        Some("yaml" | "yml") => true,
        _ => {
            return Err(Failure::File(format!(
                "the {what} file {path} must end in .json, .yaml or .yml"
            )));
        }
    };
    let text = fs::read_to_string(path)
        .map_err(|e| Failure::File(format!("can't read the {what} file {path}: {e}")))?;
    parse_text(&name(what, path), &text, is_yaml)
}

fn parse_text(name: &str, text: &str, is_yaml: bool) -> Result<Value, Failure> {
    read_text(text, is_yaml)
        .map_err(|unreadable| Failure::File(format!("{name} {}", unreadable.problem)))
}

/// Why the text of a policy, an input or params can't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable {
    /// The problem as `ergo` says it after the file's name, like `isn't valid YAML: did not find expected key at byte 43 line 4 column 2`: what is wrong, then the first line of the parser's message.
    pub problem: String,
    /// Where reading stopped, in characters from the start of the text, at the place the problem names, like `11` for the control character in `"d: thé\nx: \"\u{1}\"\n"`. It is none when the parser doesn't say.
    pub at: Option<usize>,
}

/// Reads `text` as YAML when `is_yaml` says so and as JSON otherwise. When it can't, it gives the problem and where reading stopped, as [Unreadable] says.
pub fn read_text(text: &str, is_yaml: bool) -> Result<Value, Unreadable> {
    let parsed = if is_yaml {
        yaml::parse(text).map_err(|e| match e {
            yaml::Error::Invalid(m, at) => ("isn't valid YAML", m, at),
            yaml::Error::NotJson(m, at) => ("is valid YAML that JSON can't hold", m, at),
            yaml::Error::Refused(m, at) => ("can't be read", m, at),
        })
    } else {
        serde_json::from_str(text).map_err(|e| {
            let at = char_at(text, e.line(), e.column());
            ("isn't valid JSON", e.to_string(), Some(at))
        })
    };
    parsed.map_err(|(problem, message, at)| Unreadable {
        problem: format!("{problem}: {}", message.lines().next().unwrap_or("")),
        at,
    })
}

fn char_at(text: &str, line: usize, column: usize) -> usize {
    let start: usize = text
        .split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum();
    let end = text[start..].find('\n').map_or(text.len(), |at| start + at);
    let mut byte = (start + column.saturating_sub(1)).min(end);
    while !text.is_char_boundary(byte) {
        byte -= 1;
    }
    text[..byte].chars().count()
}

#[cfg(test)]
mod tests;
