use super::stop;

#[test]
fn the_stop_is_the_character_where_the_yaml_parser_stopped() {
    assert_eq!(
        stop("ergo_spec: v0.10-dev\nrequirements:\n  a: 1\n b: 2\n"),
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
