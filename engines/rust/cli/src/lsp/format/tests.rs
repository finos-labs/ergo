use super::{Format, of_uri};

#[test]
fn a_file_named_ergo_yaml_or_ergo_yml_is_yaml() {
    assert_eq!(of_uri("file:///work/deploy.ergo.yaml"), Some(Format::Yaml));
    assert_eq!(of_uri("file:///work/deploy.ergo.yml"), Some(Format::Yaml));
}

#[test]
fn a_file_named_ergo_json_is_json() {
    assert_eq!(of_uri("file:///work/deploy.ergo.json"), Some(Format::Json));
}

#[test]
fn the_name_is_read_in_any_case_as_the_ergo_command_reads_extensions() {
    assert_eq!(of_uri("file:///work/Deploy.Ergo.YAML"), Some(Format::Yaml));
}

#[test]
fn a_query_or_a_fragment_after_the_name_is_left_out() {
    assert_eq!(
        of_uri("file:///work/deploy.ergo.yaml?version=2"),
        Some(Format::Yaml)
    );
    assert_eq!(
        of_uri("file:///work/deploy.ergo.json#top"),
        Some(Format::Json)
    );
}

#[test]
fn other_files_are_not_policies() {
    for uri in [
        "file:///work/policy.yaml",
        "file:///work/policy.json",
        "file:///work/deploy.ergo",
        "file:///work/deploy.ergo.toml",
        "file:///work/deployergo.yaml",
        "file:///work/a.ergo.yaml/notes.txt",
        "file:///work/a.ergo.yaml.bak",
        "untitled:Untitled-1",
        "",
    ] {
        assert_eq!(of_uri(uri), None, "{uri}");
    }
}

#[test]
fn a_file_named_only_by_its_suffix_is_a_policy() {
    assert_eq!(of_uri("file:///work/.ergo.yaml"), Some(Format::Yaml));
}
