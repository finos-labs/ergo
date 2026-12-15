use super::{SCHEMA, keys, values};
use ergo_policy_engine::SPEC;
use serde_json::Value;

fn path(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| key.to_string()).collect()
}

#[test]
fn the_schema_the_server_reads_is_the_policy_schema_of_the_spec() {
    let spec = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../spec/policy/schema.json"
    ))
    .unwrap();
    let read: Value = serde_json::from_str(SCHEMA).unwrap();
    let written: Value = serde_json::from_str(&spec).unwrap();
    assert_eq!(read, written);
}

#[test]
fn the_keys_of_the_policy_are_the_properties_of_the_schema() {
    assert_eq!(
        keys(&path(&[])),
        [
            "description",
            "ergo_spec",
            "meta",
            "requirements",
            "subjects",
            "tests"
        ]
    );
}

#[test]
fn the_keys_of_a_requirement_or_a_subject_come_through_its_name_and_a_ref() {
    assert_eq!(
        keys(&path(&["requirements", "r"])),
        [
            "checks",
            "description",
            "meta",
            "min_subjects",
            "require",
            "subject"
        ]
    );
    assert_eq!(
        keys(&path(&["subjects", "d"])),
        ["description", "from", "has", "identified_by"]
    );
    assert_eq!(
        keys(&path(&["subjects", "d", "has", "p"])),
        ["from", "identified_by"]
    );
}

#[test]
fn the_keys_of_a_check_are_those_of_every_object_it_can_be() {
    assert_eq!(
        keys(&path(&["requirements", "r", "checks", "c"])),
        ["any_of", "assert", "description", "for", "meta"]
    );
}

#[test]
fn the_keys_of_an_example_come_through_the_items_of_a_list() {
    assert_eq!(
        keys(&path(&["tests", "examples", "0"])),
        [
            "description",
            "for",
            "input",
            "meta",
            "name",
            "outcome",
            "params",
            "when"
        ]
    );
}

#[test]
fn there_are_no_keys_where_the_schema_names_none() {
    assert_eq!(
        keys(&path(&["requirements", "r", "checks"])),
        Vec::<String>::new()
    );
    assert_eq!(keys(&path(&["meta"])), Vec::<String>::new());
    assert_eq!(keys(&path(&["nope"])), Vec::<String>::new());
    assert_eq!(
        keys(&path(&["tests", "examples", "x"])),
        Vec::<String>::new()
    );
}

#[test]
fn the_values_of_a_key_are_the_ones_the_schema_lists() {
    assert_eq!(
        values(&path(&["requirements", "r", "require"])),
        ["every", "some"]
    );
    assert_eq!(values(&path(&["ergo_spec"])), [SPEC]);
    assert_eq!(
        values(&path(&["requirements", "r", "subject"])),
        Vec::<String>::new()
    );
    assert_eq!(values(&path(&["nope"])), Vec::<String>::new());
}
