use ergo_policy_sentences::*;
use std::collections::HashSet;

#[test]
fn two_parts_that_read_the_same_are_equal_and_hash_the_same_wherever_they_are_written() {
    let check = parse_check("x.y is 1 and x.y is 1 and  x.y  is  1").unwrap();
    let Assertion::Plain { path, .. } = &check.assertions[1] else {
        panic!("{check:?}");
    };
    assert_eq!(path.places.whole.range(), Some(13..16));
    assert_eq!(check.assertions[0], check.assertions[1]);
    assert_eq!(check.assertions[1], check.assertions[2]);
    let distinct: HashSet<&Assertion> = check.assertions.iter().collect();
    assert_eq!(distinct.len(), 1);
}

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
    let line = "item 2 from last of p.b[\"c d\"][3][k] named by $params.k[1].\"e\"";
    let path = parse_path(line).unwrap();
    assert_eq!(written(line, &path.places.whole), line);
    assert_eq!(written(line, &path.places.start), "p");
    assert_eq!(
        steps(line, &path),
        ["b", "\"c d\"", "3", "k", "$params.k[1].\"e\""]
    );
    let Some(Step::NamedBy(key)) = path.steps.last() else {
        panic!("{:?}", path.steps)
    };
    assert_eq!(written(line, &key.places.whole), "$params.k[1].\"e\"");
    assert_eq!(written(line, &key.places.start), "$params");
    assert_eq!(steps(line, key), ["k", "1", "\"e\""]);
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

fn phrase(check: &Check, n: usize) -> &Phrase {
    match &check.assertions[n] {
        Assertion::Plain { phrase, .. }
        | Assertion::Quantified { phrase, .. }
        | Assertion::Derived { phrase, .. } => phrase,
    }
}

#[test]
fn a_written_value_or_number_knows_where_it_is_written() {
    let line = "x is 1 within 3 and y is between 1 and 2.5 and z is one of 1, 'c', true and w is 2 plus v and u is v followed by null and count of xs plus 4 is 2";
    let check = parse_check(line).unwrap();
    let Phrase::Is {
        operand: Operand::Value(_, one),
        within_place,
        ..
    } = phrase(&check, 0)
    else {
        panic!("{check:?}");
    };
    assert_eq!(written(line, one), "1");
    assert_eq!(written(line, within_place), "3");
    let Phrase::Between {
        min_place,
        max_place,
        ..
    } = phrase(&check, 1)
    else {
        panic!("{check:?}");
    };
    assert_eq!(written(line, min_place), "1");
    assert_eq!(written(line, max_place), "2.5");
    let Phrase::OneOf {
        list: List::Values(_, places),
        ..
    } = phrase(&check, 2)
    else {
        panic!("{check:?}");
    };
    let values: Vec<String> = places.0.iter().map(|p| written(line, p)).collect();
    assert_eq!(values, ["1", "'c'", "true"]);
    let Phrase::Is {
        operand: Operand::Field(terms),
        ..
    } = phrase(&check, 3)
    else {
        panic!("{check:?}");
    };
    let Term::Number(_, two) = &terms[0] else {
        panic!("{terms:?}");
    };
    assert_eq!(written(line, two), "2");
    let Phrase::Is {
        operand: Operand::Joined(pieces),
        ..
    } = phrase(&check, 4)
    else {
        panic!("{check:?}");
    };
    let Operand::Value(_, null) = &pieces[1] else {
        panic!("{pieces:?}");
    };
    assert_eq!(written(line, null), "null");
    let Assertion::Derived { terms, .. } = &check.assertions[5] else {
        panic!("{check:?}");
    };
    let Term::Number(_, four) = &terms[1] else {
        panic!("{terms:?}");
    };
    assert_eq!(written(line, four), "4");
}

#[test]
fn an_alias_knows_where_it_is_written() {
    let line = "every xs as x, item 2 of ys sorted by z as y";
    let read = parse_for(line).unwrap();
    let ForItem::Walk { alias_place, .. } = &read.items[0] else {
        panic!("{read:?}");
    };
    assert_eq!(written(line, alias_place), "x");
    let ForItem::Pick {
        alias_place,
        position: Position::Item { place, .. },
        ..
    } = &read.items[1]
    else {
        panic!("{read:?}");
    };
    assert_eq!(written(line, alias_place), "y");
    assert_eq!(written(line, place), "2");
    let line = "one of xs as x, last of ys as y";
    let read = parse_example_for(line).unwrap();
    let places: Vec<String> =
        read.items
            .iter()
            .map(|item| match item {
                ExampleForItem::Walk { alias_place, .. }
                | ExampleForItem::Pick { alias_place, .. } => written(line, alias_place),
            })
            .collect();
    assert_eq!(places, ["x", "y"]);
}

#[test]
fn the_value_of_a_when_line_knows_where_it_is_written() {
    let line = "d.x becomes the value v";
    let WhenLine::Becomes {
        value: WhenValue::Named(_, place),
        ..
    } = parse_when(line).unwrap()
    else {
        panic!("{line}");
    };
    assert_eq!(written(line, &place), "v");
    let line = "d.x gets 'a'";
    let WhenLine::Gets {
        value: WhenValue::Value(_, place),
        ..
    } = parse_when(line).unwrap()
    else {
        panic!("{line}");
    };
    assert_eq!(written(line, &place), "'a'");
}

#[test]
fn a_field_written_in_front_of_its_list_knows_where_it_is_written() {
    let line = "every status that is not \"skipped\" of tests whose kind is \"unit\" is \"ok\"";
    let check = parse_check(line).unwrap();
    let Assertion::Quantified {
        field: Some(field), ..
    } = &check.assertions[0]
    else {
        panic!("{check:?}");
    };
    assert_eq!(
        written(line, &field.place),
        "status that is not \"skipped\" of"
    );
    assert_eq!(written(line, &field.path.places.whole), "status");
    let line = "last of status of tests whose kind is \"unit\" is \"ok\"";
    let check = parse_check(line).unwrap();
    let Assertion::Quantified {
        field: Some(field), ..
    } = &check.assertions[0]
    else {
        panic!("{check:?}");
    };
    assert_eq!(written(line, &field.place), "last of status of");
    assert_eq!(written(line, &field.path.places.whole), "last of status");
}

#[test]
fn a_field_read_into_its_list_keeps_where_each_part_is_written() {
    let line = "count of commits.sha of prs is 2";
    let check = parse_check(line).unwrap();
    let Assertion::Derived { terms, .. } = &check.assertions[0] else {
        panic!("{check:?}");
    };
    let [Term::Derived(derived)] = terms.as_slice() else {
        panic!("{terms:?}");
    };
    assert_eq!(
        print_path(&derived.path, Side::Left, &[]),
        "prs.commits.sha"
    );
    assert_eq!(
        written(line, &derived.path.places.whole),
        "commits.sha of prs"
    );
    assert_eq!(written(line, &derived.path.places.start), "prs");
    assert_eq!(steps(line, &derived.path), ["commits", "sha"]);
}
