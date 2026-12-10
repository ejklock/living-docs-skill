//! `check` names a missing bundle root exactly as `manage fmt` does, and
//! refuses extra positional paths by name instead of dropping them.

use std::path::Path;
use std::process::Output;

mod common;
use common::living_docs;

fn run_check_in(cwd: &Path, args: &[&str]) -> Output {
    living_docs()
        .current_dir(cwd)
        .arg("check")
        .arg("--plain")
        .args(args)
        .output()
        .expect("failed to run living-docs check")
}

fn run_fmt_in(cwd: &Path, args: &[&str]) -> Output {
    living_docs()
        .current_dir(cwd)
        .args(["manage", "fmt"])
        .args(args)
        .output()
        .expect("failed to run living-docs manage fmt")
}

/// The `bundle root not found: <path>` segment of a stream, if present.
fn refusal(stream: &str) -> Option<&str> {
    stream
        .split_once("bundle root not found: ")
        .map(|(_, rest)| rest.lines().next().unwrap_or_default())
}

#[test]
fn check_names_a_missing_bundle_root_the_same_way_manage_fmt_does() {
    let repo = common::Scratch::new("check-bundle-missing-name");
    common::write(&repo, "stray.md", "# stray\n");
    let stray = repo.join("stray.md");

    let check = run_check_in(&repo, &["--docs-dir", stray.to_str().unwrap()]);
    let fmt = run_fmt_in(&repo, &["--docs-dir", stray.to_str().unwrap()]);

    let check_stderr = String::from_utf8_lossy(&check.stderr);
    let fmt_stderr = String::from_utf8_lossy(&fmt.stderr);
    let named = refusal(&check_stderr).unwrap_or_else(|| panic!("no refusal in: {check_stderr}"));
    let fmt_named = refusal(&fmt_stderr).unwrap_or_else(|| panic!("no refusal in: {fmt_stderr}"));
    assert_eq!(
        named, fmt_named,
        "check and fmt must name the missing bundle the same way"
    );
    assert_eq!(
        named,
        stray.display().to_string(),
        "the path must be the one given, not a bare name"
    );
    assert_eq!(check.status.code(), Some(2));
}

#[test]
fn check_refuses_extra_paths_by_naming_them_instead_of_dropping_them() {
    let repo = common::Scratch::new("check-bundle-two-paths");
    let first = repo.join("nope-a");
    let second = repo.join("nope-b");

    let output = run_check_in(&repo, &[first.to_str().unwrap(), second.to_str().unwrap()]);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "got:\n{stderr}");
    assert!(
        stderr.contains(second.to_str().unwrap()),
        "the dropped path must be named, not ignored silently: {stderr}"
    );
}

#[test]
fn check_still_gates_a_single_missing_bundle_path() {
    let repo = common::Scratch::new("check-bundle-one-path");

    let output = run_check_in(&repo, &[repo.join("nope").to_str().unwrap()]);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        refusal(&stderr).is_some(),
        "a single missing path keeps the bundle-root refusal: {stderr}"
    );
}
