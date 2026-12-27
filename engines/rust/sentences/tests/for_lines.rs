mod support;

use ergo_policy_sentences::*;
use support::*;

#[test]
fn a_walk_item_has_a_quantifier_a_path_and_an_alias() {
    assert_eq!(
        for_line("every items.x as i").items,
        vec![ForItem::Walk {
            distinct: false,
            member: false,
            quantifier: Quantifier::Every,
            path: with_steps(key("items"), vec![dot("x")]),
            whose: vec![],
            if_any: false,
            alias: "i".into(),
            alias_place: Place::default(),
        }]
    );
}

#[test]
fn a_walk_item_keeps_its_whose_and_if_any() {
    let read = for_line("some items whose k is 1 and whose j exists, if any, as it_1");
    match &read.items[0] {
        ForItem::Walk {
            quantifier,
            whose,
            if_any,
            alias,
            ..
        } => {
            assert_eq!(*quantifier, Quantifier::Some);
            assert_eq!(whose.len(), 2);
            assert!(*if_any);
            assert_eq!(alias, "it_1");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_pick_item_has_a_position_a_path_whose_and_sorted_by() {
    assert_eq!(
        for_line("item 2 from last of items.x whose k is 1 sorted by created alphabetically as l")
            .items,
        vec![ForItem::Pick {
            position: Position::Item {
                number: "2".into(),
                from_last: true,
                place: Place::default(),
            },
            path: with_steps(key("items"), vec![dot("x")]),
            whose: vec![Condition {
                left: Left::Path(key("k")),
                phrase: Phrase::Is {
                    not: false,
                    operand: value(number("1")),
                    within: None,
                    within_place: Place::default(),
                },
                that: false
            }],
            sorted_by: Some(SortedBy {
                path: key("created"),
                alphabetically: true,
                ignoring: None
            }),
            alias: "l".into(),
            alias_place: Place::default(),
        }]
    );
    assert!(matches!(
        &for_line("first of items as f").items[0],
        ForItem::Pick {
            position: Position::First,
            sorted_by: None,
            ..
        }
    ));
    assert!(matches!(
        &for_line("last of items sorted by k as f").items[0],
        ForItem::Pick {
            sorted_by: Some(SortedBy {
                alphabetically: false,
                ..
            }),
            ..
        }
    ));
}

#[test]
fn sorted_by_keeps_the_ignoring_words_after_alphabetically_or_after_the_field() {
    assert!(matches!(
        &for_line("first of owners sorted by name alphabetically ignoring case as o").items[0],
        ForItem::Pick {
            sorted_by: Some(SortedBy {
                alphabetically: true,
                ignoring: Some(Ignoring::Case),
                ..
            }),
            ..
        }
    ));
    assert!(matches!(
        &for_line("first of owners sorted by name ignoring surrounding spaces as o").items[0],
        ForItem::Pick {
            sorted_by: Some(SortedBy {
                alphabetically: false,
                ignoring: Some(Ignoring::SurroundingSpaces),
                ..
            }),
            ..
        }
    ));
    assert!(parse_for("first of owners sorted by name ignoring case alphabetically as o").is_err());
    assert!(parse_for("first of owners sorted by name alphabetically as o ignoring case").is_err());
}

#[test]
fn a_for_line_holds_one_or_two_items() {
    assert_eq!(
        for_line("every items as i, last of other as j").items.len(),
        2
    );
    assert_eq!(
        for_failure("every items as i, some other as j, every third as k"),
        vec!["a for line holds two items at most"]
    );
}

#[test]
fn the_comma_between_items_needs_a_space_after_it() {
    assert!(parse_for("every items as i, some other as j").is_ok());
    assert!(parse_for("every items as i,  some other as j").is_ok());
    assert!(parse_for("every items as i,some other as j").is_err());
    assert!(parse_for("every items as i , some other as j").is_err());
}

#[test]
fn the_if_any_comma_is_not_the_comma_between_items() {
    let read = for_line("every items, if any, as i, some other, if any, as j");
    assert_eq!(read.items.len(), 2);
}

#[test]
fn an_alias_is_a_bare_key_and_may_be_a_word_in_the_tree() {
    assert!(parse_for("every items as empty").is_ok());
    assert!(parse_for("every items as 1x").is_err());
    assert!(parse_for("every items as .x").is_err());
    assert!(parse_for("every items as \"x\"").is_err());
    assert!(parse_for("every items as").is_err());
    assert!(parse_for("every items as i j").is_err());
}

#[test]
fn a_walk_path_may_start_with_a_position() {
    let read = for_line("every first of items as i");
    match &read.items[0] {
        ForItem::Walk { path, .. } => assert_eq!(path.position, Some(Position::First)),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sorted_by_takes_a_field_of_the_item() {
    assert!(parse_for("last of items sorted by \"a b\".c as l").is_ok());
    assert!(parse_for("last of items sorted by .empty as l").is_ok());
    assert!(parse_for("last of items sorted by $params.x as l").is_err());
    assert!(parse_for("last of items sorted by first of x as l").is_err());
    assert!(parse_for("last of items sorted by empty as l").is_err());
    assert!(parse_for("every items sorted by k as l").is_err());
    assert!(parse_for("last of items sorted by k as l, first of other whose j is 1 sorted by m alphabetically as n").is_ok());
}

#[test]
fn the_path_of_a_pick_has_no_position_of_its_own() {
    assert!(parse_for("last of first of items as l").is_err());
}

#[test]
fn a_for_line_fails_with_the_item_messages_first() {
    assert_eq!(
        for_failure("items as i"),
        vec!["an item starts with \"every\", \"some\" or a position, like \"last of\""]
    );
    assert_eq!(
        for_failure("every items"),
        vec!["an item ends with \"as\" and a name, like \"every pull_requests as pr\""]
    );
    assert_eq!(
        for_failure("every items as i,"),
        vec!["an item ends with \"as\" and a name, like \"every pull_requests as pr\""]
    );
}

#[test]
fn a_for_line_otherwise_fails_as_a_check_does() {
    assert_eq!(
        parse_for("every items as \"i").unwrap_err()[0].message,
        "unclosed quote at column 16"
    );
    assert_eq!(
        parse_for("every items whose k is \"a as i").unwrap_err()[0].message,
        "unclosed quote at column 24"
    );
    assert_eq!(
        for_failure("every items whose k is $z j as i"),
        vec!["doesn't parse"]
    );
    assert_eq!(
        for_failure("every items whose empty is 1 as i"),
        vec!["\"empty\" is a word of the grammar: write \".empty\""]
    );
    assert_eq!(
        for_failure("every items whose k is 1 j as i"),
        vec!["doesn't parse"]
    );
}

#[test]
fn a_for_line_prints_its_items_joined_by_a_comma() {
    for line in [
        "every items as i",
        "some items whose k is 1 and whose j exists, if any, as i",
        "last of items as l",
        "item 3 of items.x whose k is 1 as t",
        "item 2 from last of items sorted by created as t",
        "first of items sorted by created alphabetically as f",
        "every items as i, last of other as j",
    ] {
        assert_eq!(printed_for(line), line);
    }
}

#[test]
fn a_for_line_prints_in_canonical_spacing() {
    assert_eq!(
        printed_for("  every   items  as   i ,".trim_end_matches(" ,")),
        "every items as i"
    );
    assert_eq!(
        printed_for("every items as i,    last   of   other  as j"),
        "every items as i, last of other as j"
    );
}

#[test]
fn a_for_line_keeps_the_dot_of_a_field_called_like_an_alias() {
    let read = for_line("every items as pr, every other whose pr equals .pr as j");
    assert_eq!(
        print_for(&read, &[]),
        "every items as pr, every other whose pr equals .pr as j"
    );
    let read = for_line("last of items sorted by .l as l");
    assert_eq!(print_for(&read, &[]), "last of items sorted by .l as l");
    assert_eq!(
        print_for_item(&read.items[0], &["l"]),
        "last of items sorted by .l as l"
    );
    assert_eq!(
        print_for_item(&read.items[0], &[]),
        "last of items sorted by l as l"
    );
    let plain = for_line("last of items sorted by .m as l");
    assert_eq!(print_for(&plain, &[]), "last of items sorted by m as l");
}

#[test]
fn a_sorted_by_path_prints_its_brackets() {
    assert_eq!(
        printed_for("last of items sorted by x[0] as l"),
        "last of items sorted by x[0] as l"
    );
    assert_eq!(printed_for("last of x[2] as l"), "last of x[2] as l");
}

#[test]
fn print_assertion_prints_one_assertion() {
    let read = check("every items whose k is 1 is empty and y exists");
    assert_eq!(
        print_assertion(&read.assertions[0], &[]),
        "every items whose k is 1 is empty"
    );
    assert_eq!(print_assertion(&read.assertions[1], &[]), "y exists");
}

#[test]
fn print_check_keeps_the_dot_of_an_alias_on_the_right() {
    let read = check("x equals .pr and y equals pr");
    assert_eq!(print_check(&read, &["pr"]), "x equals .pr and y equals pr");
    assert_eq!(print_check(&read, &[]), "x equals pr and y equals pr");
}

#[test]
fn a_long_for_line_does_not_make_the_reader_slow() {
    let whose: Vec<String> = (0..60).map(|n| format!("k{n} is {n}")).collect();
    let line = format!(
        "every items whose {} as i, last of other as j",
        whose.join(" and whose ")
    );
    assert_eq!(for_line(&line).items.len(), 2);
    assert_eq!(
        for_failure(&format!("{line}, ")),
        vec!["an item ends with \"as\" and a name, like \"every pull_requests as pr\""]
    );
}

#[test]
fn a_for_line_with_an_unknown_name_reads_and_is_written_wrong() {
    let line = for_line("every items whose k is $z as i");
    assert_eq!(for_problems(&line, &[]), vec!["unknown name $z"]);
}

#[test]
fn a_lookup_item_names_one_value_with_a_path_that_ends_with_named_by() {
    assert_eq!(
        for_line("obj named by $params.k as o").items,
        vec![ForItem::Lookup {
            path: with_steps(key("obj"), vec![named_by(rooted(Start::Params, &["k"]))]),
            alias: "o".into(),
            alias_place: Place::default(),
        }]
    );
}

#[test]
fn a_for_line_may_hold_two_lookups_and_prints_them_as_written() {
    let line = "statuses named by $params.a as s, s.attestations named by $params.b as att";
    assert_eq!(for_line(line).items.len(), 2);
    assert_eq!(printed_for(line), line);
    assert_eq!(
        printed_for("every findings as f, $params.limits named by f.severity as limit"),
        "every findings as f, $params.limits named by f.severity as limit"
    );
}

#[test]
fn a_lookup_takes_no_whose_and_no_if_any() {
    assert_eq!(
        for_failure("obj named by $params.k whose v is 1 as o"),
        vec!["a lookup names one value, so it takes no \"whose\""]
    );
    assert_eq!(
        for_failure("obj named by $params.k, if any, as o"),
        vec!["a lookup names one value, so it takes no \"if any\""]
    );
    assert_eq!(
        for_failure("every xs as x, obj named by x whose v is 1 as o"),
        vec!["a lookup names one value, so it takes no \"whose\""]
    );
}

#[test]
fn a_lookup_with_sorted_by_lists_the_problems_of_its_sorted_by_too() {
    assert_eq!(
        for_failure("xs named by k sorted by $s.b ignoring case as y"),
        vec![
            "\"sorted by\" can't take \"ignoring case\": to put text in order, write \"sorted by $s.b alphabetically ignoring case\"",
            "an item starts with \"every\", \"some\" or a position, like \"last of\"",
            "unknown name $s",
        ]
    );
    assert_eq!(
        for_failure("xs named by k sorted by b named by c named by d as y"),
        vec![
            "an item starts with \"every\", \"some\" or a position, like \"last of\"",
            "named by c named by d: a key can't hold another \"named by\": name the first lookup on a for line, like \"for: … named by … as x\"",
        ]
    );
}

#[test]
fn a_lookup_is_written_with_named_by_and_ends_its_path() {
    assert_eq!(
        for_failure("obj[$params.k] as o"),
        vec!["write the lookup with \"named by\", not brackets"]
    );
    assert_eq!(
        for_failure("every xs as x, obj[x] as o"),
        vec!["write the lookup with \"named by\", not brackets"]
    );
    assert_eq!(
        for_failure("obj[$params.k].v as o"),
        vec![
            "obj[$params.k].v: nothing can follow [$params.k], which looks up a key: name the lookup as a part or on a for line"
        ]
    );
    assert_eq!(
        for_failure("obj named by $params.k sorted by v as o"),
        vec!["an item starts with \"every\", \"some\" or a position, like \"last of\""]
    );
}
