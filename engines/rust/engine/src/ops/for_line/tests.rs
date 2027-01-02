use crate::SPEC;
use serde_json::{Value, json};

fn row(for_line: &str, assertions: Value, subject: Value) -> Value {
    row_with(
        for_line,
        assertions,
        subject,
        json!({"k": "a", "list": ["x"], "kinds": "code", "need": {"b": 1}}),
    )
}

fn row_with(for_line: &str, assertions: Value, subject: Value, params: Value) -> Value {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": for_line, "assert": assertions}}}}
    });
    let mut subject = subject;
    subject["id"] = json!(1);
    let input = json!({"things": [subject]});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &params));
    report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone()
}

fn cause(for_line: &str, assertions: Value, subject: Value) -> String {
    row(for_line, assertions, subject)["cause"]
        .as_str()
        .unwrap()
        .to_string()
}

fn problems(for_line: &str) -> Value {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": for_line, "assert": "x exists"}}}}
    });
    let input = json!({"things": [{"id": 1, "xs": {"a": 1}, "x": "a", "ys": ["a"]}]});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({})));
    let rows = report["results"].as_array().unwrap();
    assert!(rows.iter().all(|row| row["check"] != "c"));
    let well_formed = rows
        .iter()
        .find(|row| row["check"] == "$well_formed")
        .unwrap();
    well_formed["inputs"][2]["value"].clone()
}

#[test]
fn a_for_item_that_names_its_own_alias_in_its_path_is_written_wrong() {
    assert_eq!(
        problems("every xs named by x as x"),
        json!(["for: unknown alias x"])
    );
}

#[test]
fn a_for_item_that_names_a_later_alias_in_its_path_is_written_wrong() {
    assert_eq!(
        problems("every xs named by q as p, every ys as q"),
        json!(["for: unknown alias q"])
    );
}

#[test]
fn a_for_item_that_names_its_own_alias_in_a_whose_is_written_wrong() {
    assert_eq!(
        problems("every xs whose v named by x is 1 as x"),
        json!(["for: unknown alias x"])
    );
}

#[test]
fn a_for_item_that_names_an_earlier_alias_in_its_path_is_read() {
    let found = row(
        "every ys as y, every xs named by y as x",
        json!("x is 1"),
        json!({"xs": {"a": [1]}, "ys": ["a"]}),
    );
    assert_eq!(found["cause"], "satisfied");
}

#[test]
fn a_for_item_of_field_named_by_whose_key_reads_an_earlier_alias_reads_the_subjects_field_for_each_item()
 {
    let found = row(
        "every ys as y, field named by y.k as x",
        json!("x is 1"),
        json!({"ys": [{"k": "a"}, {"k": "b"}], "a": 1, "b": 2}),
    );
    assert_eq!(found["cause"], "value");
    assert_eq!(found["message"], "item 2 of ys: x is 2");
    assert_eq!(found["inputs"][0]["name"], "field named by y.k");
    assert_eq!(
        found["inputs"][0]["locations"],
        json!(["/things/0/a", "/things/0/b"])
    );
}

#[test]
fn a_sentence_of_field_named_by_an_alias_key_lists_the_whole_path_with_each_items_read() {
    let found = row(
        "every ys as y",
        json!("field named by y.k is 1"),
        json!({"ys": [{"k": "a"}, {"k": "b"}], "a": 1, "b": 2}),
    );
    assert_eq!(found["cause"], "value");
    assert_eq!(found["inputs"][0]["name"], "field named by y.k");
    assert_eq!(found["inputs"][0]["value"], json!([1, 2]));
    assert_eq!(
        found["inputs"][0]["locations"],
        json!(["/things/0/a", "/things/0/b"])
    );
}

#[test]
fn a_time_elapsed_from_or_to_field_named_by_an_alias_key_lists_the_whole_path_with_each_items_read()
{
    for assertion in [
        "days elapsed from field named by y.k to y.end is at most 2",
        "days elapsed from y.end to field named by y.k is at most 2",
    ] {
        let found = row(
            "every ys as y",
            json!(assertion),
            json!({"ys": [{"k": "a", "end": "2026-01-02"}, {"k": "b", "end": "2026-01-02"}], "a": "2026-01-01", "b": "2026-01-02"}),
        );
        assert_eq!(
            found["inputs"][0]["name"], "field named by y.k",
            "{assertion}"
        );
        assert_eq!(
            found["inputs"][0]["value"],
            json!(["2026-01-01", "2026-01-02"]),
            "{assertion}"
        );
        assert_eq!(
            found["inputs"][0]["locations"],
            json!(["/things/0/a", "/things/0/b"]),
            "{assertion}"
        );
    }
}

#[test]
fn two_sentences_of_field_named_by_the_same_alias_key_list_each_items_read_once() {
    for assertions in [
        json!([
            "field named by y.k is at least 1",
            "field named by y.k is at most 1"
        ]),
        json!("field named by y.k is at least 1 and field named by y.k is at most 1"),
    ] {
        let found = row(
            "every ys as y",
            assertions.clone(),
            json!({"ys": [{"k": "a"}, {"k": "b"}], "a": 1, "b": 2}),
        );
        assert_eq!(found["inputs"][0]["name"], "field named by y.k");
        assert_eq!(found["inputs"][0]["value"], json!([1, 2]), "{assertions}");
        assert_eq!(
            found["inputs"][0]["locations"],
            json!(["/things/0/a", "/things/0/b"]),
            "{assertions}"
        );
    }
}

#[test]
fn a_sentence_of_field_named_by_an_alias_key_that_no_item_reads_lists_the_path_with_no_value() {
    for (line, assertion, subject) in [
        (
            "every ys as y",
            "field named by y.k is 1",
            json!({"ys": []}),
        ),
        (
            "every ys as y",
            "count of field named by y.k is 1",
            json!({"ys": []}),
        ),
        (
            "every ys as y, every y.zs as z",
            "field named by z.k is 1",
            json!({"ys": [{"zs": []}]}),
        ),
    ] {
        let found = row(line, json!(assertion), subject);
        let name = if line.contains("zs") {
            "field named by z.k"
        } else {
            "field named by y.k"
        };
        let entry = found["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|input| input["name"] == name)
            .cloned();
        assert_eq!(
            entry,
            Some(json!({"name": name, "value": [], "locations": [], "outcome": "usable"})),
            "{line} / {assertion}"
        );
    }
}

#[test]
fn a_sentence_of_field_named_by_an_alias_key_adds_no_entry_when_a_for_item_reads_the_same_path() {
    for line in [
        "every ys as y, field named by y.k as x",
        "every ys as y, every field named by y.k as x",
    ] {
        for second in [
            "field named by y.k is 1",
            "count of field named by y.k is 1",
            "field named by y.k exists",
        ] {
            let found = row(
                line,
                json!(["x is 1", second]),
                json!({"ys": [{"k": "a"}, {"k": "zz"}], "a": [1]}),
            );
            let names: Vec<&Value> = found["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|input| &input["name"])
                .collect();
            let mut once = names.clone();
            once.dedup();
            assert_eq!(names, once, "{line} / {second}");
        }
    }
}

#[test]
fn a_for_items_path_that_a_sentence_reads_with_an_alias_key_takes_the_worst_outcome_its_entries_read_it_with()
 {
    let found = row(
        "every ys as y, field named by y.k as x",
        json!(["x is 1", "count of field named by y.k is 1"]),
        json!({"ys": [{"k": "a"}, {"k": "b"}], "a": 1, "b": 2}),
    );
    let item = found["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|input| input["name"] == "field named by y.k")
        .unwrap();
    assert_eq!(item["outcome"], "unusable");
}

#[test]
fn a_sentence_of_field_named_by_a_for_lookups_alias_lists_the_whole_path() {
    let found = row(
        "cfg named by pick as k",
        json!("field named by k is 1"),
        json!({"pick": "p", "cfg": {"p": "a"}, "a": 2}),
    );
    assert_eq!(found["cause"], "value");
    let names: Vec<&str> = found["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["cfg named by pick", "field named by k", "pick"]);
    assert_eq!(found["inputs"][1]["locations"], json!(["/things/0/a"]));
}

#[test]
fn a_list_that_field_named_by_an_alias_key_cant_walk_adds_no_value_to_the_rows_entry() {
    for assertion in [
        "count of field named by y.k is 2",
        "every field named by y.k is 1",
    ] {
        let found = row(
            "every ys as y",
            json!(assertion),
            json!({"ys": [{"k": "a"}, {"k": "b"}, 7], "a": "abc", "b": null}),
        );
        let entry = found["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|input| input["name"] == "field named by y.k")
            .unwrap()
            .clone();
        assert_eq!(entry["value"], json!([]), "{assertion}");
        assert_eq!(entry["locations"], json!([]), "{assertion}");
    }
}

#[test]
fn a_count_of_field_named_by_a_for_lookups_alias_lists_the_count_and_the_lists_read_as_a_plain_check_does()
 {
    let names = |found: &Value| -> Vec<(String, Value)> {
        found["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|input| {
                (
                    input["name"].as_str().unwrap().to_string(),
                    input["outcome"].clone(),
                )
            })
            .collect()
    };
    let missing = row(
        "cfg named by pick as k",
        json!("count of field named by k is 2"),
        json!({"pick": "p", "cfg": {"p": "a"}}),
    );
    assert_eq!(
        names(&missing),
        [
            ("cfg named by pick".to_string(), json!("usable")),
            ("count of field named by k".to_string(), Value::Null),
            ("field named by k".to_string(), json!("absent")),
            ("pick".to_string(), json!("usable")),
        ]
    );
    let walked = row(
        "cfg named by pick as k",
        json!("every field named by k is 1"),
        json!({"pick": "p", "cfg": {"p": "a"}, "a": "abc"}),
    );
    assert_eq!(
        names(&walked),
        [
            ("cfg named by pick".to_string(), json!("usable")),
            ("field named by k".to_string(), json!("unusable")),
            ("pick".to_string(), json!("usable")),
        ]
    );
}

#[test]
fn a_for_item_of_field_named_by_walks_the_subjects_field_the_key_names() {
    let found = row_with(
        "every field named by $params.k as x",
        json!("x is 1"),
        json!({"zs": [1, 2]}),
        json!({"k": "zs"}),
    );
    assert_eq!(found["cause"], "value");
    assert_eq!(found["message"], "item 2 of zs is 2");
}

#[test]
fn a_count_of_field_named_by_under_a_for_line_names_the_list_as_written_once() {
    for (value, message) in [
        (json!(null), "field named by $params.k is null"),
        (
            json!("abc"),
            "field named by $params.k is \"abc\", which isn't a list or an object",
        ),
    ] {
        let found = row_with(
            "every ys as y",
            json!("count of field named by $params.k is 2"),
            json!({"zs": value, "ys": [1]}),
            json!({"k": "zs"}),
        );
        assert_eq!(found["message"], message);
    }
}

#[test]
fn a_for_item_whose_field_named_by_keeps_the_items_whose_field_the_key_names_holds_the_value() {
    let found = row_with(
        "every xs whose field named by $params.k is \"z\" as x",
        json!("x.n is 2"),
        json!({"xs": [
            {"s": "z", "n": 2, "field": {"s": "y"}},
            {"s": "y", "n": 3, "field": {"s": "z"}}
        ]}),
        json!({"k": "s"}),
    );
    assert_eq!(found["cause"], "satisfied");
}

#[test]
fn a_for_item_whose_field_named_by_reads_a_key_from_an_earlier_alias_for_each_of_its_items() {
    let found = row_with(
        "every ks as k, every xs whose field named by k is \"z\", if any, as x",
        json!("x.n is 2"),
        json!({"ks": ["s", 3], "xs": []}),
        json!({}),
    );
    assert_eq!(found["cause"], "unusable");
    assert_eq!(found["message"], "item 2 of ks: k is 3, which isn't text");
}

fn times_tried(for_line: &str, assertions: Value, subject: Value) -> Vec<usize> {
    super::TRIED.with(|tried| tried.borrow_mut().clear());
    row(for_line, assertions.clone(), subject);
    let tried = super::TRIED.with(|tried| tried.take());
    (0..assertions.as_array().unwrap().len())
        .map(|idx| tried.iter().filter(|at| **at == idx).count())
        .collect()
}

#[test]
fn a_sentence_of_a_two_list_for_line_is_worked_out_once_per_binding_of_the_aliases_it_reads() {
    let tried = times_tried(
        "some xs as x, some ys as y",
        json!([
            "x.a equals 1",
            "y.b equals 2",
            "x.a is at most y.b",
            "id equals 1"
        ]),
        json!({"xs": [{"a": 0}, {"a": 0}, {"a": 0}], "ys": [{"b": 2}, {"b": 2}]}),
    );
    assert_eq!(tried, [3, 2, 6, 1]);
}

fn for_checks(value: &Value, out: &mut Vec<(String, Vec<String>)>) {
    match value {
        Value::Object(map) => {
            if let (Some(Value::String(line)), Some(assert)) = (map.get("for"), map.get("assert")) {
                let asserts = match assert {
                    Value::String(text) => vec![text.clone()],
                    Value::Array(texts) => texts
                        .iter()
                        .filter_map(|text| text.as_str().map(str::to_string))
                        .collect(),
                    _ => Vec::new(),
                };
                out.push((line.clone(), asserts));
            }
            map.values().for_each(|inner| for_checks(inner, out));
        }
        Value::Array(values) => values.iter().for_each(|inner| for_checks(inner, out)),
        _ => {}
    }
}

#[test]
fn a_sentence_is_seen_to_read_every_alias_it_names_anywhere_in_its_check() {
    let mut lines: Vec<(String, Vec<String>)> = Vec::new();
    for (_, _, policy, _) in for_line_cases() {
        for_checks(&policy, &mut lines);
    }
    lines.sort();
    lines.dedup();
    let mut seen = 0;
    let mut wrong: Vec<String> = Vec::new();
    for (line, asserts) in &lines {
        let Ok(parsed) = ergo_policy_sentences::parse_for(line) else {
            continue;
        };
        let trees: Vec<_> = asserts
            .iter()
            .filter_map(|text| ergo_policy_sentences::parse_check(text).ok())
            .flat_map(|tree| tree.assertions)
            .collect();
        let places: Vec<String> = trees.iter().map(|_| "p".to_string()).collect();
        let Ok(crate::ops::Check::For(lowered)) =
            super::lower_for(&parsed, &trees, &places, &crate::lower::Scope::new())
        else {
            continue;
        };
        for sentence in &lowered.sentences {
            for item in &lowered.items {
                seen += 1;
                let named =
                    format!("{:?}", sentence.check).contains(&format!("Alias({:?})", item.alias));
                if super::mentions_alias(&sentence.check, &item.alias) != named {
                    wrong.push(format!("{line}: {} / {}", sentence.text, item.alias));
                }
            }
        }
    }
    assert!(seen > 500, "{seen}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn items(row: &Value) -> Vec<String> {
    row["failed_items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["item"].as_str().unwrap().to_string())
        .collect()
}

fn names(row: &Value) -> Vec<String> {
    row["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn every_passes_when_all_items_pass_and_lists_the_failures_otherwise() {
    let line = "every xs as x";
    let sentence = json!("x.ok is true");
    let all = row(
        line,
        sentence.clone(),
        json!({"xs": [{"ok": true}, {"ok": true}]}),
    );
    assert_eq!(all["cause"], "satisfied");
    assert_eq!(all["failed_items"], json!([]));
    let some = row(line, sentence, json!({"xs": [{"ok": true}, {"ok": false}]}));
    assert_eq!(some["cause"], "value");
    assert_eq!(items(&some), ["item 2 of xs"]);
    assert_eq!(
        some["failed_items"][0]["failed_assertions"][0]["inputs"],
        json!([{"name": "x.ok", "value": false, "locations": ["/things/0/xs/1/ok"], "outcome": "usable"}])
    );
}

#[test]
fn an_item_whose_path_goes_on_into_a_value_that_is_not_an_object_fails_as_not_an_object() {
    for item in [json!("s"), json!(null), json!(3)] {
        let subject = json!({"xs": [item, {"t": "a"}]});
        assert_eq!(
            cause("every xs.t as t", json!("t is \"a\""), subject.clone()),
            "not_an_object"
        );
        assert_eq!(
            cause("some xs.t as t", json!("t is \"b\""), subject),
            "not_an_object"
        );
    }
}

#[test]
fn an_object_item_whose_path_goes_on_into_a_text_still_fails_as_unusable() {
    let subject = json!({"xs": [{"meta": "text"}]});
    assert_eq!(
        cause("every xs.meta.k as k", json!("k is 1"), subject),
        "unusable"
    );
}

#[test]
fn some_passes_with_one_passing_item_and_lists_nothing() {
    let subject = json!({"xs": [{"ok": false}, {"ok": true}]});
    let passing = row("some xs as x", json!("x.ok is true"), subject);
    assert_eq!(passing["cause"], "satisfied");
    assert_eq!(passing["failed_items"], json!([]));
    let failing = row(
        "some xs as x",
        json!("x.ok is true"),
        json!({"xs": [{"ok": false}]}),
    );
    assert_eq!(failing["cause"], "value");
    assert_eq!(items(&failing), ["item 1 of xs"]);
}

#[test]
fn an_empty_list_fails_every_and_some_as_value_unless_if_any() {
    let subject = json!({"xs": []});
    assert_eq!(
        cause("every xs as x", json!("x is 1"), subject.clone()),
        "value"
    );
    assert_eq!(
        cause("some xs as x", json!("x is 1"), subject.clone()),
        "value"
    );
    assert_eq!(
        cause("every xs, if any, as x", json!("x is 1"), subject.clone()),
        "satisfied"
    );
    let listed = row("every xs as x", json!("x is 1"), subject);
    assert_eq!(items(&listed), ["xs"]);
    assert_eq!(listed["inputs"][0]["name"], "xs[]");
}

#[test]
fn an_empty_list_a_for_line_tolerates_still_runs_the_sentences_that_dont_read_it() {
    let subject = json!({
        "approvers": [{"u": "ada", "subs": []}, {"u": "g", "state": "REJECTED"}],
        "commits": []
    });
    for line in [
        "some approvers as ap, every commits, if any, as c",
        "every approvers as ap, every commits, if any, as c",
    ] {
        let failed = row(line, json!("ap.state is \"APPROVED\""), subject.clone());
        assert_eq!(failed["cause"], "absent");
        assert_eq!(
            items(&failed),
            ["item 1 of approvers", "item 2 of approvers"]
        );
        assert_eq!(
            failed["message"],
            "item 1 of approvers: ap.state is missing; item 2 of approvers: ap.state is \"REJECTED\""
        );
    }
}

#[test]
fn a_sentence_that_reads_the_alias_of_an_empty_list_a_for_line_tolerates_has_nothing_to_check() {
    let line = "some approvers as ap, every commits, if any, as c";
    let approved = json!({"approvers": [{"u": "ada", "state": "APPROVED"}], "commits": []});
    assert_eq!(
        cause(
            line,
            json!(["ap.state is \"APPROVED\"", "c.author does not equal ap.u"]),
            approved
        ),
        "satisfied"
    );
    let rejected = json!({"approvers": [{"u": "ada", "state": "REJECTED"}], "commits": []});
    assert_eq!(
        cause(
            line,
            json!("c.author does not equal ap.u"),
            rejected.clone()
        ),
        "satisfied"
    );
    assert_eq!(
        cause(
            line,
            json!(["ap.state is \"APPROVED\"", "c.author does not equal ap.u"]),
            rejected
        ),
        "value"
    );
}

#[test]
fn a_that_keyed_by_an_earlier_alias_fails_on_an_empty_later_list() {
    let subject = json!({"xs": [], "ys": ["a"], "zw": [{"k": 1}, 5]});
    let row = row_with(
        "every ys as y, every xs, if any, as x",
        json!("count of zw.k that is in $params.m named by y is at most x.n"),
        subject,
        json!({"m": {"a": [1]}}),
    );
    assert_eq!(row["cause"], "not_an_object");
}

#[test]
fn an_empty_first_list_a_for_line_tolerates_still_runs_the_sentences_that_dont_read_it() {
    let approvers = json!([{"u": "ada"}, {"u": "g", "state": "REJECTED"}]);
    for line in [
        "every commits, if any, as c, some approvers as ap",
        "every commits, if any, as c, every approvers as ap",
    ] {
        let failed = row(
            line,
            json!(["c.author is ap.u", "ap.state is \"APPROVED\""]),
            json!({"approvers": approvers, "commits": []}),
        );
        assert_eq!(failed["cause"], "absent");
        assert_eq!(
            items(&failed),
            ["item 1 of approvers", "item 2 of approvers"]
        );
        assert_eq!(
            failed["message"],
            "item 1 of approvers: ap.state is missing; item 2 of approvers: ap.state is \"REJECTED\""
        );
        assert_eq!(names(&failed), ["approvers[]", "commits[]"]);
    }
    let filtered = row(
        "every commits whose n is 1, if any, as c, some approvers as ap",
        json!("ap.state is \"APPROVED\""),
        json!({"approvers": approvers, "commits": [{"n": 2}]}),
    );
    assert_eq!(filtered["cause"], "absent");
    assert_eq!(
        cause(
            "every commits, if any, as c, some approvers as ap",
            json!("c.author is ap.u"),
            json!({"approvers": [{"u": "ada"}], "commits": []})
        ),
        "satisfied"
    );
    assert_eq!(
        cause(
            "every commits, if any, as c, some approvers as ap",
            json!("c.author is ap.u"),
            json!({"commits": []})
        ),
        "satisfied"
    );
}

#[test]
fn an_empty_list_a_one_item_for_line_tolerates_still_runs_the_sentences_that_dont_read_it() {
    for line in [
        "every xs, if any, as m",
        "every xs whose k is 1, if any, as m",
    ] {
        let failed = row(
            line,
            json!(["m.v is 1", "z is 1"]),
            json!({"xs": [], "z": 3}),
        );
        assert_eq!(failed["cause"], "value");
        assert_eq!(failed["message"], "z is 3");
        assert_eq!(failed["failed_items"], json!([]));
        assert_eq!(
            cause(
                line,
                json!(["m.v is 1", "z is 1"]),
                json!({"xs": [], "z": 1})
            ),
            "satisfied"
        );
    }
    assert_eq!(
        row(
            "every commits, if any, as c, every c.files as f",
            json!(["f.n is 1", "z is 1"]),
            json!({"commits": [], "z": 3})
        )["message"],
        "z is 3"
    );
    let mixed = row(
        "every xs, if any, as m",
        json!(["w exists", "y is at least 1", "z is 1"]),
        json!({"xs": [], "z": 3, "y": "s"}),
    );
    assert_eq!(mixed["cause"], "unusable");
    assert_eq!(
        mixed["message"],
        "w is missing; y is \"s\", which isn't a number; z is 3"
    );
}

#[test]
fn a_path_that_is_missing_null_or_not_a_list_fails_as_absent_null_or_unusable() {
    for (subject, wanted) in [
        (json!({}), "absent"),
        (json!({"xs": null}), "null"),
        (json!({"xs": "abc"}), "unusable"),
    ] {
        let found = row("every xs as x", json!("x is 1"), subject);
        assert_eq!(found["cause"], wanted);
        assert_eq!(found["failed_items"][0]["failed_assertions"], json!([]));
        assert_eq!(names(&found), ["xs"]);
    }
}

#[test]
fn a_subject_that_is_not_an_object_fails_as_not_an_object_with_nothing_listed() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": "every xs as x", "assert": "x is 1"}}}}
    });
    let report = crate::report::keeping_stash(|| {
        crate::report(&json!({"things": ["text"]}), &policy, &json!({}))
    });
    let found = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap();
    assert_eq!(found["cause"], "not_an_object");
    assert_eq!(found["inputs"], json!([]));
    assert_eq!(found["failed_items"], json!([]));
}

#[test]
fn a_for_line_over_the_subject_by_its_name_fails_as_not_an_object_on_a_subject_that_is_not_an_object_or_a_list()
 {
    for subject in [json!("text"), json!(3), json!(null)] {
        let policy = json!({
            "ergo_spec": SPEC,
            "subjects": {"thing": {"from": "every xs", "identified_by": "its position"}},
            "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": "every thing as k", "assert": "k is 1"}}}}
        });
        let report = crate::report::keeping_stash(|| {
            crate::report(&json!({"xs": [subject]}), &policy, &json!({}))
        });
        let found = report["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["check"] == "c")
            .unwrap();
        assert_eq!(found["cause"], "not_an_object");
        assert_eq!(found["inputs"], json!([]));
        assert_eq!(found["failed_items"], json!([]));
    }
}

#[test]
fn a_failed_assertion_keeps_the_dot_of_a_field_named_like_the_subject() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "every xs", "identified_by": "its position"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {"for": "every ys as k", "assert": ".thing is 1"}}}}
    });
    let input = json!({"xs": [{"thing": 2, "ys": [1]}]});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({})));
    let found = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap();
    assert_eq!(
        found["failed_items"][0]["failed_assertions"][0]["assertion"],
        ".thing is 1"
    );
}

#[test]
fn a_whose_leaves_an_item_out_on_value_and_fails_the_check_when_it_cannot_decide() {
    let line = "every xs whose kind is \"code\" as x";
    let sentence = json!("x.ok is true");
    let left_out = row(
        line,
        sentence.clone(),
        json!({"xs": [{"kind": "doc", "ok": false}, {"kind": "code", "ok": true}]}),
    );
    assert_eq!(left_out["cause"], "satisfied");
    let none_left = row(
        line,
        sentence.clone(),
        json!({"xs": [{"kind": "doc", "ok": true}]}),
    );
    assert_eq!(none_left["cause"], "value");
    let undecided = row(
        line,
        sentence.clone(),
        json!({"xs": [{"ok": true}, {"kind": "code", "ok": true}]}),
    );
    assert_eq!(undecided["cause"], "absent");
    assert_eq!(items(&undecided), ["item 1 of xs"]);
    assert_eq!(undecided["failed_items"][0]["failed_assertions"], json!([]));
    let null = row(line, sentence, json!({"xs": [{"kind": null, "ok": true}]}));
    assert_eq!(null["cause"], "null");
}

#[test]
fn an_item_that_ends_at_a_missing_value_fails_without_its_sentences_being_run() {
    let found = row(
        "every xs.title as t",
        json!("t is not \"WIP\""),
        json!({"xs": [{"title": "a"}, {}]}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(items(&found), ["item 2 of xs"]);
    assert_eq!(found["failed_items"][0]["failed_assertions"], json!([]));
    assert_eq!(found["failed_items"][0]["value"], Value::Null);
    assert_eq!(found["inputs"][0]["name"], "xs[].title");
    assert_eq!(found["inputs"][0]["value"], json!(["a", null]));
}

#[test]
fn an_alias_hides_a_field_of_the_subject_and_a_dot_reads_the_field() {
    let subject = json!({"xs": [{"ok": true}], "x": {"ok": false}});
    assert_eq!(
        cause("every xs as x", json!("x.ok is true"), subject.clone()),
        "satisfied"
    );
    assert_eq!(
        cause("every xs as x", json!(".x.ok is true"), subject),
        "value"
    );
}

#[test]
fn a_bare_key_in_assert_is_a_subject_field_and_is_listed_sorted_with_the_list() {
    let found = row(
        "every xs as x",
        json!("x.a does not equal owner"),
        json!({"xs": [{"a": "bob"}], "owner": "ann"}),
    );
    assert_eq!(names(&found), ["owner", "xs[]"]);
}

#[test]
fn a_bare_key_in_an_items_whose_is_the_items_field() {
    let found = row(
        "some xs whose role is \"qa\" as x",
        json!("x.at is before started"),
        json!({"xs": [{"role": "qa", "at": 1}], "started": 2}),
    );
    assert_eq!(found["cause"], "satisfied");
    assert_eq!(names(&found), ["started", "xs[]"]);
}

#[test]
fn a_second_item_is_walked_for_each_item_of_the_first() {
    let line = "every ps as p, some p.ws whose s is \"A\" as w";
    let sentence = json!("w.n does not equal p.n");
    let subject = json!({"ps": [
        {"n": "ann", "ws": [{"n": "bob", "s": "A"}]},
        {"n": "eve", "ws": [{"n": "eve", "s": "A"}]}
    ]});
    let found = row(line, sentence, subject);
    assert_eq!(found["cause"], "value");
    assert_eq!(items(&found), ["item 2 of ps"]);
    let assertion = &found["failed_items"][0]["failed_assertions"][0];
    assert_eq!(assertion["assertion"], "w.n does not equal p.n");
    assert_eq!(assertion["items"][0]["item"], "item 1 of p.ws");
    assert_eq!(names(&found), ["p.ws[]", "ps[]"]);
}

#[test]
fn a_sentence_that_does_not_read_the_second_alias_shows_its_inputs_directly() {
    let found = row(
        "every ps as p, every p.ws as w",
        json!(["p.n is 1", "w.n is 1"]),
        json!({"ps": [{"n": 2, "ws": [{"n": 1}]}]}),
    );
    let assertions = found["failed_items"][0]["failed_assertions"]
        .as_array()
        .unwrap();
    assert!(assertions[0].get("inputs").is_some());
    assert!(assertions[0].get("items").is_none());
}

#[test]
fn a_failed_count_whose_whose_reads_a_part_lists_the_parts_value_with_its_location() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id", "has": {"pa": "meta"}}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {
            "for": "every groups as g",
            "assert": "count of items whose w is pa.w is 5"
        }}}}
    });
    let input = json!({"things": [{"id": "t", "groups": [1], "items": [{"w": 1}, {"w": 2}], "meta": {"w": 2}}]});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({})));
    let found = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap();
    let failed = &found["failed_items"][0]["failed_assertions"][0]["inputs"];
    for inputs in [failed, &found["inputs"]] {
        let part = inputs
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["name"] == "pa.w")
            .unwrap();
        assert_eq!(part["value"], json!(2));
        assert_eq!(part["locations"], json!(["/things/0/meta/w"]));
        assert_eq!(part["part"], json!({"id": null, "name": "pa"}));
    }
}

#[test]
fn an_empty_second_list_is_listed_under_the_first_item() {
    let found = row(
        "every ps as p, every p.ws as w",
        json!("w is 1"),
        json!({"ps": [{"ws": []}]}),
    );
    assert_eq!(found["cause"], "value");
    assert_eq!(found["failed_items"][0]["failed_items"][0]["item"], "p.ws");
    assert_eq!(found["failed_items"][0]["failed_assertions"], json!([]));
}

#[test]
fn a_second_item_whose_whose_leaves_nothing_in_lists_the_first_item_with_no_sentences() {
    let found = row(
        "every xs as p, every ys whose k is 1 as q",
        json!("q.n is 1"),
        json!({"xs": [{"v": 1}], "ys": [{"k": 2}]}),
    );
    assert_eq!(found["cause"], "value");
    assert_eq!(items(&found), ["item 1 of xs"]);
    assert_eq!(found["failed_items"][0]["failed_assertions"], json!([]));
}

#[test]
fn a_failure_of_a_second_list_that_does_not_read_the_first_alias_is_listed_once() {
    let found = row(
        "some ps as p, every bs as b",
        json!("p.n is more than b.n"),
        json!({"ps": [{"n": 1}, {"n": 2}], "bs": "text"}),
    );
    assert_eq!(found["cause"], "unusable");
    assert_eq!(items(&found), ["bs"]);
    assert_eq!(found["failed_items"][0]["failed_assertions"], json!([]));
}

#[test]
fn a_picked_item_is_named_where_it_is_and_the_list_shows_only_it() {
    let found = row(
        "last of xs sorted by t as x",
        json!("x.ok is true"),
        json!({"xs": [{"t": 2, "ok": false}, {"t": 1, "ok": true}]}),
    );
    assert_eq!(found["cause"], "value");
    assert_eq!(items(&found), ["item 1 of xs"]);
    assert_eq!(names(&found), ["item 1 of xs"]);
}

#[test]
fn a_pick_takes_the_position_from_the_start_or_the_end_in_the_order_of_the_field() {
    let subject = json!({"xs": [{"t": 3, "n": "c"}, {"t": 1, "n": "a"}, {"t": 2, "n": "b"}]});
    for (line, wanted) in [
        ("first of xs sorted by t as x", "a"),
        ("last of xs sorted by t as x", "c"),
        ("item 2 of xs sorted by t as x", "b"),
        ("item 2 from last of xs sorted by t as x", "b"),
        ("first of xs as x", "c"),
        ("last of xs as x", "b"),
    ] {
        assert_eq!(
            cause(line, json!(format!("x.n is \"{wanted}\"")), subject.clone()),
            "satisfied",
            "{line}"
        );
    }
}

#[test]
fn a_pick_sorts_strings_alphabetically_by_code_point() {
    let subject = json!({"xs": [{"n": "adam"}, {"n": "Zoe"}]});
    assert_eq!(
        cause(
            "first of xs sorted by n alphabetically as x",
            json!("x.n is \"Zoe\""),
            subject.clone()
        ),
        "satisfied"
    );
    assert_eq!(
        cause(
            "first of xs sorted by n as x",
            json!("x.n is \"Zoe\""),
            subject.clone()
        ),
        "unusable"
    );
    assert_eq!(
        cause(
            "first of xs sorted by n alphabetically as x",
            json!("x.n is 1"),
            json!({"xs": [{"n": 1}]})
        ),
        "unusable"
    );
}

#[test]
fn a_pick_sorts_numbers_times_and_dates_each_in_their_own_order() {
    assert_eq!(
        cause(
            "last of xs sorted by t as x",
            json!("x.t is \"2026-10-02T00:00:00Z\""),
            json!({"xs": [{"t": "2026-10-02T00:00:00Z"}, {"t": "2026-10-01T00:00:00Z"}]})
        ),
        "satisfied"
    );
    assert_eq!(
        cause(
            "last of xs sorted by t as x",
            json!("x.t is \"2026-10-02\""),
            json!({"xs": [{"t": "2026-10-02"}, {"t": "2026-09-30"}]})
        ),
        "satisfied"
    );
}

#[test]
fn mixed_kinds_keep_the_first_kind_and_fail_the_others_as_unusable() {
    let found = row(
        "last of xs sorted by t as x",
        json!("x.t is 1"),
        json!({"xs": [{"t": 1}, {"t": "2026-10-02T00:00:00Z"}]}),
    );
    assert_eq!(found["cause"], "unusable");
    assert_eq!(items(&found), ["item 2 of xs"]);
    assert_eq!(found["failed_items"][0]["value"], "2026-10-02T00:00:00Z");
}

#[test]
fn a_tie_at_the_picked_position_fails_every_tied_item_as_ambiguous() {
    let found = row(
        "last of xs sorted by t as x",
        json!("x.ok is true"),
        json!({"xs": [{"t": 2}, {"t": 2}, {"t": 1}]}),
    );
    assert_eq!(found["cause"], "ambiguous");
    assert_eq!(items(&found), ["item 1 of xs", "item 2 of xs"]);
    assert_eq!(found["failed_items"][0]["value"], 2);
}

#[test]
fn a_tie_elsewhere_does_not_matter() {
    assert_eq!(
        cause(
            "last of xs sorted by t as x",
            json!("x.ok is true"),
            json!({"xs": [{"t": 1}, {"t": 1}, {"t": 3, "ok": true}]})
        ),
        "satisfied"
    );
}

#[test]
fn a_missing_null_or_wrong_typed_sort_field_fails_the_item_and_nothing_is_picked() {
    for (field, wanted) in [
        (json!({}), "absent"),
        (json!({"t": null}), "null"),
        (json!({"t": "yesterday"}), "unusable"),
    ] {
        let found = row(
            "last of xs sorted by t as x",
            json!("x.ok is true"),
            json!({"xs": [{"t": 1}, field]}),
        );
        assert_eq!(found["cause"], wanted);
        assert_eq!(items(&found), ["item 2 of xs"]);
    }
}

#[test]
fn a_position_past_the_end_fails_as_absent() {
    assert_eq!(
        cause("item 3 of xs as x", json!("x is 1"), json!({"xs": [1, 2]})),
        "absent"
    );
    assert_eq!(
        cause("first of xs as x", json!("x is 1"), json!({"xs": []})),
        "absent"
    );
    assert_eq!(
        cause("last of xs as x", json!("x is 1"), json!({"xs": []})),
        "absent"
    );
}

fn for_row_message(for_line: &str, assertion: &str, subject: Value, params: Value) -> String {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let tree = ergo_policy_sentences::parse_check(assertion).unwrap();
    let checked = super::lower_for(
        &line,
        &tree.assertions,
        &["p".to_string()],
        &crate::lower::Scope::new(),
    )
    .unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("{for_line} is not a for line");
    };
    let input = json!({"things": [subject]});
    let ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    line.run(&ctx).message.unwrap_or_default()
}

#[test]
fn a_count_on_a_for_line_says_every_item_of_each_alias_or_counts_it_in_and_n_more_beside_a_missing_key()
 {
    let assertion = "count of g.es.v that is m named by $params.k is 0";
    for (gs, said) in [
        (
            json!([{"es": [{"v": {}}, {"v": {}}, {"v": {}}, {"v": {}}, {"v": {}}]}]),
            "$params.k is missing; item 1 of gs: item 1 of g.es: v: m is missing; item 1 of gs: item 2 of g.es: v: m is missing; item 1 of gs: item 3 of g.es: v: m is missing; and 2 more",
        ),
        (
            json!([{"es": [{"v": {}}, {"v": {}}]}, {"es": [{"v": {}}, {"v": {}}]}]),
            "$params.k is missing; item 1 of gs: item 1 of g.es: v: m is missing; item 1 of gs: item 2 of g.es: v: m is missing; item 2 of gs: item 1 of g.es: v: m is missing; and 1 more",
        ),
    ] {
        assert_eq!(
            for_row_message("every gs as g", assertion, json!({"gs": gs}), json!({})),
            said
        );
    }
}

#[test]
fn an_items_whose_reads_the_value_its_path_ends_at() {
    let line = "every rs.m whose s is \"A\" as m";
    assert_eq!(
        cause(
            line,
            json!("m.by exists"),
            json!({"rs": [{"m": {"s": "A", "by": "x"}}, {"s": "A", "m": {"s": "B"}}]})
        ),
        "satisfied"
    );
    let found = row(
        line,
        json!("m.by exists"),
        json!({"rs": [{"s": "A", "m": {"t": 1}}, {"m": {"s": "A", "t": 1}}]}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(
        found["message"],
        "item 1 of rs: m: s is missing; item 2 of rs: m.by is missing"
    );
}

#[test]
fn an_items_whose_fails_as_absent_when_the_value_its_path_ends_at_is_missing() {
    let found = row(
        "every rs.m whose s is \"A\" as m",
        json!("m.by exists"),
        json!({"rs": [{"m": {"s": "A", "by": "x"}}, {"s": "A"}]}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(found["message"], "item 2 of rs: m is missing");
    assert_eq!(
        found["failed_items"],
        json!([{"path": "item 2 of rs", "item": "item 2 of rs", "cause": "absent", "value": null, "locations": ["/things/0/rs/1"], "failed_assertions": [], "ergo/said": "item 2 of rs: m", "ergo/text": "item 2 of rs: m is missing"}])
    );
}

#[test]
fn an_items_whose_fails_as_not_an_object_when_the_value_its_path_ends_at_is_null() {
    let found = row(
        "every rs.m whose s is \"A\" as m",
        json!("m.by exists"),
        json!({"rs": [{"s": "A", "m": null}, {"m": {"s": "A", "by": "x"}}]}),
    );
    assert_eq!(found["cause"], "not_an_object");
    assert_eq!(
        found["message"],
        "item 1 of rs: m is null, which isn't an object"
    );
}

#[test]
fn a_pick_sorts_by_a_field_of_the_value_its_path_ends_at() {
    let subject = json!({"rs": [
        {"t": 9, "m": {"s": "A", "by": "x", "t": 2}},
        {"t": 0, "m": {"s": "B", "by": "y", "t": 1}},
        {"t": 1, "m": {"s": "A", "by": "z", "t": 3}}
    ]});
    assert_eq!(
        cause(
            "first of rs.m whose s is \"A\" sorted by t as m",
            json!("m.by is \"x\""),
            subject.clone()
        ),
        "satisfied"
    );
    assert_eq!(
        cause(
            "last of rs.m sorted by t as m",
            json!("m.by is \"z\""),
            subject
        ),
        "satisfied"
    );
    let found = row(
        "last of rs.m sorted by t as m",
        json!("m.by exists"),
        json!({"rs": [{"t": 1, "m": {"t": "zz"}}, {"m": {"t": 1}}]}),
    );
    assert_eq!(found["cause"], "unusable");
    assert_eq!(
        found["message"],
        "item 1 of rs: m: t is \"zz\", which isn't a number, a time or a date"
    );
}

#[test]
fn a_first_item_that_isnt_an_object_is_not_named_when_only_a_second_items_whose_failed_under_it() {
    let found = row(
        "every xs as x, every ys whose q is 1 as y",
        json!("y.q is 1"),
        json!({"xs": [{"n": 1}, 5], "ys": [{"q": 1}, "s"]}),
    );
    assert_eq!(found["cause"], "not_an_object");
    assert_eq!(
        found["message"],
        "item 2 of ys is \"s\", which isn't an object"
    );
}

#[test]
fn a_value_past_the_list_that_isnt_an_object_is_named_after_its_item_and_the_rest_of_the_path() {
    let found = row(
        "every ys.z as z",
        json!("z.q is 1"),
        json!({"ys": [{"z": {"q": 1}}, {"z": "s"}, {}]}),
    );
    assert_eq!(found["cause"], "not_an_object");
    assert_eq!(
        found["message"],
        "item 2 of ys: z is \"s\", which isn't an object; item 3 of ys: z is missing"
    );
}

#[test]
fn a_sort_on_a_value_that_isnt_an_object_names_the_item() {
    let found = row(
        "last of rs.m sorted by t as m",
        json!("m.by exists"),
        json!({"rs": [{"t": 1, "m": null}, {"m": {"t": 1}}]}),
    );
    assert_eq!(found["cause"], "not_an_object");
    assert_eq!(
        found["message"],
        "item 1 of rs is null, which isn't an object"
    );
}

#[test]
fn a_pick_keeps_the_items_its_whose_keeps_before_sorting() {
    assert_eq!(
        cause(
            "item 2 from last of xs whose s is \"A\" sorted by t as x",
            json!("x.n is \"b\""),
            json!({"xs": [{"s": "A", "t": 1, "n": "a"}, {"s": "A", "t": 2, "n": "b"}, {"s": "B", "t": 3, "n": "c"}, {"s": "A", "t": 4, "n": "d"}]})
        ),
        "satisfied"
    );
    assert_eq!(
        cause(
            "item 2 from last of xs whose s is \"A\" sorted by t as x",
            json!("x.n is \"b\""),
            json!({"xs": [{"s": "A", "t": 1, "n": "a"}, {"s": "A", "t": 2, "n": "b"}, {"s": "B", "t": 3, "n": "c"}]})
        ),
        "value"
    );
}

#[test]
fn a_whose_a_pick_cannot_decide_fails_the_check_and_nothing_is_picked() {
    let found = row(
        "first of xs whose s is \"A\" as x",
        json!("x.n is 1"),
        json!({"xs": [{"n": 1}, {"s": "A", "n": 1}]}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(items(&found), ["item 1 of xs"]);
}

#[test]
fn a_path_named_by_a_for_alias_reads_the_key_the_item_holds() {
    let line = "every ks as k";
    let sentence = json!("m named by k is 1");
    let subject = json!({"ks": ["a", "b"], "m": {"a": 1, "b": 2}});
    let found = row(line, sentence.clone(), subject);
    assert_eq!(found["cause"], "value");
    assert_eq!(items(&found), ["item 2 of ks"]);
    assert_eq!(names(&found), ["ks[]", "m"]);
    let null = row(line, sentence.clone(), json!({"ks": [null], "m": {"a": 1}}));
    assert_eq!(null["cause"], "null");
    let number = row(line, sentence, json!({"ks": [5], "m": {"a": 1}}));
    assert_eq!(number["cause"], "unusable");
}

#[test]
fn a_path_named_by_a_param_that_is_missing_fails_with_the_list_shown_as_empty() {
    let found = row(
        "every m named by $params.nope as x",
        json!("x is 1"),
        json!({"m": {"a": [1]}}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(found["failed_items"], json!([]));
    assert_eq!(found["inputs"][0]["value"], json!([]));
}

#[test]
fn a_count_under_a_for_line_reads_the_alias_and_lists_the_number_then_the_list() {
    let found = row(
        "every xs as x",
        json!("count of x.fs is at least 1"),
        json!({"xs": [{"fs": ["a"]}, {"fs": []}]}),
    );
    assert_eq!(found["cause"], "value");
    let inputs = &found["failed_items"][0]["failed_assertions"][0]["inputs"];
    assert_eq!(inputs[0]["name"], "count of x.fs");
    assert_eq!(inputs[0]["value"], 0);
    assert_eq!(inputs[1]["name"], "x.fs[]");
}

#[test]
fn a_tally_of_member_of_an_object_in_params_on_a_for_line_counts_its_members() {
    let counted = |n: i64| {
        row_with(
            "every xs as x",
            json!("count of member of $params.ms is at most x.n"),
            json!({"xs": [{"n": n}]}),
            json!({"ms": {"a": 1, "b": 2}}),
        )
    };
    assert_eq!(counted(3)["cause"], "satisfied");
    assert_eq!(counted(1)["cause"], "value");
    let added = row_with(
        "every xs as x",
        json!("sum of member of $params.ms is at most x.n"),
        json!({"xs": [{"n": 3}]}),
        json!({"ms": {"a": 1, "b": 2}}),
    );
    assert_eq!(added["cause"], "satisfied");
}

#[test]
fn a_tally_of_an_object_in_params_without_member_of_on_a_for_line_is_still_unusable() {
    let found = row_with(
        "every xs as x",
        json!("count of $params.ms is at most x.n"),
        json!({"xs": [{"n": 3}]}),
        json!({"ms": {"a": 1, "b": 2}}),
    );
    assert_eq!(found["cause"], "unusable");
}

#[test]
fn a_tally_of_member_of_a_root_on_a_for_line_that_isnt_an_object_says_it_needs_an_object_once() {
    let subject = json!({
        "xs": [{"n": 1}, {"n": 2}],
        "o": {"ms": "s"},
        "t": true,
        "f": false,
        "n": 3,
        "ls": [{"v": 1}]
    });
    let params = json!({"ms": "s", "ls": [1, 2]});
    for (assertion, said) in [
        (
            "count of member of o.ms is at most x.n",
            "o.ms is \"s\", which isn't an object",
        ),
        (
            "count of member of o.ms whose v is 1 is 1",
            "o.ms is \"s\", which isn't an object",
        ),
        (
            "count of member of t is at most x.n",
            "t is true, which isn't an object",
        ),
        (
            "sum of member of f is at most x.n",
            "f is false, which isn't an object",
        ),
        (
            "x.n is at least sum of member of n",
            "n is 3, which isn't an object",
        ),
        (
            "count of member of ls is at most x.n",
            "ls is [{\"v\": 1}], which isn't an object",
        ),
        (
            "count of member of $params.ms is at most x.n",
            "$params.ms is \"s\", which isn't an object",
        ),
        (
            "count of member of $params.ls is at most x.n",
            "$params.ls is [1, 2], which isn't an object",
        ),
    ] {
        assert_eq!(
            for_roots(
                "every xs as x",
                &[assertion],
                subject.clone(),
                params.clone()
            ),
            said,
            "{assertion}"
        );
    }
}

#[test]
fn a_tally_of_a_root_named_by_a_key_from_outside_the_item_on_a_for_line_says_its_problem_once() {
    let subject = json!({
        "xs": [{"n": 1}, {"n": 2}],
        "k": "a",
        "mm": {"a": "s"},
        "ml": {"a": [{"v": 1}]},
        "mo": {"a": {"v": 1}}
    });
    let params = json!({"k": "a", "j": "b", "pm": {"a": "s"}});
    for (assertion, said) in [
        (
            "count of member of mm named by $params.k is at most x.n",
            "mm.a is \"s\", which isn't an object",
        ),
        (
            "sum of member of ml named by $params.k is at most x.n",
            "ml.a is [{\"v\": 1}], which isn't an object",
        ),
        (
            "count of member of mm named by k is at most x.n",
            "mm.a is \"s\", which isn't an object",
        ),
        (
            "count of mm named by $params.k is at most x.n",
            "mm.a is \"s\", which isn't a list or an object",
        ),
        (
            "count of mo named by $params.k is at most x.n",
            "mo.a is {\"v\": 1}, which isn't a list",
        ),
        (
            "count of member of mm named by $params.j is at most x.n",
            "mm.b is missing",
        ),
        (
            "count of member of $params.pm named by $params.k is at most x.n",
            "$params.pm.a is \"s\", which isn't an object",
        ),
        (
            "count of member of mo named by $params.k is at most x.n",
            "",
        ),
        ("count of ml named by $params.k is at most x.n", ""),
    ] {
        assert_eq!(
            for_roots(
                "every xs as x",
                &[assertion],
                subject.clone(),
                params.clone()
            ),
            said,
            "{assertion}"
        );
    }
}

#[test]
fn a_tally_of_member_of_a_root_on_a_for_line_over_an_empty_list_fails_on_the_root_with_or_without_if_any()
 {
    use crate::cause::Cause;
    let subject = json!({
        "xs": [],
        "ms": [{"v": 1}, {"v": 5}],
        "mm": {"a": {"v": 1}, "zz": "s", "n": null}
    });
    let params = json!({"k": "zz", "j": "b", "i": "n"});
    for line in ["every xs as x", "every xs, if any, as x"] {
        for (assertion, cause, said) in [
            (
                "count of member of ms is at most x.n",
                Cause::Unusable,
                "ms is [{\"v\": 1}, {\"v\": 5}], which isn't an object",
            ),
            (
                "sum of member of ms is at most x.n",
                Cause::Unusable,
                "ms is [{\"v\": 1}, {\"v\": 5}], which isn't an object",
            ),
            (
                "count of member of mm named by $params.k is at most x.n",
                Cause::Unusable,
                "mm.zz is \"s\", which isn't an object",
            ),
            (
                "count of member of mm named by $params.j is at most x.n",
                Cause::Absent,
                "mm.b is missing",
            ),
            (
                "count of member of mm named by $params.i is at most x.n",
                Cause::Null,
                "mm.n is null",
            ),
        ] {
            let found: Vec<(Cause, String)> =
                for_root_clauses(line, &[assertion], subject.clone(), params.clone())
                    .into_iter()
                    .map(|clause| (clause.cause, clause.text))
                    .collect();
            assert_eq!(
                found,
                vec![(cause, said.to_string())],
                "{line}: {assertion}"
            );
        }
    }
}

#[test]
fn a_failed_sentence_lists_each_value_it_read_in_the_order_it_reads_them() {
    let found = row(
        "every xs as x",
        json!("x.a is at least y"),
        json!({"xs": [{"a": 1}], "y": 5}),
    );
    let inputs = found["failed_items"][0]["failed_assertions"][0]["inputs"]
        .as_array()
        .unwrap();
    let names: Vec<&str> = inputs.iter().map(|i| i["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["x.a", "y"]);
}

#[test]
fn inputs_with_the_same_name_are_ordered_by_value_before_their_locations() {
    let found = row(
        "some approvals.approver as approver",
        json!(".approver equals approver"),
        json!({"approver": "", "approvals": [{"approver": "grace"}]}),
    );
    let inputs = found["failed_items"][0]["failed_assertions"][0]["inputs"]
        .as_array()
        .unwrap();
    let values: Vec<&str> = inputs
        .iter()
        .map(|i| i["value"].as_str().unwrap())
        .collect();
    assert_eq!(values, ["", "grace"]);
}

#[test]
fn two_sentences_both_failing_are_listed_in_the_order_written() {
    let found = row(
        "every xs as x",
        json!(["x.b is 1", "x.a is 1"]),
        json!({"xs": [{"a": 2, "b": 2}]}),
    );
    let assertions: Vec<&str> = found["failed_items"][0]["failed_assertions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["assertion"].as_str().unwrap())
        .collect();
    assert_eq!(assertions, ["x.b is 1", "x.a is 1"]);
}

#[test]
fn a_whose_ref_that_is_not_a_list_fails_the_check_as_unusable_and_lists_the_items_it_cant_decide() {
    let found = row(
        "every xs whose kind is in $params.kinds as x",
        json!("x.ok is true"),
        json!({"xs": [{"kind": "code", "ok": false}]}),
    );
    assert_eq!(found["cause"], "unusable");
    assert_eq!(items(&found), ["item 1 of xs"]);
    assert_eq!(names(&found), ["xs[]"]);
    let usable = row(
        "every xs whose kind is in $params.list as x",
        json!("x.ok is true"),
        json!({"xs": [{"kind": "x", "ok": true}]}),
    );
    assert_eq!(usable["cause"], "satisfied");
}

#[test]
fn a_second_path_whose_ref_step_cannot_be_read_fails_the_first_item_with_the_refs_cause() {
    let found = row(
        "every gs as g, every g.ss named by $params.nope as s",
        json!("s.ok is true"),
        json!({"gs": [{"ss": {"a": [{"ok": true}]}}]}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(items(&found), ["item 1 of gs"]);
    let inner = &found["failed_items"][0]["failed_items"][0];
    assert_eq!(inner["item"], "g.ss named by $params.nope");
    assert_eq!(inner["cause"], "absent");
    assert_eq!(inner["value"], Value::Null);
    assert_eq!(inner["locations"], json!(["/things/0/gs/0/ss"]));
    assert_eq!(found["inputs"][0]["name"], "g.ss named by $params.nope");
    assert_eq!(found["inputs"][0]["value"], json!([]));
}

#[test]
fn a_second_item_reading_into_a_first_item_that_is_not_an_object_fails_it_as_not_an_object() {
    let found = row(
        "every ps as p, some p.as as w",
        json!("w.n does not equal p.n"),
        json!({"ps": [1, null, {"as": [{"n": "b"}], "n": "a"}]}),
    );
    assert_eq!(found["cause"], "not_an_object");
    assert_eq!(items(&found), ["item 1 of ps", "item 2 of ps"]);
    assert_eq!(found["failed_items"][0]["failed_assertions"], json!([]));
    assert!(found["failed_items"][0].get("failed_items").is_none());
    assert_eq!(found["failed_items"][1]["value"], Value::Null);
}

#[test]
fn a_path_named_by_an_alias_is_named_as_the_sentence_writes_it() {
    let found = row(
        "every ks as k",
        json!("m named by k is 1"),
        json!({"ks": ["b"], "m": {"b": 2}}),
    );
    assert_eq!(
        found["failed_items"][0]["failed_assertions"][0]["inputs"][0]["name"],
        "m named by k"
    );
}

#[test]
fn a_walk_through_an_alias_adds_nothing_read_on_the_item_to_the_rows_inputs() {
    let found = row(
        "every xs as x",
        json!("every x.fs is a string"),
        json!({"xs": [null]}),
    );
    assert_eq!(found["cause"], "null");
    assert_eq!(names(&found), ["xs[]"]);
}

#[test]
fn a_second_list_that_is_empty_in_one_item_and_missing_in_another_is_shown_by_its_walked_name() {
    let found = row(
        "every ms as m, every m.cs as c",
        json!("c.ok is true"),
        json!({"ms": [{"n": 1}, {"cs": []}]}),
    );
    assert_eq!(names(&found), ["m.cs[]", "ms[]"]);
}

#[test]
fn a_sum_that_reads_no_alias_is_listed_with_the_row_and_one_that_does_is_not() {
    let found = row(
        "every xs as x",
        json!("x.t is at least p plus q"),
        json!({"xs": [{"t": 1}], "p": 1, "q": 1}),
    );
    assert_eq!(names(&found), ["p", "p plus q", "q", "xs[]"]);
    let aliased = row(
        "every xs as x",
        json!("x.t is at least x.u plus 1"),
        json!({"xs": [{"t": 1, "u": 1}]}),
    );
    assert_eq!(names(&aliased), ["xs[]"]);
}

#[test]
fn a_walk_in_a_sentence_lists_its_own_list_unless_it_reads_through_an_alias() {
    let own = row(
        "every ks as k",
        json!("every rs.n is at least 1"),
        json!({"ks": ["a"], "rs": [{"n": 1}]}),
    );
    assert_eq!(names(&own), ["ks[]", "rs[].n"]);
    let through = row(
        "every ks as k",
        json!("some m named by k is at least 1"),
        json!({"ks": ["a"], "m": {"a": [1]}}),
    );
    assert_eq!(names(&through), ["ks[]", "m"]);
}

#[test]
fn a_row_lists_the_params_value_a_sentence_compares_with() {
    let found = row(
        "every items as x",
        json!("x.v equals $params.k"),
        json!({"items": [{"v": 1}]}),
    );
    assert_eq!(names(&found), ["$params.k", "items[]"]);
}

#[test]
fn a_row_lists_the_params_value_in_a_sentence_that_reads_no_alias() {
    let found = row(
        "every items as x",
        json!(["x.v exists", "n is $params.k"]),
        json!({"items": [{"v": 1}], "n": 1}),
    );
    assert_eq!(names(&found), ["$params.k", "items[]", "n"]);
}

#[test]
fn a_row_lists_the_params_value_a_count_is_compared_with_and_the_count() {
    let found = row(
        "every items as x",
        json!("count of items is $params.k"),
        json!({"items": [{"v": 1}]}),
    );
    assert_eq!(names(&found), ["$params.k", "count of items", "items[]"]);
}

#[test]
fn a_row_lists_the_count_on_the_right_of_a_sentence_that_reads_an_alias() {
    let found = row(
        "every items as x",
        json!("x.v is at most count of items"),
        json!({"items": [{"v": 1}]}),
    );
    assert_eq!(names(&found), ["count of items", "items[]"]);
}

#[test]
fn a_row_lists_the_elapsed_time_of_a_sentence_that_reads_no_alias() {
    let found = row(
        "every items as x",
        json!("fc is days elapsed from fa to fb"),
        json!({"items": [{"v": 1}], "fa": "2026-10-01T00:00:00Z", "fb": "2026-10-02T00:00:00Z", "fc": 1}),
    );
    assert_eq!(
        names(&found),
        ["days elapsed from fa to fb", "fa", "fb", "fc", "items[]"]
    );
}

#[test]
fn a_row_lists_the_other_terms_of_a_plus_that_reads_an_alias() {
    let found = row(
        "every items as x",
        json!("x.v plus n is 5"),
        json!({"items": [{"v": 1}], "n": 4}),
    );
    assert_eq!(names(&found), ["items[]", "n"]);
    let later = row(
        "every items as x",
        json!("n plus count of xs whose w named by x.k is 1 is 2"),
        json!({"items": [{"k": "a"}], "n": 1, "xs": [{"w": {"a": 1}}]}),
    );
    assert_eq!(names(&later), ["items[]", "n", "xs[]"]);
}

#[test]
fn a_row_lists_the_field_in_front_of_a_key_an_alias_holds_in_a_term_of_a_plus() {
    let found = row(
        "every items as x",
        json!("w named by x.k plus 1 is 2"),
        json!({"items": [{"k": "a"}], "w": {"a": 1}}),
    );
    assert_eq!(names(&found), ["items[]", "w"]);
}

#[test]
fn a_row_leaves_out_the_input_a_whose_on_the_for_line_reads() {
    let found = row(
        "every items whose v is at least $input.things as x",
        json!("x.v exists"),
        json!({"items": [{"v": 1}]}),
    );
    assert_eq!(names(&found), ["items[]"]);
}

#[test]
fn a_row_leaves_out_the_params_of_a_walk_and_of_a_whose_on_the_for_line() {
    let found = row(
        "every items whose v is $params.k as x",
        json!("every items.v is at least $params.k"),
        json!({"items": [{"v": 1}]}),
    );
    assert_eq!(names(&found), ["items[]", "items[].v"]);
}

#[test]
fn a_pick_that_starts_at_the_first_alias_is_one_entry_holding_every_value_picked() {
    let found = row(
        "every items as x, last of x.subs as y",
        json!("y.w is 1"),
        json!({"items": [{"subs": [{"w": 1}, {"w": 2}]}, {"subs": [{"w": 3}]}]}),
    );
    let inputs = found["inputs"].as_array().unwrap();
    let picked: Vec<&Value> = inputs.iter().filter(|i| i["name"] == "x.subs[]").collect();
    assert_eq!(picked.len(), 1);
    assert_eq!(picked[0]["value"], json!([{"w": 2}, {"w": 3}]));
    assert_eq!(
        picked[0]["locations"],
        json!(["/things/0/items/0/subs/1", "/things/0/items/1/subs/0"])
    );
    assert!(!names(&found).iter().any(|n| n.starts_with("item ")));
}

#[test]
fn a_pick_that_finds_nothing_lists_the_list_it_looked_in_as_a_failure_of_its_own() {
    let found = row(
        "every items as x, last of x.subs as y",
        json!("y.w is 1"),
        json!({"items": [{"subs": [{"w": 1}]}, {"subs": []}]}),
    );
    assert_eq!(
        found["failed_items"][0]["failed_items"],
        json!([{"cause": "absent", "item": "x.subs", "path": "x.subs", "value": null, "locations": [], "ergo/said": "x.subs", "ergo/text": "x.subs is missing"}])
    );
    let past_the_end = row(
        "every items as x, item 2 of x.subs as y",
        json!("y.w is 1"),
        json!({"items": [{"subs": [{"w": 1}]}]}),
    );
    assert_eq!(
        past_the_end["failed_items"][0]["failed_items"][0]["item"],
        "x.subs"
    );
    assert_eq!(names(&past_the_end), ["items[]", "x.subs[]"]);
}

#[test]
fn a_pick_that_starts_at_another_list_still_names_the_item_where_it_is() {
    let found = row(
        "every items as x, last of ps as y",
        json!("y.w is 1"),
        json!({"items": [{"v": 1}], "ps": [{"w": 1}, {"w": 2}]}),
    );
    assert_eq!(names(&found), ["item 2 of ps", "items[]"]);
}

#[test]
fn an_empty_first_list_fails_as_the_second_items_pick_does_when_that_pick_fails() {
    let line = "every items as x, first of ps as y";
    let fails = |subject: Value, cause: &str| {
        let found = row(line, json!("y exists"), subject);
        assert_eq!(found["cause"], cause);
        assert_eq!(found["failed_items"], json!([]));
    };
    fails(json!({"items": []}), "absent");
    fails(json!({"items": [], "ps": null}), "null");
    fails(json!({"items": [], "ps": 5}), "unusable");
    fails(json!({"items": [], "ps": []}), "absent");
}

#[test]
fn an_empty_first_list_still_fails_as_value_when_the_second_pick_works() {
    let found = row(
        "every items as x, first of ps as y",
        json!("y exists"),
        json!({"items": [], "ps": [1]}),
    );
    assert_eq!(found["cause"], "value");
}

#[test]
fn an_empty_first_list_lists_the_items_a_second_pick_tied_on() {
    let found = row(
        "every items as x, first of ps sorted by t as y",
        json!("y exists"),
        json!({"items": [], "ps": [{"t": 1}, {"t": 1}]}),
    );
    assert_eq!(found["cause"], "ambiguous");
    assert_eq!(found["failed_items"].as_array().unwrap().len(), 2);
}

#[test]
fn a_first_pick_that_finds_nothing_keeps_its_own_cause_over_the_second_pick() {
    let found = row(
        "first of items as x, first of ps as y",
        json!("y exists"),
        json!({"items": [], "ps": 5}),
    );
    assert_eq!(found["cause"], "absent");
}

#[test]
fn a_params_path_named_by_an_alias_lists_the_part_before_the_name() {
    let found = row(
        "every ks as k",
        json!("$params.need named by k exists"),
        json!({"ks": ["b"]}),
    );
    assert_eq!(names(&found), ["$params.need", "ks[]"]);
}

#[test]
fn a_count_whose_list_does_not_start_at_an_alias_lists_that_list() {
    let found = row(
        "every cs as c",
        json!("count of ps whose n is c.a is at least 1"),
        json!({"cs": [{"a": 1}], "ps": [{"n": 1}]}),
    );
    assert_eq!(names(&found), ["cs[]", "ps[]"]);
}

#[test]
fn an_item_read_beside_a_param_keeps_its_alias() {
    let found = row(
        "every cs as c",
        json!("c.a is in $params.list"),
        json!({"cs": [{"a": "y"}]}),
    );
    assert_eq!(
        found["message"],
        "item 1 of cs: c.a is \"y\", and $params.list is [\"x\"]"
    );
}

#[test]
fn a_missing_param_in_an_inner_whose_is_named_once_with_no_item() {
    let found = row(
        "every ws as w",
        json!("every w.items whose lo is at least $params.p exists"),
        json!({"ws": [{"items": [{"hi": 2}, {"lo": 5}]}]}),
    );
    assert_eq!(
        found["message"],
        "$params.p is missing; item 1 of ws: item 1 of w.items: lo is missing"
    );
}

#[test]
fn a_sentence_root_that_cant_be_read_fails_once_before_any_item_on_an_empty_list() {
    for (subject, cause, message) in [
        (json!({"xs": []}), "absent", "z is missing"),
        (json!({"xs": [], "z": null}), "null", "z is null"),
        (
            json!({"xs": [], "z": "s"}),
            "unusable",
            "z is \"s\", which isn't a number",
        ),
        (
            json!({"xs": [{"v": 1}, {"v": 2}], "z": "s"}),
            "unusable",
            "z is \"s\", which isn't a number",
        ),
    ] {
        let found = row(
            "every xs, if any, as m",
            json!("m.v is at least z"),
            subject,
        );
        assert_eq!(found["cause"], cause);
        assert_eq!(found["message"], message);
    }
}

#[test]
fn a_sentence_root_that_cant_be_read_comes_before_an_empty_list_without_if_any() {
    let found = row(
        "every xs as m",
        json!("m.v is at least $params.missing"),
        json!({"xs": []}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(found["message"], "$params.missing is missing; xs is []");
}

#[test]
fn a_sentence_root_named_by_the_lines_alias_is_read_for_each_item() {
    let found = row(
        "every ks as k",
        json!("m named by k is 1"),
        json!({"ks": ["a", "b"], "m": {"a": 1}}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(found["message"], "item 2 of ks: m named by k is missing");
}

#[test]
fn a_param_key_that_isnt_text_names_the_value_before_it_but_not_an_item_that_isnt_an_object() {
    let found = row(
        "every ws as w",
        json!("w.k named by $params.need is 1"),
        json!({"ws": [{"k": 1}, 2]}),
    );
    assert_eq!(
        found["message"],
        "$params.need is {\"b\": 1}, which isn't text; item 1 of ws: w.k is 1, which isn't an object"
    );
}

#[test]
fn a_key_read_from_the_item_keeps_the_alias_and_names_an_item_that_isnt_an_object() {
    let found = row(
        "every ws as w",
        json!("w.k named by w is 1"),
        json!({"ws": [{"k": 1, "j": "k"}, 2]}),
    );
    assert_eq!(
        found["message"],
        "item 1 of ws: w is {\"j\": \"k\", \"k\": 1}, which isn't text; item 2 of ws: w is 2, which isn't text, and w is 2, which isn't an object"
    );
}

#[test]
fn an_item_that_lacks_the_field_is_still_an_object() {
    let found = row(
        "every ws as w, last of w.items as i",
        json!("i.k named by i is 1"),
        json!({"ws": [{"items": [{"a": 1}]}]}),
    );
    assert_eq!(
        found["message"],
        "item 1 of ws: item 1 of w.items: i is {\"a\": 1}, which isn't text"
    );
}

#[test]
fn a_failed_assertion_lists_the_alias_before_the_path_through_it() {
    let found = row(
        "every ts as ok",
        json!("every ok.fs.k is in ok"),
        json!({"ts": [{"fs": [{"k": 1}]}]}),
    );
    let names: Vec<&Value> = found["failed_items"][0]["failed_assertions"][0]["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|input| &input["name"])
        .collect();
    assert_eq!(names, [&json!("ok"), &json!("ok.fs[].k")]);
}

fn pr_row(
    has: Value,
    for_line: &str,
    assertions: Value,
    fields: Value,
    params: Value,
) -> (String, Value) {
    let mut subject = json!({"from": "prs", "identified_by": "id"});
    if !has.is_null() {
        subject["has"] = has;
    }
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"pr": subject},
        "requirements": {"r": {"subject": "pr", "checks": {"c": {"for": for_line, "assert": assertions}}}}
    });
    let mut pr = fields;
    pr["id"] = json!("p0");
    let report =
        crate::report::keeping_stash(|| crate::report(&json!({"prs": [pr]}), &policy, &params));
    let found = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap();
    (
        found["cause"].as_str().unwrap().to_string(),
        found["message"].clone(),
    )
}

#[test]
fn an_empty_part_is_walked_on_the_right_of_a_list_phrase_and_named_as_not_an_object_elsewhere() {
    for (assertion, cause, message) in [
        (
            "m.v is in pl.z",
            "value",
            "item 1 of xs: m.v is 1, and pl is []",
        ),
        (
            "m.v matches pl.z",
            "value",
            "item 1 of xs: m.v is 1, and pl is []",
        ),
        (
            "pl.z contains m.v",
            "unusable",
            "pl is [], which isn't an object",
        ),
        (
            "m.v is at least pl.z",
            "unusable",
            "pl is [], which isn't an object",
        ),
    ] {
        let found = pr_row(
            json!({"pl": "c"}),
            "every xs as m",
            json!(assertion),
            json!({"c": [], "xs": [{"v": 1}]}),
            json!({}),
        );
        assert_eq!(found, (cause.to_string(), json!(message)), "{assertion}");
    }
}

fn two_roots_rows(pos: Value, os: Value) -> Vec<(String, Value)> {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"pr": {"from": "prs", "identified_by": "id", "has": {"pos": "os"}}},
        "requirements": {"r": {"subject": "pr", "checks": {
            "every": "every rows whose v is in pos.name and whose v is in $params.os.name exists",
            "every_rev": "every rows whose v is in $params.os.name and whose v is in pos.name exists",
            "for_count": {"for": "every ms as m", "assert": "count of m.ws whose v is in pos.name and whose v is in $params.os.name is 1"}
        }}}
    });
    let input = json!({"prs": [{"id": "p0", "os": pos, "rows": [{"v": "bob"}], "ms": [{"ws": [{"v": "bob"}]}]}]});
    let report =
        crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({"os": os})));
    ["every", "every_rev", "for_count"]
        .iter()
        .map(|check| {
            let row = report["results"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["check"] == *check)
                .unwrap();
            (
                row["cause"].as_str().unwrap().to_string(),
                row["message"].clone(),
            )
        })
        .collect()
}

#[test]
fn two_roots_in_one_whose_are_named_worst_cause_first_and_then_by_name() {
    let kinds = "which isn't a list of one kind of value";
    let pos = format!("pos[].name is [\"bob\", 3], {kinds}");
    let params = format!("$params.os[].name is [\"bob\", 3], {kinds}");
    let missing = "item 2 of pos: name is missing";
    let mixed = json!([{"name": "bob"}, {"name": 3}]);
    let unusable = |text: String| ("unusable".to_string(), json!(text));
    assert_eq!(
        two_roots_rows(mixed.clone(), mixed.clone()),
        vec![
            unusable(format!("{params}; {pos}")),
            unusable(format!("{params}; {pos}")),
            unusable(format!("{params}; {pos}")),
        ]
    );
    assert_eq!(
        two_roots_rows(json!([{"name": "bob"}, {}]), mixed),
        vec![
            unusable(format!("{params}; {missing}")),
            unusable(format!("{params}; {missing}")),
            unusable(format!("{params}; {missing}")),
        ]
    );
}

#[test]
fn a_part_that_is_a_list_of_objects_is_walked_on_the_right_of_a_list_phrase_but_not_before_contains()
 {
    for (assertion, cause, message) in [
        ("m.v is in pl.z", "satisfied", Value::Null),
        (
            "pl.z contains m.v",
            "unusable",
            json!("pl is [{\"z\": 1}], which isn't an object"),
        ),
        (
            "m.v matches pl.z",
            "unusable",
            json!(
                "pl[].z is [1], which isn't a list of patterns; item 1 of xs: m.v is 1, which isn't text"
            ),
        ),
    ] {
        let found = pr_row(
            json!({"pl": "c"}),
            "every xs as m",
            json!(assertion),
            json!({"c": [{"z": 1}], "xs": [{"v": 1}]}),
            json!({}),
        );
        assert_eq!(found, (cause.to_string(), message), "{assertion}");
    }
}

#[test]
fn a_part_that_is_text_or_null_on_the_right_of_a_list_phrase_says_so() {
    for (part, cause, message) in [
        (json!("s"), "unusable", "pl is \"s\", which isn't an object"),
        (json!(null), "null", "pl is null"),
    ] {
        let found = pr_row(
            json!({"pl": "c"}),
            "every xs as m",
            json!("m.v is in pl.z"),
            json!({"c": part, "xs": [{"v": 1}]}),
            json!({}),
        );
        assert_eq!(found, (cause.to_string(), json!(message)));
    }
}

#[test]
fn a_part_that_is_an_object_with_a_list_still_works_on_the_right_of_a_list_phrase() {
    let (cause, _) = pr_row(
        json!({"pl": "c"}),
        "every xs as m",
        json!("m.v is in pl.z"),
        json!({"c": {"z": [1]}, "xs": [{"v": 1}]}),
        json!({}),
    );
    assert_eq!(cause, "satisfied");
}

#[test]
fn a_walk_through_a_field_of_the_subject_or_the_item_is_still_read_on_the_right_of_a_list_phrase() {
    let fields = json!({"ws": [{"z": 1}], "xs": [{"v": 1, "ws": [{"z": 1}]}]});
    for assertion in ["m.v is in ws.z", "m.v is in m.ws.z", "m.v is in .ws.z"] {
        let (cause, _) = pr_row(
            json!(null),
            "every xs as m",
            json!(assertion),
            fields.clone(),
            json!({}),
        );
        assert_eq!(cause, "satisfied", "{assertion}");
    }
}

#[test]
fn params_that_are_not_an_object_make_a_for_line_unusable_even_when_its_items_are_not_objects() {
    for params in [json!([]), json!(3), json!("s"), json!(true)] {
        for (for_line, assertion) in [
            ("every xs as m", "m.v is at least 1"),
            ("every xs as m", "m.v is at least $params.n"),
            ("some xs as m", "m.v is 1"),
            (
                "every xs whose k is 1 and whose v is in $params.l as m",
                "m.v is 1",
            ),
        ] {
            for xs in [json!(["s", {"v": "x"}]), json!([null])] {
                let (cause, _) = pr_row(
                    json!(null),
                    for_line,
                    json!(assertion),
                    json!({"xs": xs}),
                    params.clone(),
                );
                assert_eq!(cause, "unusable", "{params} {for_line} {assertion} {xs}");
            }
        }
    }
}

#[test]
fn params_that_are_not_an_object_leave_the_items_messages_of_a_for_line_that_does_not_read_them() {
    let (cause, message) = pr_row(
        json!(null),
        "every xs as m",
        json!("m.v is at least 1"),
        json!({"xs": ["s", {"v": "x"}]}),
        json!(3),
    );
    assert_eq!(cause, "unusable");
    assert_eq!(
        message,
        "item 1 of xs is \"s\", which isn't an object; item 2 of xs: m.v is \"x\", which isn't a number"
    );
    let (_, message) = pr_row(
        json!(null),
        "every xs as m",
        json!("m.v is at least $params.n"),
        json!({"xs": [null, "s"]}),
        json!(3),
    );
    assert_eq!(message, "$params is 3, which isn't an object");
}

#[test]
fn missing_or_empty_params_leave_items_that_are_not_objects_as_not_an_object() {
    for params in [json!(null), json!({})] {
        let (cause, _) = pr_row(
            json!(null),
            "every xs as m",
            json!("m.v is at least 1"),
            json!({"xs": ["s", {"v": "x"}]}),
            params,
        );
        assert_eq!(cause, "not_an_object");
    }
}

#[test]
fn a_null_item_under_a_named_by_key_says_it_is_null_once_beside_the_item_that_is_not_text() {
    for for_line in ["every xs as m", "every xs, if any, as m"] {
        let (cause, message) = pr_row(
            json!(null),
            for_line,
            json!("m.k named by m is 1"),
            json!({"xs": [null, {"k": "a"}]}),
            json!({}),
        );
        assert_eq!(cause, "unusable");
        assert_eq!(
            message,
            "item 1 of xs: m is null; item 2 of xs: m is {\"k\": \"a\"}, which isn't text"
        );
    }
    let (_, message) = pr_row(
        json!(null),
        "every xs as m",
        json!(["m is $params.l", "m.v named by m is 1"]),
        json!({"xs": [null, {"k": "a"}]}),
        json!({}),
    );
    assert_eq!(
        message,
        "$params.l is missing; item 1 of xs: m is null; item 2 of xs: m is {\"k\": \"a\"}, which isn't text"
    );
}

const TIED: &str = "item 1 of xs: item 1 and item 2 of xs tie on v; item 2 of xs: item 1 and item 2 of xs tie on v";
const TIE_LINE: &str = "every xs as p, first of xs whose k is p.k sorted by v as m";

#[test]
fn params_that_are_not_an_object_leave_a_tie_ambiguous_when_the_check_does_not_read_them() {
    for params in [
        json!(3),
        json!([]),
        json!("s"),
        json!(true),
        json!({}),
        json!(null),
    ] {
        let (cause, message) = pr_row(
            json!(null),
            TIE_LINE,
            json!("m.v is 1"),
            json!({"xs": [{"k": "a", "v": 1}, {"k": "a", "v": 1}]}),
            params,
        );
        assert_eq!(cause, "ambiguous");
        assert_eq!(message, TIED);
    }
}

#[test]
fn params_that_are_not_an_object_are_named_before_a_tie_when_the_check_reads_them() {
    for (params, said) in [
        (json!(3), "$params is 3, which isn't an object"),
        (json!([]), "$params is [], which isn't an object"),
        (json!("s"), "$params is \"s\", which isn't an object"),
        (json!(true), "$params is true, which isn't an object"),
        (json!({}), "$params.n is missing"),
        (json!(null), "$params.n is missing"),
    ] {
        let (cause, message) = pr_row(
            json!(null),
            TIE_LINE,
            json!("m.v is at least $params.n"),
            json!({"xs": [{"k": "a", "v": 1}, {"k": "a", "v": 1}]}),
            params,
        );
        assert_eq!(cause, "ambiguous");
        assert_eq!(message, format!("{said}; {TIED}"));
    }
}

#[test]
fn params_that_are_not_an_object_still_fail_a_check_without_a_tie_as_unusable() {
    for params in [json!(3), json!([]), json!("s"), json!(true)] {
        for assertion in ["m.v is at least 1", "m.v is at least $params.n"] {
            let (cause, _) = pr_row(
                json!(null),
                "every xs as m",
                json!(assertion),
                json!({"xs": ["s", null]}),
                params.clone(),
            );
            assert_eq!(cause, "unusable");
        }
    }
}

#[test]
fn a_part_that_holds_a_list_is_walked_by_a_count_of_whose_under_a_for_line() {
    let xs = json!([{"v": 1, "ys": [{"v": 1}]}]);
    for (part, assertion, cause) in [
        (json!([]), "count of xs whose v is in pl.z is 0", "value"),
        (json!([]), "count of m.ys whose v is in pl.z is 0", "value"),
        (
            json!([{"z": 1}]),
            "count of xs whose v is in pl.z is 0",
            "value",
        ),
        (
            json!([{"z": 1}]),
            "count of m.ys whose v is in pl.z is 0",
            "value",
        ),
        (
            json!([{"z": 1}]),
            "count of xs whose v is in pl.z is at least 0",
            "satisfied",
        ),
    ] {
        let (found, _) = pr_row(
            json!({"pl": "c"}),
            "every xs as m",
            json!(assertion),
            json!({"c": part, "xs": xs}),
            json!({}),
        );
        assert_eq!(found, cause, "{assertion}");
    }
}

#[test]
fn a_part_that_is_text_null_missing_or_an_object_with_a_list_is_read_as_before_in_a_count_of_whose()
{
    let xs = json!([{"v": 1}]);
    for (fields, cause, said) in [
        (
            json!({"c": "s", "xs": xs}),
            "unusable",
            "pl is \"s\", which isn't an object",
        ),
        (json!({"c": null, "xs": xs}), "null", "pl is null"),
        (json!({"xs": xs}), "absent", "pl.z is missing"),
        (
            json!({"c": {"z": [1]}, "xs": xs}),
            "value",
            "count of xs whose v is in pl.z is 1",
        ),
        (json!({"c": {"z": [2]}, "xs": xs}), "satisfied", ""),
    ] {
        let (found, message) = pr_row(
            json!({"pl": "c"}),
            "every xs as m",
            json!("count of xs whose v is in pl.z is 0"),
            fields,
            json!({}),
        );
        assert_eq!(found, cause);
        assert_eq!(message.as_str().unwrap_or(""), said);
    }
}

#[test]
fn a_count_of_member_of_a_part_in_the_lines_own_whose_counts_the_members_of_the_object() {
    for (xs, cause) in [
        (json!([{"n": 5}, {"n": 1}]), "satisfied"),
        (json!([{"n": 1}]), "value"),
    ] {
        let (found, message) = pr_row(
            json!({"pm": "deep.ms"}),
            "every xs whose n is at least count of member of pm as x",
            json!("x.n exists"),
            json!({"xs": xs, "deep": {"ms": {"a": 1, "b": 2}}}),
            json!({}),
        );
        assert_eq!(found, cause, "{message}");
    }
}

#[test]
fn an_items_own_problem_is_said_after_a_tally_root_of_the_lines_own_whose_that_cant_be_read() {
    for root in ["$params.ms", "$params.m named by $params.k"] {
        let (found, message) = pr_row(
            Value::Null,
            &format!("every xs whose n is at least count of member of {root}, if any, as x"),
            json!("x.n exists"),
            json!({"xs": [{"n": 5}, {"n": "x"}]}),
            json!({"ms": "s", "m": {"a": "s"}, "k": "a"}),
        );
        assert_eq!(
            (found.as_str(), message),
            (
                "unusable",
                json!(format!(
                    "{root} is \"s\", which isn't an object; item 2 of xs: n is \"x\", which isn't a number"
                ))
            ),
        );
    }
}

#[test]
fn a_tally_of_a_root_named_by_a_key_in_the_lines_own_whose_is_said_once_and_under_no_item() {
    for xs in [json!([]), json!([{"n": 5}, {"n": 1}])] {
        let (found, message) = pr_row(
            Value::Null,
            "every xs whose n is at least count of member of $params.m named by $params.k, if any, as x",
            json!("x.n exists"),
            json!({"xs": xs}),
            json!({"m": {"a": "s"}, "k": "a"}),
        );
        assert_eq!(
            (found.as_str(), message),
            (
                "unusable",
                json!("$params.m named by $params.k is \"s\", which isn't an object")
            ),
            "{xs}"
        );
    }
}

#[test]
fn a_tally_of_a_root_in_the_lines_own_whose_is_said_once_before_any_item_even_on_an_empty_list() {
    for (tally, ms, said) in [
        (
            "count of member of",
            json!("s"),
            "$params.ms is \"s\", which isn't an object",
        ),
        (
            "1 plus count of member of",
            json!("s"),
            "$params.ms is \"s\", which isn't an object",
        ),
        ("1 plus count of member of", json!({"a": 1}), ""),
        (
            "count of member of",
            json!([{"v": 1}]),
            "$params.ms is [{\"v\": 1}], which isn't an object",
        ),
        (
            "sum of member of",
            json!(false),
            "$params.ms is false, which isn't an object",
        ),
        (
            "count of",
            json!("s"),
            "$params.ms is \"s\", which isn't a list or an object",
        ),
        (
            "count of",
            json!({"a": 1}),
            "$params.ms is {\"a\": 1}, which isn't a list",
        ),
        ("count of member of", json!({"a": 1}), ""),
        ("count of", json!([1]), ""),
    ] {
        for xs in [json!([]), json!([{"n": 5}])] {
            let line = format!("every xs whose n is at least {tally} $params.ms, if any, as x");
            assert_eq!(
                for_roots(&line, &["x.n exists"], json!({"xs": xs}), json!({"ms": ms})),
                said,
                "{line} {ms} {xs}"
            );
        }
    }
}

fn for_roots(for_line: &str, assertions: &[&str], subject: Value, params: Value) -> String {
    let clauses = for_root_clauses(for_line, assertions, subject, params);
    crate::ops::clause::text(&crate::ops::clause::shown(&clauses))
}

fn for_root_clauses(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
) -> Vec<crate::ops::clause::Clause> {
    on_line(for_line, assertions, subject, params, |line, ctx| {
        line.root_clauses(ctx)
    })
}

fn for_assertion_roots(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
    idx: usize,
) -> String {
    on_line(for_line, assertions, subject, params, |line, ctx| {
        crate::ops::clause::text(&crate::ops::clause::shown(&line.assertion_roots(idx, ctx)))
    })
}

fn on_line<T>(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
    with: impl FnOnce(&super::For, &crate::path::Ctx) -> T,
) -> T {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let parsed: Vec<_> = assertions
        .iter()
        .flat_map(|assertion| {
            ergo_policy_sentences::parse_check(assertion)
                .unwrap()
                .assertions
        })
        .collect();
    let places: Vec<String> = assertions.iter().map(|_| "p".to_string()).collect();
    let checked = super::lower_for(&line, &parsed, &places, &crate::lower::Scope::new()).unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("{for_line} is not a for line");
    };
    let input = json!({"things": [subject]});
    let ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    with(&line, &ctx)
}

#[test]
fn each_sentence_that_reads_a_root_gives_it() {
    let roots = |idx| {
        for_assertion_roots(
            "every xs as x",
            &["x.v is at least $params.min", "x.w is at least $params.min"],
            json!({"xs": [{"v": 1}, {}]}),
            json!({"min": "s"}),
            idx,
        )
    };
    assert_eq!(roots(0), "$params.min is \"s\", which isn't a number");
    assert_eq!(roots(1), "$params.min is \"s\", which isn't a number");
}

#[test]
fn a_sentence_gives_only_the_roots_it_reads() {
    let roots = |idx| {
        for_assertion_roots(
            "every xs as x",
            &[
                "x.v is at least $params.a",
                "x.w is at least $params.b",
                "x.u is 1",
            ],
            json!({"xs": [{}]}),
            json!({"a": "s"}),
            idx,
        )
    };
    assert_eq!(roots(0), "$params.a is \"s\", which isn't a number");
    assert_eq!(roots(1), "$params.b is missing");
    assert_eq!(roots(2), "");
}

#[test]
fn a_field_of_the_subject_after_contains_ignoring_case_that_isnt_text_is_a_root_said_whatever_the_list_holds()
 {
    for assertion in [
        "p.f contains r ignoring case",
        "p.f does not contain r ignoring case",
    ] {
        for prs in [json!([]), json!([{"f": "a"}])] {
            assert_eq!(
                for_roots(
                    "every prs, if any, as p",
                    &[assertion],
                    json!({"prs": prs, "r": 3}),
                    json!({}),
                ),
                "r is 3, which isn't text",
                "{assertion} {prs}"
            );
        }
        assert_eq!(
            for_roots(
                "every prs, if any, as p",
                &[assertion],
                json!({"prs": [], "r": "a"}),
                json!({}),
            ),
            "",
            "{assertion}"
        );
    }
    assert_eq!(
        for_roots(
            "every prs, if any, as p",
            &["p.f contains r"],
            json!({"prs": [], "r": 3}),
            json!({}),
        ),
        ""
    );
}

#[test]
fn a_root_after_contains_ignoring_case_that_isnt_text_beside_a_list_that_cant_be_read_fails_as_the_worst_of_both()
 {
    for assertion in [
        "p.f contains r ignoring case",
        "p.f does not contain r ignoring case",
    ] {
        for prs in [None, Some(Value::Null), Some(json!(4))] {
            let mut subject = json!({"r": 3});
            if let Some(prs) = &prs {
                subject["prs"] = prs.clone();
            }
            let row = row("every prs as p", json!([assertion]), subject);
            assert_eq!(row["cause"], json!("unusable"), "{assertion} {prs:?}");
            assert!(
                row["message"]
                    .as_str()
                    .is_some_and(|said| said.starts_with("r is 3, which isn't text; prs is ")),
                "{assertion} {prs:?} {}",
                row["message"]
            );
        }
    }
}

#[test]
fn a_ref_after_contains_ignoring_case_or_a_piece_of_followed_by_that_isnt_text_is_a_root_said_whatever_the_list_holds()
 {
    for (assertion, said) in [
        (
            "p.f contains $params.r ignoring case",
            "$params.r is 3, which isn't text",
        ),
        (
            "p.f does not contain $params.r ignoring case",
            "$params.r is 3, which isn't text",
        ),
        (
            "p.f contains \"a\" followed by $params.r ignoring case",
            "$params.r is 3, which isn't text",
        ),
        (
            "p.f does not contain \"a\" followed by r ignoring case",
            "r is 3, which isn't text",
        ),
        (
            "p.f starts with \"a\" followed by $params.r ignoring case",
            "$params.r is 3, which isn't text",
        ),
        (
            "p.f starts with \"a\" followed by $params.r",
            "$params.r is 3, which isn't text",
        ),
        ("p.f is \"a\" followed by r", "r is 3, which isn't text"),
        (
            "p.f contains \"a\" followed by $params.r",
            "$params.r is 3, which isn't text",
        ),
    ] {
        for prs in [json!([]), json!([{"f": "a"}])] {
            assert_eq!(
                for_roots(
                    "every prs, if any, as p",
                    &[assertion],
                    json!({"prs": prs, "r": 3}),
                    json!({"r": 3}),
                ),
                said,
                "{assertion} {prs}"
            );
        }
        assert_eq!(
            for_roots(
                "every prs, if any, as p",
                &[assertion],
                json!({"prs": [], "r": "a"}),
                json!({"r": "a"}),
            ),
            "",
            "{assertion}"
        );
    }
}

#[test]
fn root_clauses_say_each_sentences_roots_in_turn() {
    assert_eq!(
        for_roots(
            "every xs as x",
            &["x.v is at least $params.b", "x.w is at least $params.a"],
            json!({"xs": [{"v": 1, "w": 1}]}),
            json!({"a": "s"}),
        ),
        "$params.b is missing; $params.a is \"s\", which isn't a number"
    );
}

#[test]
fn root_clauses_say_the_lines_whose_roots_first() {
    assert_eq!(
        for_roots(
            "every xs whose v is at least $params.min as x",
            &["x.w is at least $params.a"],
            json!({"xs": [{"v": 1, "w": 1}]}),
            json!({"a": "s"}),
        ),
        "$params.min is missing; $params.a is \"s\", which isn't a number"
    );
}

#[test]
fn the_lists_unreadable_key_comes_before_the_roots_of_the_sentences() {
    assert_eq!(
        for_roots(
            "every xs named by $params.k as x",
            &["x.w is at least $params.a"],
            json!({"xs": [{"w": 1}]}),
            json!({"a": "s"}),
        ),
        "$params.k is missing; $params.a is \"s\", which isn't a number"
    );
}

#[test]
fn a_root_whose_value_holds_a_semicolon_is_one_clause() {
    let line = ergo_policy_sentences::parse_for("every xs as x").unwrap();
    let tree = ergo_policy_sentences::parse_check("x.v is at least $params.min").unwrap();
    let crate::ops::Check::For(line) = super::lower_for(
        &line,
        &tree.assertions,
        &["p".to_string()],
        &crate::lower::Scope::new(),
    )
    .unwrap() else {
        panic!("not a for line");
    };
    let input = json!({"things": [{"xs": [{"v": "a; b"}]}]});
    let params = json!({"min": "s; t"});
    let ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    let clauses = crate::ops::clause::shown(&line.root_clauses(&ctx));
    assert_eq!(clauses.len(), 1);
    assert_eq!(
        clauses[0].text,
        "$params.min is \"s; t\", which isn't a number"
    );
}

#[test]
fn root_clauses_give_the_roots_the_row_says_today() {
    for (for_line, assertions, subject, params) in [
        (
            "every xs as x",
            vec!["x.v is at least $params.b"],
            json!({"xs": [{"v": 1}]}),
            json!({}),
        ),
        (
            "every xs whose v is at least $params.min as x",
            vec!["x.w is at least $params.a"],
            json!({"xs": [{"v": 1, "w": 1}]}),
            json!({"a": "s"}),
        ),
    ] {
        let roots = for_roots(for_line, &assertions, subject.clone(), params.clone());
        let message = for_row_message(for_line, assertions[0], subject, params);
        assert!(!roots.is_empty(), "{for_line}: no roots");
        assert!(
            message.starts_with(&roots),
            "{for_line}: {message} does not start with {roots}"
        );
    }
}

fn item_clauses(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
    item: usize,
    sentence: usize,
) -> (crate::cause::Cause, Vec<crate::ops::clause::Clause>) {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let parsed: Vec<_> = assertions
        .iter()
        .flat_map(|assertion| {
            ergo_policy_sentences::parse_check(assertion)
                .unwrap()
                .assertions
        })
        .collect();
    let places: Vec<String> = assertions.iter().map(|_| "p".to_string()).collect();
    let checked = super::lower_for(&line, &parsed, &places, &crate::lower::Scope::new()).unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("{for_line} is not a for line");
    };
    let input = json!({"things": [subject]});
    let list = crate::name::name(&line.items[0].path);
    let mut ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    ctx.aliases.insert(
        line.items[0].alias.clone(),
        crate::path::Located {
            value: &input["things"][0][&list][item],
            location: crate::path::Location::input_root()
                .key("things")
                .index(0)
                .key(&list)
                .index(item as u64),
        },
    );
    line.sentence_clauses(sentence, &ctx)
}

fn item_text(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
    item: usize,
    sentence: usize,
) -> String {
    let (_, clauses) = item_clauses(for_line, assertions, subject, params, item, sentence);
    crate::ops::clause::text(&clauses)
}

#[test]
fn a_sentence_says_its_own_read_without_the_root() {
    let subject = json!({"xs": [{"v": "a"}, {}]});
    let params = json!({"min": "s"});
    let said = |item| {
        item_text(
            "every xs as x",
            &["x.v is at least $params.min"],
            subject.clone(),
            params.clone(),
            item,
            0,
        )
    };
    assert_eq!(said(0), "x.v is \"a\", which isn't a number");
    assert_eq!(said(1), "x.v is missing");
}

#[test]
fn a_sentence_keeps_a_value_that_holds_a_semicolon_whole() {
    let (_, clauses) = item_clauses(
        "every xs as x",
        &["x.v is at least $params.min"],
        json!({"xs": [{"v": "a; b"}, {}]}),
        json!({"min": "s; t"}),
        0,
        0,
    );
    let texts: Vec<&str> = clauses.iter().map(|clause| clause.text.as_str()).collect();
    assert_eq!(texts, ["x.v is \"a; b\", which isn't a number"]);
}

#[test]
fn a_count_under_the_line_gives_its_items_as_clauses() {
    let (_, clauses) = item_clauses(
        "every gs as g",
        &["count of g.es whose v is at least $params.min is 0"],
        json!({"gs": [{"es": [{}, {}]}, {"es": [{}, {"v": 2}]}]}),
        json!({"min": "s"}),
        0,
        0,
    );
    let items: Vec<(crate::ops::clause::Kind, &str)> = clauses
        .iter()
        .map(|clause| (clause.kind, clause.name.as_str()))
        .collect();
    assert_eq!(
        items,
        [
            (crate::ops::clause::Kind::Item, "item 1 of g.es"),
            (crate::ops::clause::Kind::Item, "item 2 of g.es"),
        ]
    );
    assert_eq!(
        crate::ops::clause::text(&clauses),
        "item 1 of g.es: v is missing; item 2 of g.es: v is missing"
    );
}

#[test]
fn a_sum_under_the_line_gives_its_items_as_clauses() {
    let subject = json!({"gs": [{"rs": [{"n": "a"}, {}]}, {"rs": [{"n": null}]}]});
    let said = |item| {
        item_text(
            "every gs as g",
            &["sum of g.rs.n is 3"],
            subject.clone(),
            json!({}),
            item,
            0,
        )
    };
    assert_eq!(
        said(0),
        "item 1 of g.rs: n is \"a\", which isn't a number; item 2 of g.rs: n is missing"
    );
    assert_eq!(said(1), "item 1 of g.rs: n is null");
}

#[test]
fn a_key_from_params_is_left_out_of_the_items_of_a_count_under_the_line() {
    assert_eq!(
        item_text(
            "every gs as g",
            &["count of g.es.v that is m named by $params.k is 0"],
            json!({"gs": [{"es": [{"v": {}}]}, {"es": [{"v": {}}]}]}),
            json!({}),
            0,
            0,
        ),
        "item 1 of g.es: v: m is missing"
    );
}

#[test]
fn two_sentences_walking_one_list_give_their_own_items_as_clauses() {
    let assertions = ["every x.ys.n is 1", "every x.ys.m is 1"];
    let subject = json!({"xs": [{"ys": [{"n": 1, "m": 2}, {"m": 1}]}]});
    let said = |sentence| {
        item_text(
            "every xs as x",
            &assertions,
            subject.clone(),
            json!({}),
            0,
            sentence,
        )
    };
    assert_eq!(said(0), "item 2 of x.ys: n is missing");
    assert_eq!(said(1), "item 1 of x.ys: m is 2");
}

#[test]
fn a_sentence_whose_only_problems_are_roots_says_nothing_for_the_item() {
    let assertions = [
        "x.v is at least $params.a",
        "x.v is at most $params.b",
        "x.w is $params.c",
        "x.u is in $params.d",
    ];
    for sentence in 0..assertions.len() {
        let (cause, clauses) = item_clauses(
            "every xs as x",
            &assertions,
            json!({"xs": [{"v": 1, "w": 1, "u": 1}]}),
            json!({}),
            0,
            sentence,
        );
        assert_eq!(
            cause,
            crate::cause::Cause::Absent,
            "{}",
            assertions[sentence]
        );
        assert!(clauses.is_empty(), "{}: {clauses:?}", assertions[sentence]);
    }
}

#[test]
fn a_sentence_says_what_it_says_as_a_check_of_its_own() {
    let subject = json!({"xs": [{"v": 2, "es": [{"v": 2}, {}, {"v": 1}]}]});
    for assertion in [
        "x.v is 1",
        "count of x.es whose v is 1 is 3",
        "sum of x.es.v is 1",
        "every x.es.v is 1",
    ] {
        let line = ergo_policy_sentences::parse_for("every xs as x").unwrap();
        let tree = ergo_policy_sentences::parse_check(assertion).unwrap();
        let crate::ops::Check::For(line) = super::lower_for(
            &line,
            &tree.assertions,
            &["p".to_string()],
            &crate::lower::Scope::new(),
        )
        .unwrap() else {
            panic!("not a for line");
        };
        let input = json!({"things": [subject.clone()]});
        let params = json!({});
        let mut ctx = crate::path::Ctx {
            label: None,
            item_by_item: false,
            subject: crate::path::Located {
                value: &input["things"][0],
                location: crate::path::Location::input_root().key("things").index(0),
            },
            input: &input,
            params: Some(&params),
            aliases: std::collections::BTreeMap::new(),
        };
        ctx.aliases.insert(
            "x".to_string(),
            crate::path::Located {
                value: &input["things"][0]["xs"][0],
                location: crate::path::Location::input_root()
                    .key("things")
                    .index(0)
                    .key("xs")
                    .index(0),
            },
        );
        let check = &line.sentences[0].check;
        let ran = crate::ops::run_full(check, &ctx);
        let own = match &ran.parts {
            Some(parts) if !parts.is_empty() => {
                crate::ops::clause::text(&crate::ops::clause::shown(parts))
            }
            _ => crate::ops::message::said_text(&crate::ops::message::row_said(
                check,
                &ctx,
                &ran.verdict,
            )),
        };
        let (cause, clauses) = line.sentence_clauses(0, &ctx);
        assert_eq!(cause, ran.verdict.cause, "{assertion}");
        assert_eq!(crate::ops::clause::text(&clauses), own, "{assertion}");
    }
}

#[test]
fn a_sentence_says_the_value_before_a_key_it_cant_read_after_leaving_out_the_key() {
    let subject = json!({"xs": [{"m": 3}, {"m": {}}]});
    let said = |item| {
        let (cause, clauses) = item_clauses(
            "every xs as x",
            &["x.m named by $params.k is 1"],
            subject.clone(),
            json!({}),
            item,
            0,
        );
        (cause, crate::ops::clause::text(&clauses))
    };
    assert_eq!(
        said(0),
        (
            crate::cause::Cause::Unusable,
            "x.m is 3, which isn't an object".to_string()
        )
    );
    assert_eq!(said(1), (crate::cause::Cause::Absent, String::new()));
}

#[test]
fn each_root_of_one_sentence_keeps_its_own_cause() {
    assert_eq!(
        for_roots(
            "every xs as x",
            &["$params.a is at least $params.b"],
            json!({"xs": [{}]}),
            json!({"b": "s"}),
        ),
        "$params.b is \"s\", which isn't a number; $params.a is missing"
    );
}

#[test]
fn a_sentence_says_an_item_once_when_two_of_its_whose_clauses_cant_read_it() {
    assert_eq!(
        item_text(
            "every xs as x",
            &["count of x.es whose v is at least $params.a and whose v is at most $params.b is 0"],
            json!({"xs": [{"es": [{"v": 1}, {}]}]}),
            json!({"a": "s"}),
            0,
            0,
        ),
        "item 2 of x.es: v is missing"
    );
}

fn for_line_cases() -> Vec<(String, Value, Value, Value)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut topics: Vec<std::path::PathBuf> = std::fs::read_dir(root.join("../../spec/cases"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir())
        .collect();
    topics.sort();
    let mut out = Vec::new();
    for topic in topics {
        let name = topic.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(topic.join("cases.json"))
            .unwrap()
            .replace("{{spec}}", SPEC);
        let groups: Value = serde_json::from_str(&text).unwrap();
        for group in groups.as_array().unwrap() {
            if !group["policy"].to_string().contains("\"for\"") {
                continue;
            }
            for case in group["cases"].as_array().unwrap() {
                let id = format!(
                    "{name} / {} / {}",
                    group["description"].as_str().unwrap(),
                    case["description"].as_str().unwrap()
                );
                let params = group.get("params").cloned().unwrap_or_else(|| json!({}));
                out.push((id, case["input"].clone(), group["policy"].clone(), params));
            }
        }
    }
    out
}

const OTHER_SUBJECTS_CAUSE: &str = "the tree gives item 1 of ys its own cause, absent, as for.try says, in a subject where neither engine gives it an entry, and this test compares it with the entries of the same name in the case's other subjects, which are unusable and null";

const SAID_NOWHERE: &str = "the row fails from something it says nowhere, a subject that isn't an object or an item of the first list that picks nothing, as for.pick says, so no clause of the tree carries that cause, and the row takes that cause from the line";

const ROWS_THE_CLAUSES_DONT_SAY_YET: &[(&str, usize, &str)] = &[
    (
        "for / a for line on a subject that isn't an object / fails as not_an_object when the first path starts at the subject",
        1,
        SAID_NOWHERE,
    ),
    (
        "for / a for line on a subject that isn't an object names the subject / the message names thing, never the subject",
        1,
        SAID_NOWHERE,
    ),
    (
        "for / a for line walks a subject that is a list / an empty list fails as value, and a null subject as not_an_object",
        2,
        SAID_NOWHERE,
    ),
    (
        "for / a for line walks a subject that is a list / an empty list fails as value, and a null subject as not_an_object",
        5,
        SAID_NOWHERE,
    ),
    (
        "for / a for line walks a subject that is a list / an empty list fails as value, and a null subject as not_an_object",
        6,
        SAID_NOWHERE,
    ),
    (
        "for / a for line walks a subject that is a list / an empty list fails as value, and a null subject as not_an_object",
        7,
        SAID_NOWHERE,
    ),
    (
        "for / a for line walks a subject that is a list / an empty list fails as value, and a null subject as not_an_object",
        8,
        SAID_NOWHERE,
    ),
    (
        "for / a for line walks a subject that is a list / every and some walk the stages, and an item with a position fails as not_an_object",
        2,
        SAID_NOWHERE,
    ),
    (
        "for / a for line whose item path is the subject's own name walks a subject that is a list, and fails one that isn't an object / a text subject is not an object",
        1,
        SAID_NOWHERE,
    ),
    (
        "for / a second for item picking after the first alias lists nothing when it picks nothing / a first item that fails its check is listed and one that matches nothing is not",
        1,
        SAID_NOWHERE,
    ),
    (
        "messages / a root that reads the alias of the first item of a for line, in the second item / fails before any item of the second list, naming each first item, on an empty list too",
        5,
        OTHER_SUBJECTS_CAUSE,
    ),
];

fn item_entries(failures: &Value, out: &mut Vec<(String, String)>) {
    for failure in failures.as_array().into_iter().flatten() {
        if failure["kind"] == "item" {
            out.push((
                failure["name"].as_str().unwrap_or("").to_string(),
                failure["cause"].as_str().unwrap_or("").to_string(),
            ));
        }
        item_entries(&failure["failures"], out);
    }
}

fn item_causes(clauses: &[crate::ops::clause::Clause], out: &mut Vec<(String, String)>) {
    for clause in clauses {
        if clause.kind == crate::ops::clause::Kind::Item {
            out.push((clause.name.clone(), clause.cause.name().to_string()));
        }
        item_causes(&clause.said, out);
    }
}

fn tree_causes(clauses: &[crate::ops::clause::Clause]) -> Vec<crate::cause::Cause> {
    clauses
        .iter()
        .flat_map(|clause| std::iter::once(clause.cause).chain(tree_causes(&clause.said)))
        .collect()
}

#[test]
fn the_clauses_of_every_for_row_say_what_the_row_and_its_entries_say_today() {
    let mut differ: Vec<String> = Vec::new();
    let mut compared = 0;
    let mut listed: Vec<(&str, usize)> = Vec::new();
    for (id, input, policy, params) in for_line_cases() {
        super::RAN.with(|ran| ran.borrow_mut().clear());
        let report = crate::report(&input, &policy, &params);
        let mut entries: Vec<(String, String)> = Vec::new();
        for result in report["results"].as_array().into_iter().flatten() {
            item_entries(&result["failures"], &mut entries);
        }
        for (at, (cause, message, clauses)) in
            super::RAN.with(|ran| ran.take()).into_iter().enumerate()
        {
            let row = at + 1;
            let message = message.unwrap_or_default();
            let shown = crate::ops::clause::shown(&clauses);
            let said = crate::ops::clause::text(&shown);
            let mut causes: Vec<(String, String)> = Vec::new();
            item_causes(&shown, &mut causes);
            let mut wrong: Vec<String> = causes
                .iter()
                .filter(|(name, cause)| {
                    let same: Vec<&String> = entries
                        .iter()
                        .filter(|(entry, _)| entry == name)
                        .map(|(_, cause)| cause)
                        .collect();
                    !same.is_empty() && !same.contains(&cause)
                })
                .map(|(name, cause)| format!("{name} is {cause}"))
                .collect();
            let worst = crate::cause::Cause::worst(tree_causes(&clauses))
                .unwrap_or(crate::cause::Cause::Satisfied);
            if worst != cause {
                wrong.push(format!(
                    "the clauses fail as {} and the row as {}",
                    worst.name(),
                    cause.name()
                ));
            }
            if said == message && wrong.is_empty() {
                if cause != crate::cause::Cause::Satisfied {
                    compared += 1;
                }
                continue;
            }
            match ROWS_THE_CLAUSES_DONT_SAY_YET
                .iter()
                .find(|(listed, listed_row, _)| *listed == id && *listed_row == row)
            {
                Some((listed_id, listed_row, _)) => listed.push((*listed_id, *listed_row)),
                None => differ.push(format!(
                    "{id}, row {row}\n  row:   {message}\n  items: {said}\n  causes: {}\n  tree: {}",
                    wrong.join(", "),
                    self::causes(&clauses).join(", ")
                )),
            }
        }
    }
    assert!(
        differ.is_empty(),
        "{} rows differ, {compared} say what the row says:\n{}",
        differ.len(),
        differ.join("\n")
    );
    let said: Vec<String> = ROWS_THE_CLAUSES_DONT_SAY_YET
        .iter()
        .filter(|(id, row, _)| !listed.contains(&(*id, *row)))
        .map(|(id, row, reason)| format!("{id}, row {row} ({reason})"))
        .collect();
    assert!(
        said.is_empty(),
        "{} listed rows say what the row says:\n{}",
        said.len(),
        said.join("\n")
    );
    assert!(compared > 0);
}

fn record_clauses(record: &Value) -> Vec<String> {
    crate::ops::clause::lines(
        &crate::ops::clause::of_value(&record["ergo/clauses"]).unwrap_or_default(),
    )
}

#[test]
fn a_record_carries_each_sentences_clauses_whole() {
    let run = for_run(
        "every xs as x",
        &["x.v is 1", "x.w is 1"],
        json!({"xs": [{"v": "p; q"}]}),
        json!({}),
    );
    let assertions = &run.failed_items[0]["failed_assertions"];
    assert_eq!(
        record_clauses(&assertions[0]),
        ["x.v is \"p; q\", which isn't a number"]
    );
    assert_eq!(record_clauses(&assertions[1]), ["x.w is missing"]);
}

#[test]
fn a_record_of_a_second_list_carries_each_sentences_clauses() {
    let run = for_run(
        "every ws as w, every w.ys as y",
        &["y.v is 1", "w.n is 1"],
        json!({"ws": [{"n": 2, "ys": [{"v": "p; q"}]}]}),
        json!({}),
    );
    let assertions = &run.failed_items[0]["failed_assertions"];
    assert_eq!(
        record_clauses(&assertions[0]["items"][0]),
        ["y.v is \"p; q\", which isn't a number"]
    );
    assert_eq!(record_clauses(&assertions[1]), ["w.n is 2"]);
}

fn for_items(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
) -> Vec<crate::ops::clause::Clause> {
    for_run(for_line, assertions, subject, params).items
}

fn for_row(for_line: &str, assertions: &[&str], subject: Value, params: Value) -> (String, String) {
    let run = for_run(for_line, assertions, subject, params);
    (
        run.verdict.cause.name().to_string(),
        run.message.unwrap_or_default(),
    )
}

fn for_run(for_line: &str, assertions: &[&str], subject: Value, params: Value) -> super::Run {
    for_run_in(for_line, assertions, json!({"things": [subject]}), params)
}

fn for_run_in(for_line: &str, assertions: &[&str], input: Value, params: Value) -> super::Run {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let parsed: Vec<_> = assertions
        .iter()
        .flat_map(|assertion| {
            ergo_policy_sentences::parse_check(assertion)
                .unwrap()
                .assertions
        })
        .collect();
    let places: Vec<String> = assertions.iter().map(|_| "p".to_string()).collect();
    let checked = super::lower_for(&line, &parsed, &places, &crate::lower::Scope::new()).unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("{for_line} is not a for line");
    };
    let ctx = crate::path::Ctx {
        label: Some("thing".to_string()),
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    line.run(&ctx)
}

#[test]
fn an_item_of_an_earlier_line_that_isnt_an_object_still_fails_what_a_later_line_reads_of_it_whole()
{
    let said = |line: &str, assertion: &str, subject: Value| {
        for_row(line, &[assertion], subject, json!({}))
    };
    assert_eq!(
        said(
            "every deps as d, every rows whose v is in d.name, if any, as r",
            "r.n is 1",
            json!({"rows": [], "deps": [[{"name": "bob"}, {}]]}),
        ),
        (
            "absent".to_string(),
            "item 1 of deps: item 2 of d: name is missing".to_string()
        )
    );
    assert_eq!(
        said(
            "every deps as d, every rows, if any, as r",
            "count of r.tags that is in d.name is 0",
            json!({"rows": [], "deps": [[{"name": "bob"}, {"name": 3}]]}),
        ),
        (
            "unusable".to_string(),
            "item 1 of deps: d[].name is [\"bob\", 3], which isn't a list of one kind of value"
                .to_string()
        )
    );
    assert_eq!(
        said(
            "every ks as k, every xs, if any, as m",
            "m.t named by k is 1",
            json!({"ks": [3], "xs": []}),
        ),
        (
            "unusable".to_string(),
            "item 1 of ks: k is 3, which isn't text".to_string()
        )
    );
    assert_eq!(
        said(
            "every deps as d, every rows whose v is in d.name, if any, as r",
            "r.n is 1",
            json!({"rows": [], "deps": [null]}),
        )
        .0,
        "satisfied"
    );
}

#[test]
fn a_key_read_from_a_field_isnt_said_when_the_list_before_it_is_null() {
    for p in [json!("k"), json!(3), json!(["k"]), Value::Null] {
        assert_eq!(
            for_row(
                "every rows.w named by p as w",
                &["w is \"xy\""],
                json!({"p": p, "rows": null}),
                json!({}),
            ),
            ("null".to_string(), "rows is null".to_string()),
            "{p}"
        );
    }
}

#[test]
fn a_sentence_that_reads_the_alias_only_as_a_key_of_a_count_is_said_for_each_item() {
    for (for_line, assertion, subject, said) in [
        (
            "every ks as k",
            "count of es whose zz is m named by k is 0",
            json!({"ks": ["a", 3, null], "es": [{"zz": 1}]}),
            "item 1 of ks: item 1 of es: m named by k is missing; item 2 of ks: k is 3, which isn't text; item 2 of ks: item 1 of es: m is missing; item 3 of ks: k is null; item 3 of ks: item 1 of es: m is missing",
        ),
        (
            "every ks as k",
            "count of es whose zz is m named by k is 0",
            json!({"ks": [3], "es": [{"zz": 1, "m": {"a": 1}}]}),
            "item 1 of ks: k is 3, which isn't text",
        ),
    ] {
        assert_eq!(
            for_row(for_line, &[assertion], subject, json!({})),
            ("unusable".to_string(), said.to_string()),
            "{for_line} {assertion}"
        );
    }
    assert_eq!(
        for_row(
            "every xs as x",
            &["count of es whose zz is m named by x is 0"],
            json!({"xs": [{"k": 3}], "es": [{"zz": 1, "m": {"a": 1}}]}),
            json!({}),
        ),
        (
            "unusable".to_string(),
            "item 1 of xs: x is {\"k\": 3}, which isn't text".to_string()
        )
    );
}

#[test]
fn a_sentence_that_reads_the_alias_only_as_a_key_of_a_count_isnt_run_on_an_empty_list() {
    for (for_line, cause) in [("every xs as x", "null"), ("first of xs as x", "absent")] {
        assert_eq!(
            for_row(
                for_line,
                &["count of es whose zz is m named by x.k is 0", "z is 1"],
                json!({"xs": [], "es": [null, {"zz": null, "m": null}], "z": null}),
                json!({}),
            ),
            (cause.to_string(), "z is null; xs is []".to_string()),
            "{for_line}"
        );
    }
}

#[test]
fn a_for_line_says_every_root_and_caps_only_items() {
    assert_eq!(
        for_row(
            "every xs as x",
            &[
                "x.v is at least $params.a",
                "x.v is at most $params.b",
                "x.w is $params.c",
                "x.u is in $params.d",
            ],
            json!({"xs": [{"v": 1, "w": 1, "u": 1}]}),
            json!({}),
        ),
        (
            "absent".to_string(),
            "$params.a is missing; $params.b is missing; $params.c is missing; $params.d is missing"
                .to_string()
        )
    );
}

#[test]
fn a_count_under_the_line_names_the_outer_item_before_each_inner_item() {
    assert_eq!(
        for_row(
            "every gs as g",
            &["count of g.es whose v is at least $params.min is 0"],
            json!({"gs": [{"es": [{}, {}]}, {"es": [{}, {"v": 2}]}]}),
            json!({"min": "s"}),
        ),
        (
            "unusable".to_string(),
            "$params.min is \"s\", which isn't a number; item 1 of gs: item 1 of g.es: v is missing; item 1 of gs: item 2 of g.es: v is missing; item 2 of gs: item 1 of g.es: v is missing"
                .to_string()
        )
    );
    assert_eq!(
        for_row(
            "every gs as g",
            &["sum of g.rs.n is 3"],
            json!({"gs": [{"rs": [{"n": "a"}, {}]}, {"rs": [{"n": null}]}]}),
            json!({}),
        ),
        (
            "unusable".to_string(),
            "item 1 of gs: item 1 of g.rs: n is \"a\", which isn't a number; item 1 of gs: item 2 of g.rs: n is missing; item 2 of gs: item 1 of g.rs: n is null"
                .to_string()
        )
    );
}

#[test]
fn two_sentences_walking_one_list_say_its_items_in_list_order() {
    assert_eq!(
        for_row(
            "every xs as x",
            &["every x.ys.n is 1", "every x.ys.m is 1"],
            json!({"xs": [{"ys": [{"n": 1, "m": 2}, {"m": 1}]}]}),
            json!({}),
        )
        .1,
        "item 1 of xs: item 1 of x.ys: m is 2; item 1 of xs: item 2 of x.ys: n is missing"
    );
}

#[test]
fn a_value_that_holds_a_semicolon_stays_whole_on_a_second_list() {
    assert_eq!(
        for_row(
            "every ws as w, some ys whose n is at least w.z and whose n is at most u as y",
            &["y.n exists"],
            json!({"ws": [{"z": "p; q"}], "ys": [{"n": 1}, {"n": 2}]}),
            json!({}),
        )
        .1,
        "item 1 of ws: w.z is \"p; q\", which isn't a number; item 1 of ws: item 1 of ys: u is missing; item 1 of ws: item 2 of ys: u is missing"
    );
}

#[test]
fn a_key_from_params_is_said_once_before_the_items_of_a_count_under_the_line() {
    let gs: Vec<Value> = (0..5).map(|_| json!({"es": [{"v": {}}]})).collect();
    assert_eq!(
        for_row(
            "every gs as g",
            &["count of g.es.v that is m named by $params.k is 0"],
            json!({ "gs": gs }),
            json!({}),
        )
        .1,
        "$params.k is missing; item 1 of gs: item 1 of g.es: v: m is missing; item 2 of gs: item 1 of g.es: v: m is missing; item 3 of gs: item 1 of g.es: v: m is missing; and 2 more"
    );
}

#[test]
fn the_roots_of_two_sentences_keep_their_order() {
    assert_eq!(
        for_row(
            "every xs as x",
            &["x.v is $params.a", "x.v is $params.b"],
            json!({"xs": [{"v": 1}]}),
            json!({"a": null}),
        ),
        (
            "absent".to_string(),
            "$params.a is null; $params.b is missing".to_string()
        )
    );
    assert_eq!(
        for_row(
            "every xs as x",
            &["x.v is at least $params.b", "x.w is at least $params.a"],
            json!({"xs": [{"v": 1, "w": 1}]}),
            json!({"a": "s"}),
        )
        .1,
        "$params.b is missing; $params.a is \"s\", which isn't a number"
    );
}

fn tree(clauses: &[crate::ops::clause::Clause]) -> Vec<String> {
    clauses
        .iter()
        .map(|clause| {
            let said = tree(&clause.said);
            if said.is_empty() {
                format!("{}|{}", clause.name, clause.text)
            } else {
                format!("{}[{}]", clause.name, said.join(", "))
            }
        })
        .collect()
}

#[test]
fn a_sentence_of_the_first_list_rides_with_the_first_pair() {
    let items = for_items(
        "every prs as pr, every pr.as as ap",
        &["ap.state is 1", "ap.user is 1", "pr.ok is true"],
        json!({"prs": [{"ok": false, "as": [{"state": 2, "user": 1}, {"state": 1, "user": 3}]}]}),
        json!({}),
    );
    assert_eq!(
        tree(&items),
        [
            "item 1 of prs[item 1 of pr.as[ap.state is 2|ap.state is 2, pr.ok is false|pr.ok is false], item 2 of pr.as[ap.user is 3|ap.user is 3]]"
        ]
    );
}

#[test]
fn two_sentences_walking_one_list_merge_by_item() {
    let items = for_items(
        "every xs as x",
        &["every x.ys.n is 1", "every x.ys.m is 1"],
        json!({"xs": [{"ys": [{"n": 1, "m": 2}, {"m": 1}]}]}),
        json!({}),
    );
    assert_eq!(
        tree(&items),
        ["item 1 of xs[item 1 of x.ys[m is 2|m is 2], item 2 of x.ys[n is missing|n is missing]]"]
    );
}

fn causes(clauses: &[crate::ops::clause::Clause]) -> Vec<String> {
    clauses
        .iter()
        .flat_map(|clause| {
            std::iter::once(format!("{}: {}", clause.name, clause.cause.name()))
                .chain(causes(&clause.said))
        })
        .collect()
}

#[test]
fn an_item_beside_a_root_takes_only_its_own_cause() {
    let items = for_items(
        "every xs as x",
        &["count of x.es whose v is at least $params.a is $params.b"],
        json!({"xs": [{"es": [{"v": 1}, {}]}]}),
        json!({"a": "s", "b": 0}),
    );
    assert_eq!(
        causes(&items),
        [
            "item 1 of xs: absent",
            "item 2 of x.es: absent",
            "v is missing: absent"
        ]
    );
}

fn for_tree(for_line: &str, assertions: &[&str], subject: Value, params: Value) -> String {
    super::RAN.with(|ran| ran.borrow_mut().clear());
    for_items(for_line, assertions, subject, params);
    let (_, _, clauses) = super::RAN
        .with(|ran| ran.take())
        .pop()
        .expect("the line ran");
    crate::ops::clause::text(&crate::ops::clause::shown(&clauses))
}

#[test]
fn the_list_before_a_key_that_cant_be_read_comes_after_the_key() {
    assert_eq!(
        for_tree(
            "every o named by $params.k as x",
            &["x is 1"],
            json!({"o": "s"}),
            json!({}),
        ),
        "$params.k is missing; o is \"s\", which isn't a list or an object"
    );
}

#[test]
fn a_sentence_that_reads_no_alias_comes_before_a_key_that_cant_be_read() {
    let said = |o: Value| {
        for_tree(
            "every o named by $params.k as x",
            &["x is 1", "z is 3"],
            json!({"z": 2, "o": o}),
            json!({}),
        )
    };
    assert_eq!(said(json!({"a": [1]})), "z is 2; $params.k is missing");
    assert_eq!(
        said(json!("s")),
        "z is 2; $params.k is missing; o is \"s\", which isn't a list or an object"
    );
}

#[test]
fn an_item_takes_no_cause_from_a_root_a_later_line_reads_through_its_alias() {
    let items = for_items(
        "every items as i, every $params.l whose v is at least i.t as x",
        &["x.v is 1"],
        json!({"items": [{"t": "s"}]}),
        json!({"l": [{"w": 1}]}),
    );
    assert_eq!(causes(&items)[0], "item 1 of items: absent");
}

#[test]
fn an_item_whose_path_goes_through_a_key_that_cant_be_read_takes_the_keys_cause() {
    let items = for_items(
        "every rs as r",
        &["r.x.y named by $params.i does not exist"],
        json!({"rs": [{}]}),
        json!({"i": [1]}),
    );
    assert_eq!(
        causes(&items),
        ["item 1 of rs: unusable", "r.x.y is missing: unusable"]
    );
}

#[test]
fn a_sentence_that_reads_no_alias_is_a_clause_on_an_empty_list_the_line_tolerates() {
    assert_eq!(
        for_tree(
            "every xs, if any, as x",
            &["x.w is 1", "z is 3"],
            json!({"xs": [], "z": 2}),
            json!({}),
        ),
        "z is 2"
    );
}

#[test]
fn a_root_that_a_sentence_reading_no_alias_gives_is_said_once_on_an_empty_list() {
    assert_eq!(
        for_tree(
            "every ys, if any, as m",
            &["count of zb is count of za"],
            json!({"id": "p0", "zb": "s", "za": 3, "ys": []}),
            json!({}),
        ),
        "za is 3, which isn't a list or an object; zb is \"s\", which isn't a list or an object"
    );
}

#[test]
fn a_path_whose_key_cant_be_read_isnt_said_again_after_the_key() {
    let said = |assertion: &str, subject: Value, params: Value| {
        for_tree("every rs as r", &[assertion], subject, params)
    };
    let things = json!({"m": {"a": "a"}, "rs": [{"v": "a"}, {"v": 4}]});
    assert_eq!(
        said(
            "r.zz is m named by $params.k",
            things.clone(),
            json!({"k": null})
        ),
        "$params.k is null; item 1 of rs: r.zz is missing; item 2 of rs: r.zz is missing"
    );
    assert_eq!(
        said("k is m named by $params.k", things, json!({"k": null})),
        "k is missing; $params.k is null"
    );
    let rows = json!({"m": {"k": [1]}, "rs": [{"v": [1]}, {"v": "no"}]});
    assert_eq!(said("r.v is m named by p", rows, json!({})), "p is missing");
    assert_eq!(
        said(
            "r.v is zz.x named by p",
            json!({"zz": "str", "p": 3, "rs": [{"v": 1}]}),
            json!({})
        ),
        "p is 3, which isn't text, and zz is \"str\", which isn't an object"
    );
    assert_eq!(
        for_tree(
            "every ks as k",
            &["count of n named by k is at most 5"],
            json!({"ks": [null], "n": {"q": [1]}}),
            json!({}),
        ),
        "item 1 of ks: k is null"
    );
}

#[test]
fn a_key_that_sorts_the_line_is_said_once_before_the_items_own_problems() {
    let said = |rows: Value| {
        for_tree(
            "first of rows sorted by m named by $params.km as r",
            &["r.v is 1"],
            json!({ "rows": rows }),
            json!({}),
        )
    };
    assert_eq!(
        said(json!([{"m": {"q": 2}, "v": 2}, {"m": {"q": 1}, "v": 1}])),
        "$params.km is missing"
    );
    assert_eq!(
        said(json!([{"m": [5, 1]}, {"m": {"a": 1}}, {"v": 1}])),
        "$params.km is missing; item 1 of rows: m is [5, 1], which isn't an object; item 3 of rows: m is missing"
    );
    assert_eq!(
        for_tree(
            "first of rows sorted by m named by $params.kn as r",
            &["r.v is 1"],
            json!({"rows": [{"m": [5, 1], "v": 1}]}),
            json!({"kn": 1}),
        ),
        "$params.kn is 1, which isn't text; item 1 of rows: m is [5, 1], which isn't an object"
    );
}

#[test]
fn a_key_read_from_a_field_of_the_subject_on_the_first_list_is_a_root_clause() {
    let said = |p: Option<Value>| {
        let mut subject = json!({"rows": [{"w": {"k": "xy"}}]});
        if let Some(p) = p {
            subject["p"] = p;
        }
        for_tree(
            "every rows.w named by p as w",
            &["w is \"xy\""],
            subject,
            json!({}),
        )
    };
    assert_eq!(said(None), "p is missing");
    assert_eq!(said(Some(Value::Null)), "p is null");
    assert_eq!(said(Some(json!(3))), "p is 3, which isn't text");
}

#[test]
fn a_sentence_that_reads_no_alias_comes_before_the_key_of_the_lines_whose() {
    assert_eq!(
        for_tree(
            "every es whose zz is m named by $params.k as e",
            &["e.v exists", "z is 1"],
            json!({"z": 2}),
            json!({"k": 3}),
        ),
        "z is 2; $params.k is 3, which isn't text; es is missing"
    );
}

#[test]
fn a_clause_an_earlier_sentence_gave_for_the_item_is_left_out() {
    assert_eq!(
        for_tree(
            "every xs as x",
            &["x.e exists", "x.e is after x.a"],
            json!({"xs": [{}]}),
            json!({}),
        ),
        "item 1 of xs: x.e is missing, and x.a is missing"
    );
}

#[test]
fn a_sentence_that_reads_no_alias_keeps_its_message_whole() {
    assert_eq!(
        for_tree(
            "every xs as x",
            &["count of rows is at least m"],
            json!({"m": 3, "rows": [{"n": 1}], "xs": [{"v": 5}]}),
            json!({}),
        ),
        "count of rows is 1, and m is 3"
    );
}

#[test]
fn a_walk_over_the_second_list_under_the_first_item_gives_its_items_beside_the_pairs() {
    let said = |assertions: &[&str]| {
        for_tree(
            "every ws as w, every w.items as i",
            assertions,
            json!({"ws": [{"items": [{"k": 2, "m": 1}, {"k": 1}]}]}),
            json!({}),
        )
    };
    let want =
        "item 1 of ws: item 1 of w.items: i.k is 2; item 1 of ws: item 2 of w.items: m is missing";
    assert_eq!(said(&["every w.items.m is 1", "i.k is 1"]), want);
    assert_eq!(said(&["i.k is 1", "every w.items.m is 1"]), want);
}

#[test]
fn a_sentence_that_reads_only_the_first_alias_is_said_before_a_second_list_that_fails() {
    let said = |assertion: &str, items: Value| {
        for_tree(
            "every ws as w, every w.items as i",
            &[assertion, "i.k is 1"],
            json!({"ws": [{"items": items, "zs": [{}]}]}),
            json!({}),
        )
    };
    assert_eq!(
        said("w.n is 1", json!(null)),
        "item 1 of ws: w.n is missing; item 1 of ws: w.items is null"
    );
    assert_eq!(
        said("every w.zs.m is 1", json!({})),
        "item 1 of ws: item 1 of w.zs: m is missing; item 1 of ws: w.items is {}, which isn't a list"
    );
    assert_eq!(
        said("every w.zs.m is 1", json!([])),
        "item 1 of ws: item 1 of w.zs: m is missing; item 1 of ws: w.items is []"
    );
}

#[test]
fn a_root_read_through_the_first_alias_fails_the_item_when_nothing_is_checked_for_it() {
    assert_eq!(
        for_tree(
            "every ks as k, every xs, if any, as m",
            &["m.t named by k is 1"],
            json!({"ks": [{}], "xs": []}),
            json!({}),
        ),
        "item 1 of ks: k is {}, which isn't text"
    );
    assert_eq!(
        for_tree(
            "every ys as m, every xs whose w is in m.q and whose v is in $params.l, if any, as n",
            &["n.v is 1"],
            json!({"xs": [], "ys": [{"q": 1}, {}]}),
            json!({}),
        ),
        "$params.l is missing; item 1 of ys: m.q is 1, which isn't a list; item 2 of ys: m.q is missing"
    );
}

#[test]
fn a_root_that_lists_items_is_said_once_with_its_own_count_before_the_items_of_the_line() {
    let os = json!([{"name": "bob"}, {"v": 0}, {"v": 1}, {"v": 2}, {"v": 3}, {"v": 4}]);
    let root = "item 2 of $params.os: name is missing; item 3 of $params.os: name is missing; item 4 of $params.os: name is missing; and 2 more";
    let said = |rows: Value| {
        for_tree(
            "every rows whose n is count of $params.os.name as r",
            &["r.n is 1"],
            json!({ "rows": rows }),
            json!({ "os": os.clone() }),
        )
    };
    assert_eq!(said(json!([{"n": 1}])), root);
    assert_eq!(
        said(json!([{"n": 1}, {}, {}])),
        format!("{root}; item 2 of rows: n is missing; item 3 of rows: n is missing")
    );
}

#[test]
fn a_root_walked_by_a_sentence_that_walks_a_list_under_the_item_is_said_once_with_no_item() {
    assert_eq!(
        for_tree(
            "every ms as m",
            &["every m.ys.v is in $params.os.name"],
            json!({"ms": [{"ys": [{"v": "bob"}]}, {"ys": [{"v": "ann"}]}]}),
            json!({"os": [{"name": "bob"}, {"k": 1}]}),
        ),
        "item 2 of $params.os: name is missing"
    );
}

#[test]
fn an_item_whose_second_list_reads_a_missing_name_through_its_alias_fails_as_absent_on_an_empty_list()
 {
    let items = for_items(
        "some approvers as approver, every commits whose author does not equal approver.u as commit",
        &["commit.signed is true"],
        json!({
            "approvers": [{"username": "ada"}, {"username": "grace", "u": "grace", "state": "APPROVED"}],
            "commits": []
        }),
        json!({}),
    );
    assert_eq!(
        causes(&items),
        [
            "commits: value",
            "item 1 of approvers: absent",
            "approver.u is missing: absent"
        ]
    );
}

#[test]
fn a_root_list_walked_through_a_list_in_its_items_sorts_by_the_path_it_starts_at() {
    assert_eq!(
        for_roots(
            "every rows whose n is count of $params.os.tags.n and whose m is $params.ot as r",
            &["r.n is 1"],
            json!({"rows": [{"n": 1, "m": 1}]}),
            json!({"os": [{"tags": [{"n": 1}, {}]}]}),
        ),
        "item 1 of $params.os: item 2 of tags: n is missing; $params.ot is missing"
    );
}

#[test]
fn two_root_lists_whose_inner_lists_have_the_same_name_are_two_roots_named_by_their_paths() {
    let names: Vec<String> = for_root_clauses(
        "every rows whose n is count of $params.os.tags.n and whose m is count of $params.ps.tags.n as r",
        &["r.n is 1"],
        json!({"rows": [{"n": 1, "m": 1}]}),
        json!({"os": [{"tags": [{}]}], "ps": [{"tags": [{}]}]}),
    )
    .into_iter()
    .map(|clause| clause.name)
    .collect();
    assert_eq!(names, ["$params.os.tags.n", "$params.ps.tags.n"]);
}

#[test]
fn a_root_list_whose_name_holds_a_colon_is_named_whole() {
    assert_eq!(
        for_roots(
            "every rows whose n is count of $params.\"x: y\".n and whose m is $params.a as r",
            &["r.n is 1"],
            json!({"rows": [{"n": 1, "m": 1}]}),
            json!({"x: y": [{}]}),
        ),
        "item 1 of $params.\"x: y\": n is missing; $params.a is missing"
    );
}

#[test]
fn a_whose_item_says_only_its_own_read_beside_a_root() {
    let items = for_items(
        "every xs whose v is at least $params.min as x",
        &["x.w is 1"],
        json!({"xs": [{"v": 1}, {}]}),
        json!({"min": "s"}),
    );
    assert_eq!(
        crate::ops::clause::text(&items),
        "item 2 of xs: v is missing"
    );
}

#[test]
fn a_whose_item_says_each_own_read_beside_a_key_that_isnt_text() {
    let items = for_items(
        "every es whose zz is m named by $params.k as e",
        &["e.v exists"],
        json!({"es": [{"v": 1}, {"v": 2, "zz": 1, "m": {"a": 1}}, {"v": 3, "m": null}]}),
        json!({"k": 3}),
    );
    assert_eq!(
        crate::ops::clause::text(&items),
        "item 1 of es: zz is missing, and m is missing; item 3 of es: zz is missing, and m is null"
    );
}

fn entries(failures: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for entry in failures.as_array().into_iter().flatten() {
        out.push(format!(
            "{} {} {}: {}",
            entry["kind"].as_str().unwrap_or_default(),
            entry["name"].as_str().unwrap_or_default(),
            entry["cause"].as_str().unwrap_or_default(),
            entry["message"].as_str().unwrap_or_default()
        ));
        out.extend(
            entries(&entry["failures"])
                .into_iter()
                .map(|e| format!("  {e}")),
        );
    }
    out
}

#[test]
fn a_whose_key_that_cant_be_read_is_an_input_of_the_row_and_no_list_entry() {
    for (params, outcome, key) in [
        (
            json!({"k": 3}),
            "unusable",
            "$params.k is 3, which isn't text",
        ),
        (json!({"k": null}), "null", "$params.k is null"),
        (json!({}), "absent", "$params.k is missing"),
    ] {
        let row = row_with(
            "every xs whose v is m named by $params.k as x",
            json!("x.v is 1"),
            json!({"xs": [{"v": 1}, {"v": 1, "m": null}, {"v": 1, "m": {}}]}),
            params,
        );
        assert_eq!(
            row["message"],
            format!("{key}; item 1 of xs: m is missing; item 2 of xs: m is null")
        );
        assert_eq!(
            entries(&row["failures"]),
            [
                "item item 1 of xs absent: m is missing",
                "item item 2 of xs null: m is null"
            ],
            "{key}"
        );
        let inputs: Vec<&Value> = row["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|input| input["name"] == "$params.k")
            .collect();
        assert_eq!(inputs.len(), 1, "{key}");
        assert_eq!(inputs[0]["outcome"], outcome, "{key}");
    }
}

#[test]
fn a_second_lines_whose_names_a_key_that_isnt_text_once_and_each_item_its_own_read() {
    for (for_line, subject) in [
        (
            "every ms as m, every m.es whose zz is m named by $params.k as e",
            json!({"ms": [{"es": [{"n": 2}, {"n": 2, "zz": 1}]}]}),
        ),
        (
            "every ms as m, every es whose zz is m named by $params.k as e",
            json!({"ms": [{"a": 1}], "es": [{"n": 2}, {"n": 2, "zz": 1}]}),
        ),
    ] {
        let list = if for_line.contains("m.es") {
            "m.es"
        } else {
            "es"
        };
        for (params, key) in [
            (json!({"k": 3}), "$params.k is 3, which isn't text"),
            (json!({"k": null}), "$params.k is null"),
        ] {
            assert_eq!(
                for_row_message(for_line, "e.n is 2", subject.clone(), params),
                format!("{key}; item 1 of ms: item 1 of {list}: zz is missing"),
                "{for_line}"
            );
        }
    }
}

#[test]
fn a_first_item_whose_second_items_fail_only_on_a_whose_key_has_no_entry() {
    let row = row_with(
        "every ms as m, every m.es whose zz is m named by $params.k as e",
        json!("e.n is 2"),
        json!({"ms": [{"es": [{"n": 2, "zz": 1}]}, {"es": [{"n": 2}]}]}),
        json!({"k": 3}),
    );
    assert_eq!(
        row["message"],
        "$params.k is 3, which isn't text; item 2 of ms: item 1 of m.es: zz is missing"
    );
    assert_eq!(
        entries(&row["failures"]),
        [
            "item item 2 of ms absent: ",
            "  item item 1 of m.es absent: zz is missing"
        ]
    );
}

#[test]
fn a_second_lines_whose_key_that_is_the_first_alias_is_said_under_its_first_item() {
    for (for_line, m, rest) in [
        (
            "every ms as m, every m.es whose zz is q named by m.q as e",
            "m.q is 3, which isn't text",
            "q is missing",
        ),
        (
            "every ms as m, every m.es whose zz is q named by m as e",
            r#"m is {"es": [{"n": 2, "zz": 1}], "q": 3}, which isn't text"#,
            "q is missing",
        ),
    ] {
        let row = row(
            for_line,
            json!("e.n is 2"),
            json!({"ms": [{"q": 3, "es": [{"n": 2, "zz": 1}]}]}),
        );
        assert_eq!(row["cause"], "unusable", "{for_line}");
        assert_eq!(
            row["message"],
            format!("item 1 of ms: {m}; item 1 of ms: item 1 of m.es: {rest}"),
            "{for_line}"
        );
        assert_eq!(
            entries(&row["failures"]),
            [
                format!("assertion e.n is 2 unusable: item 1 of ms: {m}"),
                "item item 1 of ms absent: ".to_string(),
                format!("  item item 1 of m.es absent: {rest}"),
            ],
            "{for_line}"
        );
    }
}

#[test]
fn a_second_lines_whose_key_that_is_the_first_alias_fails_the_row_on_an_empty_list() {
    for (for_line, message) in [
        (
            "every ms as m, every es whose zz is q named by m as e",
            "es is []; item 1 of ms: m is 3, which isn't text",
        ),
        (
            "every ms as m, every es whose zz is q named by m, if any, as e",
            "item 1 of ms: m is 3, which isn't text",
        ),
    ] {
        let row = row(for_line, json!("e.n is 2"), json!({"ms": [3], "es": []}));
        assert_eq!(row["cause"], "unusable", "{for_line}");
        assert_eq!(row["message"], message, "{for_line}");
    }
}

#[test]
fn a_sentence_that_reads_only_the_first_alias_says_each_items_own_read_beside_a_root_on_two_lists()
{
    let items = "item 1 of xs: x.v is \"s\", which isn't a number; item 2 of xs: x.v is null; item 3 of xs: x.v is missing";
    for (for_line, assertion, root, params) in [
        (
            "every xs as x, every es as e",
            "x.v is at least z",
            "z is missing",
            json!({}),
        ),
        (
            "every xs as x, every x.ys, if any, as y",
            "x.v is at least z",
            "z is missing",
            json!({}),
        ),
        (
            "some xs as x, every es, if any, as e",
            "x.v is at least z",
            "z is missing",
            json!({}),
        ),
        (
            "every xs as x, every es as e",
            "x.v is at least $params.min",
            "$params.min is missing",
            json!({}),
        ),
        (
            "every xs as x, every es as e",
            "x.v is at least $params.min",
            "$params.min is null",
            json!({"min": null}),
        ),
    ] {
        assert_eq!(
            for_row(
                for_line,
                &[assertion],
                json!({"xs": [{"v": "s", "ys": [1]}, {"v": null, "ys": [1]}, {"ys": [1]}], "es": [{"n": 1}]}),
                params,
            ),
            ("unusable".to_string(), format!("{root}; {items}")),
            "{for_line} {assertion}"
        );
    }
}

#[test]
fn a_list_that_a_sentence_and_the_line_both_cant_walk_is_said_once() {
    assert_eq!(
        for_row(
            "every xs as x, every x.ys as y",
            &["every x.ys.n is 1"],
            json!({"xs": [{"ys": []}, {"ys": null}]}),
            json!({}),
        ),
        (
            "null".to_string(),
            "item 1 of xs: x.ys is []; item 2 of xs: x.ys is null".to_string()
        )
    );
    assert_eq!(
        for_row(
            "every xs as x, every es as e",
            &["every es.zz is 1"],
            json!({"xs": [{"v": 1}], "es": null}),
            json!({}),
        ),
        ("null".to_string(), "es is null".to_string())
    );
}

#[test]
fn a_list_the_line_picks_nothing_from_is_said_after_a_sentence_that_reads_no_alias() {
    let kept = json!({"xs": [{"v": 3}], "z": 3});
    for (for_line, subject, cause, list) in [
        (
            "every xs whose v is 1 as x",
            &kept,
            "value",
            "xs is [{\"v\": 3}]",
        ),
        (
            "some xs whose v is 1 as x",
            &kept,
            "value",
            "xs is [{\"v\": 3}]",
        ),
        (
            "first of xs whose v is 1 as x",
            &kept,
            "absent",
            "xs is [{\"v\": 3}]",
        ),
        (
            "first of xs sorted by v as x",
            &json!({"xs": [], "z": 3}),
            "absent",
            "xs is []",
        ),
    ] {
        assert_eq!(
            for_row(
                for_line,
                &["x.v is 1", "z is 1"],
                subject.clone(),
                json!({})
            ),
            (cause.to_string(), format!("z is 3; {list}")),
            "{for_line}"
        );
    }
}

#[test]
fn a_sentence_that_reads_params_that_arent_an_object_says_only_the_params_beside_a_tie() {
    assert_eq!(
        for_row(
            "first of xs sorted by v as x",
            &[
                "x.v is at least $params.min",
                "count of es whose zz is m named by $params.k is 0",
            ],
            json!({"xs": [{"v": 1}, {"v": 1}], "es": [null, {"zz": 2, "m": 3}]}),
            json!(3),
        ),
        (
            "ambiguous".to_string(),
            "$params is 3, which isn't an object; item 1 and item 2 of xs tie on v".to_string()
        )
    );
}

#[test]
fn an_item_that_isnt_an_object_is_named_without_a_colon_beside_a_second_list_that_fails() {
    for for_line in [
        "some xs as x, every es, if any, as e",
        "every xs as x, every es, if any, as e",
        "every xs as x, every es as e",
        "some xs as x, every es whose zz is x.v, if any, as e",
    ] {
        assert_eq!(
            for_row(
                for_line,
                &["x.v exists"],
                json!({"xs": [{}, [1]], "es": null}),
                json!({}),
            ),
            (
                "not_an_object".to_string(),
                "es is null; item 1 of xs: x.v is missing; item 2 of xs is [1], which isn't an object"
                    .to_string()
            ),
            "{for_line}"
        );
    }
}

#[test]
fn an_item_that_isnt_an_object_isnt_named_for_a_later_lines_whose_that_reads_it_through_a_field() {
    assert_eq!(
        for_row(
            "some xs as x, every es whose zz is x.v, if any, as e",
            &["e.n exists"],
            json!({"xs": [{"v": null}, [1]], "es": null}),
            json!({}),
        ),
        (
            "null".to_string(),
            "es is null; item 1 of xs: x.v is null".to_string()
        )
    );
}

#[test]
fn a_pairs_part_says_its_sentences_in_the_order_they_are_written() {
    for (assertions, es, said) in [
        (
            &["x.v is 1", "e.n is 1"][..],
            json!([{"n": 1}, {"n": 2}]),
            "item 1 of xs: item 2 of es: x.v is 2, and e.n is 2",
        ),
        (
            &["e.n is 1", "x.v is 1"][..],
            json!([{"n": 1}, {"n": 2}]),
            "item 1 of xs: item 2 of es: e.n is 2, and x.v is 2",
        ),
        (
            &["x.v is 1", "e.n is 1"][..],
            json!([{"n": 3}, {"n": 2}]),
            "item 1 of xs: item 1 of es: x.v is 2, and e.n is 3; item 1 of xs: item 2 of es: e.n is 2",
        ),
        (
            &["e.m is 1", "x.v is 1", "e.n is 1"][..],
            json!([{"n": 3, "m": 2}]),
            "item 1 of xs: item 1 of es: e.m is 2, and x.v is 2, and e.n is 3",
        ),
    ] {
        assert_eq!(
            for_row(
                "every xs as x, every es as e",
                assertions,
                json!({"xs": [{"v": 2}], "es": es}),
                json!({}),
            ),
            ("value".to_string(), said.to_string()),
            "{assertions:?}"
        );
    }
}

#[test]
fn a_pairs_part_that_holds_a_sentence_that_doesnt_read_the_second_item_gives_no_list_entry() {
    let row = row(
        "every xs as x, every es as e",
        json!(["x.v is 1", "e.n is 1"]),
        json!({"xs": [{"v": 2}], "es": [{"n": 1}, {"n": 2}]}),
    );
    assert_eq!(
        row["message"],
        "item 1 of xs: item 2 of es: x.v is 2, and e.n is 2"
    );
    let said = entries(&row["failures"]);
    assert!(
        !said.iter().any(|entry| entry.starts_with("list ")),
        "{said:#?}"
    );
}

#[test]
fn a_list_a_sentence_walks_joins_the_items_own_part_where_the_lines_second_list_has_its_own() {
    assert_eq!(
        for_row(
            "every ws as w",
            &["every es whose v is in w.z, if any, exists"],
            json!({"es": null, "ws": [{}]}),
            json!({}),
        ),
        (
            "absent".to_string(),
            "item 1 of ws: w.z is missing, and es is null".to_string()
        )
    );
    assert_eq!(
        for_row(
            "every ws as w, every w.items as i",
            &["w.n is 1", "i.k is 1"],
            json!({"ws": [{"items": null}]}),
            json!({}),
        ),
        (
            "absent".to_string(),
            "item 1 of ws: w.n is missing; item 1 of ws: w.items is null".to_string()
        )
    );
}

#[test]
fn a_count_whose_walked_part_cant_be_read_is_null_in_the_rows_inputs_on_an_empty_list() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {
            "c": {"from": "cs", "identified_by": "id", "has": {"pos": "os"}},
            "k": {"from": "every c.kids", "identified_by": "id"}
        },
        "requirements": {"r": {"subject": "k", "checks": {"count": {
            "for": "every rows, if any, as r",
            "assert": "count of rows whose v is in c.os.name is 0"
        }}}}
    });
    let input = json!({"cs": [{"id": "c1", "os": [{"name": "bob"}, {}], "kids": [{"id": "k1", "rows": []}]}]});
    let report = crate::report(&input, &policy, &json!({}));
    let row = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "count")
        .unwrap();
    assert_eq!(row["cause"], "absent");
    let count = row["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|input| input["name"] == "count of rows whose v is in c.os.name")
        .unwrap();
    assert_eq!(count["value"], Value::Null, "{count}");
}

#[test]
fn a_params_key_of_the_second_list_that_cant_be_read_is_said_once_after_the_sentence_that_doesnt_read_it()
 {
    assert_eq!(
        for_row(
            "every ws as w, every w.o named by $params.k as x",
            &["x is 1", "w.n is 1"],
            json!({"ws": [{"o": {"a": [1]}, "n": 2}, {"o": {"a": [1]}, "n": 1}]}),
            json!({"k": 3}),
        ),
        (
            "unusable".to_string(),
            "item 1 of ws: w.n is 2; $params.k is 3, which isn't text".to_string()
        )
    );
}

#[test]
fn a_params_key_of_the_second_list_that_cant_be_read_is_said_once_before_each_items_list_that_fails_whatever_the_key()
 {
    assert_eq!(
        for_row(
            "every ws as w, every w.o named by $params.k as x",
            &["x is 1"],
            json!({"ws": [{"o": {"a": [1]}}, {"o": "s"}, {}]}),
            json!({}),
        ),
        (
            "unusable".to_string(),
            "$params.k is missing; item 2 of ws: w.o is \"s\", which isn't a list or an object; item 3 of ws: w.o is missing"
                .to_string()
        )
    );
}

#[test]
fn a_list_the_line_cant_walk_isnt_counted_as_an_item() {
    let zz = |n: usize| {
        (1..=n)
            .map(|at| json!({"zz": at + 1}))
            .collect::<Vec<Value>>()
    };
    for (for_line, assertion, subject, said) in [
        (
            "every xs as x, every es as e",
            "x.v is 1",
            json!({"xs": [{"v": 2}, {"v": 3}, {"v": 4}], "es": null}),
            (
                "null",
                "es is null; item 1 of xs: x.v is 2; item 2 of xs: x.v is 3; item 3 of xs: x.v is 4",
            ),
        ),
        (
            "every ks, if any, as k",
            "every es.zz is 1",
            json!({"ks": null, "es": zz(3)}),
            (
                "null",
                "item 1 of es: zz is 2; item 2 of es: zz is 3; item 3 of es: zz is 4; ks is null",
            ),
        ),
        (
            "every ks, if any, as k",
            "every es.zz is 1",
            json!({"ks": null, "es": zz(4)}),
            (
                "null",
                "item 1 of es: zz is 2; item 2 of es: zz is 3; item 3 of es: zz is 4; ks is null; and 1 more",
            ),
        ),
        (
            "every ks as k",
            "every es.zz is 1",
            json!({"ks": [], "es": zz(3)}),
            (
                "value",
                "item 1 of es: zz is 2; item 2 of es: zz is 3; item 3 of es: zz is 4; ks is []",
            ),
        ),
    ] {
        assert_eq!(
            for_row(for_line, &[assertion], subject, json!({})),
            (said.0.to_string(), said.1.to_string()),
            "{for_line} {assertion}"
        );
    }
}

#[test]
fn sentences_that_read_no_alias_are_said_first_in_the_order_they_are_written_with_their_roots() {
    let subject =
        |ks: Value| json!({"ks": ks, "xs": [{"v": 2, "w": 3}], "es": [{"zz": 2}], "z": 2});
    for (for_line, assertions, ks, said) in [
        (
            "every ks as k",
            &["every es.zz is 1", "z is 1"][..],
            json!(["a"]),
            ("value", "item 1 of es: zz is 2; z is 2"),
        ),
        (
            "every ks as k",
            &["every es.zz is 1", "z is 1"][..],
            json!([]),
            ("value", "item 1 of es: zz is 2; z is 2; ks is []"),
        ),
        (
            "every ks, if any, as k",
            &["every es.zz is 1", "z is 1"][..],
            json!([]),
            ("value", "item 1 of es: zz is 2; z is 2"),
        ),
        (
            "every ks as k",
            &["some es.zz is 5", "z is 1"][..],
            json!(["a"]),
            ("value", "item 1 of es: zz is 2; z is 2"),
        ),
        (
            "every ks as k",
            &["every es.zz is 1", "z is 1", "k is 1"][..],
            json!(["a"]),
            (
                "unusable",
                "item 1 of es: zz is 2; z is 2; item 1 of ks: k is \"a\", which isn't a number",
            ),
        ),
        (
            "every ks as k",
            &["every es.zz is 1", "z is 1", "z is at least $params.min"][..],
            json!(["a"]),
            (
                "unusable",
                "item 1 of es: zz is 2; z is 2; $params.min is \"s\", which isn't a number",
            ),
        ),
        (
            "every xs as x",
            &["x.v is 1", "x.w is at least $params.min"][..],
            json!(["a"]),
            (
                "unusable",
                "$params.min is \"s\", which isn't a number; item 1 of xs: x.v is 2",
            ),
        ),
        (
            "every xs as x",
            &[
                "x.v is 1",
                "every es.zz is 1",
                "x.w is at least $params.min",
                "z is 1",
            ][..],
            json!(["a"]),
            (
                "unusable",
                "item 1 of es: zz is 2; z is 2; $params.min is \"s\", which isn't a number; item 1 of xs: x.v is 2",
            ),
        ),
    ] {
        assert_eq!(
            for_row(for_line, assertions, subject(ks), json!({"min": "s"})),
            (said.0.to_string(), said.1.to_string()),
            "{for_line} {assertions:?}"
        );
    }
}

#[test]
fn a_root_of_a_sentence_that_reads_the_first_alias_stays_before_the_second_list_when_the_first_is_empty()
 {
    assert_eq!(
        for_row(
            "every xs, if any, as x, every es as e",
            &["x.v is at least $params.min", "z is 1", "e.n is 1"],
            json!({"xs": [], "es": [{"n": 2}], "z": 2}),
            json!({"min": "s"}),
        ),
        (
            "unusable".to_string(),
            "z is 2; $params.min is \"s\", which isn't a number; item 1 of es: e.n is 2"
                .to_string()
        )
    );
}

#[test]
fn root_clauses_say_a_key_that_isnt_text_once_and_not_again_with_the_path_it_reads() {
    assert_eq!(
        for_roots(
            "every xs as x",
            &["m named by $params.k is 1"],
            json!({"xs": [{"m": {"a": 1}}], "m": null}),
            json!({"k": 3}),
        ),
        "$params.k is 3, which isn't text"
    );
}

#[test]
fn a_key_that_isnt_text_is_said_once_and_each_item_says_only_its_own_problem() {
    let xs = json!([{"m": {"a": 1}, "ys": [{}]}, {"m": null, "ys": [{}]}, {"ys": [{}]}]);
    let said =
        "$params.k is 3, which isn't text; item 2 of xs: x.m is null; item 3 of xs: x.m is missing";
    for (for_line, assertion, subject, message) in [
        (
            "every xs as x, every es as e",
            "x.m named by $params.k is 1",
            json!({"xs": xs, "es": [{"zz": 1}]}),
            said,
        ),
        (
            "some xs as x, every es as e",
            "x.m named by $params.k is 1",
            json!({"xs": xs, "es": [{"zz": 1}]}),
            said,
        ),
        (
            "every xs as x, every x.ys as y",
            "x.m named by $params.k is 1",
            json!({"xs": xs}),
            said,
        ),
        (
            "every xs as x, every es as e",
            "x.m named by z is 1",
            json!({"xs": [{"m": {"a": 1}}, {"m": null}], "es": [{"zz": 1}], "z": 1}),
            "z is 1, which isn't text; item 2 of xs: x.m is null",
        ),
        (
            "every xs as x",
            "m named by $params.k is 1",
            json!({"xs": [{"m": {"a": 1}}], "m": null}),
            "$params.k is 3, which isn't text; m is null",
        ),
    ] {
        assert_eq!(
            for_row(for_line, &[assertion], subject, json!({"k": 3})),
            ("unusable".to_string(), message.to_string()),
            "{for_line} {assertion}"
        );
    }
}

#[test]
fn a_root_of_a_sentence_that_reads_the_alias_comes_before_the_list_the_line_cant_walk() {
    assert_eq!(
        for_row(
            "every o named by $params.k as x",
            &["every x.ys.n is 1", "x.v is at least z"],
            json!({"z": "s"}),
            json!({}),
        ),
        (
            "unusable".to_string(),
            "$params.k is missing; z is \"s\", which isn't a number; o is missing".to_string()
        )
    );
}

#[test]
fn an_item_that_isnt_an_object_isnt_said_again_as_a_walk_of_its_alias_by_the_second_list() {
    let xs = json!([[1], {"m": {"a": 1}, "ys": [{}]}]);
    for (for_line, assertion, message) in [
        (
            "every xs as x, every x.ys as y",
            "x.m named by z is 1",
            "item 1 of xs is [1], which isn't an object",
        ),
        (
            "every xs as x, every x.ys as y",
            "x.v exists",
            "item 1 of xs is [1], which isn't an object; item 2 of xs: x.v is missing",
        ),
        (
            "every xs as x, every x.m named by $params.k as y",
            "x.v is at least $params.min",
            "item 1 of xs is [1], which isn't an object; item 2 of xs: x.v is missing; item 2 of xs: x.m.a is 1, which isn't a list or an object",
        ),
    ] {
        assert_eq!(
            for_row(
                for_line,
                &[assertion],
                json!({"xs": xs, "z": "a"}),
                json!({"k": "a", "min": 0}),
            ),
            ("not_an_object".to_string(), message.to_string()),
            "{for_line} {assertion}"
        );
    }
}

#[test]
fn sentences_that_read_no_alias_and_walk_one_list_each_keep_their_own_parts() {
    let es = json!([{"m": null}, {"zz": "s", "m": null}]);
    for (assertions, cause, message) in [
        (
            [
                "count of es whose zz is at least $params.min is 1",
                "count of es whose zz is m named by $params.k is 0",
            ],
            "unusable",
            "$params.min is missing; item 1 of es: zz is missing; item 2 of es: zz is \"s\", which isn't a number; $params.k is missing; item 1 of es: zz is missing, and m is null; and 1 more",
        ),
        (
            ["every es.zz is 1", "every es.m is 1"],
            "unusable",
            "item 1 of es: zz is missing; item 2 of es: zz is \"s\", which isn't a number; item 1 of es: m is null; and 1 more",
        ),
    ] {
        assert_eq!(
            for_row(
                "every ks as k",
                &assertions,
                json!({"ks": ["a"], "es": es}),
                json!({}),
            ),
            (cause.to_string(), message.to_string()),
            "{assertions:?}"
        );
    }
}

#[test]
fn a_root_that_a_sentence_reading_no_alias_reads_is_said_with_that_sentence() {
    for (for_line, assertions, subject, params, message) in [
        (
            "every xs as x",
            vec!["x.v is at least zb", "zb is at least 1", "w is 1"],
            json!({"zb": "s", "xs": [{"v": 1}]}),
            json!({}),
            "zb is \"s\", which isn't a number; w is missing",
        ),
        (
            "every o named by $params.k as x",
            vec!["$params.k is \"a\"", "w is 1", "x is 1"],
            json!({"o": {"a": [1]}}),
            json!({"k": 3}),
            "$params.k is 3, which isn't text; w is missing",
        ),
        (
            "every xs whose v is in $params.l as x",
            vec![
                "x.v is at least $params.min",
                "count of es whose zz is at least $params.min is 1",
            ],
            json!({"xs": [{"v": 1}], "es": []}),
            json!({"min": "s", "l": null}),
            "$params.min is \"s\", which isn't a number; $params.l is null",
        ),
    ] {
        assert_eq!(
            for_row(for_line, &assertions, subject, params),
            ("unusable".to_string(), message.to_string()),
            "{for_line} {assertions:?}"
        );
    }
}

#[test]
fn a_problem_a_sentence_that_reads_no_alias_gave_isnt_said_again_under_an_item() {
    for assertions in [
        ["count of es is 1", "every es.m named by k is 1"],
        ["every es.m named by k is 1", "count of es is 1"],
    ] {
        assert_eq!(
            for_row(
                "every ks as k",
                &assertions,
                json!({"ks": ["v"], "es": null}),
                json!({}),
            ),
            ("null".to_string(), "es is null".to_string()),
            "{assertions:?}"
        );
    }
}

#[test]
fn an_item_that_isnt_an_object_is_said_when_the_sort_key_cant_be_read() {
    for (params, key) in [
        (json!({}), "$params.k is missing"),
        (json!({"k": 3}), "$params.k is 3, which isn't text"),
    ] {
        for assertion in ["x.v exists", "count of es whose zz is m named by x.k is 0"] {
            assert_eq!(
                for_row(
                    "first of xs sorted by m named by $params.k as x",
                    &[assertion],
                    json!({"xs": [{"v": 1}, "str"], "es": [{"zz": 1}]}),
                    params.clone(),
                ),
                (
                    "not_an_object".to_string(),
                    format!(
                        "{key}; item 1 of xs: m is missing; item 2 of xs is \"str\", which isn't an object"
                    )
                ),
                "{params} {assertion}"
            );
        }
    }
}

#[test]
fn an_items_own_problem_is_said_beside_a_second_list_whose_items_arent_objects_when_a_key_isnt_text()
 {
    let xs = json!([{"v": "s", "k": "a"}, {"v": 1, "m": [5]}]);
    let by_z = "z is 3, which isn't text; item 1 of xs: x.m named by z is missing; item 1 of xs: item 1 of es is 3, which isn't an object; item 2 of xs: item 1 of es is 3, which isn't an object";
    for (for_line, assertion, params, message) in [
        (
            "every xs as x, every es as e",
            "x.m named by z is 1",
            json!({}),
            by_z,
        ),
        (
            "some xs as x, every es, if any, as e",
            "x.m named by z is 1",
            json!({}),
            by_z,
        ),
        (
            "every xs as x, every es as e",
            "x.m named by $params.k is 1",
            json!({"k": 3}),
            "$params.k is 3, which isn't text; item 1 of xs: x.m is missing; item 1 of xs: item 1 of es is 3, which isn't an object; item 2 of xs: x.m is [5], which isn't an object; item 2 of xs: item 1 of es is 3, which isn't an object",
        ),
    ] {
        assert_eq!(
            for_row(
                for_line,
                &[assertion, "e.zz is x.v"],
                json!({"xs": xs, "es": [3], "z": 3}),
                params,
            ),
            ("not_an_object".to_string(), message.to_string()),
            "{for_line} {assertion}"
        );
    }
}

#[test]
fn a_problem_two_sentences_that_read_no_alias_give_is_said_with_the_first() {
    for (assertions, message) in [
        (
            [
                "every es.zz is 1",
                "count of es whose zz is m named by $params.k is 0",
            ],
            "es is null; $params.k is 3, which isn't text",
        ),
        (
            [
                "count of es whose zz is m named by $params.k is 0",
                "every es.zz is 1",
            ],
            "$params.k is 3, which isn't text; es is null",
        ),
    ] {
        assert_eq!(
            for_row(
                "every ks as k",
                &assertions,
                json!({"ks": ["a"], "es": null}),
                json!({"k": 3}),
            ),
            ("unusable".to_string(), message.to_string()),
            "{assertions:?}"
        );
    }
}

#[test]
fn an_item_a_second_lines_whose_cant_decide_is_said_beside_what_else_fails() {
    for (assertion, message) in [
        (
            "x.v is at least zb",
            "zb is [1], which isn't a number; item 1 of xs is [1], which isn't an object; item 2 of xs: item 1 of x.ys: n is \"s\", which isn't a number",
        ),
        (
            "y.n is 1",
            "item 1 of xs is [1], which isn't an object; item 2 of xs: item 1 of x.ys: n is \"s\", which isn't a number; item 2 of xs: item 2 of x.ys: y.n is 3",
        ),
    ] {
        assert_eq!(
            for_row(
                "every xs as x, every x.ys whose n is at least x.v as y",
                &[assertion],
                json!({"xs": [[1], {"v": 1, "ys": [{"n": "s"}, {"n": 3}]}], "zb": [1]}),
                json!({}),
            ),
            ("not_an_object".to_string(), message.to_string()),
            "{assertion}"
        );
    }
}

#[test]
fn a_sort_key_from_params_that_arent_an_object_says_only_the_params_once() {
    for (assertion, message) in [
        ("x.v exists", "$params is 3, which isn't an object"),
        (
            "w exists",
            "w is missing; $params is 3, which isn't an object",
        ),
    ] {
        assert_eq!(
            for_row(
                "first of xs sorted by m named by $params.k as x",
                &[assertion],
                json!({"xs": [{"v": 1, "m": null}, {"v": 2, "m": null}]}),
                json!(3),
            ),
            ("unusable".to_string(), message.to_string()),
            "{assertion}"
        );
    }
}

#[test]
fn a_root_is_said_with_the_sentence_that_cant_read_it_and_not_with_a_sentence_that_reads_no_alias_and_reads_it_fine()
 {
    for (for_line, assertions, subject, params, message) in [
        (
            "every o named by $params.k as x",
            vec!["x.m named by z is 1", "z is in $params.l"],
            json!({"z": 1, "o": {"a": [{"m": {"a": 1}}]}}),
            json!({}),
            "$params.l is missing; $params.k is missing; z is 1, which isn't text",
        ),
        (
            "every o named by $params.k as x",
            vec!["z is in $params.l", "x.m named by z is 1"],
            json!({"z": 1, "o": {"a": [{"m": {"a": 1}}]}}),
            json!({}),
            "$params.l is missing; $params.k is missing; z is 1, which isn't text",
        ),
        (
            "every ks as k",
            vec!["z is in $params.l", "w is 1", "z is at least 1"],
            json!({"ks": ["a"], "z": "s"}),
            json!({}),
            "$params.l is missing; w is missing; z is \"s\", which isn't a number",
        ),
        (
            "every xs as x",
            vec!["z is in $params.l", "w is 1", "x.m named by z is 1"],
            json!({"z": 1, "xs": [{"m": {"a": 1}}]}),
            json!({"l": [1, 2]}),
            "w is missing; z is 1, which isn't text",
        ),
        (
            "every xs as x",
            vec!["w is 1", "z is in $params.l", "x.m named by z is 1"],
            json!({"z": 1, "xs": [{"m": {"a": 1}}]}),
            json!({"l": [1, 2]}),
            "w is missing; z is 1, which isn't text",
        ),
        (
            "every xs as x",
            vec!["z is 1", "w is 1", "x.m named by z is 1"],
            json!({"z": 1, "xs": [{"m": {"a": 1}}]}),
            json!({}),
            "w is missing; z is 1, which isn't text",
        ),
        (
            "every xs as x",
            vec!["z exists", "w is 1", "x.m named by z is 1"],
            json!({"z": 1, "xs": [{"m": {"a": 1}}]}),
            json!({}),
            "w is missing; z is 1, which isn't text",
        ),
        (
            "every xs as x",
            vec![
                "count of es whose zz is z is 0",
                "w is 1",
                "x.m named by z is 1",
            ],
            json!({"z": 1, "xs": [{"m": {"a": 1}}], "es": []}),
            json!({}),
            "w is missing; z is 1, which isn't text",
        ),
    ] {
        assert_eq!(
            for_row(for_line, &assertions, subject, params),
            ("unusable".to_string(), message.to_string()),
            "{for_line} {assertions:?}"
        );
    }
}

#[test]
fn a_walked_list_is_a_root_named_by_its_path_so_its_own_sentence_says_it_first() {
    assert_eq!(
        for_row(
            "every xs as x",
            &[
                "x.v is 1",
                "every es.m named by $params.k is 1",
                "count of es whose zz is at least z is 0"
            ],
            json!({"xs": [{"v": 1}], "es": "s", "z": 3}),
            json!({"k": 3}),
        ),
        (
            "unusable".to_string(),
            "$params.k is 3, which isn't text; es is \"s\", which isn't an object; es is \"s\", which isn't a list or an object".to_string()
        )
    );
}

#[test]
fn a_value_a_sentence_that_reads_no_alias_already_said_isnt_said_again_under_each_item() {
    for (assertions, said) in [
        (["z is 1", "x.v is at least z"], "z is 5"),
        (["x.v is at least z", "z is 1"], "z is 5"),
        (
            ["$params.q is 1", "x.v is at least $params.q"],
            "$params.q is 5",
        ),
        (
            ["count of es is 1", "x.v is at least count of es"],
            "count of es is 4",
        ),
        (
            ["sum of es is 1", "x.v is at least sum of es"],
            "sum of es is 10",
        ),
    ] {
        assert_eq!(
            for_tree(
                "every xs as x",
                &assertions,
                json!({"xs": [{"v": 1}, {"v": 3}], "es": [1, 2, 3, 4], "z": 5}),
                json!({"q": 5}),
            ),
            format!("{said}; item 1 of xs: x.v is 1; item 2 of xs: x.v is 3"),
            "{assertions:?}"
        );
    }
}

#[test]
fn a_list_a_sentence_that_reads_no_alias_already_said_isnt_said_again_under_each_item() {
    for assertions in [
        ["every es.zz is 1", "sum of es.m named by k is 1"],
        ["every es.zz is 1", "count of es.m named by k is 1"],
        ["sum of es.m named by k is 1", "every es.zz is 1"],
    ] {
        assert_eq!(
            for_tree(
                "every ks as k",
                &assertions,
                json!({"es": null, "ks": ["a", "v"]}),
                json!({}),
            ),
            "es is null",
            "{assertions:?}"
        );
    }
}

#[test]
fn an_item_merged_with_one_of_the_same_name_keeps_each_text_once() {
    use crate::cause::Cause;
    use crate::ops::clause::Clause;
    let null =
        |text: &str| Clause::item("item 2 of x.ys", Cause::Null, text.to_string(), Vec::new());
    let mut said = vec![null("item 2 of x.ys is null")];
    for text in [
        "item 2 of x.ys is null, which isn't an object",
        "item 2 of x.ys is null",
        "item 2 of x.ys is null, which isn't an object",
    ] {
        super::merge_clause(&mut said, &null(text));
    }
    assert_eq!(
        crate::ops::clause::lines(&said),
        [
            "item 2 of x.ys is null",
            "item 2 of x.ys is null, which isn't an object"
        ]
    );
}

#[test]
fn two_sentences_that_say_different_problems_of_one_item_of_a_list_under_the_item_say_both() {
    assert_eq!(
        for_tree(
            "every xs as x",
            &["every x.ys exists", "sum of x.ys.n is 3"],
            json!({"xs": [{"v": 2, "ys": [{"n": 1}, null]}]}),
            json!({}),
        ),
        "item 1 of xs: item 2 of x.ys is null, and item 2 of x.ys is null, which isn't an object"
    );
    assert_eq!(
        for_tree(
            "every xs as x",
            &["sum of x.ys.n is 3", "every x.ys exists"],
            json!({"xs": [{"v": 2, "ys": [{"n": 1}, null]}]}),
            json!({}),
        ),
        "item 1 of xs: item 2 of x.ys is null, which isn't an object, and item 2 of x.ys is null"
    );
}

#[test]
fn sentences_that_say_two_problems_of_one_item_of_a_list_under_the_item_say_each_once() {
    for (assertions, said) in [
        (
            vec![
                "every x.ys exists",
                "sum of x.ys.n is 3",
                "every x.ys.n is 1",
            ],
            "item 1 of xs: item 2 of x.ys is null, and item 2 of x.ys is null, which isn't an object",
        ),
        (
            vec![
                "sum of x.ys.n is 3",
                "every x.ys exists",
                "sum of x.ys.n is 4",
            ],
            "item 1 of xs: item 2 of x.ys is null, which isn't an object, and item 2 of x.ys is null",
        ),
        (
            vec!["every x.ys exists", "every x.ys.n is 1"],
            "item 1 of xs: item 2 of x.ys is null, and item 2 of x.ys is null, which isn't an object",
        ),
        (
            vec!["every x.ys exists", "sum of x.ys.n is 3", "x.v is 1"],
            "item 1 of xs: item 2 of x.ys is null, and item 2 of x.ys is null, which isn't an object; item 1 of xs: x.v is 2",
        ),
    ] {
        assert_eq!(
            for_tree(
                "every xs as x",
                &assertions,
                json!({"xs": [{"v": 2, "ys": [{"n": 1}, null]}]}),
                json!({}),
            ),
            said,
            "{assertions:?}"
        );
    }
}

#[test]
fn an_alias_read_whole_keeps_its_problem_beside_an_item_a_later_lines_whose_cant_read() {
    for for_line in [
        "every xs as x, every es whose zz is x.v as e",
        "every xs as x, some es whose zz is x.v as e",
        "every xs as x, first of es whose zz is x.v as e",
        "some xs as x, every es whose zz is x.v as e",
        "first of xs as x, every es whose zz is x.v as e",
    ] {
        for (assertions, said) in [
            (&["m named by x is 1"][..], "x is 3, which isn't text"),
            (&["x.m named by x is 1"][..], "x is 3, which isn't text"),
            (
                &["m named by x is 1", "count of x.ys is 1"][..],
                "x is 3, which isn't text",
            ),
            (
                &["count of x.ys is 1", "m named by x is 1"][..],
                "x is 3, which isn't text",
            ),
        ] {
            assert_eq!(
                for_row(
                    for_line,
                    assertions,
                    json!({"xs": [3], "es": [{"zz": 1}], "m": {"a": 1}}),
                    json!({}),
                ),
                (
                    "not_an_object".to_string(),
                    format!("item 1 of xs: {said}; item 1 of xs is 3, which isn't an object")
                ),
                "{for_line} {assertions:?}"
            );
        }
    }
}

#[test]
fn an_alias_read_whole_that_can_be_read_isnt_said_beside_an_item_a_later_lines_whose_cant_read() {
    for assertions in [
        &["x is 1"][..],
        &["x is m"][..],
        &["m named by x is 1", "x is 1"][..],
    ] {
        let said = if assertions.len() == 2 {
            "item 1 of xs: x is 3, which isn't text; item 1 of xs is 3, which isn't an object"
        } else {
            "item 1 of xs is 3, which isn't an object"
        };
        assert_eq!(
            for_row(
                "every xs as x, every es whose zz is x.v as e",
                assertions,
                json!({"xs": [3], "es": [{"zz": 1}], "m": {"a": 1}}),
                json!({}),
            ),
            ("not_an_object".to_string(), said.to_string()),
            "{assertions:?}"
        );
    }
}

#[test]
fn an_alias_read_whole_keeps_its_problem_beside_an_item_a_later_lines_path_cant_walk() {
    for for_line in [
        "every xs as x, every x.ys as y",
        "every xs as x, some x.ys as y",
        "every xs as x, first of x.ys as y",
        "every xs as x, every x.ys whose n is 1 as y",
        "some xs as x, every x.ys as y",
    ] {
        for assertions in [
            &["m named by x is 1"][..],
            &["x.m named by x is 1"][..],
            &["m named by x is 1", "y.n is 1"][..],
            &["x is 1", "m named by x is 1"][..],
        ] {
            assert_eq!(
                for_row(
                    for_line,
                    assertions,
                    json!({"xs": [3], "m": {"a": 1}}),
                    json!({}),
                ),
                (
                    "not_an_object".to_string(),
                    "item 1 of xs: x is 3, which isn't text; item 1 of xs is 3, which isn't an object"
                        .to_string()
                ),
                "{for_line} {assertions:?}"
            );
        }
    }
}

#[test]
fn an_alias_read_whole_is_said_before_an_item_that_only_a_sentence_finds_isnt_an_object() {
    for for_line in [
        "every xs as x, every es as e",
        "every xs as x, every es whose zz is 1 as e",
    ] {
        assert_eq!(
            for_row(
                for_line,
                &["m named by x is 1", "x.v is 1"],
                json!({"xs": [3], "es": [{"zz": 1}], "m": {"a": 1}}),
                json!({}),
            ),
            (
                "not_an_object".to_string(),
                "item 1 of xs: x is 3, which isn't text; item 1 of xs is 3, which isn't an object"
                    .to_string()
            ),
            "{for_line}"
        );
    }
}

#[test]
fn an_alias_key_read_whole_counts_before_its_item_when_a_row_says_and_n_more() {
    assert_eq!(
        for_row(
            "every xs as x, every es whose zz is x.v as e",
            &["m named by x is 1"],
            json!({"xs": [3, 3], "es": [{"zz": 1}], "m": {"a": 1}}),
            json!({}),
        ),
        (
            "not_an_object".to_string(),
            "item 1 of xs: x is 3, which isn't text; item 1 of xs is 3, which isn't an object; item 2 of xs: x is 3, which isn't text; and 1 more"
                .to_string()
        )
    );
}

#[test]
fn a_count_under_a_for_line_says_an_empty_list_once_and_each_item_under_its_item() {
    for (xs, said) in [
        (
            json!([{"ys": [{}]}]),
            "$params.cs is []; item 1 of xs: item 1 of m.ys: v is missing",
        ),
        (
            json!([{}]),
            "$params.cs is []; item 1 of xs: m.ys is missing",
        ),
        (json!([null]), "$params.cs is []; item 1 of xs: m is null"),
    ] {
        let found = row_with(
            "every xs as m",
            json!("count of m.ys whose v is in $params.cs.name is 0"),
            json!({"xs": xs}),
            json!({"cs": []}),
        );
        assert_eq!(found["message"], said, "{xs}");
    }
}

#[test]
fn a_for_lines_whose_says_an_empty_list_on_a_list_entry_as_a_null_list() {
    for (cs, root) in [(json!(null), "null"), (json!([]), "[]")] {
        let found = row_with(
            "every xs whose v is in $params.cs.name as m",
            json!("m.v exists"),
            json!({"xs": []}),
            json!({"cs": cs}),
        );
        assert_eq!(
            entries(&found["failures"]),
            [
                format!(
                    "list xs {}: $params.cs is {root}",
                    found["cause"].as_str().unwrap()
                ),
                "list xs value: xs is []".to_string(),
            ],
            "{cs}"
        );
    }
}

#[test]
fn a_list_after_is_in_ignoring_case_on_an_assertion_fails_the_for_row_with_the_worst_cause_of_its_items()
 {
    let params = json!({"l": ["a", null]});
    for (line, xs, cause, message) in [
        (
            "every xs as e",
            json!([]),
            "null",
            "item 2 of $params.l is null; xs is []",
        ),
        (
            "every xs as e",
            json!([{"v": "A"}]),
            "null",
            "item 2 of $params.l is null",
        ),
        (
            "some xs as e",
            json!([{"v": "A"}]),
            "null",
            "item 2 of $params.l is null",
        ),
        (
            "every xs, if any, as e",
            json!([]),
            "null",
            "item 2 of $params.l is null",
        ),
    ] {
        let one = row_with(
            line,
            json!("e.v is in $params.l ignoring case"),
            json!({"xs": xs}),
            params.clone(),
        );
        assert_eq!(
            (line, &one["cause"], &one["message"]),
            (line, &json!(cause), &json!(message))
        );
    }
    let field = row_with(
        "every xs as e",
        json!("e.v is in allowed ignoring case"),
        json!({"xs": [{"v": "A"}], "allowed": ["a", null]}),
        json!({}),
    );
    assert_eq!(field["cause"], "null");
    let number = row_with(
        "every xs as e",
        json!("e.v is in $params.l ignoring case"),
        json!({"xs": []}),
        json!({"l": ["a", null, 3]}),
    );
    assert_eq!(number["cause"], "unusable");
    let missing = row_with(
        "every xs as e",
        json!("e.v is in $params.l ignoring case"),
        json!({}),
        params,
    );
    assert_eq!(missing["cause"], "absent");
}

#[test]
fn a_for_assertion_lists_a_list_after_is_in_ignoring_case_it_cant_use_as_unusable() {
    let row = row_with(
        "every xs as e",
        json!("e.v is in $params.l ignoring case"),
        json!({"xs": []}),
        json!({"l": ["a", null]}),
    );
    assert_eq!(
        row["failures"][0]["inputs"],
        json!([{"locations": ["$params:/l"], "name": "$params.l", "outcome": "unusable", "value": ["a", null]}])
    );
    let missing = row_with(
        "every xs as e",
        json!("e.v is in $params.l ignoring case"),
        json!({}),
        json!({"l": ["a", null]}),
    );
    assert_eq!(
        missing["failures"][0]["inputs"],
        row["failures"][0]["inputs"]
    );
}

fn alias_root_faults(subject: Value, walked_roots: bool) -> Vec<(crate::cause::Cause, String)> {
    let line = ergo_policy_sentences::parse_for("every ms as m, every rows, if any, as r").unwrap();
    let parsed = ergo_policy_sentences::parse_check("r.v is in m.ys.name")
        .unwrap()
        .assertions;
    let checked = super::lower_for(
        &line,
        &parsed,
        &["p".to_string()],
        &crate::lower::Scope::new(),
    )
    .unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("not a for line");
    };
    let input = json!({"things": [subject]});
    let params = json!({});
    let mut ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    ctx.aliases.insert(
        line.items[0].alias.clone(),
        crate::path::Located {
            value: &input["things"][0]["ms"][0],
            location: crate::path::Location::input_root()
                .key("things")
                .index(0)
                .key("ms")
                .index(0),
        },
    );
    let forms = super::root_forms(&line.sentences[0].check);
    let faults = if walked_roots {
        crate::ops::reading_walked_roots(|| super::sentence_root_faults(&forms, &ctx))
    } else {
        super::sentence_root_faults(&forms, &ctx)
    };
    faults
        .into_iter()
        .map(|(cause, pieces)| (cause, pieces.join("; ")))
        .collect()
}

#[test]
fn an_empty_list_read_through_an_earlier_alias_is_a_root_fault_when_the_walked_roots_are_read() {
    let empty = json!({"rows": [], "ms": [{"ys": []}]});
    assert_eq!(
        alias_root_faults(empty.clone(), true),
        vec![(crate::cause::Cause::Value, "m.ys is []".to_string())]
    );
    assert_eq!(alias_root_faults(empty, false), vec![]);
    let named = json!({"rows": [], "ms": [{"ys": [{"name": "a"}]}]});
    assert_eq!(alias_root_faults(named, true), vec![]);
}

#[test]
fn an_items_own_problem_beside_a_root_its_sentence_cant_read_is_an_item_entry_under_the_sentence() {
    let row = row_with(
        "every ws as w, every ys whose n is in $params.z as x",
        json!(["z is 1", "w.v is at least $params.min"]),
        json!({"z": 1, "ws": [{"v": 1}, {"v": "a"}, {}], "ys": [{"n": 1}]}),
        json!({"min": null, "z": [1]}),
    );
    assert_eq!(
        row["message"],
        "$params.min is null; item 2 of ws: w.v is \"a\", which isn't a number; item 3 of ws: w.v is missing"
    );
    assert_eq!(row["cause"], "unusable");
    assert_eq!(
        entries(&row["failures"]),
        [
            "assertion w.v is at least $params.min unusable: $params.min is null",
            "  item item 2 of ws unusable: w.v is \"a\", which isn't a number",
            "  item item 3 of ws absent: w.v is missing"
        ]
    );
}

#[test]
fn an_item_of_a_second_list_its_whose_cant_read_sits_on_the_row_after_the_sentences() {
    let row = row(
        "every commits as c, every approvers whose commit is c.id as ap",
        json!("ap.ok is true"),
        json!({
            "commits": [{"id": "c1"}],
            "approvers": [{"commit": "c1", "ok": false}, {"ok": true}]
        }),
    );
    assert_eq!(
        row["message"],
        "item 1 of commits: item 1 of approvers: ap.ok is false; item 1 of commits: item 2 of approvers: commit is missing"
    );
    assert_eq!(
        entries(&row["failures"]),
        [
            "assertion ap.ok is true value: ",
            "  item item 1 of commits value: ",
            "    item item 1 of approvers value: ap.ok is false",
            "item item 1 of commits absent: ",
            "  item item 2 of approvers absent: commit is missing"
        ]
    );
}

#[test]
fn a_sentence_that_reads_only_the_first_alias_has_an_entry_for_an_item_whose_second_list_fails() {
    let row = row(
        "every ws as w, every w.ys as y",
        json!(["y is 1", "w.n is 1", "z is 3"]),
        json!({"z": 2, "ws": [{"n": 2, "ys": [1]}, {"n": 2, "ys": null}, {"n": 1}]}),
    );
    assert_eq!(
        row["message"],
        "z is 2; item 1 of ws: w.n is 2; item 2 of ws: w.n is 2; item 2 of ws: w.ys is null; item 3 of ws: w.ys is missing"
    );
    assert_eq!(
        entries(&row["failures"]),
        [
            "assertion w.n is 1 value: ",
            "  item item 1 of ws value: w.n is 2",
            "  item item 2 of ws value: w.n is 2",
            "assertion z is 3 value: z is 2",
            "item item 2 of ws null: ",
            "  list w.ys null: w.ys is null",
            "item item 3 of ws absent: ",
            "  list w.ys absent: w.ys is missing"
        ]
    );
}

#[test]
fn a_second_list_whose_key_cant_be_read_has_an_entry_only_where_it_fails_whatever_the_key() {
    let row = row_with(
        "every ws as w, every w.o named by $params.k as x",
        json!("x is 1"),
        json!({"ws": [{"o": {"a": [1]}}, {"o": "s"}, {}]}),
        json!({}),
    );
    assert_eq!(
        row["message"],
        "$params.k is missing; item 2 of ws: w.o is \"s\", which isn't a list or an object; item 3 of ws: w.o is missing"
    );
    assert_eq!(
        entries(&row["failures"]),
        [
            "item item 2 of ws unusable: ",
            "  list w.o unusable: w.o is \"s\", which isn't a list or an object",
            "item item 3 of ws absent: ",
            "  list w.o absent: w.o is missing"
        ]
    );
    assert_eq!(
        row["failures"][0]["failures"][0]["inputs"],
        json!([{"name": "w.o", "value": "s", "outcome": "unusable", "locations": ["/things/0/ws/1/o"]}])
    );
    assert_eq!(
        row["failures"][1]["failures"][0]["inputs"],
        json!([{"name": "w.o", "value": null, "outcome": "absent", "locations": ["/things/0/ws/2"]}])
    );
    let fine = row_with(
        "every ws as w, every w.o named by $params.k as x",
        json!(["x is 1", "w.n is 1"]),
        json!({"ws": [{"o": {"a": [1]}, "n": 2}, {"o": {"a": [1]}, "n": 1}]}),
        json!({"k": 3}),
    );
    assert_eq!(
        entries(&fine["failures"]),
        [
            "assertion w.n is 1 value: ",
            "  item item 1 of ws value: w.n is 2"
        ]
    );
}

#[test]
fn a_sort_key_that_cant_be_read_is_a_row_input_and_an_item_has_an_entry_only_for_its_own_problem() {
    let row = row_with(
        "first of rows sorted by m named by $params.km as r",
        json!("r.v is 1"),
        json!({"rows": [{"m": [5, 1]}, {"m": {"a": 1}}, {"v": 1}]}),
        json!({}),
    );
    assert_eq!(
        row["message"],
        "$params.km is missing; item 1 of rows: m is [5, 1], which isn't an object; item 3 of rows: m is missing"
    );
    assert_eq!(
        entries(&row["failures"]),
        [
            "item item 1 of rows unusable: m is [5, 1], which isn't an object",
            "item item 3 of rows absent: m is missing"
        ]
    );
    assert_eq!(row["failures"][1]["inputs"][0]["name"], "rows[2].m");
    for rows in [json!([{"m": [5, 1]}]), json!([]), json!({})] {
        let row = row_with(
            "first of rows sorted by m named by $params.km as r",
            json!("r.v is 1"),
            json!({ "rows": rows }),
            json!({}),
        );
        let keys: Vec<&Value> = row["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|input| input["name"] == "$params.km")
            .collect();
        assert_eq!(
            keys,
            [
                &json!({"name": "$params.km", "value": null, "outcome": "absent", "locations": ["$params:"]})
            ],
            "{rows}"
        );
    }
}

#[test]
fn an_items_own_problem_joined_with_a_root_of_the_second_whose_is_said_once_in_the_entries() {
    let row = row_with(
        "every ws as w, every w.ys whose n is w.n as y",
        json!(["y.n is 1", "w.v is at least $params.min"]),
        json!({"ws": [{"n": 1, "v": 1, "ys": [{"n": 1}]}, {"v": "a"}, {"n": 1, "v": 2, "ys": null}]}),
        json!({"min": null}),
    );
    assert_eq!(
        row["message"],
        "$params.min is null; item 2 of ws: w.n is missing, and w.v is \"a\", which isn't a number; item 2 of ws: w.ys is missing; item 3 of ws: w.ys is null"
    );
    let said = entries(&row["failures"]);
    assert_eq!(
        said[..2],
        [
            "assertion w.v is at least $params.min unusable: $params.min is null",
            "  item item 2 of ws unusable: w.v is \"a\", which isn't a number"
        ]
    );
    assert_eq!(
        said.iter()
            .filter(|entry| entry.contains("w.v is \"a\""))
            .count(),
        1,
        "{said:?}"
    );
    assert_eq!(
        row["failures"][0]["failures"][0]["inputs"][0]["outcome"],
        "unusable"
    );
}

#[test]
fn a_root_a_sentence_reads_sits_on_its_assertion_and_not_on_an_item_of_the_second_list() {
    let row = row_with(
        "every ws as w, every w.ys as x",
        json!("x.v is at least $params.min"),
        json!({"ws": [{"ys": [{"v": 3}, {}]}]}),
        json!({"min": 2}),
    );
    let assertion = &row["failures"][0];
    let inputs = |entry: &Value| -> Vec<String> {
        entry["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|input| input["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(inputs(assertion), ["$params.min"]);
    assert_eq!(inputs(&assertion["failures"][0]["failures"][0]), ["x.v"]);
}

#[test]
fn a_first_alias_sentence_that_says_its_right_side_is_said_once_and_its_assertion_lists_the_root() {
    let row = row_with(
        "every ws as w, every w.ys as y",
        json!(["w.v is in $params.z", "y.n is 1"]),
        json!({"ws": [{"v": 3, "ys": []}]}),
        json!({"z": [1, 2]}),
    );
    assert_eq!(
        row["message"],
        "item 1 of ws: w.v is 3, and $params.z is [1, 2]; item 1 of ws: w.ys is []"
    );
    assert_eq!(
        entries(&row["failures"]),
        [
            "assertion w.v is in $params.z value: ",
            "  item item 1 of ws value: w.v is 3, and $params.z is [1, 2]",
            "item item 1 of ws value: ",
            "  list w.ys value: w.ys is []"
        ]
    );
    let names: Vec<&str> = row["failures"][0]["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|input| input["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["$params.z"]);
}

#[test]
fn a_list_entry_of_the_first_list_takes_the_cause_of_what_it_says() {
    let row = row_with(
        "every ws as w, every w.ys whose n is w.n as y",
        json!(["y.n is 1", "w.v is at least $params.min"]),
        json!({"ws": [{"n": 1, "v": 1, "ys": [{"n": 1}]}, {"v": "a"}]}),
        json!({"min": null}),
    );
    assert!(
        entries(&row["failures"])
            .contains(&"list ws absent: item 2 of ws: w.n is missing".to_string()),
        "{:?}",
        entries(&row["failures"])
    );
}

#[test]
fn a_root_of_the_second_whose_joined_with_a_first_alias_sentence_is_said_by_an_entry() {
    let row = row_with(
        "some ws as w, every ys whose n is w.n as y",
        json!(["y.n is w.n", "w.v is in $params.z"]),
        json!({"ws": [{"v": "a", "n": null}], "ys": [{}]}),
        json!({"z": [1, 2]}),
    );
    assert_eq!(
        row["message"],
        "item 1 of ws: w.n is null, and w.v is \"a\", which isn't a number; item 1 of ws: item 1 of ys: n is missing"
    );
    let said = entries(&row["failures"]);
    assert!(
        said.iter()
            .any(|entry| entry.ends_with("item 1 of ws: w.n is null")),
        "{said:?}"
    );
}

#[test]
fn a_clause_two_sentences_give_one_item_is_said_once_whoever_owns_it() {
    let got = row(
        "every xs as x",
        json!(["x.v exists", "x.v is 1"]),
        json!({"xs": [{}]}),
    );
    assert_eq!(got["message"], "item 1 of xs: x.v is missing");
    assert_eq!(
        entries(&got["failures"]),
        [
            "assertion x.v exists value: ",
            "  item item 1 of xs value: x.v is missing",
            "assertion x.v is 1 absent: ",
            "  item item 1 of xs absent: x.v is missing",
        ]
    );
}

#[test]
fn a_sort_key_named_by_the_first_alias_is_picked_per_item_of_the_first_list_as_a_whose_is() {
    let es = json!([{"v": 1, "m": {"q": 1}}]);
    for (first, xs, cause, said) in [
        ("every xs as x", json!([]), "value", "xs is []"),
        ("some xs as x", json!([]), "value", "xs is []"),
        ("every xs as x", json!(null), "null", "xs is null"),
        ("some xs as x", json!(null), "null", "xs is null"),
        ("every xs, if any, as x", json!([]), "satisfied", ""),
    ] {
        for pick in ["first of", "last of"] {
            let line = format!("{first}, {pick} es sorted by m named by x as e");
            assert_eq!(
                for_row(
                    &line,
                    &["e.v is 1"],
                    json!({"xs": xs.clone(), "es": es.clone()}),
                    json!({})
                ),
                (cause.to_string(), said.to_string()),
                "{line} on {xs}"
            );
        }
    }
}

#[test]
fn a_sort_key_named_by_the_first_alias_that_cannot_be_read_is_said_under_its_item_of_the_first_list()
 {
    let found = row(
        "every xs as x, first of es sorted by m named by x as e",
        json!(["e.v is 1"]),
        json!({"xs": [3], "es": [{"v": 1, "m": {"q": 1}}]}),
    );
    assert_eq!(
        entries(&found["failures"]),
        [
            "item item 1 of xs unusable: ",
            "  item item 1 of es unusable: x is 3, which isn't text"
        ]
    );
}

#[test]
fn a_tie_on_a_sort_key_named_by_the_first_alias_is_said_under_the_item_of_the_first_list() {
    assert_eq!(
        for_row(
            "every xs as x, first of es sorted by m named by x as e",
            &["e.v is 1"],
            json!({"xs": ["q", "r"], "es": [{"v": 1, "m": {"q": 1, "r": 1}}, {"v": 2, "m": {"q": 1, "r": 2}}]}),
            json!({})
        ),
        (
            "ambiguous".to_string(),
            "item 1 of xs: item 1 and item 2 of es tie on m named by x".to_string()
        )
    );
}

#[test]
fn an_exists_condition_on_a_for_line_that_finds_its_field_missing_leaves_the_item_out_whatever_the_other_conditions_give()
 {
    for line in [
        "every xs whose v exists and whose v is 1 as x",
        "every xs whose v is 1 and whose v exists as x",
    ] {
        assert_eq!(
            cause(
                line,
                json!(["x.v is 1"]),
                json!({"xs": [{"v": 1}, {"v": null}, {"w": 2}]})
            ),
            "satisfied",
            "{line}"
        );
    }
}

#[test]
fn a_count_beside_a_plus_in_a_sentence_reads_its_root_once_before_any_item_on_an_empty_list() {
    for assertion in [
        "x.n is at least count of zs plus 1",
        "x.n is at least 1 plus count of zs",
        "count of zs plus 1 is at most x.n",
    ] {
        for line in ["every xs, if any, as x", "every xs as x"] {
            let (cause, message) =
                for_row(line, &[assertion], json!({"xs": [], "zs": "s"}), json!({}));
            assert_eq!(cause, "unusable", "{line} / {assertion}");
            assert!(
                message.starts_with("zs is \"s\", which isn't a list or an object"),
                "{line} / {assertion}: {message}"
            );
        }
        assert_eq!(
            for_row(
                "every xs as x",
                &[assertion],
                json!({"xs": [{"n": 5}, {"n": 6}], "zs": null}),
                json!({})
            ),
            ("null".to_string(), "zs is null".to_string()),
            "{assertion}"
        );
    }
}

#[test]
fn a_root_a_plus_adds_in_a_sentence_is_read_once_before_any_item_on_an_empty_list() {
    let params = json!({"q": "s"});
    for (assertion, cause, said) in [
        (
            "x.n is at least zs plus 1",
            "unusable",
            "zs is \"s\", which isn't a number",
        ),
        (
            "1 plus zl is at most x.n",
            "unusable",
            "zl is [1], which isn't a number",
        ),
        (
            "x.n is at least $params.q plus 1",
            "unusable",
            "$params.q is \"s\", which isn't a number",
        ),
        ("x.n is at least 1 plus zn", "null", "zn is null"),
        ("x.n is at least zm plus 1", "absent", "zm is missing"),
    ] {
        let run = |line: &str, xs: Value| {
            for_row(
                line,
                &[assertion],
                json!({"xs": xs, "zs": "s", "zl": [1], "zn": null}),
                params.clone(),
            )
        };
        assert_eq!(
            run("every xs, if any, as x", json!([])),
            (cause.to_string(), said.to_string()),
            "if any, empty / {assertion}"
        );
        assert_eq!(
            run("every xs as x", json!([])),
            (cause.to_string(), format!("{said}; xs is []")),
            "empty / {assertion}"
        );
        assert_eq!(
            run("every xs as x", json!([{"n": 5}, {"n": 6}])),
            (cause.to_string(), said.to_string()),
            "items / {assertion}"
        );
    }
}

#[test]
fn a_sum_in_a_sentence_reads_a_root_that_holds_a_value_it_cant_add_once_before_any_item() {
    let params = json!({"sv": [1, "x"], "sn": [1, null], "sm": {"a": 1, "b": "x"}});
    let subject = |xs: Value| json!({"xs": xs, "pv": [1, "x"], "zx": [1, "x"], "zn": [1, null], "deep": {"v": [1, "x"]}});
    for (assertion, cause, said) in [
        (
            "x.n is at least sum of $params.sv",
            "unusable",
            "item 2 of $params.sv is \"x\", which isn't a number",
        ),
        (
            "x.n is at least sum of $params.sn",
            "null",
            "item 2 of $params.sn is null",
        ),
        (
            "x.n is at least sum of member of $params.sm",
            "unusable",
            "member b of $params.sm is \"x\", which isn't a number",
        ),
        (
            "x.n is at least sum of zx",
            "unusable",
            "item 2 of zx is \"x\", which isn't a number",
        ),
        ("x.n is at least sum of zn", "null", "item 2 of zn is null"),
        (
            "sum of zx plus 1 is at most x.n",
            "unusable",
            "item 2 of zx is \"x\", which isn't a number",
        ),
    ] {
        assert_eq!(
            for_row(
                "every xs, if any, as x",
                &[assertion],
                subject(json!([])),
                params.clone()
            ),
            (cause.to_string(), said.to_string()),
            "if any, empty / {assertion}"
        );
        assert_eq!(
            for_row(
                "every xs as x",
                &[assertion],
                subject(json!([])),
                params.clone()
            ),
            (cause.to_string(), format!("{said}; xs is []")),
            "empty / {assertion}"
        );
        assert_eq!(
            for_row(
                "every xs as x",
                &[assertion],
                subject(json!([{"n": 5}, {"n": 6}])),
                params.clone()
            ),
            (cause.to_string(), said.to_string()),
            "items / {assertion}"
        );
    }
}

const UNDECIDED_COUNTS: [(&str, &str, &str); 7] = [
    (
        "count of zw whose k is at least $params.min is at most x.n",
        "unusable",
        "$params.min is missing; item 2 of zw: k is \"z\", which isn't a number",
    ),
    (
        "count of zw whose k is 1 is at most x.n",
        "unusable",
        "item 2 of zw: k is \"z\", which isn't a number",
    ),
    (
        "count of zw whose k is at least $params.q is at most x.n",
        "unusable",
        "item 2 of zw: k is \"z\", which isn't a number",
    ),
    (
        "count of member of zm whose k is at least 1 is at most x.n",
        "null",
        "member b of zm: k is null",
    ),
    (
        "1 plus count of zw whose k is at least $params.q is at most x.n",
        "unusable",
        "item 2 of zw: k is \"z\", which isn't a number",
    ),
    (
        "count of zw.k that is at least $params.q is at most x.n",
        "unusable",
        "item 2 of zw: k is \"z\", which isn't a number",
    ),
    (
        "count of zw whose k is at least zr is at most x.n",
        "absent",
        "item 1 of zw: zr is missing; item 2 of zw: zr is missing",
    ),
];

fn undecided_subject(xs: Value) -> Value {
    json!({
        "xs": xs,
        "zr": 1,
        "zw": [{"k": 1}, {"k": "z"}],
        "zm": {"a": {"k": 1}, "b": {"k": null}},
    })
}

#[test]
fn root_clauses_say_an_item_a_count_whose_cant_decide_in_a_sentence_once_on_an_empty_list() {
    for (assertion, _, said) in UNDECIDED_COUNTS {
        assert_eq!(
            for_roots(
                "every xs, if any, as x",
                &[assertion],
                undecided_subject(json!([])),
                json!({"q": 1}),
            ),
            said,
            "{assertion}"
        );
    }
}

#[test]
fn a_count_whose_cant_decide_an_item_in_a_sentence_fails_once_before_any_item() {
    for (assertion, cause, said) in UNDECIDED_COUNTS {
        let run = |line: &str, xs: Value| {
            for_row(line, &[assertion], undecided_subject(xs), json!({"q": 1}))
        };
        assert_eq!(
            run("every xs, if any, as x", json!([])),
            (cause.to_string(), said.to_string()),
            "if any, empty / {assertion}"
        );
        assert_eq!(
            run("every xs as x", json!([])),
            (cause.to_string(), format!("{said}; xs is []")),
            "empty / {assertion}"
        );
        for xs in [json!([{"n": 5}]), json!([{"n": 5}, {"n": 6}])] {
            assert_eq!(
                run("every xs as x", xs.clone()),
                (cause.to_string(), said.to_string()),
                "{xs} / {assertion}"
            );
        }
    }
}

const UNDECIDED_OUTSIDE_ROOTS: [(&str, &str, &str); 6] = [
    (
        "count of mm named by $params.key whose k is 1 is at most x.n",
        "unusable",
        "item 2 of mm.zw: k is \"z\", which isn't a number",
    ),
    (
        "count of $params.zw whose k is 1 is at most x.n",
        "unusable",
        "item 2 of $params.zw: k is \"z\", which isn't a number",
    ),
    (
        "count of $input.zw whose k is 1 is at most x.n",
        "unusable",
        "item 2 of $input.zw: k is \"z\", which isn't a number",
    ),
    (
        "count of $params.zn.k that is 1 is at most x.n",
        "absent",
        "item 2 of $params.zn: k is missing",
    ),
    (
        "sum of $input.zm.k that is at least 1 is at most x.n",
        "null",
        "item 2 of $input.zm: k is null",
    ),
    (
        "sum of mm named by $params.key.k that is at least 1 is at most x.n",
        "unusable",
        "$params.key is \"zw\", which isn't an object",
    ),
];

#[test]
fn a_count_whose_cant_decide_an_item_of_a_root_from_params_input_or_a_named_by_key_fails_once_before_any_item()
 {
    let bad = json!([{"k": 1}, {"k": "z"}]);
    let params = json!({"key": "zw", "zw": bad, "zn": [{"k": 1}, {}]});
    for (assertion, cause, said) in UNDECIDED_OUTSIDE_ROOTS {
        let run = |line: &str, xs: Value| {
            let input = json!({
                "things": [{"xs": xs, "mm": {"zw": bad}}],
                "zw": bad,
                "zm": [{"k": 1}, {"k": null}],
            });
            let run = for_run_in(line, &[assertion], input, params.clone());
            (
                run.verdict.cause.name().to_string(),
                run.message.unwrap_or_default(),
            )
        };
        assert_eq!(
            run("every xs, if any, as x", json!([])),
            (cause.to_string(), said.to_string()),
            "if any, empty / {assertion}"
        );
        assert_eq!(
            run("every xs as x", json!([{"n": 5}, {"n": 6}])),
            (cause.to_string(), said.to_string()),
            "two items / {assertion}"
        );
    }
}

#[test]
fn a_count_whose_cant_decide_an_item_of_an_earlier_lines_alias_fails_once_for_that_item() {
    let said = "item 1 of ys: item 2 of y.zw: k is \"z\", which isn't a number";
    for (line, xs) in [
        ("every ys as y, every xs, if any, as x", json!([])),
        ("every ys as y, every xs as x", json!([{"n": 5}, {"n": 6}])),
    ] {
        assert_eq!(
            for_row(
                line,
                &["count of y.zw whose k is 1 is at most x.n"],
                json!({"xs": xs, "ys": [{"zw": [{"k": 1}, {"k": "z"}]}]}),
                json!({}),
            ),
            ("unusable".to_string(), said.to_string()),
            "{line}"
        );
    }
}

#[test]
fn a_count_whose_that_reads_the_lines_alias_only_as_a_named_by_key_is_not_read_before_any_item() {
    let params = json!({"m": {"a": [1, 2]}});
    for zw in [json!([{"k": 1}, {"v": 2}]), json!([{"k": 1}, 3])] {
        for assertion in [
            "count of zw whose k is in $params.m named by x is at most x.n",
            "count of zw whose k is in $input.m named by x is at most x.n",
            "count of zw whose k is in $params.m named by x.key is at most x.n",
            "count of member of zm whose k is in $params.m named by x is at most x.n",
            "count of zw whose k is in m named by x is at most x.n",
        ] {
            let zm = json!({"a": zw[0].clone(), "b": zw[1].clone()});
            let input = json!({
                "things": [{"xs": [], "zw": zw, "zm": zm, "m": {"a": [1, 2]}}],
                "m": {"a": [1, 2]},
            });
            let run = for_run_in(
                "every xs, if any, as x",
                &[assertion],
                input,
                params.clone(),
            );
            assert_eq!(
                (
                    run.verdict.cause.name().to_string(),
                    run.message.unwrap_or_default()
                ),
                ("satisfied".to_string(), String::new()),
                "{zw} / {assertion}"
            );
        }
    }
}

#[test]
fn a_count_whose_reads_the_part_before_a_key_the_counted_item_holds_once_before_any_item() {
    let shapes = [
        (
            "count of zw whose k is in $params.m named by key is at most x.n",
            json!({"m": "s"}),
            "unusable",
            "$params.m is \"s\", which isn't an object",
        ),
        (
            "count of zw whose k is in $params.m named by key is at most x.n",
            json!({}),
            "absent",
            "$params.m is missing",
        ),
        (
            "count of zw whose k is $input.m named by key is at most x.n",
            json!({}),
            "null",
            "$input.m is null",
        ),
        (
            "count of member of zm whose k is in $params.m named by key is at most x.n",
            json!({"m": "s"}),
            "unusable",
            "$params.m is \"s\", which isn't an object",
        ),
    ];
    for (assertion, params, cause, said) in shapes {
        let run = |line: &str, xs: Value| {
            let input = json!({
                "things": [{
                    "xs": xs,
                    "zw": [{"k": 1, "key": "a"}],
                    "zm": {"a": {"k": 1, "key": "a"}},
                }],
                "m": null,
            });
            let run = for_run_in(line, &[assertion], input, params.clone());
            (
                run.verdict.cause.name().to_string(),
                run.message.unwrap_or_default(),
            )
        };
        assert_eq!(
            run("every xs, if any, as x", json!([])),
            (cause.to_string(), said.to_string()),
            "if any, empty / {assertion} / {params}"
        );
        assert_eq!(
            run("every xs as x", json!([])),
            (cause.to_string(), format!("{said}; xs is []")),
            "empty / {assertion} / {params}"
        );
        assert_eq!(
            run("every xs as x", json!([{"n": 5}])),
            (cause.to_string(), said.to_string()),
            "one item / {assertion} / {params}"
        );
    }
}

#[test]
fn the_whose_of_the_items_a_tally_keeps_a_field_from_is_a_whose_of_the_sentence_as_the_whose_of_a_tally_of_the_items_is()
 {
    let scope = crate::lower::Scope::new().with_for_alias("k");
    let lowered = |text: &str| {
        crate::lower::lower_assertion(
            &ergo_policy_sentences::parse_check(text).unwrap().assertions[0],
            &scope,
        )
        .unwrap()
    };
    let items = lowered("count of tests whose kind is k is 1");
    for text in [
        "count of m of tests whose kind is k is 1",
        "sum of m of tests whose kind is k is 2",
        "count of distinct m of tests whose kind is k is 1",
    ] {
        let kept = lowered(text);
        assert_eq!(
            super::nested_whose(&kept, false),
            super::nested_whose(&items, false),
            "{text}"
        );
    }
}

#[test]
fn a_sentence_that_reads_the_line_alias_only_as_the_key_of_a_ref_on_the_right_of_is_in_reads_the_alias()
 {
    let scope = crate::lower::Scope::new().with_for_alias("x");
    let lowered = |text: &str| {
        crate::lower::lower_assertion(
            &ergo_policy_sentences::parse_check(text).unwrap().assertions[0],
            &scope,
        )
        .unwrap()
    };
    for text in [
        "count of zw.k that is in $params.m named by x is at most 5",
        "count of zw whose k is in $params.m named by x is at most 5",
        "count of zw.k that is in $input.m named by x is at most 5",
        "count of zw.k that is in $params.m named by x.k is at most 5",
        "sum of zv.k that is in $params.m named by x is at most 5",
        "k is in $params.m named by x",
    ] {
        assert!(super::reads_alias(&lowered(text), "x"), "{text}");
    }
}

#[test]
fn a_count_of_or_sum_of_a_field_named_like_the_line_alias_reads_the_alias() {
    let scope = crate::lower::Scope::new().with_for_alias("d");
    let lowered = |text: &str| {
        crate::lower::lower_assertion(
            &ergo_policy_sentences::parse_check(text).unwrap().assertions[0],
            &scope,
        )
        .unwrap()
    };
    for text in [
        "sum of d of tests whose kind is \"unit\" is 2",
        "sum of d.n of tests whose kind is \"unit\" is 2",
        "count of d of tests whose kind is \"unit\" is 2",
        "count of d.n of tests whose kind is \"unit\" is 2",
        "count of distinct d of tests whose kind is \"unit\" is 1",
    ] {
        assert!(super::reads_alias(&lowered(text), "d"), "{text}");
    }
    for text in [
        "count of .d of tests whose kind is \"unit\" is 2",
        "sum of .d of tests whose kind is \"unit\" is 2",
    ] {
        assert!(!super::reads_alias(&lowered(text), "d"), "{text}");
    }
}

#[test]
fn a_sum_of_a_field_named_like_the_line_alias_adds_the_alias_and_not_the_list_it_walks() {
    let scope = crate::lower::Scope::new().with_for_alias("d");
    let sums = |text: &str| {
        let check = crate::lower::lower_assertion(
            &ergo_policy_sentences::parse_check(text).unwrap().assertions[0],
            &scope,
        )
        .unwrap();
        let path = super::counted_terms(&check)[0].path.clone();
        super::sums_root(&check, &path)
    };
    assert!(!sums("sum of d of tests whose kind is \"unit\" is 2"));
    assert!(!sums("sum of d.n of tests whose kind is \"unit\" is 2"));
    assert!(sums("sum of .d of tests whose kind is \"unit\" is 2"));
    assert!(sums("sum of tests.d is 2"));
}

fn faults_before_any_item(
    for_line: &str,
    sentence: &str,
    subject: Value,
    params: Value,
) -> Vec<(crate::cause::Cause, String)> {
    faults_before_any_later_item(for_line, sentence, subject, params, None)
}

fn faults_before_any_later_item(
    for_line: &str,
    sentence: &str,
    subject: Value,
    params: Value,
    first: Option<Value>,
) -> Vec<(crate::cause::Cause, String)> {
    read_before_any_item(for_line, sentence, subject, params, first, |check, ctx| {
        let forms = super::root_forms(check);
        let mut found: Vec<(crate::cause::Cause, String)> =
            crate::ops::reading_walked_roots(|| super::sentence_root_faults(&forms, ctx))
                .into_iter()
                .map(|(cause, pieces)| (cause, pieces.join("; ")))
                .collect();
        for clause in crate::ops::reading_walked_roots(|| super::sentence_roots_listed(check, ctx))
        {
            found.push((clause.cause, clause.text));
        }
        found
    })
}

fn root_faults_before_any_item(
    sentence: &str,
    subject: Value,
) -> Vec<(crate::cause::Cause, String)> {
    read_before_any_item(
        "every xs, if any, as x",
        sentence,
        subject,
        json!({}),
        None,
        |check, ctx| {
            let forms = super::root_forms(check);
            crate::ops::reading_walked_roots(|| {
                super::sentence_root_faults(&forms, &super::outer_ctx(ctx))
            })
            .into_iter()
            .map(|(cause, pieces)| (cause, pieces.join("; ")))
            .collect()
        },
    )
}

fn undecided_before_any_item(
    for_line: &str,
    sentence: &str,
    subject: Value,
) -> Vec<(crate::cause::Cause, String)> {
    read_before_any_item(
        for_line,
        sentence,
        subject,
        json!({}),
        None,
        |check, ctx| {
            super::undecided_count_clauses(check, &super::outer_ctx(ctx))
                .into_iter()
                .map(|clause| (clause.cause, clause.text))
                .collect()
        },
    )
}

fn read_before_any_item<T>(
    for_line: &str,
    sentence: &str,
    subject: Value,
    params: Value,
    first: Option<Value>,
    read: impl Fn(&crate::ops::Check, &crate::path::Ctx) -> T,
) -> T {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let parsed = ergo_policy_sentences::parse_check(sentence)
        .unwrap()
        .assertions;
    let checked = super::lower_for(
        &line,
        &parsed,
        &["p".to_string()],
        &crate::lower::Scope::new(),
    )
    .unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("not a for line");
    };
    let input = json!({"things": [subject], "m": null, "first": first});
    let mut ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    if first.is_some() {
        ctx.aliases.insert(
            line.items[0].alias.clone(),
            crate::path::Located {
                value: &input["first"],
                location: crate::path::Location::input_root().key("first"),
            },
        );
    }
    read(&line.sentences[0].check, &ctx)
}

#[test]
fn the_items_a_count_under_a_for_line_cannot_decide_come_after_the_roots_its_whose_reads() {
    let subject = json!({"xs": [{"n": 5}], "zw": [{"k": "y"}, {"k": 2}], "zn": ["y", 2]});
    let zw = "item 1 of zw: k is \"y\", which isn't a number";
    for (sentence, params, said) in [
        (
            "count of zw whose k is at least $params.v is at most x.n",
            json!({}),
            format!("$params.v is missing; {zw}"),
        ),
        (
            "count of zw whose k is at least $params.v is at most x.n",
            json!({"v": null}),
            format!("$params.v is null; {zw}"),
        ),
        (
            "sum of zn that is at least $params.v is at most x.n",
            json!({}),
            "$params.v is missing; item 1 of zn is \"y\", which isn't a number".to_string(),
        ),
        (
            "count of $params.aw whose k is at least $params.v is at most x.n",
            json!({"aw": [{"k": "y"}, {"k": 2}], "v": "s"}),
            "$params.v is \"s\", which isn't a number; item 1 of $params.aw: k is \"y\", which isn't a number".to_string(),
        ),
    ] {
        let found = read_before_any_item(
            "every xs as x",
            sentence,
            subject.clone(),
            params.clone(),
            None,
            |check, ctx| {
                let roots = super::listed_roots(super::lines_once(super::sentence_roots_listed(
                    check,
                    &super::outer_ctx(ctx),
                )));
                super::super::clause::text(&super::super::clause::ordered(&roots))
            },
        );
        assert_eq!(found, said, "{sentence} with {params}");
    }
}

#[test]
fn the_key_from_params_a_sum_of_a_field_named_like_the_line_alias_reads_it_through_is_a_root_read_before_any_item()
 {
    use crate::cause::Cause;
    let sentence = "sum of d named by $params.k of tests whose kind is \"x\" is 0";
    let subject = json!({"envs": [{"a": 5}], "tests": [{"kind": "unit", "d": 1}]});
    for (params, said) in [
        (json!({"k": "a"}), vec![]),
        (
            json!({}),
            vec![(Cause::Absent, "$params.k is missing".to_string())],
        ),
        (
            json!({"k": null}),
            vec![(Cause::Null, "$params.k is null".to_string())],
        ),
        (
            json!({"k": 3}),
            vec![(
                Cause::Unusable,
                "$params.k is 3, which isn't text".to_string(),
            )],
        ),
    ] {
        let mut found =
            faults_before_any_item("every envs as d", sentence, subject.clone(), params.clone());
        found.dedup();
        assert_eq!(found, said, "{params}");
    }
}

#[test]
fn an_item_the_whose_of_a_count_of_or_sum_of_a_field_cannot_decide_is_said_before_any_item_when_the_whose_reads_no_alias()
 {
    use crate::cause::Cause;
    let tests = json!([{"kind": "unit", "d": 1, "e": 1}, {"kind": null, "d": 1, "e": 1}]);
    let untold = json!([{"kind": "unit", "d": 1, "e": 1}, {"d": 1, "e": 1}]);
    let null = (Cause::Null, "item 2 of tests: kind is null".to_string());
    let absent = (
        Cause::Absent,
        "item 2 of tests: kind is missing".to_string(),
    );
    for (sentence, listed, said) in [
        (
            "sum of d of tests whose kind is \"unit\" is 10",
            &tests,
            &null,
        ),
        (
            "count of d of tests whose kind is \"unit\" is 0",
            &tests,
            &null,
        ),
        (
            "count of distinct d of tests whose kind is \"unit\" is 0",
            &tests,
            &null,
        ),
        (
            "sum of d.n of tests whose kind is \"unit\" is 10",
            &tests,
            &null,
        ),
        (
            "sum of e of tests whose kind is \"unit\" is at most d",
            &tests,
            &null,
        ),
        (
            "count of tests whose kind is \"unit\" is at most d",
            &tests,
            &null,
        ),
        (
            "sum of d of tests whose kind is \"unit\" is 10",
            &untold,
            &absent,
        ),
        (
            "count of d of tests whose kind is \"unit\" is 0",
            &untold,
            &absent,
        ),
    ] {
        for envs in [json!([]), json!([5])] {
            let found = undecided_before_any_item(
                "every envs, if any, as d",
                sentence,
                json!({"envs": envs, "tests": listed}),
            );
            assert_eq!(found, vec![said.clone()], "{sentence} with {envs}");
        }
    }
}

#[test]
fn an_item_the_whose_of_a_count_of_or_sum_of_a_field_cannot_decide_is_said_before_any_item_when_only_the_that_reads_the_alias()
 {
    use crate::cause::Cause;
    let tests = json!([{"kind": "unit", "d": 1, "e": 1}, {"kind": null, "d": 1, "e": 1}]);
    let untold = json!([{"kind": "unit", "d": 1, "e": 1}, {"d": 1, "e": 1}]);
    let null = (Cause::Null, "item 2 of tests: kind is null".to_string());
    let absent = (
        Cause::Absent,
        "item 2 of tests: kind is missing".to_string(),
    );
    for (sentence, listed, said) in [
        (
            "count of d that is at least 3 of tests whose kind is \"unit\" is 2",
            &tests,
            &null,
        ),
        (
            "sum of d that is at least 3 of tests whose kind is \"unit\" is 2",
            &tests,
            &null,
        ),
        (
            "count of d.n that is at least 3 of tests whose kind is \"unit\" is 2",
            &tests,
            &null,
        ),
        (
            "count of e that is at least d of tests whose kind is \"unit\" is 2",
            &tests,
            &null,
        ),
        (
            "count of d that is at least 3 of tests whose kind is \"unit\" is 2",
            &untold,
            &absent,
        ),
        (
            "count of e that is at least d of tests whose kind is \"unit\" is 2",
            &untold,
            &absent,
        ),
    ] {
        for envs in [json!([]), json!([5]), json!([null]), json!(["x"])] {
            let found = undecided_before_any_item(
                "every envs, if any, as d",
                sentence,
                json!({"envs": envs, "tests": listed}),
            );
            assert_eq!(found, vec![said.clone()], "{sentence} with {envs}");
        }
    }
}

#[test]
fn a_that_that_reads_the_alias_reads_only_the_field_before_any_item() {
    use crate::cause::Cause;
    let unit = |e: Value| json!([{"kind": "unit", "e": e}]);
    let absent = (Cause::Absent, "item 1 of tests: e is missing".to_string());
    for (sentence, tests, said) in [
        (
            "sum of e that is d of tests whose kind is \"unit\" is 0",
            unit(json!("x")),
            vec![],
        ),
        (
            "sum of e that starts with d of tests whose kind is \"unit\" is 0",
            unit(json!("xy")),
            vec![],
        ),
        (
            "sum of e that is not d of tests whose kind is \"unit\" is 0",
            unit(json!("x")),
            vec![],
        ),
        (
            "count of e that is d of tests whose kind is \"unit\" is 0",
            unit(json!(null)),
            vec![],
        ),
        (
            "sum of e that is d of tests whose kind is \"unit\" is 0",
            unit(json!(null)),
            vec![],
        ),
        (
            "count of d that is null of tests whose kind is \"unit\" is 2",
            unit(json!(1)),
            vec![],
        ),
        (
            "sum of e that is d of tests whose kind is \"unit\" is 0",
            json!([{"kind": "unit"}]),
            vec![absent.clone()],
        ),
        (
            "count of e that is d of tests whose kind is \"unit\" is 1",
            json!([{"kind": "unit"}]),
            vec![absent.clone()],
        ),
        (
            "count of e.n that is d of tests whose kind is \"unit\" is 1",
            unit(json!("x")),
            vec![(
                Cause::Unusable,
                "item 1 of tests: e is \"x\", which isn't an object".to_string(),
            )],
        ),
        (
            "count of e.n that is d of tests whose kind is \"unit\" is 1",
            unit(json!({"m": 1})),
            vec![(Cause::Absent, "item 1 of tests: e.n is missing".to_string())],
        ),
        (
            "count of e that is d of tests whose kind is \"unit\" is 1",
            json!([7]),
            vec![(
                Cause::NotAnObject,
                "item 1 of tests is 7, which isn't an object".to_string(),
            )],
        ),
    ] {
        for envs in [json!([]), json!([5]), json!(["y"]), json!([null])] {
            let found = undecided_before_any_item(
                "every envs, if any, as d",
                sentence,
                json!({"envs": envs, "tests": tests}),
            );
            assert_eq!(found, said, "{sentence} with {tests} and {envs}");
        }
    }
}

#[test]
fn a_that_that_reads_a_bound_earlier_alias_is_compared_for_that_item_and_not_before_any_item() {
    let subject = json!({"envs": [5], "xs": [], "tests": [{"kind": "unit", "e": "x"}]});
    for sentence in [
        "sum of e that is d of tests whose kind is \"unit\" is x",
        "count of e that is at least d of tests whose kind is \"unit\" is x",
    ] {
        assert_eq!(
            faults_before_any_item(
                "every envs as d, every xs, if any, as x",
                sentence,
                subject.clone(),
                json!({}),
            ),
            vec![],
            "{sentence}"
        );
        let row = row_with(
            "every envs as d, every xs, if any, as x",
            json!(sentence),
            subject.clone(),
            json!({}),
        );
        assert_eq!(row["cause"], "unusable", "{sentence}");
        assert_eq!(
            row["message"], "item 1 of envs: item 1 of tests: e is \"x\", which isn't a number",
            "{sentence}"
        );
    }
}

#[test]
fn an_item_the_whose_of_a_count_of_or_sum_of_a_field_cannot_decide_is_not_said_before_any_item_when_the_whose_reads_the_alias()
 {
    let found = undecided_before_any_item(
        "every envs, if any, as d",
        "sum of e of tests whose kind is d is 10",
        json!({"envs": [], "tests": [{"kind": null, "e": 1}]}),
    );
    assert_eq!(found, vec![]);
}

#[test]
fn a_value_that_isnt_a_number_in_a_sum_whose_that_reads_the_line_alias_is_not_said_before_any_item()
{
    for sentence in [
        "sum of zn that is at least x.n is at most x.n",
        "sum of zn that is x.n is at most 5",
    ] {
        assert_eq!(
            root_faults_before_any_item(sentence, json!({"xs": [], "zn": [1, "z"]})),
            vec![],
            "{sentence}"
        );
    }
}

#[test]
fn a_null_value_in_a_sum_whose_that_reads_the_line_alias_is_not_said_before_any_item() {
    assert_eq!(
        root_faults_before_any_item(
            "sum of zn that is at least x.n is at most x.n",
            json!({"xs": [], "zn": [1, null]}),
        ),
        vec![]
    );
}

#[test]
fn a_null_member_in_a_sum_of_members_whose_that_reads_the_line_alias_is_not_said_before_any_item() {
    assert_eq!(
        root_faults_before_any_item(
            "sum of member of zo that is at least x.n is at most x.n",
            json!({"xs": [], "zo": {"a": 1, "b": null}}),
        ),
        vec![]
    );
}

#[test]
fn a_null_value_or_member_that_exists_leaves_out_of_a_sum_is_not_said_before_any_item() {
    for (sentence, subject) in [
        (
            "sum of zn that exists is at most x.n",
            json!({"xs": [], "zn": [null, 4]}),
        ),
        (
            "sum of member of zo that exists is at most 5",
            json!({"xs": [], "zo": {"a": null, "b": 4}}),
        ),
    ] {
        assert_eq!(
            root_faults_before_any_item(sentence, subject),
            vec![],
            "{sentence}"
        );
    }
}

#[test]
fn a_value_that_exists_keeps_and_a_sum_cannot_add_is_still_said_before_any_item() {
    assert_eq!(
        root_faults_before_any_item(
            "sum of zn that exists is at most x.n",
            json!({"xs": [], "zn": [null, "z"]}),
        ),
        vec![(
            crate::cause::Cause::Unusable,
            "item 2 of zn is \"z\", which isn't a number".to_string()
        )]
    );
}

#[test]
fn a_value_that_isnt_a_number_in_a_sum_whose_that_reads_no_alias_is_still_said_before_any_item() {
    assert_eq!(
        root_faults_before_any_item(
            "sum of zn that is at least 0 is at most x.n",
            json!({"xs": [], "zn": [1, "z"]}),
        ),
        vec![(
            crate::cause::Cause::Unusable,
            "item 2 of zn is \"z\", which isn't a number".to_string()
        )]
    );
}

#[test]
fn a_field_beside_a_list_that_a_count_or_sum_cannot_walk_is_said_before_any_item_when_its_that_reads_the_line_alias()
 {
    for kind in ["count", "sum"] {
        let sentence = format!("{kind} of zv.k that is at least x.n is at most x.n");
        for (k, cause, text) in [
            (
                json!(null),
                crate::cause::Cause::Null,
                "item 1 of zv: k is null",
            ),
            (
                json!("z"),
                crate::cause::Cause::Unusable,
                "item 1 of zv: k is \"z\", which isn't a list",
            ),
        ] {
            assert_eq!(
                root_faults_before_any_item(
                    &sentence,
                    json!({"xs": [], "zv": [{"k": k}, {"k": [1]}]}),
                ),
                vec![(cause, text.to_string())],
                "{sentence} {k}"
            );
        }
        assert_eq!(
            root_faults_before_any_item(&sentence, json!({"xs": [], "zv": [{}, {"k": [1]}]})),
            vec![(
                crate::cause::Cause::Absent,
                "item 1 of zv: k is missing".to_string()
            )],
            "{sentence} missing"
        );
    }
}

#[test]
fn a_value_inside_a_list_along_a_field_whose_count_or_sum_that_reads_the_line_alias_is_not_said_before_any_item()
 {
    for kind in ["count", "sum"] {
        let sentence = format!("{kind} of zv.k that is at least x.n is at most x.n");
        for zv in [
            json!([{"k": ["z"]}, {"k": [1]}]),
            json!([{"k": [null]}, {"k": [1]}]),
            json!([{"k": null}, {"k": 1}]),
        ] {
            assert_eq!(
                root_faults_before_any_item(&sentence, json!({"xs": [], "zv": zv})),
                vec![],
                "{sentence} {zv}"
            );
        }
    }
}

#[test]
fn a_field_a_count_or_sum_walks_with_no_that_is_said_before_any_item_beside_another_that_reads_the_line_alias()
 {
    for kind in ["count", "sum"] {
        let sentence = format!("{kind} of zv.k plus count of ys that is x.n is at most x.n");
        assert_eq!(
            root_faults_before_any_item(
                &sentence,
                json!({"xs": [], "ys": [], "zv": [{"k": null}, {"k": [1]}]}),
            ),
            vec![(
                crate::cause::Cause::Null,
                "item 1 of zv: k is null".to_string()
            )],
            "{sentence}"
        );
    }
}

#[test]
fn a_count_or_sum_with_no_that_is_said_before_any_item_beside_one_of_the_same_field_whose_that_reads_the_line_alias()
 {
    for (sentence, zv, cause, text) in [
        (
            "sum of zv.k plus sum of zv.k that is at least x.n is at least 0",
            json!([{"k": "z"}]),
            crate::cause::Cause::Unusable,
            "item 1 of zv: k is \"z\", which isn't a number",
        ),
        (
            "sum of zv.k plus sum of zv.k that is at least x.n is at least 0",
            json!([{"k": null}]),
            crate::cause::Cause::Null,
            "item 1 of zv: k is null",
        ),
        (
            "sum of zv.k plus sum of zv.k that is at least x.n is at least 0",
            json!([{"k": {"j": 1}}]),
            crate::cause::Cause::Unusable,
            "item 1 of zv: k is {\"j\": 1}, which isn't a number",
        ),
        (
            "sum of zv.k plus count of zv.k that is x.n is at least 0",
            json!([{}]),
            crate::cause::Cause::Absent,
            "item 1 of zv: k is missing",
        ),
        (
            "count of zv.k plus count of zv.k that is x.n is at least 0",
            json!([{}]),
            crate::cause::Cause::Absent,
            "item 1 of zv: k is missing",
        ),
    ] {
        assert_eq!(
            root_faults_before_any_item(sentence, json!({"xs": [], "zv": zv})),
            vec![(cause, text.to_string())],
            "{sentence} {zv}"
        );
    }
}

#[test]
fn what_walking_a_field_breaks_is_said_once_by_a_count_or_sum_with_no_that_and_one_whose_that_reads_the_line_alias()
 {
    assert_eq!(
        root_faults_before_any_item(
            "sum of zv.k plus count of zv.k that is x.n is at least 0",
            json!({"xs": [], "zv": [{"k": {"j": null}}, {"k": [{"j": 2}]}]}),
        ),
        vec![(
            crate::cause::Cause::Unusable,
            "item 1 of zv: k is {\"j\": null}, which isn't a list; item 2 of zv: item 1 of k is {\"j\": 2}, which isn't a number"
                .to_string()
        )]
    );
}

#[test]
fn a_missing_or_null_field_with_no_list_beside_it_is_left_to_a_that_that_reads_the_line_alias() {
    for kind in ["count", "sum"] {
        let sentence = format!("{kind} of zv.k that is x.v is at most x.n");
        for zv in [json!([{"k": 1}, {"v": 2}]), json!([{"k": 1}, {"k": null}])] {
            assert_eq!(
                root_faults_before_any_item(&sentence, json!({"xs": [], "zv": zv})),
                vec![],
                "{sentence} {zv}"
            );
        }
    }
}

#[test]
fn a_field_whose_walk_breaks_in_an_item_is_said_before_any_item_when_its_that_reads_the_line_alias()
{
    for kind in ["count", "sum"] {
        for (field, zv, cause, text) in [
            (
                "zv.k.j",
                json!([{"k": null}]),
                crate::cause::Cause::Null,
                "item 1 of zv: k is null",
            ),
            (
                "zv.k",
                json!([1, {"k": 1}]),
                crate::cause::Cause::NotAnObject,
                "item 1 of zv is 1, which isn't an object",
            ),
            (
                "zv.k",
                json!([null, {"k": 1}]),
                crate::cause::Cause::NotAnObject,
                "item 1 of zv is null, which isn't an object",
            ),
            (
                "zv.k.j",
                json!([{"k": 3}]),
                crate::cause::Cause::Unusable,
                "item 1 of zv: k is 3, which isn't an object",
            ),
            (
                "zv.k.j",
                json!([{"k": [1]}]),
                crate::cause::Cause::NotAnObject,
                "item 1 of zv: item 1 of k is 1, which isn't an object",
            ),
        ] {
            let sentence = format!("{kind} of {field} that is x.n is at least 0");
            assert_eq!(
                root_faults_before_any_item(&sentence, json!({"xs": [], "zv": zv})),
                vec![(cause, text.to_string())],
                "{sentence} {zv}"
            );
        }
    }
}

#[test]
fn a_null_along_a_field_is_left_to_an_exists_in_a_that_that_reads_the_line_alias() {
    for (sentence, zv) in [
        (
            "count of zv.k.j that exists and that is x.n is at least 0",
            json!([{"k": null}]),
        ),
        (
            "count of zv.k.j that is x.n and that exists is at least 0",
            json!([{"k": null}]),
        ),
        (
            "sum of zv.k.j that exists and that is at least x.n is at most 5",
            json!([{"k": null}, {"k": {"j": 1}}]),
        ),
        (
            "count of zv.k.j.m that is x.n and that exists is at most 5",
            json!([{"k": {"j": null}}]),
        ),
        (
            "count of zv.k.j.m that is x.n and that exists is at most 5",
            json!([{"k": null}]),
        ),
        (
            "count of k.j that exists and that is x.n of zv is at least 0",
            json!([{"k": null}]),
        ),
        (
            "count of distinct zv.k.j that exists and that is x.n is at least 0",
            json!([{"k": null}]),
        ),
    ] {
        assert_eq!(
            root_faults_before_any_item(sentence, json!({"xs": [], "zv": zv})),
            vec![],
            "{sentence} {zv}"
        );
    }
}

#[test]
fn an_exists_in_a_that_that_reads_the_line_alias_leaves_a_field_that_cant_be_read_to_fail() {
    for (field, zv, cause, text) in [
        (
            "zv.k.j",
            json!([{"k": 3}]),
            crate::cause::Cause::Unusable,
            "item 1 of zv: k is 3, which isn't an object",
        ),
        (
            "zv.k",
            json!([1, {"k": 1}]),
            crate::cause::Cause::NotAnObject,
            "item 1 of zv is 1, which isn't an object",
        ),
        (
            "zv.k.j",
            json!([{"k": [1]}]),
            crate::cause::Cause::NotAnObject,
            "item 1 of zv: item 1 of k is 1, which isn't an object",
        ),
    ] {
        let sentence = format!("count of {field} that exists and that is x.n is at least 0");
        assert_eq!(
            root_faults_before_any_item(&sentence, json!({"xs": [], "zv": zv})),
            vec![(cause, text.to_string())],
            "{sentence} {zv}"
        );
    }
    let sentence = "count of zv.k.j that does not exist and that is x.n is at least 0";
    assert_eq!(
        root_faults_before_any_item(sentence, json!({"xs": [], "zv": [{"k": null}]})),
        vec![(
            crate::cause::Cause::Null,
            "item 1 of zv: k is null".to_string()
        )],
        "{sentence}"
    );
}

#[test]
fn a_sum_of_a_field_whose_list_has_a_whose_that_reads_the_line_alias_reads_no_item_before_any_item()
{
    for that in ["that exists", "that is 1", "that does not exist"] {
        let sentence = format!("sum of k {that} of zv whose v is x.n is at most 5");
        assert_eq!(
            root_faults_before_any_item(&sentence, json!({"xs": [], "zv": [{"v": 5}]})),
            vec![],
            "{sentence}"
        );
    }
}

#[test]
fn a_missing_field_or_a_null_at_its_end_is_left_to_a_that_that_reads_the_line_alias() {
    for kind in ["count", "sum"] {
        let sentence = format!("{kind} of zv.k.j that is x.n is at least 0");
        for zv in [json!([{}]), json!([{"k": {}}]), json!([{"k": {"j": null}}])] {
            assert_eq!(
                root_faults_before_any_item(&sentence, json!({"xs": [], "zv": zv})),
                vec![],
                "{sentence} {zv}"
            );
        }
    }
}

#[test]
fn the_part_before_a_named_by_key_that_is_the_line_alias_is_not_a_root_read_before_any_item() {
    for sentence in [
        "count of zw whose k is in $params.m named by x is at most x.n",
        "count of zw whose k is in $input.m named by x is at most x.n",
        "count of zw whose k is in $params.m named by x is at most 5",
        "count of zw.k that is in $params.m named by x is at most 5",
        "count of tests whose v is in $params.m named by x.k is 0",
    ] {
        assert_eq!(
            faults_before_any_item(
                "every xs, if any, as x",
                sentence,
                json!({"xs": [], "zw": [{"k": 1}], "tests": []}),
                json!({}),
            ),
            vec![],
            "{sentence}"
        );
    }
}

#[test]
fn a_root_whose_keys_do_not_read_the_line_alias_is_still_read_before_any_item() {
    let said = |sentence: &str, subject: Value, params: Value| -> Vec<String> {
        faults_before_any_item("every xs, if any, as x", sentence, subject, params)
            .into_iter()
            .map(|(_, text)| text)
            .collect()
    };
    let subject = json!({"xs": [], "zw": [{"k": 1}], "tests": [], "k": 3});
    assert!(
        said(
            "count of tests whose v is in $params.m named by $params.k is 0",
            subject.clone(),
            json!({}),
        )
        .contains(&"$params.k is missing".to_string())
    );
    assert!(
        said(
            "count of zw whose k is in $params.m is at most x.n",
            subject,
            json!({}),
        )
        .contains(&"$params.m is missing".to_string())
    );
}

#[test]
fn a_key_that_isnt_text_and_does_not_read_the_line_alias_fails_the_check_before_any_item() {
    for (sentence, params, message) in [
        (
            "$params.m named by k is at most x.n",
            json!({"m": {"a": 1}}),
            "k is 3, which isn't text",
        ),
        (
            "$params.m named by $params.k is at most x.n",
            json!({"m": {"a": 1}, "k": 3}),
            "$params.k is 3, which isn't text",
        ),
    ] {
        let row = row_with(
            "every xs, if any, as x",
            json!(sentence),
            json!({"xs": [], "k": 3}),
            params,
        );
        assert_eq!(row["cause"], "unusable", "{sentence}");
        assert_eq!(row["message"], message, "{sentence}");
    }
}

#[test]
fn an_empty_list_without_if_any_fails_on_the_list_alone_when_a_key_reads_the_line_alias() {
    let row = row_with(
        "every xs as x",
        json!("count of zw whose k is in $params.m named by x is at most x.n"),
        json!({"xs": [], "zw": [{"k": 1}]}),
        json!({}),
    );
    assert_eq!(row["cause"], "value");
    assert_eq!(row["message"], "xs is []");
}

#[test]
fn a_that_on_a_count_of_or_sum_of_a_field_named_like_the_line_alias_is_not_a_root_of_the_line() {
    let subject = json!({"tests": [{"kind": "unit", "d": 1}]});
    for (sentence, alias) in [
        (
            "sum of d that is at least 3 of tests whose kind is \"x\" is 0",
            json!(null),
        ),
        (
            "sum of d that is at least 3 of tests whose kind is \"x\" is 0",
            json!("s"),
        ),
        (
            "sum of d that is at least 3 of tests whose kind is \"x\" is 0",
            json!({}),
        ),
        (
            "count of d that is at least 3 of tests whose kind is \"x\" is 0",
            json!(null),
        ),
        (
            "sum of d.n that is at least 3 of tests whose kind is \"x\" is 0",
            json!(5),
        ),
        (
            "sum of d.n that is at least 3 of tests whose kind is \"x\" is 0",
            json!({}),
        ),
        (
            "sum of d that is at least 3 of tests whose kind is \"unit\" is 10",
            json!(null),
        ),
    ] {
        assert_eq!(
            faults_before_any_later_item(
                "every envs as d",
                sentence,
                subject.clone(),
                json!({}),
                Some(alias.clone()),
            ),
            vec![],
            "{sentence} with {alias}"
        );
    }
}

#[test]
fn the_part_before_a_named_by_key_that_is_the_alias_of_a_line_over_the_earlier_item_is_not_read_before_any_item()
 {
    for sentence in [
        "count of zw whose k is in $params.m named by x is at most 5",
        "count of zw.k that is in $params.m named by x is at most 5",
        "count of tests whose v is in $params.m named by x.k is 0",
    ] {
        assert_eq!(
            faults_before_any_later_item(
                "every ys as y, every y.xs, if any, as x",
                sentence,
                json!({"ys": [{"xs": []}], "zw": [{"k": 1}], "tests": []}),
                json!({}),
                Some(json!({"xs": []})),
            ),
            vec![],
            "{sentence}"
        );
    }
}

#[test]
fn a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_reads_the_alias() {
    for sentence in [
        "count of n of tests whose kind is d.k is 1",
        "count of distinct n of tests whose kind is d.k is 1",
        "sum of n of tests whose kind is d.k is 1",
        "sum of distinct n of tests whose kind is d.k is 1",
    ] {
        let reads = on_line(
            "every envs as d",
            &[sentence],
            json!({"envs": [], "tests": []}),
            json!({}),
            |line, _| super::reads_alias(&line.sentences[0].check, "d"),
        );
        assert!(reads, "{sentence}");
    }
}

#[test]
fn a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_shows_the_input_its_whose_reads_too() {
    for sentence in [
        "count of tests whose kind is d.k and whose v is at least $input.min is 1",
        "count of n of tests whose kind is d.k and whose v is at least $input.min is 1",
        "sum of n of tests whose kind is d.k and whose v is at least $input.min is 1",
    ] {
        let entries = on_line(
            "every envs as d",
            &[sentence],
            json!({"envs": [{"k": "unit"}], "tests": [{"kind": "unit", "n": 1, "v": 3}]}),
            json!({}),
            |line, ctx| line.subject_inputs(ctx),
        );
        let mut names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, vec!["$input.min", "tests[]"], "{sentence}");
    }
}

#[test]
fn a_tally_of_a_field_of_a_list_whose_whose_reads_the_alias_shows_the_whole_list_on_the_line() {
    let tests = json!([{"kind": "unit", "n": 1}, {"kind": "e2e", "n": 3}]);
    for sentence in [
        "count of n of tests whose kind is d.k is 1",
        "count of distinct n of tests whose kind is d.k is 1",
        "sum of n of tests whose kind is d.k is 1",
        "sum of distinct n of tests whose kind is d.k is 1",
    ] {
        let entries = on_line(
            "every envs as d",
            &[sentence],
            json!({"envs": [{"k": "unit"}], "tests": tests}),
            json!({}),
            |line, ctx| line.subject_inputs(ctx),
        );
        let shown: Vec<(&str, &Value, Vec<&str>)> = entries
            .iter()
            .map(|entry| {
                (
                    entry.name.as_str(),
                    &entry.value,
                    entry.locations.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            vec![(
                "tests[]",
                &tests,
                vec!["/things/0/tests/0", "/things/0/tests/1"]
            )],
            "{sentence}"
        );
    }
}

#[test]
fn a_sort_key_with_the_ignoring_words_is_the_prepared_text() {
    let case = Some(super::super::compare::Ignoring {
        case: true,
        spaces: false,
    });
    let both = Some(super::super::compare::Ignoring {
        case: true,
        spaces: true,
    });
    let key = |value: Value, ignoring| match super::sort_key(&value, true, ignoring) {
        Some(super::Key::Text(text)) => text,
        _ => panic!("the key isn't text"),
    };
    assert_eq!(key(json!(" Zoe"), case), " zoe");
    assert_eq!(key(json!(" Zoe "), both), "zoe");
    assert_eq!(key(json!("\u{212a}"), case), "k");
    assert_eq!(
        key(json!("\u{3a3}\u{391}\u{3a3}"), case),
        "\u{3c3}\u{3b1}\u{3c3}"
    );
    assert!(super::sort_key(&json!(7), true, case).is_none());
}

#[test]
fn a_pick_sorted_alphabetically_with_the_ignoring_words_orders_the_prepared_names_and_ties_on_the_same_one()
 {
    let subject = json!({"xs": [{"n": "Zoe"}, {"n": "adam"}, {"n": "Bob"}]});
    for (line, wanted) in [
        (
            "first of xs sorted by n alphabetically ignoring case as x",
            "adam",
        ),
        (
            "last of xs sorted by n alphabetically ignoring case as x",
            "Zoe",
        ),
        (
            "item 2 of xs sorted by n alphabetically ignoring case as x",
            "Bob",
        ),
    ] {
        assert_eq!(
            cause(line, json!(format!("x.n is \"{wanted}\"")), subject.clone()),
            "satisfied",
            "{line}"
        );
    }
    assert_eq!(
        cause(
            "first of xs sorted by n alphabetically ignoring case as x",
            json!("x exists"),
            json!({"xs": [{"n": "Zoe"}, {"n": "adam"}, {"n": "Adam"}]})
        ),
        "ambiguous"
    );
    assert_eq!(
        cause(
            "first of xs sorted by n alphabetically ignoring surrounding spaces as x",
            json!("x exists"),
            json!({"xs": [{"n": "adam "}, {"n": "adam"}, {"n": "bob"}]})
        ),
        "ambiguous"
    );
}

fn row_from(subject: Value, input: Value, for_line: &str, assertion: &str) -> Value {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"t": subject},
        "requirements": {"r": {"subject": "t", "checks": {"c": {"for": for_line, "assert": assertion}}}}
    });
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({})));
    report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone()
}

#[test]
fn a_for_item_with_a_position_does_not_walk_an_input_or_a_part_that_is_a_list() {
    let part = json!({"from": "things", "identified_by": "id", "has": {"pl": "c"}});
    let things = json!({"things": [{"id": "t", "c": [{"v": 1}]}]});
    for line in [
        "last of pl.v as n",
        "item 1 of pl.v as n",
        "item 1 from last of pl.v as n",
    ] {
        let found = row_from(part.clone(), things.clone(), line, "n is 1");
        assert_eq!(found["cause"], "unusable", "{line}");
        assert_eq!(
            found["message"], "pl is [{\"v\": 1}], which isn't an object",
            "{line}"
        );
    }
    assert_eq!(
        row_from(part, things, "every pl.v as n", "n is 1")["cause"],
        "satisfied"
    );
    let whole = json!({"from": "$input", "identified_by": "id"});
    let list = json!([{"id": "a", "xs": [{"v": 1}]}]);
    for line in [
        "last of $input.xs as n",
        "item 1 of $input.xs as n",
        "first of $input.xs sorted by v as n",
    ] {
        let found = row_from(whole.clone(), list.clone(), line, "n.v is 1");
        assert_eq!(found["cause"], "not_an_object", "{line}");
        assert_eq!(
            found["message"],
            "$input is [{\"id\": \"a\", \"xs\": [{\"v\": 1}]}], which isn't an object",
            "{line}"
        );
    }
    assert_eq!(
        row_from(whole, list, "every $input.xs as n", "n.v is 1")["cause"],
        "satisfied"
    );
}

fn plain_row(assertion: &str, subject: Value, params: Value) -> Value {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": assertion}}}
    });
    let mut subject = subject;
    subject["id"] = json!(1);
    let input = json!({"things": [subject]});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &params));
    report["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "c")
        .unwrap()
        .clone()
}

fn plain_cause(assertion: &str, subject: Value, params: Value) -> String {
    plain_row(assertion, subject, params)["cause"]
        .as_str()
        .unwrap()
        .to_string()
}

fn locations_of(row: &Value, name: &str) -> Value {
    row["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|input| input["name"] == name)
        .unwrap()["locations"]
        .clone()
}

#[test]
fn a_first_lookup_whose_key_from_the_params_cant_be_read_fails_with_the_cause_message_and_place_of_an_assert_line()
 {
    for (subject, params) in [
        (json!({}), json!({"k": null})),
        (json!({"obj": [1]}), json!({})),
        (json!({"obj": [1]}), json!({"k": null})),
        (json!({"obj": [1]}), json!({"k": 3})),
        (json!({}), json!({})),
        (json!({}), json!({"k": 3})),
        (json!({"obj": null}), json!({})),
        (json!({"obj": {"b": 1}}), json!({})),
        (json!({"obj": {"b": 1}}), json!({"k": 3})),
    ] {
        let wanted = plain_row(
            "obj named by $params.k is 1",
            subject.clone(),
            params.clone(),
        );
        let found = row_with(
            "obj named by $params.k as o",
            json!("o.v is 1"),
            subject.clone(),
            params.clone(),
        );
        assert_eq!(found["cause"], wanted["cause"], "{subject} {params}");
        assert_eq!(found["message"], wanted["message"], "{subject} {params}");
        assert_eq!(
            locations_of(&found, "obj named by $params.k"),
            locations_of(&wanted, "obj named by $params.k"),
            "{subject} {params}"
        );
    }
}

#[test]
fn a_lookup_item_gives_its_alias_the_one_value_the_lookup_finds() {
    let line = "obj named by $params.k as o";
    let params = json!({"k": "b"});
    let pass = row_with(
        line,
        json!("o.v is 1"),
        json!({"obj": {"b": {"v": 1}, "x": 5}}),
        params.clone(),
    );
    assert_eq!(pass["cause"], "satisfied");
    assert_eq!(
        pass["inputs"],
        json!([{"name": "obj named by $params.k", "value": {"v": 1}, "locations": ["/things/0/obj/b"]}])
    );
    let fail = row_with(
        line,
        json!("o.v is 1"),
        json!({"obj": {"b": {"v": 2}}}),
        params,
    );
    assert_eq!(fail["cause"], "value");
}

#[test]
fn a_lookup_item_that_finds_a_list_stands_for_the_list_and_not_for_each_item() {
    let found = row_with(
        "obj named by $params.k as o",
        json!("count of o is 2"),
        json!({"obj": {"b": [5, 6]}}),
        json!({"k": "b"}),
    );
    assert_eq!(found["cause"], "satisfied");
}

#[test]
fn a_lookup_item_fails_as_the_same_lookup_fails_on_an_assert_line() {
    for (subject, params) in [
        (json!({"obj": {"x": 1}}), json!({"k": "b"})),
        (json!({"obj": {"b": 1}}), json!({})),
        (json!({"obj": {"b": 1}}), json!({"k": null})),
        (json!({"obj": {"b": 1}}), json!({"k": 3})),
        (json!({"obj": {"b": 1}}), json!({"k": ["b"]})),
        (json!({"obj": null}), json!({"k": "b"})),
        (json!({"obj": "text"}), json!({"k": "b"})),
        (json!({"obj": [1]}), json!({"k": "b"})),
        (json!({"obj": [1]}), json!({})),
        (json!({"obj": "s"}), json!({"k": null})),
        (json!({}), json!({"k": "b"})),
    ] {
        let wanted = plain_cause(
            "obj named by $params.k is 1",
            subject.clone(),
            params.clone(),
        );
        assert!(
            wanted != "satisfied" && wanted != "value",
            "{subject} {params}"
        );
        let found = row_with(
            "obj named by $params.k as o",
            json!("o is 1"),
            subject.clone(),
            params,
        );
        assert_eq!(found["cause"], wanted, "{subject}");
    }
}

#[test]
fn a_first_lookup_whose_key_reads_says_only_where_its_path_stops_as_an_assert_line_does() {
    for (subject, wanted) in [
        (json!({"obj": null}), "obj is null"),
        (
            json!({"obj": {"b": null}}),
            "obj named by $params.k is null",
        ),
        (
            json!({"obj": "text"}),
            "obj is \"text\", which isn't an object",
        ),
    ] {
        let found = row_with(
            "obj named by $params.k as o",
            json!("o.v is 1"),
            subject.clone(),
            json!({"k": "b"}),
        );
        assert_eq!(found["message"], wanted, "{subject}");
    }
}

#[test]
fn a_first_lookup_whose_key_is_missing_says_first_the_worse_problem_that_the_path_before_the_key_isnt_an_object()
 {
    let found = row_with(
        "obj named by $params.k as o",
        json!("o.v is 1"),
        json!({"obj": [1]}),
        json!({}),
    );
    assert_eq!(
        found["message"],
        "obj is [1], which isn't an object; $params.k is missing"
    );
}

#[test]
fn a_first_lookup_item_names_no_item_so_the_message_is_the_sentence_alone() {
    let found = row_with(
        "obj named by $params.k as o",
        json!("o.v is 1"),
        json!({"obj": {"b": {"v": 2}}}),
        json!({"k": "b"}),
    );
    assert_eq!(found["message"], "o.v is 2");
    assert!(
        found["failed_items"]
            .as_array()
            .is_none_or(|all| all.iter().all(|f| f.get("item").is_none()))
    );
}

#[test]
fn a_first_lookup_item_that_finds_nothing_says_the_lookup_once_and_lists_its_key() {
    let found = row_with(
        "obj named by $params.k as o",
        json!("o.v is 1"),
        json!({"obj": {}}),
        json!({"k": "b"}),
    );
    assert_eq!(found["cause"], "absent");
    assert_eq!(found["message"], "obj named by $params.k is missing");
    assert_eq!(names(&found), ["obj named by $params.k", "$params.k"]);
}

#[test]
fn a_first_lookup_whose_key_cant_be_read_says_what_the_same_path_says_on_an_assert_line() {
    for (subject, params) in [
        (json!({"obj": null}), json!({})),
        (json!({"obj": {}}), json!({"a": null})),
        (json!({}), json!({"k": 3})),
    ] {
        let line = if params.get("a").is_some() {
            "obj named by $params.a.b as o"
        } else {
            "obj named by $params.k as o"
        };
        let plain = line.trim_end_matches(" as o").to_string() + " exists";
        let policy = json!({
            "ergo_spec": SPEC,
            "subjects": {"thing": {"from": "things", "identified_by": "id"}},
            "requirements": {"r": {"subject": "thing", "checks": {"c": plain}}}
        });
        let mut one = subject.clone();
        one["id"] = json!(1);
        let input = json!({"things": [one]});
        let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &params));
        let wanted = report["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["check"] == "c")
            .unwrap()["message"]
            .clone();
        let found = row_with(line, json!("o.v is 1"), subject.clone(), params.clone());
        assert_eq!(found["message"], wanted, "{subject} {params}");
    }
}

#[test]
fn a_lookup_after_the_first_item_that_reads_its_own_alias_is_written_wrong() {
    assert_eq!(
        problems("every ys as y, xs named by o as o"),
        json!(["for: unknown alias o"])
    );
}

#[test]
fn a_later_lookup_whose_key_is_an_alias_the_first_item_gives_only_says_the_alias_is_given_twice() {
    assert_eq!(
        problems("every xs as x, obj named by x as x"),
        json!(["for: x is given twice"])
    );
}

#[test]
fn a_lookup_after_the_first_item_still_says_the_other_problems_of_its_path() {
    assert_eq!(
        problems("some ys as y, xs named by last of cfg as o"),
        json!([
            "for: \"last of\" isn't supported yet here: pick the item on a for line, like \"for: last of commits as commit\""
        ])
    );
}

#[test]
fn a_later_lookup_that_finds_nothing_leaves_its_requirement_not_met() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"s": {"subject": "thing", "checks": {"c": {
            "for": "every findings as f, $params.limits named by f as limit",
            "assert": "limit does not exist"
        }}}}
    });
    let input = json!({"things": [{"id": "t1", "findings": ["b"]}]});
    let params = json!({"limits": {"a": 1}});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &params));
    assert_eq!(report["requirements"]["s"]["status"], "not_met");
    let rows: Vec<(&str, bool)> = report["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["check"].as_str().unwrap(),
                row["passed"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("$well_formed", true),
            ("$min_subjects", true),
            ("$unique_ids", true),
            ("c", false)
        ]
    );
    assert_eq!(report["results"][3]["cause"], "absent");
}

#[test]
fn a_first_lookup_whose_key_from_a_field_is_read_where_the_path_before_it_is_missing_says_what_an_assert_line_says()
 {
    for subject in [json!({}), json!({"z": 3}), json!({"z": null})] {
        let wanted = plain_row("obj named by z is 1", subject.clone(), json!({}));
        let found = row_with(
            "obj named by z as o",
            json!("o.v is 1"),
            subject.clone(),
            json!({}),
        );
        assert_eq!(found["cause"], wanted["cause"], "{subject}");
        assert_eq!(found["message"], wanted["message"], "{subject}");
        assert_eq!(
            locations_of(&found, "obj named by z"),
            locations_of(&wanted, "obj named by z"),
            "{subject}"
        );
    }
}

fn later_row(for_line: &str, assertion: &str, findings: Value, params: Value) -> Value {
    row_with(
        for_line,
        json!(assertion),
        json!({"findings": findings}),
        params,
    )
}

#[test]
fn a_later_lookup_is_read_for_each_item_with_the_first_alias_bound_to_that_item() {
    let found = later_row(
        "every findings as f, f.refs named by $params.which as r",
        "r.v is 1",
        json!([{"refs": {"a": {"v": 1}}}, {"refs": {"a": {"v": 1}, "b": {"v": 2}}}]),
        json!({"which": "a"}),
    );
    assert_eq!(found["cause"], "satisfied", "{found}");
}

#[test]
fn a_later_lookup_whose_key_cant_be_used_puts_only_item_entries_under_failures() {
    let found = later_row(
        "every findings as f, $params.refs named by f.k as r",
        "r.v is 1",
        json!([{"k": ["a"]}, {"k": ["a"]}]),
        json!({}),
    );
    let kinds: Vec<&Value> = found["failures"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| &entry["kind"])
        .collect();
    assert!(
        !kinds.is_empty() && kinds.iter().all(|kind| *kind == "item"),
        "{found}"
    );
}

#[test]
fn a_later_lookup_whose_alias_key_reads_an_item_that_isnt_an_object_fails_as_not_an_object_beside_a_list_before_its_key()
 {
    let found = row_with(
        "every findings as f, refs named by f.k as r",
        json!("r.v is 1"),
        json!({"findings": [1], "refs": [1]}),
        json!({}),
    );
    assert_eq!(found["cause"], "not_an_object", "{found}");
    assert_eq!(
        found["message"],
        "item 1 of findings: f is 1, which isn't an object; refs is [1], which isn't an object",
        "{found}"
    );
}

#[test]
fn a_later_lookup_whose_path_starts_at_input_is_a_ref_of_the_check() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {
            "for": "every findings as f, $input.refs named by f.k as r",
            "assert": "r.v is 1"
        }}}}
    });
    let input = json!({"things": [{"id": 1, "findings": [{"k": "a"}]}], "refs": {"a": {"v": 1}}});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({})));
    assert_eq!(
        report["requirements"]["r"]["checks"]["c"]["$refs"],
        json!([{"name": "$input.refs", "value": {"a": {"v": 1}}, "outcome": "usable", "locations": ["/refs"]}]),
        "{report}"
    );
}

#[test]
fn a_later_lookup_whose_key_from_params_isnt_text_lists_the_key_as_unusable_in_the_refs() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {
            "for": "every findings as f, f.refs named by $params.which as r",
            "assert": "r.v is 1"
        }}}}
    });
    let input = json!({"things": [{"id": 1, "findings": [{"refs": {}}]}]});
    let report =
        crate::report::keeping_stash(|| crate::report(&input, &policy, &json!({"which": true})));
    assert_eq!(
        report["requirements"]["r"]["checks"]["c"]["$refs"],
        json!([{"name": "$params.which", "value": true, "outcome": "unusable", "locations": ["$params:/which"]}]),
        "{report}"
    );
}

#[test]
fn a_lookup_after_a_first_lookup_whose_key_from_params_isnt_text_lists_the_key_as_unusable_in_the_refs()
 {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"thing": {"from": "things", "identified_by": "id"}},
        "requirements": {"r": {"subject": "thing", "checks": {"c": {
            "for": "$params.sets named by set as f, f.refs named by $params.which as r",
            "assert": "r.v is 1"
        }}}}
    });
    let input = json!({"things": [{"id": 1, "set": "a"}]});
    let params = json!({"sets": {"a": {"refs": {}}}, "which": 3});
    let report = crate::report::keeping_stash(|| crate::report(&input, &policy, &params));
    let which: Vec<&Value> = report["requirements"]["r"]["checks"]["c"]["$refs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry["name"] == "$params.which")
        .collect();
    assert_eq!(
        which,
        [
            &json!({"name": "$params.which", "value": 3, "outcome": "unusable", "locations": ["$params:/which"]})
        ],
        "{report}"
    );
}

#[test]
fn a_later_lookup_after_an_item_with_a_position_is_read_for_the_picked_item_only() {
    let line = "first of findings as f, f.refs named by f.k as r";
    let passing = later_row(
        line,
        "r.v is 1",
        json!([{"k": "a", "refs": {"a": {"v": 1}}}, {"k": "a", "refs": {}}]),
        json!({}),
    );
    assert_eq!(passing["cause"], "satisfied", "{passing}");
    let failing = later_row(
        line,
        "r.v is 1",
        json!([{"k": "a", "refs": {}}, {"k": "a", "refs": {"a": {"v": 1}}}]),
        json!({}),
    );
    assert_eq!(
        failing["message"], "item 1 of findings: f.refs named by f.k is missing",
        "{failing}"
    );
}

#[test]
fn a_later_lookup_reads_its_key_from_a_field_of_the_first_alias_for_each_item() {
    let line = "every findings as f, f.refs named by f.k as r";
    let passing = later_row(
        line,
        "r.v is 1",
        json!([
            {"k": "a", "refs": {"a": {"v": 1}, "b": {"v": 9}}},
            {"k": "b", "refs": {"a": {"v": 7}, "b": {"v": 1}}}
        ]),
        json!({}),
    );
    assert_eq!(passing["cause"], "satisfied", "{passing}");
    let failing = later_row(
        line,
        "r.v is 1",
        json!([
            {"k": "b", "refs": {"a": {"v": 1}, "b": {"v": 9}}},
            {"k": "b", "refs": {"a": {"v": 7}, "b": {"v": 1}}}
        ]),
        json!({}),
    );
    assert_eq!(
        failing["message"], "item 1 of findings: r.v is 9",
        "{failing}"
    );
}

#[test]
fn a_field_missing_from_what_a_later_lookup_found_is_said_under_its_item_not_as_a_root() {
    let found = later_row(
        "every findings as f, $params.limits named by f.severity as limit",
        "f.age is at most limit.days",
        json!([{"severity": "none", "age": 5}]),
        json!({"limits": {"none": {}}}),
    );
    assert_eq!(
        found["message"], "item 1 of findings: limit.days is missing",
        "{found}"
    );
}

#[test]
fn a_later_lookup_that_fails_fails_its_item_with_what_the_lookup_says_and_nothing_about_the_assertion()
 {
    let found = later_row(
        "every findings as f, f.refs named by f.k as r",
        "r.v is 1",
        json!([{"k": "a", "refs": {"b": {"v": 1}}}, {"k": "b", "refs": {"b": {"v": 1}}}]),
        json!({}),
    );
    assert_eq!(found["cause"], "absent", "{found}");
    assert_eq!(
        found["message"], "item 1 of findings: f.refs named by f.k is missing",
        "{found}"
    );
    let kinds: Vec<&Value> = found["failures"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| &entry["kind"])
        .collect();
    assert_eq!(kinds, [&json!("item")], "{found}");
}

#[test]
fn the_item_entry_of_a_later_lookup_that_fails_holds_the_lookup_and_its_key_as_inputs() {
    let found = later_row(
        "every findings as f, f.refs named by f.k as r",
        "r.v is 1",
        json!([{"k": "a", "refs": {"b": {"v": 1}}}]),
        json!({}),
    );
    assert_eq!(
        found["failures"][0]["inputs"],
        json!([
            {
                "name": "f.refs named by f.k",
                "value": null,
                "locations": ["/things/0/findings/0/refs"],
                "outcome": "absent"
            },
            {
                "name": "f.k",
                "value": "a",
                "locations": ["/things/0/findings/0/k"],
                "outcome": "usable"
            }
        ]),
        "{found}"
    );
    assert_eq!(found["failures"][0]["failures"], json!([]), "{found}");
}

#[test]
fn the_row_shows_what_a_later_lookup_found_for_each_item_in_list_order() {
    let found = later_row(
        "every findings as f, f.refs named by f.k as r",
        "r.v is 1",
        json!([{"k": "b", "refs": {"b": {"v": 1}}}, {"k": "a", "refs": {"a": {"v": 2}}}]),
        json!({}),
    );
    let entry: Vec<&Value> = found["inputs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|input| input["name"] == "f.refs named by f.k")
        .collect();
    assert_eq!(
        entry,
        [&json!({
            "name": "f.refs named by f.k",
            "value": [{"v": 1}, {"v": 2}],
            "locations": ["/things/0/findings/0/refs/b", "/things/0/findings/1/refs/a"],
            "outcome": "usable"
        })],
        "{found}"
    );
}

#[test]
fn the_row_shows_a_later_lookup_that_fails_with_no_value_and_where_it_failed() {
    let found = later_row(
        "every findings as f, f.refs named by f.k as r",
        "r.v is 1",
        json!([
            {"k": "b", "refs": {"b": {"v": 1}}},
            {"k": "a", "refs": {"b": {"v": 1}}},
            {"k": "a", "refs": null}
        ]),
        json!({}),
    );
    let entry: Vec<&Value> = found["inputs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|input| input["name"] == "f.refs named by f.k")
        .collect();
    assert_eq!(
        entry,
        [&json!({
            "name": "f.refs named by f.k",
            "value": null,
            "locations": ["/things/0/findings/1/refs", "/things/0/findings/2/refs"],
            "outcome": "absent"
        })],
        "{found}"
    );
}

#[test]
fn the_row_tags_a_later_lookup_read_through_a_part_with_the_part() {
    let part = json!({"from": "things", "identified_by": "id", "has": {"cfg": "cfg"}});
    for (cfg, wanted) in [
        (json!({"a": {"v": 1}}), "satisfied"),
        (json!({"b": {"v": 1}}), "absent"),
    ] {
        let things = json!({"things": [{"id": "t", "cfg": cfg, "findings": [{"k": "a"}]}]});
        let found = row_from(
            part.clone(),
            things,
            "every findings as f, cfg named by f.k as r",
            "r.v is 1",
        );
        assert_eq!(found["cause"], wanted, "{found}");
        let tags: Vec<&Value> = found["inputs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|input| input["name"] == "cfg named by f.k")
            .map(|input| &input["part"])
            .collect();
        assert_eq!(tags, [&json!({"name": "cfg", "id": null})], "{found}");
    }
}

#[test]
fn a_later_lookup_that_fails_for_one_item_fails_a_some_that_another_item_satisfies() {
    let found = later_row(
        "some findings as f, f.refs named by f.k as r",
        "r.v is 1",
        json!([{"k": "a", "refs": {"b": {"v": 1}}}, {"k": "a", "refs": {"a": {"v": 1}}}]),
        json!({}),
    );
    assert_eq!(found["cause"], "absent", "{found}");
    assert_eq!(
        found["message"], "item 1 of findings: f.refs named by f.k is missing",
        "{found}"
    );
}

fn lower_problems(for_line: &str, scope: &crate::lower::Scope) -> Vec<String> {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let tree = ergo_policy_sentences::parse_check("c is 1").unwrap();
    match super::lower_for(&line, &tree.assertions, &["p".to_string()], scope) {
        Ok(_) => Vec::new(),
        Err(problems) => problems,
    }
}

#[test]
fn a_lookup_after_the_first_item_that_reads_a_parent_subject_is_written_right() {
    let scope = crate::lower::Scope::new().with_parent("build", std::collections::BTreeMap::new());
    for line in [
        "every xs as x, build.cfg named by x.k as c",
        "every xs as x, x.m named by build as c",
        "every xs as x, x.m named by build.key as c",
        "$params.m named by $params.k as e, build.cfg named by $params.j as c",
    ] {
        assert_eq!(lower_problems(line, &scope), Vec::<String>::new(), "{line}");
    }
}

#[test]
fn a_first_lookup_that_reads_a_parent_subject_and_a_later_lookup_that_reads_a_field_are_written_right()
 {
    let scope = crate::lower::Scope::new().with_parent("build", std::collections::BTreeMap::new());
    for line in [
        "build.cfg named by $params.k as c",
        "every xs as x, .build.cfg named by x.k as c",
        "every xs as x, x.m named by $params.k as c",
    ] {
        assert_eq!(lower_problems(line, &scope), Vec::<String>::new(), "{line}");
    }
}

fn for_row_said(for_line: &str, assertion: &str, subject: Value, params: Value) -> String {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let tree = ergo_policy_sentences::parse_check(assertion).unwrap();
    let crate::ops::Check::For(line) = super::lower_for(
        &line,
        &tree.assertions,
        &["p".to_string()],
        &crate::lower::Scope::new(),
    )
    .unwrap() else {
        panic!("{for_line} is not a for line");
    };
    let input = json!({"things": [subject]});
    let ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    let run = line.run(&ctx);
    format!("{:?} {:?} {:?}", run.verdict, run.message, run.failed_items)
}

#[test]
fn a_later_lookup_that_reads_no_alias_of_the_first_item_is_read_once_as_a_root_even_when_the_list_is_empty()
 {
    assert!(
        for_row_said(
            "every xs, if any, as x, $params.m named by $params.k as v",
            "v is 6",
            json!({"xs": []}),
            json!({"m": {"a": 6}}),
        )
        .contains("Some(\"$params.k is missing\")")
    );
    for (xs, params) in [
        (json!([]), json!({"m": {"a": 6}, "k": "a"})),
        (json!([]), json!({"m": {"a": 5}, "k": "a"})),
        (json!([]), json!({"m": {"a": 6}})),
        (json!([]), json!({"m": {"a": 6}, "k": 5})),
        (json!([]), json!({"m": {"a": 6}, "k": null})),
        (json!([]), json!({"m": {}, "k": "a"})),
        (json!([1, 2]), json!({"m": {}, "k": "a"})),
        (json!([1, 2]), json!({"m": {"a": 5}, "k": "a"})),
    ] {
        for quantifier in ["every xs", "every xs, if any,", "some xs"] {
            let later = format!("{quantifier} as x, $params.m named by $params.k as v");
            let first = format!("$params.m named by $params.k as v, {quantifier} as x");
            assert_eq!(
                for_row_said(&later, "v is 6", json!({"xs": xs}), params.clone()),
                for_row_said(&first, "v is 6", json!({"xs": xs}), params.clone()),
                "{later} {xs} {params}"
            );
        }
    }
}

#[test]
fn a_later_lookup_on_a_distinct_item_is_read_for_the_first_copy_only() {
    let line = "every distinct xs as x, $params.m named by x as v";
    let passed = for_row_said(
        line,
        "v is 1",
        json!({"xs": ["a", "a"]}),
        json!({"m": {"a": 1}}),
    );
    assert_eq!(passed.matches("$params:/m/a").count(), 1, "{passed}");
    let failed = for_row_said(
        line,
        "v is 1",
        json!({"xs": ["a", "b", "a"]}),
        json!({"m": {"b": 1}}),
    );
    assert!(
        failed.contains("Some(\"item 1 of xs: $params.m named by x is missing\")"),
        "{failed}"
    );
    let verdict = failed.split(" Some(").next().unwrap_or_default();
    assert_eq!(verdict.matches("\"$params:/m\"").count(), 1, "{failed}");
    assert!(
        failed.contains(
            "\"locations\": Array [String(\"/things/0/xs/0\"), String(\"/things/0/xs/2\")]"
        ),
        "{failed}"
    );
}

fn later_run(for_line: &str, assertion: &str, subject: Value, params: Value) -> Value {
    let run = for_run(for_line, &[assertion], subject, params);
    json!({
        "cause": run.verdict.cause.name(),
        "message": run.message,
        "failed_items": run.failed_items.len(),
        "inputs": run.verdict.inputs.iter().map(|input| json!([input.name, input.value, input.locations, format!("{:?}", input.state)])).collect::<Vec<_>>(),
    })
}

#[test]
fn a_later_lookup_whose_key_reads_no_alias_fails_once_on_the_key_before_any_item_even_on_an_empty_list()
 {
    let line = "every ss, if any, as s, s.atts named by $params.b as att";
    let empty = later_run(line, "att is 1", json!({"ss": []}), json!({}));
    assert_eq!(empty["cause"], "absent", "{empty}");
    assert_eq!(empty["message"], "$params.b is missing", "{empty}");
    assert_eq!(empty["failed_items"], 0, "{empty}");
    assert_eq!(
        empty["inputs"],
        json!([
            ["s.atts named by $params.b", null, [], "Absent"],
            ["$params.b", null, ["$params:"], "Absent"]
        ]),
        "{empty}"
    );
    let two = later_run(
        line,
        "att is 1",
        json!({"ss": [{"atts": {"k": 1}}, {"atts": {"k": 1}}]}),
        json!({}),
    );
    assert_eq!(two["message"], empty["message"], "{two}");
    assert_eq!(two["inputs"], empty["inputs"], "{two}");
    assert_eq!(two["failed_items"], 0, "{two}");
    let number = later_run(line, "att is 1", json!({"ss": []}), json!({"b": 5}));
    assert_eq!(
        [&number["cause"], &number["message"]],
        [
            &json!("unusable"),
            &json!("$params.b is 5, which isn't text")
        ],
        "{number}"
    );
    let null = later_run(line, "att is 1", json!({"ss": []}), json!({"b": null}));
    assert_eq!(null["message"], "$params.b is null", "{null}");
}

#[test]
fn a_later_lookup_whose_key_is_a_field_of_the_subject_fails_once_on_that_field_before_any_item() {
    let found = later_run(
        "every ss, if any, as s, s.atts named by b as att",
        "att is 1",
        json!({"ss": [], "b": 3}),
        json!({}),
    );
    assert_eq!(
        [&found["cause"], &found["message"]],
        [&json!("unusable"), &json!("b is 3, which isn't text")],
        "{found}"
    );
    assert_eq!(
        found["inputs"][1],
        json!(["b", 3, ["/things/0/b"], "Unusable"]),
        "{found}"
    );
}

#[test]
fn a_later_lookup_whose_key_reads_the_first_alias_is_still_read_for_each_item() {
    let found = later_run(
        "every ss, if any, as s, $params.m named by s.k as att",
        "att is 1",
        json!({"ss": []}),
        json!({}),
    );
    assert_eq!(found["cause"], "satisfied", "{found}");
}

#[test]
fn a_count_or_sum_read_through_the_alias_of_a_first_lookup_adds_nothing_to_the_rows_inputs() {
    let params = json!({"m": {"a": {"tags": [1, 2]}}, "k": "a"});
    for line in [
        "every xs, if any, as x, $params.m named by $params.k as v",
        "$params.m named by $params.k as v, every xs, if any, as x",
    ] {
        for (assertion, cause) in [
            ("count of v.tags is 2", "satisfied"),
            ("sum of v.tags is 4", "value"),
        ] {
            for xs in [json!([]), json!([1])] {
                let found = later_run(line, assertion, json!({"xs": xs}), params.clone());
                assert_eq!(found["cause"], cause, "{line} {assertion} {found}");
                let names: Vec<&Value> = found["inputs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|input| &input[0])
                    .collect();
                assert_eq!(
                    names,
                    [&json!("$params.m named by $params.k"), &json!("xs[]")],
                    "{line} {assertion} {found}"
                );
            }
        }
    }
}

#[test]
fn the_key_of_a_later_lookup_that_reads_a_parent_and_no_alias_of_the_first_item_is_a_root() {
    let scope = crate::lower::Scope::new().with_parent("build", std::collections::BTreeMap::new());
    let lowered = |for_line: &str| {
        let line = ergo_policy_sentences::parse_for(for_line).unwrap();
        let tree = ergo_policy_sentences::parse_check("c is 1").unwrap();
        match super::lower_for(&line, &tree.assertions, &["p".to_string()], &scope) {
            Ok(crate::ops::Check::For(line)) => line,
            other => panic!("{for_line}: {other:?}"),
        }
    };
    let subject = json!({"xs": [], "m": {}});
    let build = json!({"id": "b1"});
    let ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &subject,
            location: crate::path::Location::input_root().key("arts").index(0),
        },
        input: &subject,
        params: None,
        aliases: std::collections::BTreeMap::from([(
            "build".to_string(),
            crate::path::Located {
                value: &build,
                location: crate::path::Location::input_root().key("builds").index(0),
            },
        )]),
    };
    let root = lowered("every xs as x, x.m named by build.key as c").later_root_key(&ctx);
    assert_eq!(
        root.map(|(outcome, text, _)| (outcome, text)),
        Some((
            crate::path::Outcome::Absent,
            "build.key is missing".to_string()
        ))
    );
    assert!(
        lowered("every xs as x, build.cfg named by x.k as c")
            .later_root_key(&ctx)
            .is_none()
    );
}

fn with_line<T>(
    for_line: &str,
    assertions: &[&str],
    subject: Value,
    params: Value,
    work: impl FnOnce(&super::For, &crate::path::Ctx) -> T,
) -> T {
    let line = ergo_policy_sentences::parse_for(for_line).unwrap();
    let parsed: Vec<_> = assertions
        .iter()
        .flat_map(|assertion| {
            ergo_policy_sentences::parse_check(assertion)
                .unwrap()
                .assertions
        })
        .collect();
    let places: Vec<String> = assertions.iter().map(|_| "p".to_string()).collect();
    let checked = super::lower_for(&line, &parsed, &places, &crate::lower::Scope::new()).unwrap();
    let crate::ops::Check::For(line) = checked else {
        panic!("{for_line} is not a for line");
    };
    let input = json!({"things": [subject]});
    let ctx = crate::path::Ctx {
        label: None,
        item_by_item: false,
        subject: crate::path::Located {
            value: &input["things"][0],
            location: crate::path::Location::input_root().key("things").index(0),
        },
        input: &input,
        params: Some(&params),
        aliases: std::collections::BTreeMap::new(),
    };
    work(&line, &ctx)
}

#[test]
fn a_whose_root_whose_value_holds_a_semicolon_is_one_root() {
    let roots = with_line(
        "every xs whose v is at least $params.q as x",
        &["x.v is at most 9"],
        json!({"xs": [{"v": 1}]}),
        json!({"q": "a; b"}),
        |line, ctx| line.whose_roots(ctx),
    );
    assert_eq!(
        roots,
        vec![
            "$params.q is \"a; b\", which isn't a number",
            "v is missing"
        ]
    );
}

#[test]
fn a_sentence_root_whose_value_holds_a_semicolon_is_one_root() {
    let roots = with_line(
        "every xs as x",
        &["x.v is at least $params.q"],
        json!({"xs": [{"v": 1}]}),
        json!({"q": "a; b"}),
        |line, ctx| line.sentence_roots(0, ctx),
    );
    assert_eq!(roots, vec!["$params.q is \"a; b\", which isn't a number"]);
}

#[test]
fn a_whose_root_that_counts_a_list_gives_each_item_it_cannot_read() {
    let roots = with_line(
        "every xs whose v is count of $params.pos.name as x",
        &["x.v is at most 9"],
        json!({"xs": [{"v": 1}]}),
        json!({"pos": [{"name": "a"}, {}, {}, {}, {}]}),
        |line, ctx| line.whose_roots(ctx),
    );
    assert_eq!(
        roots,
        vec![
            "item 2 of $params.pos: name is missing",
            "item 3 of $params.pos: name is missing",
            "item 4 of $params.pos: name is missing",
            "and 1 more",
            "v is missing",
        ]
    );
}

#[test]
fn a_root_line_whose_value_holds_a_semicolon_is_one_piece() {
    let root = crate::ops::clause::Clause::root(
        "$params.q",
        crate::cause::Cause::Unusable,
        "$params.q is \"a; b\", which isn't a number".to_string(),
    );
    assert_eq!(
        super::root_lines(&[root]),
        vec!["$params.q is \"a; b\", which isn't a number"]
    );
}

fn lookup_run(for_line: &str, subject: Value, params: Value) -> (String, String, Vec<String>) {
    on_line(
        for_line,
        &["v is 1", "z.y is 1"],
        subject,
        params,
        |line, ctx| {
            let run = line.run(ctx);
            (
                run.verdict.cause.name().to_string(),
                run.message.unwrap_or_default(),
                run.verdict.inputs.iter().map(|i| i.name.clone()).collect(),
            )
        },
    )
}

#[test]
fn a_lookup_whose_key_cant_be_read_still_says_each_sentence_that_reads_no_alias_and_takes_the_worst_cause()
 {
    let later = "every ss as s, s.m named by $params.k as v";
    let first = "$params.m named by $params.k as v, every ss as s";
    let text = json!({"z": "text", "ss": [{"m": {"a": 1}}]});
    let other = json!({"z": {"y": 2}, "ss": [{"m": {"a": 1}}]});
    for (line, subject, params, cause, message) in [
        (
            later,
            text.clone(),
            json!({"k": null}),
            "unusable",
            "z is \"text\", which isn't an object; $params.k is null",
        ),
        (
            later,
            text.clone(),
            json!({}),
            "unusable",
            "z is \"text\", which isn't an object; $params.k is missing",
        ),
        (
            later,
            other.clone(),
            json!({"k": null}),
            "null",
            "z.y is 2; $params.k is null",
        ),
        (
            first,
            text,
            json!({"m": {"a": 1}, "k": null}),
            "unusable",
            "z is \"text\", which isn't an object; $params.k is null",
        ),
        (
            first,
            other,
            json!({"m": {"a": 1}, "k": null}),
            "null",
            "z.y is 2; $params.k is null",
        ),
    ] {
        let (found, said, names) = lookup_run(line, subject.clone(), params.clone());
        assert_eq!(found, cause, "{line} {subject} {params}");
        assert_eq!(said, message, "{line} {subject} {params}");
        let lookup = line.split(", ").find(|i| i.contains("named by")).unwrap();
        assert_eq!(
            names,
            ["$params.k", lookup.trim_end_matches(" as v"), "z.y"],
            "{line} {subject} {params}"
        );
    }
}

#[test]
fn a_lookup_whose_key_cant_be_read_says_only_the_key_but_lists_what_a_passing_sentence_that_reads_no_alias_read()
 {
    for (line, params) in [
        (
            "every ss as s, s.m named by $params.k as v",
            json!({"k": null}),
        ),
        (
            "$params.m named by $params.k as v, every ss as s",
            json!({"m": {"a": 1}, "k": null}),
        ),
    ] {
        let (cause, message, names) = lookup_run(
            line,
            json!({"z": {"y": 1}, "ss": [{"m": {"a": 1}}]}),
            params,
        );
        assert_eq!(cause, "null", "{line}");
        assert_eq!(message, "$params.k is null", "{line}");
        let lookup = line.split(", ").find(|i| i.contains("named by")).unwrap();
        assert_eq!(
            names,
            ["$params.k", lookup.trim_end_matches(" as v"), "z.y"],
            "{line}"
        );
    }
}

#[test]
fn a_lookup_whose_key_cant_be_read_because_the_params_arent_an_object_says_only_the_params() {
    for line in [
        "every ss as s, s.m named by $params.k as v",
        "$params.m named by $params.k as v, every ss as s",
    ] {
        let (cause, message, names) = lookup_run(
            line,
            json!({"z": "text", "ss": [{"m": {"a": 1}}]}),
            json!("x"),
        );
        assert_eq!(cause, "unusable", "{line}");
        assert_eq!(message, "$params is \"x\", which isn't an object", "{line}");
        assert!(!names.contains(&"z.y".to_string()), "{line} {names:?}");
    }
}

#[test]
fn a_lookup_row_that_says_a_sentence_reading_no_alias_sorts_all_its_inputs_by_name() {
    for (line, params, lookup) in [
        (
            "every ss as s, s.m named by $params.k as v",
            json!({"k": null}),
            "s.m named by $params.k",
        ),
        (
            "$params.m named by $params.k as v, every ss as s",
            json!({"m": {"a": 1}, "k": null}),
            "$params.m named by $params.k",
        ),
    ] {
        let names = on_line(
            line,
            &["v is 1", "c.y is 1"],
            json!({"c": {"y": 2}, "ss": [{"m": {"a": 1}}]}),
            params,
            |line, ctx| {
                line.run(ctx)
                    .verdict
                    .inputs
                    .iter()
                    .map(|i| i.name.clone())
                    .collect::<Vec<String>>()
            },
        );
        assert_eq!(names, ["c.y", "$params.k", lookup], "{line}");
    }
}

#[test]
fn an_exists_in_a_that_that_reads_the_line_alias_leaves_an_item_out_before_any_item_of_a_list_with_a_whose()
 {
    for (sentence, zv) in [
        (
            "count of k that exists and that is x.n of zv whose v exists is 1",
            json!([{"v": 1}, {"k": 1, "v": 1}]),
        ),
        (
            "count of k that exists and that is x.n of zv whose v is 1 is 1",
            json!([{"v": 1}, {"k": 1, "v": 1}]),
        ),
        (
            "count of k that is x.n and that exists of zv whose v exists is 1",
            json!([{"k": null, "v": 1}, {"k": 1, "v": 1}]),
        ),
        (
            "sum of k that exists and that is x.n of zv whose v exists is 1",
            json!([{"v": 1}, {"k": 1, "v": 1}]),
        ),
        (
            "count of k.j that exists and that is x.n of zv whose v exists is 1",
            json!([{"v": 1}, {"k": null, "v": 1}, {"k": {"j": 1}, "v": 1}]),
        ),
    ] {
        for xs in [json!([]), json!([{"n": 1}])] {
            assert_eq!(
                undecided_before_any_item(
                    "every xs, if any, as x",
                    sentence,
                    json!({"xs": xs, "zv": zv})
                ),
                vec![],
                "{sentence} {zv} {xs}"
            );
        }
    }
}

fn path_key_said_before_any_item(
    for_line: &str,
    sentence: &str,
    subject: Value,
    params: Value,
    input_k: Option<Value>,
) -> Vec<(crate::cause::Cause, String)> {
    read_before_any_item(for_line, sentence, subject, params, None, |check, ctx| {
        let mut input = json!({});
        if let Some(k) = &input_k {
            input["k"] = k.clone();
        }
        let mut at = super::outer_ctx(ctx);
        at.input = &input;
        super::sentence_roots_listed(check, &at)
            .into_iter()
            .map(|clause| (clause.cause, clause.text))
            .collect()
    })
}

fn unread_key_states() -> Vec<(Option<Value>, crate::cause::Cause, &'static str)> {
    use crate::cause::Cause;
    vec![
        (None, Cause::Absent, "is missing"),
        (Some(Value::Null), Cause::Null, "is null"),
        (Some(json!(5)), Cause::Unusable, "is 5, which isn't text"),
        (
            Some(json!(["a"])),
            Cause::Unusable,
            "is [\"a\"], which isn't text",
        ),
        (
            Some(json!({"a": 1})),
            Cause::Unusable,
            "is {\"a\": 1}, which isn't text",
        ),
        (
            Some(json!(true)),
            Cause::Unusable,
            "is true, which isn't text",
        ),
    ]
}

#[test]
fn a_params_or_input_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_is_said_before_any_item()
 {
    for (k, cause, said) in unread_key_states() {
        for (sentence, name) in [
            ("every x.g named by $params.k, if any, exists", "$params.k"),
            ("every x.g named by $params.k exists", "$params.k"),
            ("every x.o named by $params.k is 1", "$params.k"),
            ("some x.g named by $params.k exists", "$params.k"),
            ("every x.g named by $input.k, if any, exists", "$input.k"),
            ("some x.g named by $input.k exists", "$input.k"),
        ] {
            for for_line in [
                "every xs, if any, as x",
                "every ys as y, every y.xs, if any, as x",
            ] {
                let params = k.as_ref().map(|k| json!({"k": k})).unwrap_or(json!({}));
                assert_eq!(
                    path_key_said_before_any_item(
                        for_line,
                        sentence,
                        json!({"xs": []}),
                        params,
                        k.clone()
                    ),
                    vec![(cause, format!("{name} {said}"))],
                    "{for_line}: {sentence} with {k:?}"
                );
            }
        }
    }
}

#[test]
fn a_subject_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_is_said_before_any_item() {
    for (k, cause, said) in unread_key_states() {
        for sentence in [
            "every x.g named by k, if any, exists",
            "every x.g named by k exists",
            "some x.g named by k exists",
        ] {
            let mut subject = json!({"xs": []});
            if let Some(k) = &k {
                subject["k"] = k.clone();
            }
            assert_eq!(
                path_key_said_before_any_item(
                    "every xs, if any, as x",
                    sentence,
                    subject,
                    json!({}),
                    None
                ),
                vec![(cause, format!("k {said}"))],
                "{sentence} with {k:?}"
            );
        }
    }
}

#[test]
fn a_text_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_says_nothing_before_any_item()
{
    for sentence in [
        "every x.g named by $params.k, if any, exists",
        "some x.g named by $input.k exists",
        "every x.g named by k, if any, exists",
    ] {
        assert_eq!(
            path_key_said_before_any_item(
                "every xs, if any, as x",
                sentence,
                json!({"xs": [], "k": "g"}),
                json!({"k": "g"}),
                Some(json!("g")),
            ),
            vec![],
            "{sentence}"
        );
    }
}

#[test]
fn a_subject_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_is_an_input_of_the_line() {
    for (k, _, _) in unread_key_states().into_iter().skip(1) {
        let k = k.unwrap();
        for sentence in [
            "every x.g named by k, if any, exists",
            "some x.g named by k exists",
        ] {
            for xs in [json!([]), json!([{"g": {}}])] {
                let entries = on_line(
                    "every xs, if any, as x",
                    &[sentence],
                    json!({"xs": xs, "k": k}),
                    json!({}),
                    |line, ctx| line.subject_inputs(ctx),
                );
                let keys: Vec<(&Value, Vec<&str>)> = entries
                    .iter()
                    .filter(|entry| entry.name == "k")
                    .map(|entry| {
                        (
                            &entry.value,
                            entry.locations.iter().map(String::as_str).collect(),
                        )
                    })
                    .collect();
                assert_eq!(
                    keys,
                    vec![(&k, vec!["/things/0/k"])],
                    "{sentence} with {k} over {xs}"
                );
            }
        }
    }
}

#[test]
fn a_for_row_says_a_named_by_key_in_the_path_of_an_every_or_a_some_read_through_an_alias_once() {
    for (for_line, sentence, subject, message) in [
        (
            "every xs, if any, as x",
            "every x.g named by $params.k, if any, exists",
            json!({"xs": []}),
            "$params.k is 5, which isn't text",
        ),
        (
            "every xs, if any, as x",
            "every x.o named by $params.k is 1",
            json!({"xs": [{"o": {"a": [1]}}]}),
            "$params.k is 5, which isn't text",
        ),
        (
            "every xs, if any, as x",
            "every x.g named by k, if any, exists",
            json!({"xs": [{"g": {"a": [1]}}], "k": 5}),
            "k is 5, which isn't text",
        ),
        (
            "every xs as x",
            "every x.g named by $params.k exists",
            json!({"xs": []}),
            "$params.k is 5, which isn't text; xs is []",
        ),
        (
            "every ys, if any, as y, every xs, if any, as x",
            "some x.g named by $params.k exists",
            json!({"xs": [{"g": {"a": [1]}}], "ys": [1]}),
            "$params.k is 5, which isn't text",
        ),
    ] {
        let found = row_with(for_line, json!(sentence), subject, json!({"k": 5}));
        assert_eq!(
            (&found["cause"], &found["message"]),
            (&json!("unusable"), &json!(message)),
            "{for_line}: {sentence}"
        );
    }
}

#[test]
fn a_key_read_through_an_earlier_alias_that_isnt_an_object_fails_its_item_though_the_later_list_holds_no_test()
 {
    let sentences = [
        "count of x.tests whose v equals m named by y.k is 0",
        "count of x.tests whose v equals m named by y.k.j is 0",
        "every x.tests whose v equals m named by y.k, if any, exists",
        "some x.tests whose v equals m named by y.k exists",
    ];
    for for_line in [
        "every ys, if any, as y, every xs, if any, as x",
        "every ys as y, every xs as x",
        "some ys as y, some xs as x",
    ] {
        for sentence in sentences {
            for (y, shown) in [
                (json!(5), "5"),
                (json!(null), "null"),
                (json!(true), "true"),
                (json!("a"), "\"a\""),
                (json!(["a"]), "[\"a\"]"),
            ] {
                let found = row(
                    for_line,
                    json!(sentence),
                    json!({"m": {"a": 1}, "xs": [{"tests": []}], "ys": [y]}),
                );
                assert_eq!(
                    (&found["cause"], &found["message"]),
                    (
                        &json!("not_an_object"),
                        &json!(format!("item 1 of ys is {shown}, which isn't an object"))
                    ),
                    "{for_line}: {sentence} over {shown}"
                );
            }
        }
    }
}

#[test]
fn a_key_read_through_an_earlier_alias_that_isnt_an_object_leaves_an_empty_later_list_alone() {
    for sentence in [
        "count of x.tests whose v equals m named by y.k is 0",
        "every x.tests whose v equals m named by y.k, if any, exists",
    ] {
        let found = row(
            "every ys, if any, as y, every xs, if any, as x",
            json!(sentence),
            json!({"m": {"a": 1}, "xs": [], "ys": [5]}),
        );
        assert_eq!(found["cause"], json!("satisfied"), "{sentence}");
    }
}

#[test]
fn a_for_item_whose_field_named_by_a_subject_key_that_cant_be_read_fails_an_item_that_isnt_an_object_like_its_twin()
 {
    for key in [None, Some(json!(null)), Some(json!(3))] {
        for items in [json!([5]), json!([null]), json!([[1]])] {
            for line in [
                "every es whose {} named by thing.which is \"z\" as e",
                "every es whose {} named by thing.which is \"z\", if any, as e",
                "first of es whose {} named by thing.which is \"z\" as e",
            ] {
                let mut subject = json!({"es": items});
                if let Some(key) = &key {
                    subject["which"] = key.clone();
                }
                let field = row_with(
                    &line.replace("{}", "field"),
                    json!("e.v is 2"),
                    subject.clone(),
                    json!({}),
                );
                let twin = row_with(
                    &line.replace("{}", "w"),
                    json!("e.v is 2"),
                    subject,
                    json!({}),
                );
                assert_eq!(field["cause"], twin["cause"], "{line} {items}");
                assert_eq!(
                    field["message"]
                        .as_str()
                        .unwrap()
                        .replace("field named by", "w named by"),
                    twin["message"].as_str().unwrap(),
                    "{line} {items}"
                );
            }
        }
    }
}

#[test]
fn sorting_by_field_named_by_a_bare_key_reads_each_items_own_key() {
    for line in [
        "first of xs sorted by field named by k as y",
        "first of xs sorted by o named by k as y",
    ] {
        let found = row(
            line,
            json!("y.n is 2"),
            json!({"xs": [
                {"k": "a", "a": 1, "b": 9, "n": 1, "o": {"a": 1, "b": 9}},
                {"k": "b", "a": 9, "b": 0, "n": 2, "o": {"a": 9, "b": 0}}
            ]}),
        );
        assert_eq!(found["cause"], "satisfied", "{line}: {found}");
    }
}

#[test]
fn sorting_by_field_named_by_a_param_key_reads_that_field_of_each_item() {
    let found = row_with(
        "last of xs sorted by field named by $params.s alphabetically as y",
        json!("y.n is 1"),
        json!({"xs": [{"t": "b", "n": 1}, {"t": "a", "n": 2}]}),
        json!({"s": "t"}),
    );
    assert_eq!(found["cause"], "satisfied", "{found}");
}

#[test]
fn a_part_key_that_sorts_the_line_is_said_once_before_the_items() {
    let part = json!({"from": "things", "identified_by": "id", "has": {"pc": "conf"}});
    let things = json!({"things": [{"id": "t", "conf": {"k": 3}, "xs": [{"o": {"t": 1}, "t": 1, "n": 1}, {"o": {"t": 2}, "t": 2, "n": 2}]}]});
    for line in [
        "first of xs sorted by o named by pc.k as y",
        "first of xs sorted by field named by pc.k as y",
    ] {
        let found = row_from(part.clone(), things.clone(), line, "y.n is 1");
        assert_eq!(found["cause"], "unusable", "{line}: {found}");
        assert_eq!(
            found["message"], "pc.k is 3, which isn't text",
            "{line}: {found}"
        );
        let key: Vec<&Value> = found["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|input| input["name"] == "pc.k")
            .collect();
        assert_eq!(key.len(), 1, "{line}: {found}");
        assert_eq!(
            key[0]["locations"],
            json!(["/things/0/conf/k"]),
            "{line}: {found}"
        );
    }
}

#[test]
fn a_field_named_by_an_alias_read_from_the_subject_inside_a_walk_names_its_alias() {
    use crate::path::{self, Path, Start, Step};
    let key = Path {
        start: Start::Alias("x".to_string()),
        steps: vec![Step::Key("which".to_string())],
    };
    for start in [Start::Subject, path::root(false)] {
        let field = Path {
            start,
            steps: vec![Step::Ref(Box::new(key.clone()))],
        };
        assert_eq!(super::field_alias_key(&field), Some("x"));
    }
}
