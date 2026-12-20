use serde_json::Value;

pub const SCHEMA: &str = include_str!(concat!(env!("OUT_DIR"), "/policy-schema.json"));

pub fn keys(path: &[String]) -> Vec<String> {
    let schema = read();
    let mut found: Vec<String> = at(&schema, path)
        .into_iter()
        .filter_map(|node| node.get("properties")?.as_object())
        .flat_map(|properties| properties.keys().cloned())
        .collect();
    found.sort();
    found.dedup();
    found
}

pub fn values(path: &[String]) -> Vec<String> {
    let schema = read();
    let mut found: Vec<String> = at(&schema, path)
        .into_iter()
        .flat_map(|node| {
            let listed = node.get("enum").and_then(Value::as_array);
            listed.into_iter().flatten().chain(node.get("const"))
        })
        .filter_map(|value| value.as_str().map(str::to_string))
        .collect();
    found.sort();
    found.dedup();
    found
}

pub fn about(_path: &[String]) -> Option<String> {
    None
}

fn read() -> Value {
    serde_json::from_str(SCHEMA).unwrap_or(Value::Null)
}

fn at<'a>(schema: &'a Value, path: &[String]) -> Vec<&'a Value> {
    let mut nodes = expanded(schema, schema);
    for key in path {
        let below: Vec<&Value> = nodes.iter().filter_map(|node| step(node, key)).collect();
        nodes = below
            .into_iter()
            .flat_map(|node| expanded(schema, node))
            .collect();
    }
    nodes
}

fn step<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(named) = node
        .get("properties")
        .and_then(|properties| properties.get(key))
    {
        return Some(named);
    }
    if key.parse::<usize>().is_ok()
        && let Some(items) = node.get("items").filter(|items| items.is_object())
    {
        return Some(items);
    }
    node.get("additionalProperties")
        .filter(|other| other.is_object())
}

fn expanded<'a>(schema: &'a Value, node: &'a Value) -> Vec<&'a Value> {
    let mut found = Vec::new();
    let mut todo = vec![node];
    while let Some(node) = todo.pop() {
        if let Some(target) = node
            .get("$ref")
            .and_then(Value::as_str)
            .and_then(|reference| reference.strip_prefix('#'))
            .and_then(|pointer| schema.pointer(pointer))
        {
            todo.push(target);
        }
        for branch in ["anyOf", "oneOf", "allOf"] {
            if let Some(branches) = node.get(branch).and_then(Value::as_array) {
                todo.extend(branches.iter().rev());
            }
        }
        found.push(node);
    }
    found
}

#[cfg(test)]
mod tests;
