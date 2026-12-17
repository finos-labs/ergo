use super::{key, value_at};

#[test]
fn a_key_spans_from_its_opening_quote_to_the_end_of_a_scalar_value_at_any_depth() {
    let text = "{\"d\": \"🍵\", \"r\": {\"c\": \"x is 1\", \"m\": {\"a\": 1}}}";
    assert_eq!(key(text, &["d"]), Some(1..12));
    assert_eq!(key(text, &["r", "c"]), Some(20..33));
    assert_eq!(key(text, &["r", "m"]), Some(35..38));
    assert_eq!(key(text, &["r", "x"]), None);
}

#[test]
fn a_value_spans_where_it_is_written_counted_in_bytes() {
    let text = "{\"d\": \"🍵\", \"r\": {\"c\": \"x is 1\", \"l\": [1, \"a \\\"b\\\"\"]}}";
    assert_eq!(value_at(text, &["d"]), Some(6..12));
    assert_eq!(value_at(text, &["r", "c"]), Some(25..33));
    assert_eq!(value_at(text, &["r", "l", "1"]), Some(44..53));
}

#[test]
fn a_key_written_twice_is_the_last_one_as_serde_json_reads_it() {
    assert_eq!(value_at("{\"c\": 1, \"c\": 22}", &["c"]), Some(14..16));
}

#[test]
fn there_is_no_value_at_a_missing_key_past_a_scalar_or_in_json_that_does_not_read() {
    assert_eq!(value_at("{\"c\": 1}", &["e"]), None);
    assert_eq!(value_at("{\"c\": 1}", &["c", "d"]), None);
    assert_eq!(value_at("{\"c\": [1]}", &["c", "x"]), None);
    assert_eq!(value_at("{\"c\": ", &["c"]), None);
}
