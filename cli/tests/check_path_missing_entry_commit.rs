//! The `path-missing` advisory when the commit where a record first named a
//! path is hard to find: a citation that only an uncommitted edit holds
//! entered the record after every commit, so a path already missing is not
//! advised; and the answers do not depend on the user's `log.follow` setting.

mod common;
use common::git_history::{
    assert_advised, citing_gone, commit_all, committed, delete_and_commit, findings, git,
    rewrite_record,
};

fn follow_renames(bundle: &std::path::Path, on: bool) {
    let value = if on { "true" } else { "false" };
    git(bundle.parent().unwrap(), &["config", "log.follow", value]);
}

#[test]
fn uncommitted_citation_of_a_path_that_never_existed_is_not_advised() {
    let bundle = committed("uncommitted-never", &["src/lib.rs"], "nothing");
    rewrite_record(&bundle, "nothing", "See `src/planned.rs`.");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn uncommitted_citation_of_a_path_an_earlier_commit_deleted_is_not_advised() {
    let files = ["src/lib.rs", "src/gone.rs"];
    let bundle = committed("uncommitted-deleted", &files, "nothing");
    delete_and_commit(&bundle, "src/gone.rs");
    rewrite_record(&bundle, "nothing", "See `src/gone.rs`.");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn uncommitted_edit_of_another_line_keeps_a_committed_citation_advised() {
    let bundle = citing_gone("uncommitted-other-line");
    delete_and_commit(&bundle, "src/gone.rs");
    rewrite_record(&bundle, "## Context\n\nc.", "## Context\n\nchanged.");
    assert_advised(&bundle, "src/gone.rs");
}

#[test]
fn log_follow_on_keeps_a_deleted_path_advised_for_a_record_never_renamed() {
    let bundle = citing_gone("log-follow-plain");
    follow_renames(&bundle, true);
    delete_and_commit(&bundle, "src/gone.rs");
    assert_advised(&bundle, "src/gone.rs");
}

#[test]
fn log_follow_gives_a_renamed_record_the_same_findings_on_and_off() {
    let bundle = citing_gone("log-follow-renamed");
    delete_and_commit(&bundle, "src/gone.rs");
    let root = bundle.parent().unwrap();
    git(root, &["mv", "docs/adr/0001-x.md", "docs/adr/0001-y.md"]);
    common::index_bundle(&bundle);
    commit_all(root, "rename");
    follow_renames(&bundle, false);
    let off = findings(&bundle);
    follow_renames(&bundle, true);
    assert_eq!(findings(&bundle), off);
}
