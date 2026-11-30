//! The `path-missing` advisory judged by git history: a cited path is
//! reported only when it existed at the commit that last changed the record
//! and does not exist now; a path written relative to a package root resolves
//! by a unique suffix match at that commit; without history the advisory falls
//! back to today's existence check and says so.

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

mod common;
use common::{living_docs, write};

fn adr(body: &str) -> String {
    format!(
        "---\ntype: ADR\ntitle: X\ndescription: A record.\nowner: a@b.c\nstatus: Accepted\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# 0001. X\n\n{body}\n\n## Context\n\nc.\n\n## Decision\n\nd.\n\n## Consequences\n\nq.\n"
    )
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t.t"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", message]);
}

/// A scratch git repository whose `docs` bundle holds one ADR citing `body`,
/// with `files` tracked beside it, all committed together.
fn committed(label: &str, files: &[&str], body: &str) -> common::Scratch {
    let bundle = common::temp_bundle("path-missing-history", label);
    let root = bundle.parent().unwrap().to_path_buf();
    git(&root, &["init", "-q"]);
    for file in files {
        write(&root, file, "x");
    }
    write(&bundle, "index.md", "# Index\n\n- [adr](adr/index.md)\n");
    write(&bundle, "adr/0001-x.md", &adr(body));
    common::index_bundle(&bundle);
    commit_all(&root, "add");
    bundle
}

fn delete_and_commit(bundle: &Path, file: &str) {
    let root = bundle.parent().unwrap();
    let path = root.join(file);
    fs::remove_file(&path).unwrap();
    let _ = fs::remove_dir(path.parent().unwrap());
    commit_all(root, "delete");
}

fn findings(bundle: &Path) -> Vec<String> {
    let output = living_docs()
        .args(["check", "--json", "--advisories", "--"])
        .arg(bundle)
        .output()
        .expect("failed to run living-docs check");
    let json: Value = serde_json::from_slice(&output.stdout).expect("check --json prints JSON");
    json["advisories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["kind"] == "path-missing")
        .map(|a| a["message"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn history_a_path_deleted_after_the_record_was_committed_is_advised() {
    let body = "See `src/gone.rs`.";
    let bundle = committed("deleted", &["src/lib.rs", "src/gone.rs"], body);
    assert!(findings(&bundle).is_empty());
    delete_and_commit(&bundle, "src/gone.rs");
    let found = findings(&bundle);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`src/gone.rs`"), "{found:?}");
    assert!(!found[0].contains("unavailable"), "{found:?}");
}

#[test]
fn history_a_path_that_never_existed_is_not_advised() {
    let body = "See `src/planned.rs` and `docs/issues/0099-slug.md`.";
    let bundle = committed("never", &["src/lib.rs"], body);
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn history_a_path_that_exists_now_is_not_advised() {
    let bundle = committed("present", &["src/lib.rs"], "See `src/lib.rs`.");
    assert!(findings(&bundle).is_empty());
}

#[test]
fn history_a_path_added_after_the_record_and_deleted_again_is_not_advised() {
    let bundle = committed("later", &["src/lib.rs"], "See `src/late.rs`.");
    let root = bundle.parent().unwrap();
    write(root, "src/late.rs", "x");
    commit_all(root, "add late");
    delete_and_commit(&bundle, "src/late.rs");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn history_a_directory_deleted_after_the_record_was_committed_is_advised() {
    let bundle = committed("dir", &["src/lib.rs", "src/old/a.rs"], "See `src/old/`.");
    assert!(findings(&bundle).is_empty());
    delete_and_commit(&bundle, "src/old/a.rs");
    let found = findings(&bundle);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`src/old/`"), "{found:?}");
}

#[test]
fn suffix_a_unique_match_that_still_exists_is_not_advised() {
    let files = ["src/lib.rs", "packages/app/src/x.ts"];
    let bundle = committed("suffix-present", &files, "See `src/x.ts`.");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn suffix_a_unique_match_deleted_since_is_advised_naming_the_resolved_path() {
    let files = ["src/lib.rs", "packages/app/src/x.ts"];
    let bundle = committed("suffix-deleted", &files, "See `src/x.ts`.");
    delete_and_commit(&bundle, "packages/app/src/x.ts");
    let found = findings(&bundle);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`src/x.ts`"), "{found:?}");
    assert!(found[0].contains("`packages/app/src/x.ts`"), "{found:?}");
}

#[test]
fn suffix_two_matches_are_unresolved_and_not_advised() {
    let files = ["src/lib.rs", "packages/a/src/x.ts", "packages/b/src/x.ts"];
    let bundle = committed("suffix-two", &files, "See `src/x.ts`.");
    delete_and_commit(&bundle, "packages/a/src/x.ts");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn suffix_matches_only_on_a_path_component_boundary() {
    let files = [
        "src/lib.rs",
        "packages/app/src/xx.ts",
        "packages/app/mysrc/x.ts",
    ];
    let bundle = committed("suffix-boundary", &files, "See `src/x.ts`.");
    delete_and_commit(&bundle, "packages/app/src/xx.ts");
    delete_and_commit(&bundle, "packages/app/mysrc/x.ts");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn fallback_an_uncommitted_record_is_judged_by_existence_and_says_so() {
    let bundle = committed("uncommitted", &["src/lib.rs"], "nothing");
    write(&bundle, "adr/0002-y.md", &adr("See `src/gone.rs`."));
    common::index_bundle(&bundle);
    let found = findings(&bundle);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`src/gone.rs`"), "{found:?}");
    assert!(found[0].contains("history unavailable"), "{found:?}");
}

#[test]
fn fallback_shallow_clone_judges_by_existence_and_says_so() {
    let source = committed(
        "shallow",
        &["src/lib.rs", "src/gone.rs"],
        "See `src/gone.rs`.",
    );
    delete_and_commit(&source, "src/gone.rs");
    let scratch = common::Scratch::new("living-docs-path-missing-shallow-clone");
    let clone = scratch.root().join("clone");
    let url = format!("file://{}", source.parent().unwrap().display());
    let target = clone.to_str().unwrap();
    git(
        scratch.root(),
        &["clone", "-q", "--depth", "1", &url, target],
    );
    let found = findings(&clone.join("docs"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("`src/gone.rs`"), "{found:?}");
    assert!(found[0].contains("history unavailable"), "{found:?}");
}

#[test]
fn fallback_a_bundle_in_a_directory_git_cannot_read_says_history_unavailable() {
    let bundle = common::temp_bundle("path-missing-history", "nogit");
    let root = bundle.parent().unwrap().to_path_buf();
    fs::create_dir_all(root.join(".git")).unwrap();
    write(&root, "src/lib.rs", "x");
    write(&bundle, "index.md", "# Index\n\n- [adr](adr/index.md)\n");
    write(&bundle, "adr/0001-x.md", &adr("See `src/gone.rs`."));
    common::index_bundle(&bundle);
    let found = findings(&bundle);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("history unavailable"), "{found:?}");
}
