use super::{SCHEMA, about, keys, values};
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

#[test]
fn a_node_with_a_description_says_it_and_its_type() {
    assert_eq!(
        about(&path(&["requirements", "r", "subject"])).as_deref(),
        Some("The name of an entry in subjects.\n\nType: `string`")
    );
    assert_eq!(
        about(&path(&["tests", "examples"])).as_deref(),
        Some("Inputs, each with the outcome its report must have.\n\nType: `array`")
    );
}

#[test]
fn a_node_with_a_list_of_values_says_them() {
    assert_eq!(
        about(&path(&["requirements", "r", "require"])).as_deref(),
        Some(
            "Whether every subject in scope must pass the checks, or some. Without it, every.\n\nAllowed values: `every`, `some`"
        )
    );
    let spec = about(&path(&["ergo_spec"])).unwrap();
    assert!(spec.starts_with("The version of the spec the policy is written for."));
    assert!(spec.ends_with(&format!("Allowed values: `{SPEC}`")));
}

#[test]
fn a_node_with_two_types_says_both() {
    assert_eq!(
        about(&path(&["description"])).as_deref(),
        Some("Type: `string` or `null`")
    );
}

#[test]
fn a_node_through_a_ref_says_what_the_ref_says() {
    assert!(
        about(&path(&["subjects", "d", "from"]))
            .unwrap()
            .starts_with("A from line")
    );
}

#[test]
fn a_place_the_schema_does_not_name_says_nothing() {
    assert_eq!(about(&path(&["nope"])), None);
    assert_eq!(about(&path(&["requirements", "r", "nope"])), None);
    assert_eq!(about(&path(&[])), None);
}

#[test]
fn a_name_the_policy_chooses_says_nothing() {
    assert_eq!(about(&path(&["subjects", "require"])), None);
    assert_eq!(about(&path(&["subjects", "d"])), None);
    assert_eq!(about(&path(&["requirements", "r"])), None);
    assert_eq!(about(&path(&["requirements", "r", "checks", "c"])), None);
    assert!(about(&path(&["requirements", "r", "subject"])).is_some());
}
