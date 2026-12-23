//! The distributed pre-commit hook in its default mode: the verdict covers the
//! whole bundle, and the commit prints only what it has to act on. A failing
//! gate prints the full report; a passing one prints the advisories of the
//! staged files and nothing else.
//! Drives the real `skills/living-docs/hooks/pre-commit` script through `git commit`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod common;
use common::write;

const OWNED: &str = "owner: a@b.c\n";

fn git(repo: &Path, args: &[&str]) -> Output {
    let binary = PathBuf::from(env!("CARGO_BIN_EXE_living-docs"));
    let bin_dir = binary.parent().expect("the test binary has a directory");
    Command::new("git")
        .current_dir(repo)
        .env_clear()
        .env("HOME", repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("PATH", format!("{}:/usr/bin:/bin", bin_dir.display()))
        .env("GIT_AUTHOR_NAME", "T")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "T")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .args(args)
        .output()
        .expect("failed to run git")
}

fn printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// Writes ADR `number` with `owner` as its owner line and `extra` after its
/// body, and regenerates the indexes. An empty `owner` earns an advisory.
fn record(docs: &Path, number: &str, owner: &str, extra: &str) {
    let text = format!(
        "---\ntype: ADR\ntitle: R{number}\ndescription: A record.\n{owner}status: Accepted\ntimestamp: 2026-01-01T00:00:00Z\n---\n\n# {number}. R{number}\n\n## Context\n\nc.\n\n## Decision\n\nd.\n\n## Consequences\n\nq.\n{extra}"
    );
    write(docs, &format!("adr/{number}-r{number}.md"), &text);
    common::index_bundle(docs);
}

/// A repository whose committed bundle passes the gate and holds one standing
/// advisory, on its first record; the hook is armed after that first commit.
fn repo_with_a_standing_advisory(label: &str) -> common::Scratch {
    let docs = common::temp_bundle("pre-commit-default", label);
    let root = docs.root();
    write(&docs, "index.md", "# Docs\n");
    record(&docs, "0001", "", "");
    git(root, &["init", "-q"]);
    git(root, &["add", "docs"]);
    assert!(git(root, &["commit", "-q", "-m", "init"]).status.success());
    arm(root);
    docs
}

fn arm(root: &Path) {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills/living-docs/hooks/pre-commit");
    let hook = root.join(".git/hooks/pre-commit");
    fs::copy(source, &hook).expect("the repo ships a pre-commit hook");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("hook is executable");
    }
}

fn commit(docs: &common::Scratch, path: &str) -> Output {
    git(docs.root(), &["add", path]);
    git(docs.root(), &["commit", "-q", "-m", "x"])
}

#[test]
fn a_commit_outside_the_bundle_is_silent_over_a_standing_advisory() {
    let docs = repo_with_a_standing_advisory("outside");
    write(docs.root(), "README.md", "readme\n");

    let output = commit(&docs, "README.md");

    assert!(output.status.success(), "{}", printed(&output));
    assert_eq!(printed(&output), "");
}

#[test]
fn a_clean_staged_record_is_silent_over_a_standing_advisory() {
    let docs = repo_with_a_standing_advisory("clean-record");
    record(&docs, "0002", OWNED, "");

    let output = commit(&docs, "docs");

    assert!(output.status.success(), "{}", printed(&output));
    assert_eq!(printed(&output), "");
}

#[test]
fn an_advisory_on_a_staged_record_is_printed_without_the_standing_one() {
    let docs = repo_with_a_standing_advisory("staged-advisory");
    record(&docs, "0002", "", "");

    let output = commit(&docs, "docs");

    let shown = printed(&output);
    assert!(output.status.success(), "{shown}");
    assert!(shown.contains("OWNER advisory"), "{shown}");
    assert!(shown.contains("0002"), "{shown}");
    assert!(!shown.contains("0001"), "{shown}");
}

#[test]
fn a_violation_in_an_unstaged_record_still_fails_the_commit_and_is_printed() {
    let docs = repo_with_a_standing_advisory("unstaged-violation");
    record(&docs, "0002", OWNED, "\n{{UNFILLED: debt}}\n");
    write(docs.root(), "README.md", "readme\n");

    let output = commit(&docs, "README.md");

    let shown = printed(&output);
    assert!(!output.status.success(), "{shown}");
    assert!(shown.contains("0002-r0002.md"), "{shown}");
}

#[test]
fn a_missing_bundle_still_fails_the_commit_with_its_message() {
    let docs = repo_with_a_standing_advisory("missing");
    fs::remove_dir_all(docs.join("adr")).unwrap();
    fs::remove_file(docs.join("index.md")).unwrap();
    fs::remove_dir(&*docs).unwrap();
    write(docs.root(), "README.md", "readme\n");

    let output = commit(&docs, "README.md");

    assert!(!output.status.success(), "{}", printed(&output));
    assert!(printed(&output).contains("bundle root not found"));
}
