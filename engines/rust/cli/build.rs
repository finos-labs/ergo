use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn policy_schema() {
    let crate_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    let own = crate_dir.join("policy-schema.json");
    let own_is_a_file = fs::symlink_metadata(&own).is_ok_and(|found| found.is_file())
        && fs::read_to_string(&own).is_ok_and(|text| text.trim_start().starts_with('{'));
    println!("cargo:rerun-if-changed={}", own.display());
    let source = if own_is_a_file {
        own
    } else {
        crate_dir.join("../../../spec/policy/schema.json")
    };
    println!("cargo:rerun-if-changed={}", source.display());
    let copy =
        PathBuf::from(env::var("OUT_DIR").expect("cargo sets it")).join("policy-schema.json");
    fs::copy(&source, copy).expect("the policy schema can be read");
}

fn git(arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").args(arguments).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim().to_string())
}

fn main() {
    policy_schema();
    let in_this_repo = git(&["rev-parse", "--show-prefix"]).as_deref() == Some("engines/rust/cli/");
    let commit = if in_this_repo {
        git(&["rev-parse", "HEAD"])
    } else {
        None
    };
    if in_this_repo {
        if let Some(path) = git(&["rev-parse", "--git-path", "HEAD"]) {
            println!("cargo:rerun-if-changed={path}");
        }
        if let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"])
            && let Some(path) = git(&["rev-parse", "--git-path", &reference])
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    if let Some(commit) = commit {
        println!("cargo:rustc-env=ERGO_BUILD_COMMIT={commit}");
    }
}
