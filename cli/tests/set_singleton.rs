mod common;

use common::{living_docs, run_new, temp_bundle};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};

fn set_section(docs: &Path, reference: &str, heading: &str, stdin: &str) -> Output {
    let mut child = living_docs()
        .args(["--docs-dir", docs.to_str().unwrap(), "write", "set"])
        .args([reference, "section", heading, "--plain", "--from", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    pipe.write_all(stdin.as_bytes()).unwrap();
    drop(pipe);
    child.wait_with_output().unwrap()
}

fn bundle_with_constitution(label: &str) -> (common::Scratch, String) {
    let docs = temp_bundle("set-singleton", label);
    let made = run_new(&docs, "constitution", "Rules");
    assert!(made.status.success(), "{made:?}");
    let text = fs::read_to_string(docs.join("constitution.md")).unwrap();
    let heading = text
        .lines()
        .find_map(|line| line.strip_prefix("## "))
        .expect("the constitution template has a section")
        .to_string();
    (docs, heading)
}

fn replaces_the_section(label: &str, reference: &str) {
    let (docs, heading) = bundle_with_constitution(label);
    let out = set_section(&docs, reference, &heading, "Fresh rule text.\n");
    assert!(out.status.success(), "{out:?}");
    let text = fs::read_to_string(docs.join("constitution.md")).unwrap();
    assert!(text.contains("Fresh rule text."), "{text}");
}

#[test]
fn the_constitution_token_replaces_a_section() {
    replaces_the_section("token", "constitution");
}

#[test]
fn the_constitution_file_name_replaces_a_section() {
    replaces_the_section("file", "constitution.md");
}

#[test]
fn the_constitution_path_under_the_bundle_replaces_a_section() {
    let (docs, heading) = bundle_with_constitution("path");
    let path = docs.join("constitution.md");
    let out = set_section(
        &docs,
        path.to_str().unwrap(),
        &heading,
        "Fresh rule text.\n",
    );
    assert!(out.status.success(), "{out:?}");
    assert!(fs::read_to_string(&path)
        .unwrap()
        .contains("Fresh rule text."));
}

#[test]
fn a_missing_constitution_is_a_not_found_error() {
    let docs = temp_bundle("set-singleton", "missing");
    let out = set_section(&docs, "constitution.md", "Anything", "x\n");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("no record found"), "{stderr}");
}

#[test]
fn an_unknown_token_still_names_the_accepted_forms() {
    let docs = temp_bundle("set-singleton", "unknown");
    let out = set_section(&docs, "nonsense/0001", "Anything", "x\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("is not a valid type; expected one of"),
        "{stderr}"
    );
}

#[test]
fn a_numbered_path_still_replaces_a_section() {
    let docs = temp_bundle("set-singleton", "numbered");
    assert!(run_new(&docs, "issue", "T").status.success());
    let out = set_section(&docs, "issues/0001-t.md", "Scope", "Scoped.\n");
    assert!(out.status.success(), "{out:?}");
    assert!(fs::read_to_string(docs.join("issues/0001-t.md"))
        .unwrap()
        .contains("Scoped."));
}
