//! `check` reads a record's git history once, however many missing paths the
//! record cites, and still judges each path by the commit that first named it.
//! The reads are counted from the trace git itself writes.

use std::fs;
use std::path::Path;

mod common;
use common::git_history::{commit_all, committed, findings};
use common::living_docs;

const CITED: [&str; 4] = ["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"];

/// How many `git log` processes one `check` of `bundle` starts.
fn history_reads(bundle: &Path) -> usize {
    let trace = bundle.parent().unwrap().join("trace");
    fs::create_dir_all(&trace).unwrap();
    let output = living_docs()
        .args(["check", "--json", "--"])
        .arg(bundle)
        .env("GIT_TRACE2_EVENT", &trace)
        .output()
        .expect("failed to run living-docs check");
    assert!(output.status.success(), "{output:?}");
    fs::read_dir(&trace)
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .filter(|events| events.contains("\"name\":\"log\""))
        .count()
}

#[test]
fn a_record_citing_four_missing_paths_has_its_history_read_once() {
    let body = "See `src/a.rs`, `src/b.rs`, `src/c.rs` and `src/d.rs`.";
    let mut files = CITED.to_vec();
    files.push("src/lib.rs");
    let bundle = committed("one-read", &files, body);
    let root = bundle.parent().unwrap();
    for file in CITED {
        fs::remove_file(root.join(file)).unwrap();
    }
    commit_all(root, "delete");
    assert_eq!(findings(&bundle).len(), CITED.len());
    assert_eq!(history_reads(&bundle), 1);
}
