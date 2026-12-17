use super::*;
use serde_json::json;

#[test]
fn a_check_under_assert_that_does_not_parse_gives_its_place_column_and_expected_words() {
    let policy = json!({
        "requirements": {
            "prod_deploy": {
                "subject": "deployment",
                "checks": {
                    "fresh": {"assert": "deployed_at is at most 7 days after built_at"},
                    "ok": "approvals is at least 2"
                }
            }
        }
    });
    assert_eq!(
        of(&policy),
        json!([{
            "place": "/requirements/prod_deploy/checks/fresh/assert",
            "message": "doesn't parse",
            "column": 26,
            "expected": ["and", "followed", "ignoring", "plus"]
        }])
    );
}

fn places(problems: &Value) -> Vec<(String, String)> {
    problems
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| {
            (
                problem["place"].as_str().unwrap().to_string(),
                problem["message"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn every_place() -> Value {
    json!({
        "subjects": {
            "s": {
                "from": "x whose y is 1 j",
                "identified_by": "ab.b c",
                "has": {"p": "ab.b c", "q": {"from": "ab.b c", "identified_by": "ab.b c"}}
            }
        },
        "requirements": {
            "r": {
                "subject": "s",
                "checks": {
                    "a": {"any_of": {"one": "x isnt 1", "two": ["x is 1", "x isnt 1"]}},
                    "b": {
                        "assert": ["x is 1", "x isnt 1"],
                        "for": "every items whose k is 1 j as i"
                    }
                }
            }
        },
        "tests": {
            "examples": [
                {"name": "e", "input": {}, "outcome": ["compliant"],
                 "for": "every xs y as d", "when": "x becomes 1 plus 2"}
            ]
        }
    })
}

#[test]
fn every_place_a_sentence_goes_is_read_with_the_reader_for_its_kind() {
    let expected: Vec<(String, String)> = [
        "/requirements/r/checks/a/any_of/one",
        "/requirements/r/checks/a/any_of/two/1",
        "/requirements/r/checks/b/assert/1",
        "/requirements/r/checks/b/for",
        "/subjects/s/from",
        "/subjects/s/has/p",
        "/subjects/s/has/q/from",
        "/subjects/s/has/q/identified_by",
        "/subjects/s/identified_by",
        "/tests/examples/0/for",
        "/tests/examples/0/when",
    ]
    .iter()
    .map(|place| (place.to_string(), "doesn't parse".to_string()))
    .collect();
    assert_eq!(places(&of(&every_place())), expected);
}

fn reversed(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (key, value) in map.iter().rev() {
                out.insert(key.clone(), reversed(value));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(reversed).collect()),
        other => other.clone(),
    }
}

#[test]
fn the_list_is_the_same_whatever_order_the_policy_was_written_in() {
    let policy = every_place();
    assert_eq!(of(&reversed(&policy)).to_string(), of(&policy).to_string());
}

#[test]
fn a_policy_whose_sentences_all_read_lists_nothing() {
    let policy = json!({
        "subjects": {"s": {"from": "every xs", "identified_by": "id"}},
        "requirements": {"r": {"subject": "s", "checks": {"c": "x is 1"}}}
    });
    assert_eq!(of(&policy), json!([]));
}

#[test]
fn a_subject_identified_by_one_of_its_forms_reads_but_a_part_identified_by_one_does_not() {
    let subject = |id: &str| json!({"from": "every xs", "identified_by": id});
    let policy = json!({
        "subjects": {
            "a": subject("its position"),
            "b": subject("its   location"),
            "c": subject(" its value "),
            "d": {
                "from": "every xs",
                "identified_by": "id",
                "has": {"p": {"from": "ys", "identified_by": "its position"}}
            }
        }
    });
    assert_eq!(
        places(&of(&policy)),
        [(
            "/subjects/d/has/p/identified_by".to_string(),
            "doesn't parse".to_string()
        )]
    );
}

#[test]
fn each_text_line_of_a_when_written_as_a_list_is_read_as_a_when_line() {
    let policy = json!({"tests": {"examples": [
        {"when": ["x becomz 1", 2, "y becomes 3"]}
    ]}});
    let when = |place: &str| (place.to_string(), s::LineKind::When);
    assert_eq!(
        sentences(&policy),
        [
            when("/tests/examples/0/when/0"),
            when("/tests/examples/0/when/2")
        ]
    );
    assert_eq!(
        places(&of(&policy)),
        [(
            "/tests/examples/0/when/0".to_string(),
            "doesn't parse".to_string()
        )]
    );
}

#[test]
fn a_value_that_is_not_text_is_not_a_sentence_problem() {
    let policy = json!({
        "subjects": {"s": {"from": 1, "has": {"p": null}}},
        "requirements": {"r": {"checks": {"c": 2, "d": {"assert": [3], "for": true}}}},
        "tests": {"examples": [{"when": 4}]}
    });
    assert_eq!(of(&policy), json!([]));
}

#[test]
fn a_problem_that_names_its_column_keeps_it_and_expects_nothing() {
    let policy = json!({"requirements": {"r": {"checks": {"c": "x is \"a"}}}});
    assert_eq!(
        of(&policy),
        json!([{
            "place": "/requirements/r/checks/c",
            "message": "unclosed quote at column 6",
            "column": 6,
            "expected": []
        }])
    );
}

#[test]
fn a_name_with_a_slash_or_a_tilde_is_escaped_in_the_place() {
    let policy = json!({"requirements": {"a/b": {"checks": {"c~d": "x isnt 1"}}}});
    assert_eq!(
        of(&policy)[0]["place"],
        json!("/requirements/a~1b/checks/c~0d")
    );
}

#[test]
fn every_sentence_of_a_policy_is_listed_with_its_place_and_how_it_is_read() {
    let mut policy = every_place();
    policy["requirements"]["r"]["checks"]["c"] = json!({"assert": [true]});
    let check = |place: &str| (place.to_string(), s::LineKind::Check);
    let from = |place: &str| (place.to_string(), s::LineKind::From);
    let path = |place: &str| (place.to_string(), s::LineKind::Path);
    assert_eq!(
        sentences(&policy),
        [
            check("/requirements/r/checks/a/any_of/one"),
            check("/requirements/r/checks/a/any_of/two/0"),
            check("/requirements/r/checks/a/any_of/two/1"),
            check("/requirements/r/checks/b/assert/0"),
            check("/requirements/r/checks/b/assert/1"),
            ("/requirements/r/checks/b/for".to_string(), s::LineKind::For),
            from("/subjects/s/from"),
            path("/subjects/s/has/p"),
            path("/subjects/s/has/q/from"),
            path("/subjects/s/has/q/identified_by"),
            ("/subjects/s/identified_by".to_string(), s::LineKind::Id),
            ("/tests/examples/0/for".to_string(), s::LineKind::ExampleFor),
            ("/tests/examples/0/when".to_string(), s::LineKind::When),
        ]
    );
}

fn expected_at(policy: &Value) -> Vec<String> {
    let problems = of(policy);
    problems[0]["expected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|word| word.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_part_identified_by_its_position_names_the_words_a_path_takes_where_it_stops() {
    let policy = json!({"subjects": {"s": {
        "from": "every xs",
        "identified_by": "id",
        "has": {"p": {"from": "ys", "identified_by": "its position"}}
    }}});
    assert_eq!(expected_at(&policy), ["named"]);
}

#[test]
fn a_subject_identified_by_named_by_k_names_the_words_an_id_takes_where_it_stops() {
    let policy = json!({"subjects": {"s": {"from": "every xs", "identified_by": "named by k"}}});
    assert_eq!(
        expected_at(&policy),
        ["a path", "first", "item", "its", "last"]
    );
}

#[test]
fn a_subject_identified_by_its_x_names_what_an_id_takes_after_its() {
    let policy = json!({"subjects": {"s": {"from": "every xs", "identified_by": "its x"}}});
    assert_eq!(
        expected_at(&policy),
        ["location", "named", "position", "value"]
    );
}

#[test]
fn each_check_and_for_line_of_the_policy_is_read_once_and_handed_out_as_it_was_read() {
    let policy = json!({"requirements": {
        "r": {"checks": {"c": {"for": "every xs as x", "assert": ["x exists", "x is at lest 2"]}}},
        "s": {"checks": {"d": "x exists"}}
    }});
    let mut parsed = Parsed::of(&policy);
    let mut checks: Vec<&str> = parsed.checks.keys().copied().collect();
    checks.sort_unstable();
    assert_eq!(checks, ["x exists", "x is at lest 2"]);
    assert_eq!(parsed.fors.keys().collect::<Vec<_>>(), [&"every xs as x"]);
    parsed.checks.insert("x exists", s::parse_check("y exists"));
    parsed
        .fors
        .insert("every xs as x", s::parse_for("every ys as y"));
    assert_eq!(parsed.check("x exists"), s::parse_check("y exists"));
    assert_eq!(
        parsed.for_line("every xs as x"),
        s::parse_for("every ys as y")
    );
    assert_eq!(parsed.check("z exists"), s::parse_check("z exists"));
}

#[test]
fn no_text_of_a_policy_is_read_again_when_the_report_and_the_problems_come_together() {
    let policy = json!({
        "ergo_spec": crate::SPEC,
        "subjects": {"d": {"from": "ds", "has": {"t": "tests"}, "identified_by": "its position"}},
        "requirements": {
            "r": {"subject": "d", "checks": {
                "line": "approvals is at least 2",
                "same": "approvals is at least 2",
                "bad": "approvals is at lest 2",
                "list": {"assert": ["x exists", "y exists", "x exists"]},
                "options": {"any_of": {"a": ["x exists"], "b": "y is at lest 1"}},
                "each": {"for": "each t of d.tests", "assert": "name exists"},
                "broken": {"for": "each t in", "assert": "name exists"},
                "dup": {"for": "each t of d.tests", "assert": ["name exists", "ok exists"]}
            }},
            "q": {"subject": "d", "checks": {"line": "approvals is at least 2"}}
        }
    });
    FALLBACKS.with(|count| count.set(0));
    let (_, problems) = crate::report_and_sentence_problems(
        &json!({"ds": [{"approvals": 3, "tests": [{"name": "a"}]}]}),
        &policy,
        &json!({}),
    );
    assert!(!problems.as_array().unwrap().is_empty());
    assert_eq!(FALLBACKS.with(|count| count.get()), 0);
}
