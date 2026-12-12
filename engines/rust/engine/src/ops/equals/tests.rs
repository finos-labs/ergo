use super::*;
use crate::path::{Located, Location, Start, Step};
use serde_json::json;
use std::collections::BTreeMap;

fn cause(subject: Value, value: Value) -> Cause {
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
    let check = Equals {
        path: Path {
            start: Start::Subject,
            steps: vec![Step::Key("x".to_string())],
        },
        value,
    };
    run(&check, &ctx).cause
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn passes_on_an_equal_value_and_fails_as_value_otherwise() {
    assert_eq!(cause(json!({"x": "a"}), json!("a")), Cause::Satisfied);
    assert_eq!(cause(json!({"x": "b"}), json!("a")), Cause::Value);
}

#[test]
fn numbers_compare_by_value() {
    assert_eq!(cause(parsed(r#"{"x": 1.0}"#), json!(1)), Cause::Satisfied);
    assert_eq!(cause(json!({"x": 150}), parsed("1.5e2")), Cause::Satisfied);
}

#[test]
fn a_value_of_another_type_fails_as_unusable() {
    assert_eq!(cause(json!({"x": "1"}), json!(1)), Cause::Unusable);
    assert_eq!(cause(json!({"x": [1]}), json!(1)), Cause::Unusable);
}

#[test]
fn a_missing_field_fails_as_absent_even_against_null() {
    assert_eq!(cause(json!({}), json!("a")), Cause::Absent);
    assert_eq!(cause(json!({}), Value::Null), Cause::Absent);
}

#[test]
fn a_null_field_passes_null_and_fails_anything_else_as_null() {
    assert_eq!(cause(json!({"x": null}), Value::Null), Cause::Satisfied);
    assert_eq!(cause(json!({"x": null}), json!("a")), Cause::Null);
}

#[test]
fn a_field_that_was_read_fails_null_as_value() {
    assert_eq!(cause(json!({"x": 0}), Value::Null), Cause::Value);
    assert_eq!(cause(json!({"x": ""}), Value::Null), Cause::Value);
}

#[test]
fn a_parent_that_cannot_hold_the_field_fails_with_its_outcome() {
    assert_eq!(cause(json!("s"), json!(1)), Cause::NotAnObject);
}

fn null_cause(subject: Value, params: Option<Value>, steps: Vec<Step>) -> Cause {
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
    let check = Equals {
        path: Path {
            start: Start::Subject,
            steps,
        },
        value: Value::Null,
    };
    run(&check, &ctx).cause
}

fn key(name: &str) -> Step {
    Step::Key(name.to_string())
}

fn field(name: &str) -> Step {
    Step::Field(Box::new(Path {
        start: Start::Subject,
        steps: vec![key(name)],
    }))
}

fn param(name: &str) -> Step {
    Step::Ref(Box::new(Path {
        start: Start::Params,
        steps: vec![key(name)],
    }))
}

#[test]
fn is_null_passes_on_a_path_that_meets_null_before_its_end() {
    let subject = json!({"m": null, "k": "a"});
    assert_eq!(
        null_cause(subject.clone(), None, vec![key("m"), key("n")]),
        Cause::Satisfied
    );
    assert_eq!(
        null_cause(subject, None, vec![key("m"), key("n"), field("k")]),
        Cause::Satisfied
    );
}

#[test]
fn a_null_key_read_from_a_field_fails_is_null_as_null_because_the_field_cant_be_read() {
    let subject = json!({"o": {"a": 1}, "m": null, "kn": null});
    for steps in [
        vec![key("o"), field("kn")],
        vec![key("m"), field("kn")],
        vec![key("m"), key("n"), field("kn")],
    ] {
        assert_eq!(null_cause(subject.clone(), None, steps), Cause::Null);
    }
}

#[test]
fn a_null_key_read_from_a_ref_fails_is_null_as_null_because_the_key_cant_be_read() {
    let subject = json!({"o": {"a": 1}, "m": null});
    let params = Some(json!({"i": null}));
    for steps in [
        vec![key("o"), param("i")],
        vec![key("m"), param("i")],
        vec![key("m"), key("n"), param("i")],
    ] {
        assert_eq!(
            null_cause(subject.clone(), params.clone(), steps),
            Cause::Null
        );
    }
}
