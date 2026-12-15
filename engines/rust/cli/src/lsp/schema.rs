pub const SCHEMA: &str = include_str!(concat!(env!("OUT_DIR"), "/policy-schema.json"));

pub fn keys(_path: &[String]) -> Vec<String> {
    Vec::new()
}

pub fn values(_path: &[String]) -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests;
