use super::*;
use crate::path::{Located, Location, Step};
use serde_json::json;
use std::collections::BTreeMap;

fn key_path(start: Start, keys: &[&str]) -> Path {
    Path {
        start,
        steps: keys.iter().map(|k| Step::Key(k.to_string())).collect(),
    }
}

fn x() -> Path {
    key_path(Start::Subject, &["x"])
}

fn on(subject: Value, params: Option<Value>, run: impl Fn(&Ctx) -> Verdict) -> Verdict {
    let input = json!({"things": [subject]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: params.as_ref(),
        aliases: BTreeMap::new(),
    };
    run(&ctx)
}

fn is_in(subject: Value, values: Right, not: bool) -> Cause {
    let check = In {
        path: x(),
        values,
        not,
        ignoring: None,
    };
    on(subject, None, |ctx| run_in(&check, ctx)).cause
}

fn written(values: Value) -> Right {
    Right::Written(values)
}

#[test]
fn in_passes_on_one_of_the_values_by_value() {
    let values = written(json!([1, 2]));
    assert_eq!(
        is_in(
            serde_json::from_str(r#"{"x": 1.0}"#).unwrap(),
            values.clone(),
            false
        ),
        Cause::Satisfied
    );
    assert_eq!(is_in(json!({"x": 3}), values.clone(), false), Cause::Value);
    assert_eq!(is_in(json!({"x": "1"}), values, false), Cause::Unusable);
}

#[test]
fn not_in_passes_on_none_of_the_values_and_on_an_empty_list() {
    let values = written(json!(["prod", "staging"]));
    assert_eq!(
        is_in(json!({"x": "dev"}), values.clone(), true),
        Cause::Satisfied
    );
    assert_eq!(
        is_in(json!({"x": "prod"}), values.clone(), true),
        Cause::Value
    );
    assert_eq!(is_in(json!({"x": 5}), values, true), Cause::Unusable);
    assert_eq!(
        is_in(json!({"x": 5}), written(json!([])), true),
        Cause::Satisfied
    );
    assert_eq!(
        is_in(json!({"x": 5}), written(json!([])), false),
        Cause::Value
    );
}

#[test]
fn a_missing_or_null_field_fails_in_even_when_the_values_hold_null() {
    let values = written(json!(["a", null]));
    assert_eq!(is_in(json!({}), values.clone(), false), Cause::Absent);
    assert_eq!(
        is_in(json!({"x": null}), values.clone(), false),
        Cause::Null
    );
    assert_eq!(is_in(json!({"x": "a"}), values, false), Cause::Satisfied);
}

#[test]
fn values_read_from_a_field_that_are_not_one_list_of_one_type_fail_as_unusable_first() {
    let field = Right::Field(key_path(Start::Subject, &["ys"]));
    assert_eq!(
        is_in(json!({"ys": "a"}), field.clone(), false),
        Cause::Unusable
    );
    assert_eq!(
        is_in(json!({"x": "a", "ys": ["a", 1]}), field.clone(), false),
        Cause::Unusable
    );
    assert_eq!(
        is_in(json!({"ys": ["a", 1]}), field.clone(), false),
        Cause::Unusable
    );
    assert_eq!(
        is_in(json!({"x": "a"}), field.clone(), false),
        Cause::Absent
    );
    assert_eq!(
        is_in(json!({"x": "a", "ys": ["b", "a"]}), field, false),
        Cause::Satisfied
    );
}

#[test]
fn a_field_and_a_ref_on_the_right_are_both_inputs() {
    let field = In {
        path: x(),
        values: Right::Field(key_path(Start::Subject, &["ys"])),
        not: false,
        ignoring: None,
    };
    let names = |v: Verdict| v.inputs.into_iter().map(|i| i.name).collect::<Vec<_>>();
    assert_eq!(
        names(on(json!({"x": "a", "ys": ["a"]}), None, |ctx| run_in(
            &field, ctx
        ))),
        ["x", "ys"]
    );
    let reference = In {
        path: x(),
        values: Right::Ref(key_path(Start::Params, &["k"])),
        not: false,
        ignoring: None,
    };
    let v = on(json!({"x": "a"}), Some(json!({"k": ["a"]})), |ctx| {
        run_in(&reference, ctx)
    });
    assert_eq!(v.cause, Cause::Satisfied);
    assert_eq!(names(v), ["x", "$params.k"]);
}

#[test]
fn a_ref_that_is_missing_or_null_fails_with_its_outcome_whatever_the_field_holds() {
    let check = In {
        path: x(),
        values: Right::Ref(key_path(Start::Params, &["k"])),
        not: false,
        ignoring: None,
    };
    assert_eq!(
        on(json!({}), Some(json!({})), |ctx| run_in(&check, ctx)).cause,
        Cause::Absent
    );
    assert_eq!(
        on(json!({"x": 1}), Some(json!({"k": null})), |ctx| run_in(
            &check, ctx
        ))
        .cause,
        Cause::Null
    );
}

#[test]
fn a_ref_after_in_contains_and_matches_is_listed_after_the_field_whatever_the_cause() {
    let ref_k = || Right::Ref(key_path(Start::Params, &["k"]));
    let names = |v: Verdict| v.inputs.into_iter().map(|i| i.name).collect::<Vec<_>>();
    let subjects_and_params = [
        (json!({"x": "a"}), json!({"k": ["a"]})),
        (json!({"x": "a"}), json!({"k": "text"})),
        (json!({"x": ["a"]}), json!({})),
        (json!({"x": ["a"]}), json!({"k": null})),
        (json!({}), json!({"k": ["a"]})),
        (json!({"x": null}), json!({"k": ["a"]})),
    ];
    for (subject, params) in subjects_and_params {
        let in_check = In {
            path: x(),
            values: ref_k(),
            not: false,
            ignoring: None,
        };
        let contains_check = Contains {
            path: x(),
            wanted: Wanted::All(ref_k()),
            not: false,
            ignoring: None,
        };
        let matches_check = Matches {
            path: x(),
            patterns: ref_k(),
            not: false,
        };
        let verdicts = [
            on(subject.clone(), Some(params.clone()), |ctx| {
                run_in(&in_check, ctx)
            }),
            on(subject.clone(), Some(params.clone()), |ctx| {
                run_contains(&contains_check, ctx)
            }),
            on(subject.clone(), Some(params.clone()), |ctx| {
                run_matches(&matches_check, ctx)
            }),
        ];
        for verdict in verdicts {
            assert_eq!(names(verdict), ["x", "$params.k"]);
        }
    }
}

fn contains(subject: Value, wanted: Wanted, not: bool) -> Cause {
    let check = Contains {
        path: x(),
        wanted,
        not,
        ignoring: None,
    };
    on(subject, None, |ctx| run_contains(&check, ctx)).cause
}

#[test]
fn includes_and_excludes_need_a_list() {
    let one = Wanted::One(written(json!("a")));
    assert_eq!(
        contains(json!({"x": ["b", "a"]}), one.clone(), false),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["b"]}), one.clone(), false),
        Cause::Value
    );
    assert_eq!(contains(json!({"x": []}), one.clone(), false), Cause::Value);
    assert_eq!(
        contains(json!({"x": []}), one.clone(), true),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": "abc"}), one.clone(), false),
        Cause::Unusable
    );
    assert_eq!(
        contains(json!({"x": {"a": "a"}}), one.clone(), false),
        Cause::Unusable
    );
    assert_eq!(contains(json!({}), one.clone(), true), Cause::Absent);
    assert_eq!(contains(json!({"x": null}), one, false), Cause::Null);
}

#[test]
fn items_and_values_of_more_than_one_type_fail_as_unusable_leaving_null_aside() {
    let one = Wanted::One(written(json!(1)));
    assert_eq!(
        contains(json!({"x": ["1", 1]}), one.clone(), false),
        Cause::Unusable
    );
    assert_eq!(
        contains(json!({"x": ["1"]}), one.clone(), false),
        Cause::Unusable
    );
    assert_eq!(
        contains(json!({"x": [1, null]}), one.clone(), false),
        Cause::Satisfied
    );
    assert_eq!(contains(json!({"x": [2]}), one, true), Cause::Satisfied);
}

#[test]
fn contains_all_of_and_none_of_take_every_value() {
    let all = Wanted::All(written(json!(["b", "a"])));
    assert_eq!(
        contains(json!({"x": ["a", "c", "b"]}), all.clone(), false),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["a"]}), all.clone(), false),
        Cause::Value
    );
    assert_eq!(
        contains(json!({"x": ["c"]}), all.clone(), true),
        Cause::Satisfied
    );
    assert_eq!(contains(json!({"x": ["c", "a"]}), all, true), Cause::Value);
}

#[test]
fn contains_a_joined_string_looks_for_the_pieces_put_together() {
    let joined = || {
        Wanted::One(Right::Join(vec![
            written(json!("x")),
            Right::Field(key_path(Start::Subject, &["y"])),
        ]))
    };
    assert_eq!(
        contains(json!({"x": ["x1", "b"], "y": "1"}), joined(), false),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["x1", "b"], "y": "1"}), joined(), true),
        Cause::Value
    );
    assert_eq!(
        contains(json!({"x": ["a"], "y": "1"}), joined(), true),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["a"], "y": 1}), joined(), false),
        Cause::Unusable
    );
    assert_eq!(
        contains(json!({"x": ["a"]}), joined(), false),
        Cause::Absent
    );
    assert_eq!(
        contains(json!({"x": "a", "y": null}), joined(), false),
        Cause::Null
    );
    assert_eq!(
        contains(json!({"x": "a", "y": "1"}), joined(), false),
        Cause::Unusable
    );
}

#[test]
fn contains_some_of_needs_one_value_and_not_all_of_needs_one_missing() {
    let some = Wanted::Some(written(json!(["b", "a"])));
    assert_eq!(
        contains(json!({"x": ["a", "c"]}), some.clone(), false),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["c"]}), some.clone(), false),
        Cause::Value
    );
    assert_eq!(
        contains(json!({"x": []}), some.clone(), false),
        Cause::Value
    );
    assert_eq!(
        contains(json!({"x": ["a", "c"]}), some.clone(), true),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": []}), some.clone(), true),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["b", "a", "c"]}), some, true),
        Cause::Value
    );
}

#[test]
fn contains_some_of_and_not_all_of_never_pass_on_a_field_that_cannot_be_read_as_a_list() {
    let some = Wanted::Some(written(json!(["a"])));
    for not in [false, true] {
        assert_eq!(
            contains(json!({"x": "a"}), some.clone(), not),
            Cause::Unusable
        );
        assert_eq!(
            contains(json!({"x": ["a", 1]}), some.clone(), not),
            Cause::Unusable
        );
        assert_eq!(contains(json!({}), some.clone(), not), Cause::Absent);
        assert_eq!(contains(json!({"x": null}), some.clone(), not), Cause::Null);
    }
}

#[test]
fn a_field_of_values_for_contains_some_of_fails_as_unusable_when_empty_or_not_a_list() {
    let field = || Wanted::Some(Right::Field(key_path(Start::Subject, &["ys"])));
    for ys in [json!([]), json!("a"), json!(["a", 1])] {
        for not in [false, true] {
            assert_eq!(
                contains(json!({"x": ["a"], "ys": ys.clone()}), field(), not),
                Cause::Unusable,
                "{ys}"
            );
        }
    }
}

#[test]
fn values_read_as_an_empty_list_a_non_list_or_mixed_types_fail_as_unusable() {
    let field = || Wanted::All(Right::Field(key_path(Start::Subject, &["ys"])));
    for ys in [json!([]), json!("a"), json!(["a", 1])] {
        assert_eq!(
            contains(json!({"x": ["a"], "ys": ys.clone()}), field(), true),
            Cause::Unusable,
            "{ys}"
        );
        assert_eq!(
            contains(json!({"ys": ys.clone()}), field(), false),
            Cause::Unusable,
            "{ys}"
        );
    }
}

#[test]
fn one_value_that_is_a_list_is_looked_for_as_a_list() {
    let one = Wanted::One(Right::Field(key_path(Start::Subject, &["y"])));
    assert_eq!(
        contains(json!({"x": [["a"]], "y": ["a"]}), one.clone(), false),
        Cause::Satisfied
    );
    assert_eq!(
        contains(json!({"x": ["a"], "y": ["a"]}), one, false),
        Cause::Unusable
    );
}

fn matches(text: Value, patterns: Value, not: bool) -> Cause {
    let check = Matches {
        path: x(),
        patterns: written(patterns),
        not,
    };
    on(json!({"x": text}), None, |ctx| run_matches(&check, ctx)).cause
}

#[test]
fn a_pattern_matches_anywhere_unless_anchored() {
    assert_eq!(
        matches(json!("my_svc_x"), json!(["z", "^b", "svc_"]), false),
        Cause::Satisfied
    );
    assert_eq!(matches(json!("a"), json!(["z", "^b"]), false), Cause::Value);
    assert_eq!(matches(json!("bob"), json!(["^b"]), true), Cause::Value);
    assert_eq!(matches(json!("a"), json!(["^b"]), true), Cause::Satisfied);
    assert_eq!(matches(json!("a"), json!([]), false), Cause::Value);
    assert_eq!(matches(json!("a"), json!([]), true), Cause::Satisfied);
}

#[test]
fn matching_works_as_re2_does() {
    assert_eq!(
        matches(json!("a\nb"), json!(["^a.b$"]), false),
        Cause::Value
    );
    assert_eq!(matches(json!("a\n"), json!(["a$"]), false), Cause::Value);
    assert_eq!(
        matches(json!("abc"), json!(["(?i)^A"]), false),
        Cause::Satisfied
    );
    assert_eq!(
        matches(json!("été"), json!([r"^\p{L}+$"]), false),
        Cause::Satisfied
    );
    assert_eq!(
        matches(json!("\u{212a}"), json!(["(?i)^k$"]), false),
        Cause::Satisfied
    );
    assert_eq!(
        matches(json!("a+b"), json!([r"\Qa+b\E"]), false),
        Cause::Satisfied
    );
}

#[test]
fn digit_word_space_and_boundary_classes_are_ascii_as_in_re2() {
    assert_eq!(matches(json!("٣"), json!([r"^\d$"]), false), Cause::Value);
    assert_eq!(matches(json!("٣"), json!([r"^[\d]$"]), false), Cause::Value);
    assert_eq!(
        matches(json!("٣"), json!([r"^\D$"]), false),
        Cause::Satisfied
    );
    assert_eq!(matches(json!("é"), json!([r"^\w$"]), false), Cause::Value);
    assert_eq!(
        matches(json!("\u{b}"), json!([r"^\s$"]), false),
        Cause::Value
    );
    assert_eq!(
        matches(json!("\u{a0}"), json!([r"^\s$"]), false),
        Cause::Value
    );
    assert_eq!(
        matches(json!("aé"), json!([r"a\b"]), false),
        Cause::Satisfied
    );
    assert_eq!(
        matches(json!("é"), json!(["^[[:alpha:]]$"]), false),
        Cause::Value
    );
}

#[test]
fn a_pattern_that_cannot_be_used_fails_as_unusable() {
    assert_eq!(matches(json!("a"), json!(["("]), false), Cause::Unusable);
    assert_eq!(matches(json!("a"), json!([1]), false), Cause::Unusable);
    assert_eq!(matches(json!("a"), json!("a"), false), Cause::Unusable);
    assert_eq!(
        matches(json!("a"), json!(["a", r"a\Z"]), true),
        Cause::Unusable
    );
}

#[test]
fn matching_anything_but_a_string_fails_as_unusable() {
    assert_eq!(matches(json!(1), json!(["1"]), false), Cause::Unusable);
    assert_eq!(matches(json!(["a"]), json!(["a"]), true), Cause::Unusable);
}

#[test]
fn a_whole_ref_is_listed_in_refs_and_a_params_path_with_a_field_step_only_by_its_ref_steps() {
    let k = key_path(Start::Params, &["k"]);
    assert_eq!(Right::Ref(k.clone()).refs(), vec![k.clone()]);
    let named = Path {
        start: Start::Params,
        steps: vec![Step::Key("lists".into()), Step::Ref(Box::new(k.clone()))],
    };
    assert_eq!(Right::Ref(named).refs(), vec![k.clone()]);
    let by_field = Path {
        start: Start::Params,
        steps: vec![
            Step::Key("lists".into()),
            Step::Field(Box::new(key_path(Start::Subject, &["y"]))),
        ],
    };
    assert!(Right::Ref(by_field).refs().is_empty());
    assert!(
        Right::Field(key_path(Start::Subject, &["ys"]))
            .refs()
            .is_empty()
    );
    assert!(written(json!(["a"])).refs().is_empty());
}

#[test]
fn a_piece_of_a_join_from_the_params_is_in_refs_with_the_ref_steps_of_the_others() {
    let k = key_path(Start::Params, &["k"]);
    let y = key_path(Start::Params, &["x", "y"]);
    let named = Path {
        start: Start::Subject,
        steps: vec![Step::Key("m".into()), Step::Ref(Box::new(k.clone()))],
    };
    let join = Right::Join(vec![
        Right::Field(key_path(Start::Subject, &["v"])),
        Right::Ref(y.clone()),
        Right::Field(named),
        written(json!("-")),
    ]);
    assert_eq!(join.refs(), vec![y.clone(), k]);
    assert_eq!(join.ref_paths(), vec![&y]);
}

fn lowered(sentence: &str) -> Option<Result<Check, Vec<String>>> {
    let check = tree::parse_check(sentence).unwrap();
    match &check.assertions[0] {
        tree::Assertion::Plain { path, phrase } => {
            lower_phrase(path, phrase, &Scope::new().on_subject())
        }
        other => panic!("{sentence} isn't a plain assertion: {other:?}"),
    }
}

fn lowered_check(sentence: &str) -> Check {
    lowered(sentence).unwrap().unwrap()
}

#[test]
fn one_of_reads_into_in_with_written_values_a_ref_or_a_field() {
    match lowered_check("x is not one of \"a\", \"b\"") {
        Check::In(c) => {
            assert!(c.not);
            assert_eq!(c.values, written(json!(["a", "b"])));
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        lowered_check("x is in $params.k"),
        Check::In(In {
            values: Right::Ref(_),
            ..
        })
    ));
    assert!(matches!(
        lowered_check("x is in $input.k"),
        Check::In(In {
            values: Right::Ref(_),
            ..
        })
    ));
    assert!(matches!(
        lowered_check("x is in ys"),
        Check::In(In {
            values: Right::Field(_),
            ..
        })
    ));
    assert!(matches!(
        lowered_check("x is in $params.lists named by $params.k"),
        Check::In(In {
            values: Right::Ref(_),
            ..
        })
    ));
}

#[test]
fn each_contains_phrase_reads_into_contains() {
    for (sentence, all, not) in [
        ("x contains \"a\"", false, false),
        ("x does not contain $params.v", false, true),
        ("x contains all of \"a\", \"b\"", true, false),
        ("x contains none of ys", true, true),
    ] {
        match lowered_check(sentence) {
            Check::Contains(c) => {
                assert_eq!(matches!(c.wanted, Wanted::All(_)), all, "{sentence}");
                assert_eq!(c.not, not, "{sentence}");
            }
            other => panic!("{sentence}: {other:?}"),
        }
    }
}

#[test]
fn contains_some_of_and_does_not_contain_all_of_read_into_contains_some() {
    for (sentence, not) in [
        ("x contains some of \"a\", \"b\"", false),
        ("x does not contain all of ys", true),
    ] {
        match lowered_check(sentence) {
            Check::Contains(c) => {
                assert!(matches!(c.wanted, Wanted::Some(_)), "{sentence}");
                assert_eq!(c.not, not, "{sentence}");
            }
            other => panic!("{sentence}: {other:?}"),
        }
    }
}

#[test]
fn is_not_a_type_and_is_not_a_non_empty_string_read_into_their_checks() {
    assert!(matches!(
        lowered_check("x is not a list"),
        Check::HasType(HasType {
            kind: Kind::List,
            not: true,
            ..
        })
    ));
    assert!(matches!(
        lowered_check("x is not an object"),
        Check::HasType(HasType {
            kind: Kind::Object,
            not: true,
            ..
        })
    ));
    assert!(matches!(
        lowered_check("x is not a non-empty string"),
        Check::NonEmptyString(NonEmptyString { not: true, .. })
    ));
}

#[test]
fn is_a_date_is_a_time_and_is_a_date_or_time_read_into_a_type_check_of_their_kind() {
    for (sentence, want, not) in [
        ("x is a date", Kind::Date, false),
        ("x is a time", Kind::Time, false),
        ("x is a date or time", Kind::DateOrTime, false),
        ("x is not a date", Kind::Date, true),
        ("x is not a time", Kind::Time, true),
        ("x is not a date or time", Kind::DateOrTime, true),
    ] {
        match lowered_check(sentence) {
            Check::HasType(c) => {
                assert_eq!(c.kind, want, "{sentence}");
                assert_eq!(c.not, not, "{sentence}");
            }
            other => panic!("{sentence}: {other:?}"),
        }
    }
}

#[test]
fn matches_type_non_empty_string_and_empty_read_into_their_checks() {
    assert!(matches!(
        lowered_check("x does not match \"^a\""),
        Check::Matches(Matches { not: true, .. })
    ));
    assert!(matches!(
        lowered_check("x is an object"),
        Check::HasType(HasType {
            kind: Kind::Object,
            ..
        })
    ));
    assert!(matches!(
        lowered_check("x is a non-empty string"),
        Check::NonEmptyString(_)
    ));
    assert!(matches!(
        lowered_check("x is not empty"),
        Check::Empty(Empty { not: true, .. })
    ));
}

#[test]
fn a_phrase_compare_reads_or_a_count_on_the_right_is_not_read_here() {
    for sentence in [
        "x is 1",
        "x is at least 2",
        "x exists",
        "x contains count of ys",
    ] {
        assert!(lowered(sentence).is_none(), "{sentence}");
    }
}

#[test]
fn written_values_of_mixed_types_are_written_wrong_leaving_null_aside() {
    for sentence in [
        "x is one of \"a\", 1",
        "x is not one of true, 1e2",
        "x contains all of true, 1",
        "x contains none of \"a\", false",
    ] {
        assert_eq!(
            lowered(sentence).unwrap().unwrap_err(),
            ["values of mixed types"],
            "{sentence}"
        );
    }
    assert!(lowered("x is one of \"a\", null").unwrap().is_ok());
    assert!(lowered("x contains all of 1, 2").unwrap().is_ok());
}

fn flawed_with(check: &Check, params: Value) -> bool {
    let input = json!({"things": [{"x": "a"}]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: BTreeMap::new(),
    };
    check.flawed(&ctx)
}

#[test]
fn a_ref_that_reads_the_wrong_kind_of_value_is_a_flaw_and_a_missing_one_is_not() {
    let in_list = lowered_check("x is in $params.l");
    assert!(flawed_with(&in_list, json!({"l": "a"})));
    assert!(flawed_with(&in_list, json!({"l": ["a", 1]})));
    assert!(!flawed_with(&in_list, json!({"l": []})));
    assert!(!flawed_with(&in_list, json!({"l": ["a"]})));
    assert!(!flawed_with(&in_list, json!({})));
    assert!(!flawed_with(&in_list, json!({"l": null})));
    let all = lowered_check("x contains all of $params.l");
    assert!(flawed_with(&all, json!({"l": []})));
    assert!(flawed_with(&all, json!({"l": "a"})));
    assert!(!flawed_with(&all, json!({"l": ["a"]})));
    let one = lowered_check("x contains $params.v");
    assert!(!flawed_with(&one, json!({"v": [1, "a"]})));
    let patterns = lowered_check("x matches $params.p");
    assert!(flawed_with(&patterns, json!({"p": ["("]})));
    assert!(flawed_with(&patterns, json!({"p": "a"})));
    assert!(!flawed_with(&patterns, json!({"p": ["^a"]})));
}

#[test]
fn a_ref_after_is_in_ignoring_case_that_isnt_a_list_is_a_flaw_and_a_list_with_null_is_not() {
    let in_list = lowered_check("x is in $params.l ignoring case");
    assert!(flawed_with(&in_list, json!({"l": "a"})));
    assert!(flawed_with(&in_list, json!({"l": {}})));
    assert!(!flawed_with(&in_list, json!({"l": ["a", null]})));
    assert!(!flawed_with(&in_list, json!({"l": ["a"]})));
    assert!(!flawed_with(&in_list, json!({})));
    assert!(!flawed_with(&in_list, json!({"l": null})));
}

#[test]
fn a_written_list_or_a_field_on_the_right_is_never_a_flaw() {
    assert!(!flawed_with(
        &lowered_check("x is one of \"a\", \"b\""),
        json!({})
    ));
    assert!(!flawed_with(&lowered_check("x is in ys"), json!({})));
}

fn deps_name() -> Right {
    Right::Field(key_path(Start::Subject, &["deps", "name"]))
}

fn params_deps_name() -> Right {
    Right::Ref(key_path(Start::Params, &["deps", "name"]))
}

fn with_deps(deps: Value) -> Value {
    json!({"x": "click", "deps": deps})
}

#[test]
fn a_field_that_walks_a_list_of_objects_compares_with_what_it_reads_from_each_item() {
    let deps = json!([{"name": "click"}, {"name": "jinja2"}]);
    assert_eq!(
        is_in(with_deps(deps.clone()), deps_name(), false),
        Cause::Satisfied
    );
    assert_eq!(
        is_in(json!({"x": "attrs", "deps": deps}), deps_name(), false),
        Cause::Value
    );
}

#[test]
fn a_walk_fails_every_row_as_absent_when_an_item_has_no_value() {
    let deps = json!([{"name": "click"}, {}]);
    assert_eq!(
        is_in(with_deps(deps.clone()), deps_name(), false),
        Cause::Absent
    );
    assert_eq!(is_in(with_deps(deps), deps_name(), true), Cause::Absent);
}

#[test]
fn a_walk_fails_as_null_when_an_item_has_a_null_value() {
    let deps = json!([{"name": null}]);
    assert_eq!(is_in(with_deps(deps), deps_name(), false), Cause::Null);
}

#[test]
fn a_walk_fails_as_value_when_the_list_is_empty_even_after_is_not_in() {
    assert_eq!(is_in(with_deps(json!([])), deps_name(), true), Cause::Value);
    assert_eq!(
        is_in(with_deps(json!([])), deps_name(), false),
        Cause::Value
    );
}

#[test]
fn a_walk_fails_as_unusable_when_an_item_is_not_an_object_or_the_values_have_more_than_one_type() {
    assert_eq!(
        is_in(with_deps(json!(["click"])), deps_name(), false),
        Cause::Unusable
    );
    assert_eq!(
        is_in(
            with_deps(json!([{"name": "click"}, {"name": 3}])),
            deps_name(),
            false
        ),
        Cause::Unusable
    );
}

#[test]
fn a_path_that_meets_no_list_is_read_as_before() {
    assert_eq!(
        is_in(with_deps(json!("text")), deps_name(), false),
        Cause::Unusable
    );
    assert_eq!(
        is_in(with_deps(json!(null)), deps_name(), false),
        Cause::Null
    );
    assert_eq!(
        is_in(json!({"x": "click"}), deps_name(), false),
        Cause::Absent
    );
}

#[test]
fn a_ref_that_walks_a_list_of_objects_reads_the_params_the_same_way() {
    let check = In {
        path: x(),
        values: params_deps_name(),
        not: false,
        ignoring: None,
    };
    let params = Some(json!({"deps": [{"name": "click"}, {"name": "jinja2"}]}));
    assert_eq!(
        on(json!({"x": "click"}), params.clone(), |ctx| run_in(
            &check, ctx
        ))
        .cause,
        Cause::Satisfied
    );
    assert_eq!(
        on(json!({"x": "attrs"}), params, |ctx| run_in(&check, ctx)).cause,
        Cause::Value
    );
    assert_eq!(
        on(
            json!({"x": "click"}),
            Some(json!({"deps": [{"name": "click"}, {}]})),
            |ctx| run_in(&check, ctx)
        )
        .cause,
        Cause::Absent
    );
}

#[test]
fn a_walk_names_the_path_with_brackets_and_lists_where_each_value_was_read() {
    let input = json!({"things": [with_deps(json!([{"name": "click"}, {}]))]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: None,
        aliases: BTreeMap::new(),
    };
    let walk = walked(&key_path(Start::Subject, &["deps", "name"]), &ctx).unwrap();
    assert_eq!(walk.name, "deps[].name");
    assert_eq!(walk.value, vec![json!("click"), Value::Null]);
    assert_eq!(
        walk.locations,
        vec!["/things/0/deps/0/name", "/things/0/deps/1"]
    );
    assert_eq!(walk.cause, Some(Cause::Absent));
    assert_eq!(walk.text, "item 2 of deps: name is missing");
}

fn position_walk(w: Value) -> Walked {
    steps_walk(w, vec![Step::Index(0)])
}

fn steps_walk(w: Value, after_x: Vec<Step>) -> Walked {
    let input = json!({"things": [{"x": "a", "w": w}]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: None,
        aliases: BTreeMap::new(),
    };
    let mut steps = vec![Step::Key("w".into()), Step::Key("X".into())];
    steps.extend(after_x);
    let path = Path {
        start: Start::Subject,
        steps,
    };
    walked(&path, &ctx).unwrap()
}

#[test]
fn a_position_on_a_value_that_is_not_a_list_fails_as_unusable_and_names_the_value() {
    for (held, shown) in [
        (json!("ab"), "\"ab\""),
        (json!(3), "3"),
        (json!({"y": 1}), "{\"y\": 1}"),
        (json!(true), "true"),
    ] {
        let walk = position_walk(json!([{"X": ["a"]}, {"X": held}]));
        assert_eq!(walk.cause, Some(Cause::Unusable));
        assert_eq!(
            walk.text,
            format!("item 2 of w: X is {shown}, which isn't a list")
        );
    }
}

#[test]
fn a_position_on_a_missing_or_null_value_fails_as_absent_like_the_rego_engine() {
    for held in [json!({}), json!({"X": null})] {
        let walk = position_walk(json!([{"X": ["a"]}, held]));
        assert_eq!(walk.cause, Some(Cause::Absent));
        assert_eq!(walk.text, "item 2 of w: item 1 of X is missing");
    }
}

#[test]
fn a_position_on_lists_in_every_item_walks_without_a_fault() {
    let walk = position_walk(json!([{"X": ["a"]}, {"X": ["b"]}]));
    assert_eq!(walk.cause, None);
}

#[test]
fn a_position_after_a_position_fails_as_unusable_and_names_the_value_that_is_not_a_list() {
    let steps = || vec![Step::Index(0), Step::Index(0)];
    let walk = steps_walk(json!([{"X": [["a"]]}, {"X": ["x"]}]), steps());
    assert_eq!(walk.cause, Some(Cause::Unusable));
    assert_eq!(
        walk.text,
        "item 2 of w: item 1 of X is \"x\", which isn't a list"
    );
    let walk = steps_walk(json!([{"X": [["a"]]}, {"X": "x"}]), steps());
    assert_eq!(walk.cause, Some(Cause::Unusable));
    assert_eq!(walk.text, "item 2 of w: X is \"x\", which isn't a list");
    let walk = steps_walk(json!([{"X": [["a"]]}, {"X": [["b"]]}]), steps());
    assert_eq!(walk.cause, None);
}

#[test]
fn a_key_after_a_position_fails_as_unusable_when_another_item_holds_no_object_there() {
    let key = |name: &str| Step::Key(name.into());
    let walk = steps_walk(
        json!([{"X": [{"k": ["a"]}]}, {"X": ["x"]}]),
        vec![Step::Index(0), key("k")],
    );
    assert_eq!(walk.cause, Some(Cause::Unusable));
    let walk = steps_walk(
        json!([{"X": [{"k": [["a"]]}]}, {"X": [{"k": "s"}]}]),
        vec![Step::Index(0), key("k"), Step::Index(0)],
    );
    assert_eq!(walk.cause, Some(Cause::Unusable));
    let walk = steps_walk(
        json!([{"X": [{"k": ["a"]}]}, {"X": [{"k": ["b"]}]}]),
        vec![Step::Index(0), key("k")],
    );
    assert_eq!(walk.cause, None);
}

#[test]
fn right_paths_lists_every_ref_and_field_inside_a_join_and_skips_written_values() {
    let a = key_path(Start::Subject, &["a"]);
    let b = key_path(Start::Input, &["b"]);
    let right = Right::Join(vec![
        Right::Ref(a.clone()),
        Right::Written(json!("x")),
        Right::Join(vec![Right::Field(b.clone())]),
    ]);
    let mut out = Vec::new();
    right.paths(&mut out);
    assert_eq!(out, [&a, &b]);
    let written = Right::Written(json!(1));
    let mut none = Vec::new();
    written.paths(&mut none);
    assert!(none.is_empty());
}

fn assertion(sentence: &str) -> Check {
    crate::lower::lower_assertion(
        &tree::parse_check(sentence).unwrap().assertions[0],
        &Scope::new(),
    )
    .unwrap()
}

#[test]
fn a_key_read_from_a_list_input_says_the_input_isnt_an_object_whatever_the_sentence() {
    let item = json!({"k": "a", "m": {"a": "a"}, "rs": [{"v": "a"}], "xs": [{"m": {"a": 1}}]});
    for (input, says) in [
        (json!([item.clone()]), true),
        (item.clone(), false),
        (json!(null), false),
    ] {
        let ctx = Ctx {
            label: None,
            item_by_item: true,
            subject: Located {
                value: &item,
                location: Location::input_root(),
            },
            input: &input,
            params: None,
            aliases: BTreeMap::new(),
        };
        for sentence in [
            "count of xs.m named by $input.k is 1",
            "sum of xs.m named by $input.k is 1",
            "count of rs whose v is m named by $input.k is 1",
            "count of rs.v that is $params.m named by $input.k is 1",
            "every rs.v is m named by $input.k",
            "some rs whose v is m named by $input.k exists",
            "k is m named by $input.k",
        ] {
            let said = input_key_fault(&assertion(sentence), &ctx);
            assert_eq!(said.len() == 1, says, "{sentence} on {input}");
        }
        for sentence in [
            "every rs.v is $input.k",
            "k is $params.m named by $params.k",
        ] {
            assert!(
                input_key_fault(&assertion(sentence), &ctx).is_empty(),
                "{sentence} on {input}"
            );
        }
    }
}

#[test]
fn a_list_read_from_a_list_input_after_a_phrase_that_walks_it_says_no_key_fault() {
    let item = json!({"k": "a", "rs": [{"v": "a"}]});
    let input = json!([item.clone()]);
    let ctx = Ctx {
        label: None,
        item_by_item: true,
        subject: Located {
            value: &item,
            location: Location::input_root(),
        },
        input: &input,
        params: None,
        aliases: BTreeMap::new(),
    };
    for sentence in [
        "k is in $input.ls",
        "k is not in $input.ls",
        "k is one of $input.ls",
        "k is in $input.ls ignoring case",
        "e.v is in $input.ls",
        "every rs.v is in $input.ls",
        "k matches $input.ls",
        "k contains all of $input.ls",
    ] {
        assert!(
            input_key_fault(&assertion(sentence), &ctx).is_empty(),
            "{sentence}"
        );
    }
    assert_eq!(
        input_key_fault(&assertion("k contains $input.ls"), &ctx).len(),
        1
    );
}

#[test]
fn a_walked_list_after_is_in_ignoring_case_is_unfit_only_when_it_holds_an_item_that_isnt_text() {
    let item = json!({"x": "a"});
    for (input, unfit) in [
        (json!([{"ls": ["a"]}, {}]), false),
        (json!([{"ls": ["a"]}, {"ls": null}]), false),
        (json!([{"ls": ["a"]}, {"ls": []}]), false),
        (json!([{"ls": ["a"]}, {"ls": ["b", null]}]), true),
        (json!([{"ls": ["a"]}, {"ls": [3]}]), true),
        (json!([{"ls": ["a"]}, {"ls": ["b"]}]), false),
    ] {
        let ctx = Ctx {
            label: None,
            item_by_item: true,
            subject: Located {
                value: &item,
                location: Location::input_root(),
            },
            input: &input,
            params: None,
            aliases: BTreeMap::new(),
        };
        let check = assertion("x is in $input.ls ignoring case");
        assert_eq!(text_unfit(&check, "$input[].ls[]", &ctx), unfit, "{input}");
    }
}

const BOTH: super::super::compare::Ignoring = super::super::compare::Ignoring {
    case: true,
    spaces: true,
};

fn in_ignoring(subject: Value, params: Option<Value>, values: Right, not: bool) -> Verdict {
    let check = In {
        path: x(),
        values,
        not,
        ignoring: Some(BOTH),
    };
    on(subject, params, |ctx| run_in(&check, ctx))
}

#[test]
fn one_of_ignoring_case_reads_into_in_with_the_words_and_no_equals() {
    match lowered_check(
        "x is one of \"In Progress\", \"Done\" ignoring case and surrounding spaces",
    ) {
        Check::In(c) => {
            assert_eq!(c.ignoring, Some(BOTH));
            assert_eq!(c.values, written(json!(["In Progress", "Done"])));
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        lowered_check("x is not in \"a\" ignoring case"),
        Check::In(In {
            not: true,
            ignoring: Some(_),
            ..
        })
    ));
}

#[test]
fn in_ignoring_case_compares_the_prepared_texts() {
    let values = written(json!(["in progress", "done"]));
    for (x, hit) in [
        (" IN Progress\u{a0}", true),
        ("Done", true),
        ("blocked", false),
    ] {
        let subject = json!({ "x": x });
        assert_eq!(
            in_ignoring(subject.clone(), None, values.clone(), false).cause,
            if hit { Cause::Satisfied } else { Cause::Value },
            "{x}"
        );
        assert_eq!(
            in_ignoring(subject, None, values.clone(), true).cause,
            if hit { Cause::Value } else { Cause::Satisfied },
            "{x}"
        );
    }
}

#[test]
fn in_ignoring_case_fails_on_a_field_that_isnt_text() {
    let values = written(json!(["a"]));
    for not in [false, true] {
        for (subject, cause) in [
            (json!({"x": 3}), Cause::Unusable),
            (json!({"x": ["a"]}), Cause::Unusable),
            (json!({"x": null}), Cause::Null),
            (json!({}), Cause::Absent),
        ] {
            assert_eq!(
                in_ignoring(subject.clone(), None, values.clone(), not).cause,
                cause,
                "{subject} {not}"
            );
        }
        for (list, cause) in [
            (json!(["a", null]), Cause::Null),
            (json!(["a", 3]), Cause::Unusable),
        ] {
            assert_eq!(
                in_ignoring(json!({"x": "a"}), None, written(list.clone()), not).cause,
                cause,
                "{list} {not}"
            );
        }
    }
}

#[test]
fn in_ignoring_case_fails_on_a_list_from_the_input_with_an_item_that_isnt_text_whatever_the_field_holds_and_the_worst_cause_wins()
 {
    use Cause::{Absent, Null, Unusable};
    let field = Right::Field(key_path(Start::Subject, &["ys"]));
    let params = Right::Ref(key_path(Start::Params, &["l"]));
    let held = [Some(json!("a")), Some(json!(3)), Some(json!(null)), None];
    for not in [false, true] {
        for (list, causes) in [
            (json!(["A", 3]), [Unusable; 4]),
            (json!([1, "a"]), [Unusable; 4]),
            (json!([null]), [Null, Unusable, Null, Absent]),
            (json!(["a", null]), [Null, Unusable, Null, Absent]),
            (json!(["a", null, 3]), [Unusable; 4]),
            (json!(["a", ["a"]]), [Unusable; 4]),
            (json!(["a", {"a": 1}]), [Unusable; 4]),
            (json!([true]), [Unusable; 4]),
        ] {
            for (x, cause) in held.iter().zip(causes) {
                let mut subject = json!({ "ys": list });
                let mut alone = json!({});
                if let Some(x) = x {
                    subject["x"] = x.clone();
                    alone["x"] = x.clone();
                }
                assert_eq!(
                    in_ignoring(subject, None, field.clone(), not).cause,
                    cause,
                    "{list} {x:?} {not}"
                );
                assert_eq!(
                    in_ignoring(alone, Some(json!({ "l": list })), params.clone(), not).cause,
                    cause,
                    "{list} {x:?} {not}"
                );
            }
        }
    }
}

#[test]
fn in_ignoring_case_compares_with_a_list_from_the_input_once_both_sides_are_prepared() {
    let field = Right::Field(key_path(Start::Subject, &["ys"]));
    let subject = json!({"x": " Bug ", "ys": ["incident", "BUG"]});
    assert_eq!(
        in_ignoring(subject.clone(), None, field.clone(), false).cause,
        Cause::Satisfied
    );
    assert_eq!(
        in_ignoring(subject, None, field.clone(), true).cause,
        Cause::Value
    );
    let subject = json!({"x": "bug", "ys": []});
    assert_eq!(
        in_ignoring(subject.clone(), None, field.clone(), false).cause,
        Cause::Value
    );
    assert_eq!(
        in_ignoring(subject, None, field, true).cause,
        Cause::Satisfied
    );
}

#[test]
fn in_ignoring_case_names_the_field_that_isnt_text() {
    let check = In {
        path: x(),
        values: written(json!(["Bug"])),
        not: false,
        ignoring: Some(BOTH),
    };
    let faults = |subject: Value| {
        let input = json!({"things": [subject]});
        let ctx = Ctx {
            label: None,
            item_by_item: false,
            subject: Located {
                value: &input["things"][0],
                location: Location::input_root().key("things").index(0),
            },
            input: &input,
            params: None,
            aliases: BTreeMap::new(),
        };
        in_faults(&check, &ctx)
    };
    assert_eq!(
        faults(json!({"x": 3})),
        vec![("x".to_string(), "x is 3, which isn't text".to_string())]
    );
    assert_eq!(faults(json!({"x": "a"})), vec![]);
    assert_eq!(faults(json!({"x": null})), vec![]);
}

fn list_fault(sentence: &str, subject: Value, params: Value) -> Option<(Cause, String)> {
    let check = lowered_check(sentence);
    let input = json!({"things": [subject], "cs": [{"name": "A"}, {"name": 3}, {"name": null}]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: BTreeMap::new(),
    };
    walk_fault(&check, &ctx)
}

fn on_input(subject: Value, cs: Value, params: Value, run: impl Fn(&Ctx) -> Verdict) -> Verdict {
    let input = json!({"things": [subject], "cs": cs});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: BTreeMap::new(),
    };
    run(&ctx)
}

#[test]
fn in_ignoring_case_takes_the_worst_cause_of_a_walked_list_with_a_null_and_an_item_that_isnt_text()
{
    let Check::In(check) = lowered_check("x is in $input.cs.name ignoring case") else {
        panic!("not in");
    };
    let cs = json!([{"name": "A"}, {"name": 3}, {"name": null}]);
    assert_eq!(
        on_input(json!({"x": "a"}), cs.clone(), json!({}), |ctx| run_in(
            &check, ctx
        ))
        .cause,
        Cause::Unusable
    );
    let cs = json!([{"name": "A"}, {"name": null}]);
    assert_eq!(
        on_input(json!({"x": "a"}), cs, json!({}), |ctx| run_in(&check, ctx)).cause,
        Cause::Null
    );
}

#[test]
fn in_ignoring_case_fails_as_value_on_an_empty_walked_list_whatever_the_field_holds() {
    let Check::In(check) = lowered_check("x is in $input.cs.name ignoring case") else {
        panic!("not in");
    };
    for subject in [
        json!({}),
        json!({"x": null}),
        json!({"x": 3}),
        json!({"x": "a"}),
    ] {
        assert_eq!(
            on_input(subject.clone(), json!([]), json!({}), |ctx| run_in(
                &check, ctx
            ))
            .cause,
            Cause::Value,
            "{subject}"
        );
    }
}

#[test]
fn in_ignoring_case_says_a_list_from_the_params_that_isnt_a_list() {
    let Check::In(check) = lowered_check("x is in $params.n ignoring case") else {
        panic!("not in");
    };
    let faults = |params: Value| {
        let input = json!({"things": [{"x": "a"}]});
        let ctx = Ctx {
            label: None,
            item_by_item: false,
            subject: Located {
                value: &input["things"][0],
                location: Location::input_root().key("things").index(0),
            },
            input: &input,
            params: Some(&params),
            aliases: BTreeMap::new(),
        };
        in_faults(&check, &ctx)
    };
    assert_eq!(
        faults(json!({"n": "s"})),
        vec![(
            "$params.n".to_string(),
            "$params.n is \"s\", which isn't a list".to_string()
        )]
    );
    assert_eq!(faults(json!({"n": ["a", 3]})), vec![]);
}

#[test]
fn a_list_after_is_in_ignoring_case_names_each_item_that_isnt_text_in_list_order() {
    let said = |cause: Cause, text: &str| Some((cause, text.to_string()));
    for (sentence, subject, params, want) in [
        (
            "x is in ys ignoring case",
            json!({"x": "a", "ys": ["A", 3]}),
            json!({}),
            said(Cause::Unusable, "item 2 of ys is 3, which isn't text"),
        ),
        (
            "x is not one of ys ignoring surrounding spaces",
            json!({"ys": [null]}),
            json!({}),
            said(Cause::Null, "item 1 of ys is null"),
        ),
        (
            "x is in ys ignoring case",
            json!({"x": 3, "ys": ["a", null, {"a": 1}]}),
            json!({}),
            said(
                Cause::Unusable,
                "item 2 of ys is null; item 3 of ys is {\"a\": 1}, which isn't text",
            ),
        ),
        (
            "x is in $params.l ignoring case",
            json!({"x": "a"}),
            json!({"l": [1, "a"]}),
            said(
                Cause::Unusable,
                "item 1 of $params.l is 1, which isn't text",
            ),
        ),
        (
            "x is in $input.cs.name ignoring case",
            json!({"x": "a"}),
            json!({}),
            said(
                Cause::Unusable,
                "item 2 of $input.cs: name is 3, which isn't text; item 3 of $input.cs: name is null",
            ),
        ),
        (
            "x is in ys ignoring case",
            json!({"x": "a", "ys": ["A", "b"]}),
            json!({}),
            None,
        ),
        (
            "x is in ys",
            json!({"x": "a", "ys": ["A", null]}),
            json!({}),
            None,
        ),
    ] {
        assert_eq!(list_fault(sentence, subject, params), want, "{sentence}");
    }
}

#[test]
fn a_walked_list_after_is_in_ignoring_case_with_an_item_that_isnt_text_is_a_root_fault_whatever_the_field_holds()
 {
    let root_fault = |sentence: &str, cs: Value| {
        let check = lowered_check(sentence);
        let Check::In(In {
            values: Right::Ref(list),
            ..
        }) = &check
        else {
            panic!("not in");
        };
        let input = json!({"things": [{}], "cs": cs});
        let ctx = Ctx {
            label: None,
            item_by_item: false,
            subject: Located {
                value: &input["things"][0],
                location: Location::input_root().key("things").index(0),
            },
            input: &input,
            params: Some(&json!({})),
            aliases: BTreeMap::new(),
        };
        walked_root_fault(&check, list, &ctx)
    };
    assert_eq!(
        root_fault("v is in $input.cs.name ignoring case", json!([{"name": 3}])),
        Some((
            Cause::Unusable,
            "item 1 of $input.cs: name is 3, which isn't text".to_string()
        ))
    );
    assert_eq!(
        root_fault(
            "v is not in $input.cs.name ignoring case",
            json!([{"name": "a"}, {"name": true}])
        ),
        Some((
            Cause::Unusable,
            "item 2 of $input.cs: name is true, which isn't text".to_string()
        ))
    );
    assert_eq!(
        root_fault("v is in $input.cs.name", json!([{"name": 3}])),
        None
    );
    assert_eq!(
        root_fault(
            "v is in $input.cs.name ignoring case",
            json!([{"name": "a"}])
        ),
        None
    );
}

const CASE: super::super::compare::Ignoring = super::super::compare::Ignoring {
    case: true,
    spaces: false,
};

const SPACES: super::super::compare::Ignoring = super::super::compare::Ignoring {
    case: false,
    spaces: true,
};

fn contains_ignoring(
    subject: Value,
    params: Option<Value>,
    wanted: Wanted,
    not: bool,
    ignoring: super::super::compare::Ignoring,
) -> Cause {
    let check = Contains {
        path: x(),
        wanted,
        not,
        ignoring: Some(ignoring),
    };
    on(subject, params, |ctx| run_contains(&check, ctx)).cause
}

#[test]
fn each_contains_phrase_reads_into_contains_with_the_ignoring_words() {
    for (sentence, all, not) in [
        ("x contains \"a\" ignoring case", false, false),
        ("x does not contain $params.v ignoring case", false, true),
        ("x contains all of \"a\", \"b\" ignoring case", true, false),
        ("x contains none of ys ignoring case", true, true),
        ("x contains some of \"a\" ignoring case", false, false),
        ("x does not contain all of ys ignoring case", false, true),
    ] {
        match lowered_check(sentence) {
            Check::Contains(c) => {
                assert_eq!(matches!(c.wanted, Wanted::All(_)), all, "{sentence}");
                assert_eq!(c.not, not, "{sentence}");
                assert_eq!(c.ignoring, Some(CASE), "{sentence}");
            }
            other => panic!("{sentence}: {other:?}"),
        }
    }
}

#[test]
fn contains_ignoring_compares_each_item_with_each_value_once_both_are_prepared() {
    let labels = json!({"x": ["Bug", "  WIP"]});
    let one = |v: &str| Wanted::One(written(json!(v)));
    let all = |v: Value| Wanted::All(written(v));
    let some = |v: Value| Wanted::Some(written(v));
    for (wanted, not, ignoring, cause) in [
        (one("bug"), false, CASE, Cause::Satisfied),
        (one(" bug "), false, SPACES, Cause::Value),
        (one("wip"), true, BOTH, Cause::Value),
        (all(json!(["BUG", "wip"])), false, BOTH, Cause::Satisfied),
        (all(json!(["WIP"])), true, CASE, Cause::Satisfied),
        (some(json!(["x", "WIP "])), false, SPACES, Cause::Satisfied),
        (some(json!(["bug", "wip"])), true, BOTH, Cause::Value),
    ] {
        assert_eq!(
            contains_ignoring(labels.clone(), None, wanted.clone(), not, ignoring),
            cause,
            "{wanted:?} {not}"
        );
    }
}

#[test]
fn contains_ignoring_fails_on_an_item_of_the_field_that_isnt_text_even_when_another_matches() {
    let one = Wanted::One(written(json!("bug")));
    let all = Wanted::All(written(json!(["bug"])));
    for (wanted, not) in [
        (one.clone(), false),
        (one, true),
        (all.clone(), false),
        (all, true),
    ] {
        for (subject, cause) in [
            (json!({"x": ["bug", null]}), Cause::Null),
            (json!({"x": ["bug", 3]}), Cause::Unusable),
            (json!({"x": ["bug", 3, null]}), Cause::Unusable),
            (
                json!({"x": ["bug", true, ["x"], {"a": 1}]}),
                Cause::Unusable,
            ),
            (json!({"x": "bug"}), Cause::Unusable),
            (json!({"x": null}), Cause::Null),
            (json!({}), Cause::Absent),
        ] {
            assert_eq!(
                contains_ignoring(subject.clone(), None, wanted.clone(), not, CASE),
                cause,
                "{subject} {wanted:?} {not}"
            );
        }
    }
}

#[test]
fn contains_ignoring_works_on_an_empty_list_as_without_the_words() {
    let empty = json!({"x": []});
    let one = Wanted::One(written(json!("bug")));
    let all = Wanted::All(written(json!(["bug"])));
    assert_eq!(
        contains_ignoring(empty.clone(), None, one.clone(), false, CASE),
        Cause::Value
    );
    assert_eq!(
        contains_ignoring(empty.clone(), None, one, true, CASE),
        Cause::Satisfied
    );
    assert_eq!(
        contains_ignoring(empty.clone(), None, all.clone(), false, CASE),
        Cause::Value
    );
    assert_eq!(
        contains_ignoring(empty, None, all, true, CASE),
        Cause::Satisfied
    );
}

#[test]
fn contains_ignoring_lets_a_value_on_the_right_that_is_missing_or_null_decide_first() {
    let wanted = Wanted::One(Right::Field(key_path(Start::Subject, &["w"])));
    for not in [false, true] {
        for (subject, cause) in [
            (json!({"x": ["a", 3]}), Cause::Absent),
            (json!({"x": ["a", 3], "w": null}), Cause::Null),
            (json!({"x": 3, "w": null}), Cause::Null),
            (json!({"x": ["a"], "w": 3}), Cause::Unusable),
            (json!({"x": ["a"], "w": ["a"]}), Cause::Unusable),
            (
                json!({"x": ["A"], "w": "a"}),
                if not { Cause::Value } else { Cause::Satisfied },
            ),
        ] {
            assert_eq!(
                contains_ignoring(subject.clone(), None, wanted.clone(), not, CASE),
                cause,
                "{subject} {not}"
            );
        }
    }
}

#[test]
fn contains_ignoring_fails_on_an_item_of_a_list_on_the_right_that_isnt_text_and_takes_the_worst_cause()
 {
    let params = Wanted::All(Right::Ref(key_path(Start::Params, &["l"])));
    let field = Wanted::Some(Right::Field(key_path(Start::Subject, &["ys"])));
    for not in [false, true] {
        for (list, labels, cause) in [
            (json!(["x", null]), json!(["x"]), Cause::Null),
            (json!(["x", 3]), json!(["x"]), Cause::Unusable),
            (json!(["x", null]), json!(null), Cause::Null),
            (json!(["x", 3]), json!(null), Cause::Unusable),
            (json!([]), json!(["x"]), Cause::Unusable),
            (json!("x"), json!(["x"]), Cause::Unusable),
        ] {
            assert_eq!(
                contains_ignoring(
                    json!({ "x": labels }),
                    Some(json!({ "l": list })),
                    params.clone(),
                    not,
                    CASE
                ),
                cause,
                "{list} {labels} {not}"
            );
            assert_eq!(
                contains_ignoring(
                    json!({ "x": labels, "ys": list }),
                    None,
                    field.clone(),
                    not,
                    CASE
                ),
                cause,
                "{list} {labels} {not}"
            );
        }
        assert_eq!(
            contains_ignoring(
                json!({}),
                Some(json!({"l": ["x", null]})),
                params.clone(),
                not,
                CASE
            ),
            Cause::Absent,
            "{not}"
        );
    }
}

#[test]
fn contains_ignoring_prepares_each_piece_of_a_join_on_its_own() {
    let joined = Wanted::One(Right::Join(vec![
        written(json!("Release ")),
        Right::Field(key_path(Start::Subject, &["sep"])),
    ]));
    assert_eq!(
        contains_ignoring(
            json!({"x": ["release/"], "sep": " /"}),
            None,
            joined.clone(),
            false,
            BOTH
        ),
        Cause::Satisfied
    );
    assert_eq!(
        contains_ignoring(
            json!({"x": ["release/"], "sep": null}),
            None,
            joined.clone(),
            false,
            BOTH
        ),
        Cause::Null
    );
    assert_eq!(
        contains_ignoring(
            json!({"x": ["release/"], "sep": 3}),
            None,
            joined,
            false,
            BOTH
        ),
        Cause::Unusable
    );
}

fn text_problems_of(sentence: &str, subject: Value, params: Option<Value>) -> Option<Vec<String>> {
    let Check::Contains(check) = assertion(sentence) else {
        panic!("{sentence} isn't a contains");
    };
    let input = json!({"things": [subject]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: params.as_ref(),
        aliases: BTreeMap::new(),
    };
    contains_text_problems(&check, &ctx)
}

#[test]
fn contains_ignoring_names_each_item_that_isnt_text_in_list_order() {
    assert_eq!(
        text_problems_of(
            "labels contains \"bug\" ignoring case",
            json!({"labels": [null, " BUG", 4]}),
            None
        ),
        Some(vec![
            "item 1 of labels is null; item 3 of labels is 4, which isn't text".to_string()
        ])
    );
    assert_eq!(
        text_problems_of(
            "labels contains all of \"a\" ignoring case",
            json!({"labels": ["a", true, ["x"], {"a": 1}, 5]}),
            None
        ),
        Some(vec![
            "item 2 of labels is true, which isn't text; item 3 of labels is [\"x\"], which isn't text; item 4 of labels is {\"a\": 1}, which isn't text; and 1 more"
                .to_string()
        ])
    );
    assert_eq!(
        text_problems_of(
            "labels contains \"bug\" ignoring case",
            json!({"labels": "bug"}),
            None
        ),
        Some(vec!["labels is \"bug\", which isn't a list".to_string()])
    );
    assert_eq!(
        text_problems_of(
            "labels contains \"bug\" ignoring case",
            json!({"labels": ["bug"]}),
            None
        ),
        None
    );
}

#[test]
fn contains_ignoring_says_the_field_and_then_the_items_of_a_list_on_the_right() {
    assert_eq!(
        text_problems_of(
            "labels contains none of $params.bad ignoring case",
            json!({}),
            Some(json!({"bad": ["x", null]}))
        ),
        Some(vec![
            "labels is missing".to_string(),
            "item 2 of $params.bad is null".to_string()
        ])
    );
    assert_eq!(
        text_problems_of(
            "labels contains some of wl ignoring case",
            json!({"labels": ["X"], "wl": ["x", 3]}),
            None
        ),
        Some(vec!["item 2 of wl is 3, which isn't text".to_string()])
    );
    assert_eq!(
        text_problems_of(
            "labels does not contain all of wl ignoring case",
            json!({"labels": ["X"], "wl": 5}),
            None
        ),
        Some(vec!["wl is 5, which isn't a list".to_string()])
    );
    assert_eq!(
        text_problems_of(
            "labels contains wanted ignoring case",
            json!({"labels": ["a"], "wanted": ["bug"]}),
            None
        ),
        Some(vec!["wanted is [\"bug\"], which isn't text".to_string()])
    );
    assert_eq!(
        text_problems_of(
            "labels contains \"B\" followed by rest ignoring case",
            json!({"labels": ["a"], "rest": 3}),
            None
        ),
        Some(vec!["rest is 3, which isn't text".to_string()])
    );
}

#[test]
fn contains_ignoring_says_only_what_is_missing_or_null_beside_a_value_on_the_right_that_is() {
    for (subject, said) in [
        (json!({"labels": ["a", 3]}), "wanted is missing"),
        (
            json!({"labels": ["a", 3], "wanted": null}),
            "wanted is null",
        ),
        (json!({"labels": "bug"}), "wanted is missing"),
    ] {
        assert_eq!(
            text_problems_of("labels contains wanted ignoring case", subject, None),
            Some(vec![said.to_string()])
        );
    }
}

#[test]
fn contains_ignoring_says_the_roots_worst_cause_first_and_then_by_name_before_the_items() {
    let said = |sentence, subject, params| text_problems_of(sentence, subject, params).unwrap();
    let all = "l contains all of $params.vs ignoring case";
    for (sentence, subject, params, want) in [
        (
            "l contains x ignoring case",
            json!({"l": null}),
            None,
            vec!["x is missing", "l is null"],
        ),
        (
            "l contains x ignoring case",
            json!({"x": null}),
            None,
            vec!["l is missing", "x is null"],
        ),
        (
            "l contains x ignoring case",
            json!({"l": null, "x": null}),
            None,
            vec!["l is null", "x is null"],
        ),
        (
            "l contains \"B\" followed by x ignoring case",
            json!({"l": null}),
            None,
            vec!["x is missing", "l is null"],
        ),
        (
            all,
            json!({}),
            Some(json!({})),
            vec!["$params.vs is missing", "l is missing"],
        ),
        (
            all,
            json!({"l": null}),
            Some(json!({"vs": []})),
            vec![
                "$params.vs is [], which isn't a list with at least one value",
                "l is null",
            ],
        ),
        (
            all,
            json!({"l": null}),
            Some(json!({"vs": 3})),
            vec!["$params.vs is 3, which isn't a list", "l is null"],
        ),
        (
            all,
            json!({"l": null}),
            Some(json!({"vs": [3]})),
            vec!["l is null", "item 1 of $params.vs is 3, which isn't text"],
        ),
        (
            "l contains x ignoring case",
            json!({"l": ["a", 3], "x": 3}),
            None,
            vec![
                "x is 3, which isn't text",
                "item 2 of l is 3, which isn't text",
            ],
        ),
        (
            "l contains x ignoring case",
            json!({"l": "bug", "x": 3}),
            None,
            vec![
                "l is \"bug\", which isn't a list",
                "x is 3, which isn't text",
            ],
        ),
    ] {
        assert_eq!(
            said(sentence, subject.clone(), params.clone()),
            want.into_iter().map(String::from).collect::<Vec<_>>(),
            "{sentence} on {subject} with {params:?}"
        );
    }
}

fn unfit_in(sentence: &str, name: &str, subject: Value) -> bool {
    let check = assertion(sentence);
    let input = json!({"things": [subject]});
    let ctx = Ctx {
        label: None,
        item_by_item: false,
        subject: Located {
            value: &input["things"][0],
            location: Location::input_root().key("things").index(0),
        },
        input: &input,
        params: None,
        aliases: BTreeMap::new(),
    };
    text_unfit(&check, name, &ctx)
}

#[test]
fn a_value_the_ignoring_words_prepare_is_unfit_when_it_isnt_text_whatever_the_other_side_holds() {
    let branch = json!({"branch": 3});
    for sentence in [
        "branch starts with prefix ignoring case",
        "branch is alphabetically before other ignoring case",
        "branch does not end with \"a\" ignoring case",
    ] {
        assert!(unfit_in(sentence, "branch", branch.clone()), "{sentence}");
        assert!(
            !unfit_in(sentence, "branch", json!({"branch": "a"})),
            "{sentence}"
        );
    }
    assert!(unfit_in(
        "name is alphabetically before other ignoring case",
        "other",
        json!({"name": "a", "other": ["a"]})
    ));
    assert!(unfit_in(
        "labels contains wanted ignoring case",
        "labels",
        json!({"labels": ["a", 3]})
    ));
    assert!(unfit_in(
        "labels contains wanted ignoring case",
        "labels",
        json!({"labels": ["a", null], "wanted": "a"})
    ));
    assert!(unfit_in(
        "labels contains wanted ignoring case",
        "wanted",
        json!({"labels": ["a"], "wanted": 3})
    ));
    assert!(unfit_in(
        "labels contains some of wl ignoring case",
        "wl",
        json!({"labels": ["a"], "wl": ["x", null]})
    ));
    assert!(!unfit_in(
        "labels contains some of wl ignoring case",
        "labels",
        json!({"labels": ["a"], "wl": ["x", null]})
    ));
    assert!(!unfit_in(
        "labels contains wanted",
        "labels",
        json!({"labels": ["a", null], "wanted": "a"})
    ));
}

#[test]
fn contains_ignoring_says_an_empty_list_on_the_right_of_a_contains_of_phrase_as_without_the_words()
{
    for sentence in [
        "labels contains some of wl ignoring case",
        "labels contains all of wl ignoring case",
    ] {
        assert_eq!(
            text_problems_of(sentence, json!({"labels": ["X"], "wl": []}), None),
            Some(vec![
                "wl is [], which isn't a list with at least one value".to_string()
            ]),
            "{sentence}"
        );
    }
}

#[test]
fn contains_ignoring_never_says_an_empty_list_on_the_left() {
    assert_eq!(
        text_problems_of(
            "labels contains wanted ignoring case",
            json!({"labels": [], "wanted": 3}),
            None
        ),
        Some(vec!["wanted is 3, which isn't text".to_string()])
    );
}

#[test]
fn contains_of_ignoring_case_fails_as_unusable_first_on_values_that_are_empty_or_not_a_list_as_without_the_words()
 {
    let check = |not| Contains {
        path: x(),
        wanted: Wanted::All(Right::Ref(key_path(Start::Params, &["bad"]))),
        not,
        ignoring: Some(CASE),
    };
    for wanted in [json!([]), json!(3), json!("a")] {
        for outcome in [Outcome::NotAnObject, Outcome::Absent, Outcome::Null] {
            for not in [false, true] {
                assert_eq!(
                    contains_text(&check(not), CASE, true, &wanted, &outcome, None),
                    Cause::Unusable,
                    "{wanted} with the field {outcome:?}"
                );
            }
        }
    }
    assert_eq!(
        contains_text(
            &check(true),
            CASE,
            true,
            &json!(["a", 3]),
            &Outcome::NotAnObject,
            None
        ),
        Cause::NotAnObject
    );
}

#[test]
fn a_pattern_as_deep_as_the_rust_engine_reads_it_is_built_though_flags_wrap_its_pieces() {
    for pattern in [
        format!("{}a{}", "(?i:".repeat(999), ")".repeat(999)),
        format!("{}ab{}", "(?i:".repeat(998), ")".repeat(998)),
        format!("{}a{}", "(?:(?i:".repeat(499), ")".repeat(998)),
        format!("{}a{}", "(".repeat(999), ")".repeat(999)),
        format!("(?i){}a{}", "(?:".repeat(250), ")?".repeat(250)),
        format!("{}a{}", "(?:b|c(?:".repeat(83), "))*".repeat(83)),
    ] {
        let built = compiled(&json!(pattern)).unwrap_or_else(|| panic!("{}", &pattern[..12]));
        assert!(built.is_match("aB"));
    }
}

#[test]
fn a_class_of_many_characters_repeated_as_often_as_a_repeat_allows_is_built() {
    for pattern in [
        "\\pL{250}",
        "\\pL{1000}",
        "[\\pL\\pN]{1000}",
        "(?i)(?:\\pL|\\pN){1000}",
    ] {
        let built = compiled(&json!(pattern)).expect(pattern);
        assert!(!built.is_match("a"), "{pattern}");
    }
}

#[test]
fn a_pattern_too_large_to_build_is_not_built() {
    assert!(compiled(&json!("\\pL{1000}\\pN{1000}\\pL{1000}\\pN{1000}")).is_none());
}
