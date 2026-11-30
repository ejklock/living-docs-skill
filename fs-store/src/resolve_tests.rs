use crate::git::resolve_in_tree;
use living_docs_core::store::CitedPathHistory::{Absent, Existed};

fn tree(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn resolve_an_exact_path_wins_over_a_longer_suffix_match() {
    let listing = tree(&["src", "src/x.ts", "pkg/src/x.ts"]);
    assert_eq!(
        resolve_in_tree(&listing, "src/x.ts"),
        Existed("src/x.ts".to_owned())
    );
}

#[test]
fn resolve_a_trailing_slash_names_the_directory_without_it() {
    let listing = tree(&["src", "src/old", "src/old/a.rs"]);
    assert_eq!(
        resolve_in_tree(&listing, "src/old/"),
        Existed("src/old".to_owned())
    );
}

#[test]
fn resolve_a_unique_suffix_names_the_tracked_path() {
    let listing = tree(&["pkg", "pkg/src", "pkg/src/x.ts"]);
    assert_eq!(
        resolve_in_tree(&listing, "src/x.ts"),
        Existed("pkg/src/x.ts".to_owned())
    );
}

#[test]
fn resolve_a_suffix_must_start_on_a_component_boundary() {
    let listing = tree(&["pkg/mysrc/x.ts", "pkg/src/xx.ts"]);
    assert_eq!(resolve_in_tree(&listing, "src/x.ts"), Absent);
}

#[test]
fn resolve_two_suffix_matches_are_unresolved() {
    let listing = tree(&["a/src/x.ts", "b/src/x.ts"]);
    assert_eq!(resolve_in_tree(&listing, "src/x.ts"), Absent);
}

#[test]
fn resolve_a_path_in_no_tree_entry_is_absent() {
    let listing = tree(&["src/lib.rs"]);
    assert_eq!(resolve_in_tree(&listing, "planned/never.rs"), Absent);
}
