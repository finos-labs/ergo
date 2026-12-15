use super::{stop, top_key};

#[test]
fn the_stop_is_the_character_where_the_yaml_parser_stopped() {
    assert_eq!(
        stop("ergo_spec: v9.99-dev\nrequirements:\n  a: 1\n b: 2\n"),
        Some(43)
    );
}

#[test]
fn the_stop_counts_characters_and_not_bytes() {
    assert_eq!(stop("description: thé\nkey: \"🍵\" y\n"), Some(26));
}

#[test]
fn yaml_the_parser_reads_has_no_stop() {
    assert_eq!(stop("a: 1\nb: [1, 2]\n"), None);
    assert_eq!(stop("limit: .inf\n"), None);
    assert_eq!(stop(""), None);
}

#[test]
fn a_stop_in_a_later_document_is_found_too() {
    assert_eq!(stop("a: 1\n---\nb: [\n"), Some(14));
}

#[test]
fn a_top_key_spans_from_the_key_to_the_end_of_its_value() {
    assert_eq!(
        top_key("a: 1\nergo_spec: v0.8\n", "ergo_spec"),
        Some((5, 20))
    );
    assert_eq!(
        top_key("ergo_spec: \"v0.8\" # old\n", "ergo_spec"),
        Some((0, 17))
    );
    assert_eq!(top_key("'ergo_spec': v0.8\n", "ergo_spec"), Some((0, 17)));
}

#[test]
fn a_top_key_whose_value_is_a_list_or_a_mapping_spans_the_key() {
    assert_eq!(top_key("ergo_spec: [v0.8]\n", "ergo_spec"), Some((0, 9)));
    assert_eq!(
        top_key("ergo_spec:\n  a: 1\nb: 2\n", "ergo_spec"),
        Some((0, 9))
    );
}

#[test]
fn a_top_key_written_twice_is_the_last_one_as_the_engine_reads_it() {
    assert_eq!(
        top_key("ergo_spec: v0.1\nergo_spec: v0.8\n", "ergo_spec"),
        Some((16, 31))
    );
}

#[test]
fn a_key_below_the_top_or_in_a_later_document_is_not_a_top_key() {
    assert_eq!(
        top_key(
            "requirements:\n  ergo_spec: v0.8\n  b: [ergo_spec]\nergo_spec: v0.7\n",
            "ergo_spec"
        ),
        Some((49, 64))
    );
    assert_eq!(
        top_key("requirements:\n  ergo_spec: v0.8\n", "ergo_spec"),
        None
    );
    assert_eq!(top_key("a: 1\n---\nergo_spec: v0.8\n", "ergo_spec"), None);
    assert_eq!(top_key("- ergo_spec: v0.8\n", "ergo_spec"), None);
    assert_eq!(top_key("a: ergo_spec\n", "ergo_spec"), None);
}

#[test]
fn a_top_key_counts_characters_in_json_too() {
    assert_eq!(
        top_key("{\"d\": \"🍵\", \"ergo_spec\": \"v0.8\"}", "ergo_spec"),
        Some((11, 30))
    );
}
