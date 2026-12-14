//! Scratch git repositories for the tests that judge a cited path by the
//! history of the record that cites it.

use super::{index_bundle, living_docs, temp_bundle, write, Scratch};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

/// An ADR whose body is `body`, in a shape `check` finds no violation in.
pub fn adr(body: &str) -> String {
    format!(
        "---\ntype: ADR\ntitle: X\ndescription: A record.\nowner: a@b.c\nstatus: Accepted\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# 0001. X\n\n{body}\n\n## Context\n\nc.\n\n## Decision\n\nd.\n\n## Consequences\n\nq.\n"
    )
}

/// Runs `git` with `args` in `root` under a fixed identity and no signing,
/// failing the test when git exits non-zero.
pub fn git(root: &Path, args: &[&str]) {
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

/// Stages every change under `root` and commits it with `message`.
pub fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", message]);
}

/// A scratch git repository whose `docs` bundle holds one ADR citing `body`,
/// with `files` tracked beside it, all committed together.
pub fn committed(label: &str, files: &[&str], body: &str) -> Scratch {
    let bundle = temp_bundle("path-missing-history", label);
    let root = bundle.parent().unwrap().to_path_buf();
    git(&root, &["init", "-q"]);
    for file in files {
        write(&root, file, "x");
    }
    write(&bundle, "index.md", "# Index\n\n- [adr](adr/index.md)\n");
    write(&bundle, "adr/0001-x.md", &adr(body));
    index_bundle(&bundle);
    commit_all(&root, "add");
    bundle
}

/// Deletes `file`, a path from the repository root, and commits the deletion.
pub fn delete_and_commit(bundle: &Path, file: &str) {
    let root = bundle.parent().unwrap();
    let path = root.join(file);
    fs::remove_file(&path).unwrap();
    let _ = fs::remove_dir(path.parent().unwrap());
    commit_all(root, "delete");
}

/// A bundle whose ADR cites `src/gone.rs`, tracked beside `src/lib.rs`.
pub fn citing_gone(label: &str) -> Scratch {
    let files = ["src/lib.rs", "src/gone.rs"];
    committed(label, &files, "See `src/gone.rs`.")
}

/// Replaces `from` with `to` in the bundle's ADR without committing.
pub fn rewrite_record(bundle: &Path, from: &str, to: &str) {
    let path = bundle.join("adr/0001-x.md");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{from:?} is not in the record");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
}

/// Replaces `from` with `to` in the bundle's ADR and commits the edit.
pub fn edit_record(bundle: &Path, from: &str, to: &str) {
    rewrite_record(bundle, from, to);
    commit_all(bundle.parent().unwrap(), "edit");
}

/// The messages of the `path-missing` advisories `check` prints for `bundle`.
pub fn findings(bundle: &Path) -> Vec<String> {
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

/// Asserts the bundle has one `path-missing` finding, judged by history: it
/// names `path` and says the record first named it.
pub fn assert_advised(bundle: &Path, path: &str) {
    let found = findings(bundle);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains(&format!("`{path}`")), "{found:?}");
    assert!(found[0].contains("first named it"), "{found:?}");
    assert!(!found[0].contains("unavailable"), "{found:?}");
}
