use super::{Problem, in_report, keys};
use ergo_policy_engine::{SPEC, report};
use serde_json::{Value, json};

fn of(policy: &Value) -> Vec<Problem> {
    in_report(&report(&json!({}), policy, &json!({})), policy)
}

fn read(name: &str, requirement: &str, policy: &Value) -> Option<Vec<String>> {
    keys(name, requirement, policy)
}

fn owned(keys: &[&str]) -> Option<Vec<String>> {
    Some(keys.iter().map(|key| key.to_string()).collect())
}

#[test]
fn a_name_that_starts_with_subjects_is_read_from_the_top_of_the_policy() {
    let policy = json!({"requirements": {"r": {}}});
    assert_eq!(
        read("subjects.\"pull request\".identified_by", "r", &policy),
        owned(&["subjects", "pull request", "identified_by"])
    );
    assert_eq!(
        read("subjects.d.has.w", "r", &policy),
        owned(&["subjects", "d", "has", "w"])
    );
}

#[test]
fn a_field_named_subjects_that_the_requirement_has_is_read_under_the_requirement() {
    let policy = json!({"subjects": {}, "requirements": {"r": {"subjects": 1}}});
    assert_eq!(
        read("subjects", "r", &policy),
        owned(&["requirements", "r", "subjects"])
    );
}

#[test]
fn a_name_subjects_that_the_requirement_does_not_have_is_read_from_the_top_of_the_policy() {
    let policy = json!({"subjects": 1, "requirements": {"r": {"subject": "d"}}});
    assert_eq!(read("subjects", "r", &policy), owned(&["subjects"]));
}

#[test]
fn a_name_of_a_field_or_a_check_of_the_requirement_is_read_under_the_requirement() {
    let policy = json!({"requirements": {"r": {}}});
    assert_eq!(
        read("checks.\"a.b\"", "r", &policy),
        owned(&["requirements", "r", "checks", "a.b"])
    );
    assert_eq!(
        read("subject", "r", &policy),
        owned(&["requirements", "r", "subject"])
    );
    assert_eq!(
        read("requirement name", "r", &policy),
        owned(&["requirements", "r", "requirement name"])
    );
}

#[test]
fn a_name_that_starts_with_policy_and_a_space_is_a_field_at_the_top() {
    let policy = json!({"requirements": {"r": {}}});
    assert_eq!(
        read("policy \"policy tset\"", "r", &policy),
        owned(&["policy tset"])
    );
    assert_eq!(read("policy $schema", "r", &policy), owned(&["$schema"]));
    assert_eq!(
        read("policy ergo_spec", "r", &policy),
        owned(&["ergo_spec"])
    );
}

#[test]
fn a_name_on_the_row_of_a_requirement_the_policy_does_not_have_is_read_from_the_top() {
    assert_eq!(
        read("requirements", "$policy", &json!({})),
        owned(&["requirements"])
    );
    assert_eq!(read("policy", "$policy", &json!([])), owned(&["policy"]));
}

#[test]
fn a_name_that_can_not_be_read_has_no_keys() {
    let policy = json!({"requirements": {"r": {}}});
    assert_eq!(read("checks.\"c", "r", &policy), None);
    assert_eq!(read("checks..c", "r", &policy), None);
    assert_eq!(read("checks.\"c\"d", "r", &policy), None);
    assert_eq!(read("policy \"a", "r", &policy), None);
    assert_eq!(read("", "r", &policy), None);
}

fn problem(keys: &[&str], name: &str, text: &str) -> Problem {
    Problem {
        keys: owned(keys),
        name: name.to_string(),
        text: text.to_string(),
    }
}

#[test]
fn each_problem_of_the_failed_well_formed_rows_is_listed_once_with_where_it_is() {
    let policy = json!({
        "ergo_spec": SPEC,
        "x": 1,
        "subjects": {"d": {"from": "every ds", "identified_by": "id", "of": 1}},
        "requirements": {
            "r": {"subject": "d", "checks": {"c": "it.a exists"}, "require": "all"},
            "s": {"subject": "d", "checks": {"c": "it.a exists"}}
        }
    });
    assert_eq!(
        of(&policy),
        [
            problem(
                &["requirements", "r", "require"],
                "require",
                "neither every nor some"
            ),
            problem(&["subjects", "d", "of"], "subjects.d.of", "unknown field"),
            problem(&["x"], "policy x", "unknown field"),
        ]
    );
}

#[test]
fn a_failed_well_formed_row_that_names_no_problem_gives_one_problem_in_its_own_words() {
    let policy = json!({"requirements": {"r": {}}});
    let built = json!({"results": [
        {
            "check": "$well_formed",
            "passed": false,
            "requirement": "r",
            "message": "checks: it went wrong",
            "inputs": [{"name": "count(checks)", "value": 1}]
        },
        {"check": "$well_formed", "passed": false, "requirement": "$policy"}
    ]});
    assert_eq!(
        in_report(&built, &policy),
        [
            Problem {
                keys: None,
                name: "r".to_string(),
                text: "failed $well_formed: checks: it went wrong".to_string(),
            },
            Problem {
                keys: None,
                name: "$policy".to_string(),
                text: "failed $well_formed".to_string(),
            },
        ]
    );
}

#[test]
fn a_failed_well_formed_row_that_names_a_problem_gives_only_that_problem() {
    let policy = json!({"requirements": {"r": {}}});
    let built = json!({"results": [{
        "check": "$well_formed",
        "passed": false,
        "requirement": "r",
        "message": "require: neither every nor some",
        "inputs": [
            {"name": "count(checks)", "value": 1},
            {"name": "require", "value": ["neither every nor some"]}
        ]
    }]});
    assert_eq!(
        in_report(&built, &policy),
        [problem(
            &["requirements", "r", "require"],
            "require",
            "neither every nor some"
        )]
    );
}

#[test]
fn a_policy_the_engine_accepts_has_no_problem() {
    let policy = json!({
        "ergo_spec": SPEC,
        "subjects": {"d": {"from": "every ds", "identified_by": "id"}},
        "requirements": {"r": {"subject": "d", "checks": {"c": "it.a exists"}}}
    });
    assert_eq!(of(&policy), []);
}
