use ergo_policy_engine::report;
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub keys: Option<Vec<String>>,
    pub name: String,
    pub text: String,
}

pub fn of(policy: &Value) -> Vec<Problem> {
    in_report(&report(&json!({}), policy, &json!({})), policy)
}

fn in_report(built: &Value, policy: &Value) -> Vec<Problem> {
    let mut found: Vec<Problem> = Vec::new();
    let rows = built["results"].as_array().into_iter().flatten();
    for row in rows.filter(|row| row["check"] == "$well_formed" && row["passed"] == false) {
        let requirement = row["requirement"].as_str().unwrap_or_default();
        let mut named = in_row(row, requirement, policy).peekable();
        let problems: Vec<Problem> = if named.peek().is_some() {
            named.collect()
        } else {
            vec![unnamed(row, requirement)]
        };
        for problem in problems {
            if !found.contains(&problem) {
                found.push(problem);
            }
        }
    }
    found
}

fn in_row<'a>(
    row: &'a Value,
    requirement: &'a str,
    policy: &'a Value,
) -> impl Iterator<Item = Problem> + 'a {
    let inputs = row["inputs"].as_array().into_iter().flatten();
    inputs.flat_map(move |input| {
        let name = input["name"].as_str().unwrap_or_default();
        let texts = input["value"].as_array().into_iter().flatten();
        texts.map(move |text| Problem {
            keys: keys(name, requirement, policy),
            name: name.to_string(),
            text: text
                .as_str()
                .map_or_else(|| text.to_string(), str::to_string),
        })
    })
}

fn unnamed(row: &Value, requirement: &str) -> Problem {
    let text = match row["message"].as_str() {
        Some(message) => format!("failed $well_formed: {message}"),
        None => "failed $well_formed".to_string(),
    };
    Problem {
        keys: None,
        name: requirement.to_string(),
        text,
    }
}

fn keys(name: &str, requirement: &str, policy: &Value) -> Option<Vec<String>> {
    if let Some(field) = name.strip_prefix("policy ") {
        return match segments(field)?.as_slice() {
            [one] => Some(vec![one.clone()]),
            _ => None,
        };
    }
    let read = segments(name)?;
    let written = policy["requirements"].get(requirement);
    let under = match read.as_slice() {
        [one] if one == "subjects" => {
            written.is_some_and(|fields| fields.get("subjects").is_some())
        }
        [first, ..] => first != "subjects" && written.is_some(),
        [] => false,
    };
    Some(if under {
        [
            vec!["requirements".to_string(), requirement.to_string()],
            read,
        ]
        .concat()
    } else {
        read
    })
}

fn segments(name: &str) -> Option<Vec<String>> {
    let mut read = Vec::new();
    let mut rest = name;
    loop {
        let (segment, after) = if rest.starts_with('"') {
            quoted(rest)?
        } else {
            let (bare, after) = rest.split_at(rest.find('.').unwrap_or(rest.len()));
            if bare.is_empty() {
                return None;
            }
            (bare.to_string(), after)
        };
        read.push(segment);
        match after.strip_prefix('.') {
            Some(next) => rest = next,
            None if after.is_empty() => return Some(read),
            None => return None,
        }
    }
}

fn quoted(text: &str) -> Option<(String, &str)> {
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => {
                let decoded = serde_json::from_str(&text[..=at]).ok()?;
                return Some((decoded, &text[at + 1..]));
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests;
