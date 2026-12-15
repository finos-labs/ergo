use saphyr_parser::{Event, Parser, ScalarStyle};

pub fn stop(text: &str) -> Option<usize> {
    Parser::new_from_str(text)
        .find_map(Result::err)
        .map(|error| error.marker().index())
}

enum Node {
    Scalar {
        is_key: bool,
        end: usize,
        quote: Option<char>,
    },
    Collection,
}

pub fn top_key(text: &str, key: &str) -> Option<(usize, usize)> {
    let mut depth = 0;
    let mut at_key = true;
    let mut pending: Option<(usize, usize)> = None;
    let mut found = None;
    for item in Parser::new_from_str(text) {
        let Ok((event, span)) = item else {
            break;
        };
        let (start, end) = (span.start.index(), span.end.index());
        let node = match event {
            Event::MappingStart(..) if depth == 0 => {
                depth = 1;
                continue;
            }
            Event::SequenceStart(..) | Event::Scalar(..) | Event::Alias(_) if depth == 0 => {
                return None;
            }
            Event::MappingStart(..) | Event::SequenceStart(..) => {
                depth += 1;
                continue;
            }
            Event::MappingEnd | Event::SequenceEnd => {
                depth -= 1;
                match depth {
                    0 => break,
                    1 => Node::Collection,
                    _ => continue,
                }
            }
            Event::Scalar(value, style, ..) if depth == 1 => Node::Scalar {
                is_key: value == key,
                end,
                quote: match style {
                    ScalarStyle::DoubleQuoted => Some('"'),
                    ScalarStyle::SingleQuoted => Some('\''),
                    _ => None,
                },
            },
            Event::Alias(_) if depth == 1 => Node::Scalar {
                is_key: false,
                end,
                quote: None,
            },
            _ => continue,
        };
        if at_key {
            pending = matches!(node, Node::Scalar { is_key: true, .. }).then_some((start, end));
        } else if let Some((key_start, key_end)) = pending.take() {
            found = Some(match node {
                Node::Scalar {
                    end,
                    quote: Some(quote),
                    ..
                } => (key_start, closing_quote(text, start, end, quote)),
                Node::Scalar { end, .. } => (key_start, end),
                Node::Collection => (key_start, key_end),
            });
        }
        at_key = !at_key;
    }
    found
}

fn closing_quote(text: &str, start: usize, end: usize, quote: char) -> usize {
    text.chars()
        .skip(start)
        .take(end - start)
        .collect::<Vec<_>>()
        .iter()
        .rposition(|c| *c == quote)
        .map_or(end, |at| start + at + 1)
}

#[cfg(test)]
mod tests;
