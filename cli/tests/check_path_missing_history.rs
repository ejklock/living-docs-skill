//! The `path-missing` advisory judged by git history: a cited path is
//! reported only when it existed at the commit where the record first named
//! it and does not exist now, however often the record was edited since; a
//! path written relative to a package root resolves by a unique suffix match
//! at that commit; without history the advisory falls back to today's
//! existence check and says so.

use std::fs;
use std::path::Path;

mod common;
use common::git_history::{
    adr, assert_advised, citing_gone, commit_all, committed, delete_and_commit, edit_record,
    findings, git,
};
use common::write;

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
fn later_edit_of_another_line_keeps_a_deleted_path_advised() {
    let bundle = citing_gone("edit-other");
    delete_and_commit(&bundle, "src/gone.rs");
    edit_record(&bundle, "## Context\n\nc.", "## Context\n\nchanged.");
    assert_advised(&bundle, "src/gone.rs");
}

#[test]
fn later_edit_rewriting_the_citing_line_keeps_a_deleted_path_advised() {
    let bundle = citing_gone("edit-line");
    delete_and_commit(&bundle, "src/gone.rs");
    edit_record(&bundle, "See `src/gone.rs`.", "Read `src/gone.rs` first.");
    assert_advised(&bundle, "src/gone.rs");
}

#[test]
fn later_edit_twice_keeps_a_deleted_path_advised() {
    let bundle = citing_gone("edit-twice");
    edit_record(&bundle, "## Context\n\nc.", "## Context\n\none.");
    delete_and_commit(&bundle, "src/gone.rs");
    edit_record(&bundle, "## Context\n\none.", "## Context\n\ntwo.");
    assert_advised(&bundle, "src/gone.rs");
}

#[test]
fn later_edit_after_a_citation_added_in_the_second_commit_is_advised() {
    let bundle = committed("edit-second", &["src/lib.rs", "src/gone.rs"], "nothing");
    edit_record(&bundle, "nothing", "See `src/gone.rs`.");
    delete_and_commit(&bundle, "src/gone.rs");
    edit_record(&bundle, "## Context\n\nc.", "## Context\n\nchanged.");
    assert_advised(&bundle, "src/gone.rs");
}

#[test]
fn history_a_path_deleted_before_the_citation_was_written_is_not_advised() {
    let bundle = committed("cited-after", &["src/lib.rs", "src/gone.rs"], "nothing");
    delete_and_commit(&bundle, "src/gone.rs");
    edit_record(&bundle, "nothing", "See `src/gone.rs`.");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn literal_path_with_option_or_pattern_characters_deleted_since_is_advised() {
    let odd = "src/-odd/a+b~c.rs";
    let bundle = committed(
        "odd-advised",
        &["src/lib.rs", odd],
        "See `src/-odd/a+b~c.rs`.",
    );
    delete_and_commit(&bundle, odd);
    assert_advised(&bundle, odd);
}

#[test]
fn literal_path_with_option_or_pattern_characters_cited_after_deletion_is_not_advised() {
    let odd = "src/-odd/a+b~c.rs";
    let bundle = committed("odd-not-advised", &["src/lib.rs", odd], "nothing");
    delete_and_commit(&bundle, odd);
    edit_record(&bundle, "nothing", "See `src/-odd/a+b~c.rs`.");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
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

/// Takes `file` off the disk while git keeps tracking it, as a sparse checkout
/// does.
fn leave_out(bundle: &Path, file: &str) {
    let root = bundle.parent().unwrap();
    git(root, &["update-index", "--skip-worktree", file]);
    fs::remove_file(root.join(file)).unwrap();
    let _ = fs::remove_dir(root.join(file).parent().unwrap());
}

#[test]
fn sparse_a_file_or_directory_left_out_of_the_checkout_is_not_advised() {
    let body = "See `src/gone.rs`, `pkg/deep` and `pkg/deep/`.";
    let bundle = committed(
        "sparse",
        &["src/gone.rs", "pkg/deep/x.rs", "pkg/y.rs"],
        body,
    );
    leave_out(&bundle, "src/gone.rs");
    leave_out(&bundle, "pkg/deep/x.rs");
    let found = findings(&bundle);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn sparse_a_deleted_file_beside_ones_left_out_is_still_advised() {
    let files = ["src/gone.rs", "src/gone.rs.bak"];
    let bundle = committed("sparse-deleted", &files, "See `src/gone.rs`.");
    delete_and_commit(&bundle, "src/gone.rs");
    leave_out(&bundle, "src/gone.rs.bak");
    assert_advised(&bundle, "src/gone.rs");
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
