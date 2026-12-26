//! The `path-missing` violation: a live view or domain record that names a
//! path git shows was there and that nothing in the repository ends with today
//! fails the gate. The same citation in a record that holds a moment or is
//! never edited in place, or one the rule cannot settle, stays an advisory.

use serde_json::Value;
use std::fs;
use std::path::Path;

mod common;
use common::git_history::{commit_all, delete_and_commit, git};
use common::{living_docs, write};

const RULE: &str = "context/x.md";

/// The headings every record type requires, so a record of any type here has
/// no violation of its own.
const SECTIONS: &str = "## Context\n\nc.\n\n## Decision\n\nd.\n\n## Consequences\n\nq.\n\n## Scope\n\ns.\n\n## Acceptance\n\na.\n\n## Problem / Motivation\n\np.\n\n## Non-goals\n\nn.\n\n## Product\n\np.\n\n## Scope Boundaries\n\nb.\n\n## Non-negotiables\n\nn.\n";

fn record(kind: &str, body: &str) -> String {
    format!(
        "---\ntype: {kind}\ntitle: X\ndescription: A record.\nowner: a@b.c\nstatus: Accepted\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# X\n\n{body}\n\n{SECTIONS}"
    )
}

/// A scratch git repository tracking `src/lib.rs`, `src/gone.rs` and `files`,
/// whose bundle holds one record of `kind` at `path` with `body`, committed.
fn repository(
    label: &str,
    (path, kind): (&str, &str),
    files: &[&str],
    body: &str,
) -> common::Scratch {
    let bundle = common::temp_bundle("path-missing-gate", label);
    let root = bundle.parent().unwrap().to_path_buf();
    git(&root, &["init", "-q"]);
    for file in ["src/lib.rs", "src/gone.rs"].iter().chain(files) {
        write(&root, file, "x");
    }
    write(&bundle, "index.md", "# Index\n");
    write(&bundle, path, &record(kind, body));
    common::index_bundle(&bundle);
    commit_all(&root, "add");
    bundle
}

fn citing_gone(label: &str, record: (&str, &str)) -> common::Scratch {
    repository(label, record, &[], "See `src/gone.rs`.")
}

struct Verdict {
    code: Option<i32>,
    violations: Vec<String>,
    advisories: Vec<String>,
}

fn messages(json: &Value, list: &str, wanted: impl Fn(&Value) -> bool) -> Vec<String> {
    json[list]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|finding| wanted(finding))
        .map(|finding| finding["message"].as_str().unwrap().to_owned())
        .collect()
}

fn check(bundle: &Path) -> Verdict {
    let output = living_docs()
        .args(["check", "--json", "--"])
        .arg(bundle)
        .output()
        .expect("failed to run living-docs check");
    let json: Value = serde_json::from_slice(&output.stdout).expect("check --json prints JSON");
    Verdict {
        code: output.status.code(),
        violations: messages(&json, "violations", |v| {
            v["message"].as_str().unwrap().starts_with("path-missing:")
        }),
        advisories: messages(&json, "advisories", |a| a["kind"] == "path-missing"),
    }
}

fn assert_gated(verdict: &Verdict, path: &str) {
    assert_eq!(verdict.violations.len(), 1, "{:?}", verdict.violations);
    assert!(verdict.violations[0].contains(&format!("`{path}`")));
    assert!(verdict.advisories.is_empty(), "{:?}", verdict.advisories);
    assert_eq!(verdict.code, Some(1));
}

fn assert_only_advised(verdict: &Verdict) {
    assert!(verdict.violations.is_empty(), "{:?}", verdict.violations);
    assert_eq!(verdict.advisories.len(), 1, "{:?}", verdict.advisories);
    assert_eq!(verdict.code, Some(0));
}

#[test]
fn a_record_that_states_the_code_of_today_fails_on_a_removed_path() {
    for (label, path, kind) in [
        ("domain", RULE, "Context"),
        ("view", "architecture/x.md", "Architecture View"),
    ] {
        let bundle = citing_gone(label, (path, kind));
        assert!(check(&bundle).violations.is_empty(), "{label}");
        delete_and_commit(&bundle, "src/gone.rs");
        assert_gated(&check(&bundle), "src/gone.rs");
    }
}

#[test]
fn a_record_of_any_other_type_is_only_advised() {
    for (label, path, kind) in [
        ("adr", "adr/0001-x.md", "ADR"),
        ("issue", "issues/0001-x.md", "Issue"),
        ("research", "research/0001-x.md", "Research"),
        ("prd", "prd/0001-x.md", "PRD"),
        ("constitution", "constitution.md", "Constitution"),
    ] {
        let bundle = citing_gone(label, (path, kind));
        delete_and_commit(&bundle, "src/gone.rs");
        assert_only_advised(&check(&bundle));
    }
}

#[test]
fn a_domain_record_passes_the_gate_once_the_citation_is_corrected() {
    let bundle = citing_gone("corrected", (RULE, "Context"));
    delete_and_commit(&bundle, "src/gone.rs");
    write(&bundle, RULE, &record("Context", "See `src/lib.rs`."));
    let verdict = check(&bundle);
    assert!(verdict.violations.is_empty(), "{:?}", verdict.violations);
    assert_eq!(verdict.code, Some(0));
}

#[test]
fn a_path_some_file_still_ends_with_is_only_advised() {
    let files = ["pkg/src/gone.rs", "other/src/gone.rs"];
    let bundle = repository("tail", (RULE, "Context"), &files, "See `src/gone.rs`.");
    delete_and_commit(&bundle, "src/gone.rs");
    assert_only_advised(&check(&bundle));
}

#[test]
fn a_directory_some_path_still_holds_is_only_advised() {
    let files = ["src/old/a.rs", "pkg/src/old/b.rs"];
    let bundle = repository("tail-dir", (RULE, "Context"), &files, "See `src/old/`.");
    delete_and_commit(&bundle, "src/old/a.rs");
    assert_only_advised(&check(&bundle));
}

#[test]
fn a_tail_that_breaks_a_path_component_does_not_soften_the_violation() {
    let files = ["pkg/mysrc/gone.rs", "pkg/src/gone.rs.bak"];
    let bundle = repository("boundary", (RULE, "Context"), &files, "See `src/gone.rs`.");
    delete_and_commit(&bundle, "src/gone.rs");
    assert_gated(&check(&bundle), "src/gone.rs");
}

#[test]
fn a_removal_not_committed_yet_already_fails() {
    for staged in [false, true] {
        let label = if staged { "staged" } else { "unstaged" };
        let bundle = citing_gone(label, (RULE, "Context"));
        let root = bundle.parent().unwrap();
        fs::remove_file(root.join("src/gone.rs")).unwrap();
        if staged {
            git(root, &["add", "-A"]);
        }
        assert_gated(&check(&bundle), "src/gone.rs");
    }
}

#[test]
fn a_file_moved_to_another_package_is_only_advised_before_it_is_staged() {
    let bundle = citing_gone("moved", (RULE, "Context"));
    let root = bundle.parent().unwrap();
    fs::create_dir_all(root.join("pkg/src")).unwrap();
    fs::rename(root.join("src/gone.rs"), root.join("pkg/src/gone.rs")).unwrap();
    assert_only_advised(&check(&bundle));
}

#[test]
fn a_copy_git_ignores_does_not_soften_the_violation() {
    let bundle = citing_gone("ignored", (RULE, "Context"));
    let root = bundle.parent().unwrap();
    write(root, ".gitignore", "dist/\n");
    write(root, "dist/src/gone.rs", "x");
    delete_and_commit(&bundle, "src/gone.rs");
    assert_gated(&check(&bundle), "src/gone.rs");
}

#[test]
fn a_tracked_file_a_sparse_checkout_leaves_out_gives_no_finding() {
    let bundle = citing_gone("sparse", (RULE, "Context"));
    let root = bundle.parent().unwrap();
    git(root, &["update-index", "--skip-worktree", "src/gone.rs"]);
    fs::remove_file(root.join("src/gone.rs")).unwrap();
    let verdict = check(&bundle);
    assert!(verdict.violations.is_empty(), "{:?}", verdict.violations);
    assert!(verdict.advisories.is_empty(), "{:?}", verdict.advisories);
}

#[test]
fn a_removed_path_cited_from_its_package_root_fails_naming_both_paths() {
    let files = ["pkg/src/x.rs"];
    let bundle = repository("resolved", (RULE, "Context"), &files, "See `src/x.rs`.");
    delete_and_commit(&bundle, "pkg/src/x.rs");
    let verdict = check(&bundle);
    assert_gated(&verdict, "src/x.rs");
    assert!(verdict.violations[0].contains("`pkg/src/x.rs`"));
}

#[test]
fn a_record_not_committed_yet_is_only_advised() {
    let bundle = repository("uncommitted", (RULE, "Context"), &[], "Nothing.");
    let body = "See `src/planned.rs`.";
    write(&bundle, "context/y.md", &record("Context", body));
    common::index_bundle(&bundle);
    assert_only_advised(&check(&bundle));
}

#[test]
fn a_citation_no_history_can_judge_is_only_advised() {
    let source = citing_gone("shallow", (RULE, "Context"));
    delete_and_commit(&source, "src/gone.rs");
    let scratch = common::Scratch::new("living-docs-path-missing-gate-clone");
    let clone = scratch.root().join("clone");
    let url = format!("file://{}", source.parent().unwrap().display());
    git(
        scratch.root(),
        &["clone", "-q", "--depth", "1", &url, clone.to_str().unwrap()],
    );
    let verdict = check(&clone.join("docs"));
    assert_only_advised(&verdict);
    assert!(verdict.advisories[0].contains("history unavailable"));
}

#[test]
fn a_path_that_never_existed_gives_a_domain_record_no_finding() {
    let body = "Put it in `src/planned.rs`.";
    let bundle = repository("planned", (RULE, "Context"), &[], body);
    let verdict = check(&bundle);
    assert!(verdict.violations.is_empty(), "{:?}", verdict.violations);
    assert!(verdict.advisories.is_empty(), "{:?}", verdict.advisories);
}
