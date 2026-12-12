use ergo_policy_sentences::*;

fn written(line: &str, place: &Place) -> String {
    let range = place
        .range()
        .unwrap_or_else(|| panic!("no place in {line:?}"));
    line.trim()
        .chars()
        .skip(range.start)
        .take(range.len())
        .collect()
}

fn steps(line: &str, path: &Path) -> Vec<String> {
    path.places
        .steps
        .0
        .iter()
        .map(|place| written(line, place))
        .collect()
}

#[test]
fn a_path_knows_where_it_and_each_of_its_parts_are_written() {
    let line = "item 2 from last of p.b named by $params.k[\"c d\"][3][k].\"e\"";
    let path = parse_path(line).unwrap();
    assert_eq!(written(line, &path.places.whole), line);
    assert_eq!(written(line, &path.places.start), "p");
    assert_eq!(
        steps(line, &path),
        ["b", "$params.k", "\"c d\"", "3", "k", "\"e\""]
    );
    match &path.position {
        Some(Position::Item { place, .. }) => assert_eq!(written(line, place), "2"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_place_counts_characters_of_the_trimmed_line() {
    let path = parse_path("  x[\"é\"].y  ").unwrap();
    assert_eq!(path.places.whole.range(), Some(0..8));
    assert_eq!(path.places.start.range(), Some(0..1));
    let ranges: Vec<_> = path.places.steps.0.iter().map(Place::range).collect();
    assert_eq!(ranges, [Some(2..5), Some(7..8)]);
}

#[test]
fn the_place_of_a_start_leaves_out_its_dot_and_keeps_its_quotes() {
    let line = ".empty.x";
    let path = parse_path(line).unwrap();
    assert_eq!(written(line, &path.places.whole), ".empty.x");
    assert_eq!(written(line, &path.places.start), "empty");
    let line = "\"empty\".x";
    let path = parse_path(line).unwrap();
    assert_eq!(written(line, &path.places.start), "\"empty\"");
    let line = "$input.items";
    let path = parse_path(line).unwrap();
    assert_eq!(written(line, &path.places.start), "$input");
    assert_eq!(steps(line, &path), ["items"]);
}

#[test]
fn a_path_inside_a_check_knows_where_it_is_written() {
    let line = "count of xs whose y.z is 1 is at least first of ns";
    let check = parse_check(line).unwrap();
    let Assertion::Derived { terms, phrase, .. } = &check.assertions[0] else {
        panic!("{check:?}");
    };
    let [Term::Derived(derived)] = terms.as_slice() else {
        panic!("{terms:?}");
    };
    assert_eq!(written(line, &derived.path.places.whole), "xs");
    let Left::Path(y) = &derived.whose[0].left else {
        panic!("{derived:?}");
    };
    assert_eq!(written(line, &y.places.whole), "y.z");
    let Phrase::Order {
        operand: Operand::Field(right),
        ..
    } = phrase
    else {
        panic!("{phrase:?}");
    };
    let [Term::Path(ns)] = right.as_slice() else {
        panic!("{right:?}");
    };
    assert_eq!(written(line, &ns.places.whole), "first of ns");
    assert_eq!(written(line, &ns.places.start), "ns");
}

#[test]
fn the_names_of_named_by_each_of_know_where_they_are_written() {
    let line = "every scans named by each of $params.k";
    let from = parse_from(line).unwrap();
    assert_eq!(written(line, &from.path.places.whole), "scans");
    let each = from.named_by_each_of.unwrap();
    assert_eq!(written(line, &each.places.whole), "$params.k");
}
