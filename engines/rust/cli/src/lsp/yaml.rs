use saphyr_parser::Parser;

pub fn stop(text: &str) -> Option<usize> {
    Parser::new_from_str(text)
        .find_map(Result::err)
        .map(|error| error.marker().index())
}

pub fn top_key(_text: &str, _key: &str) -> Option<(usize, usize)> {
    None
}

#[cfg(test)]
mod tests;
