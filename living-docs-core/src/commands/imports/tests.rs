mod spelling;

use super::*;

fn files(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn edges(pairs: &[(&str, &str)]) -> Vec<ImportEdge> {
    pairs
        .iter()
        .map(|(from, to)| ImportEdge {
            from: (*from).to_owned(),
            to: (*to).to_owned(),
        })
        .collect()
}

fn mermaid(dir: &str, depth: usize, paths: &[&str], pairs: &[(&str, &str)]) -> String {
    let query = ImportsQuery::new(dir, depth).expect("a valid query");
    query.group(&files(paths), &edges(pairs)).mermaid()
}

/// Proves: depth 1 folds `check.rs` and `check/path.rs` into one node and
/// draws the edge between groups.
#[test]
fn depth_one_groups_a_file_and_its_directory_into_one_node() {
    let text = mermaid(
        "src",
        1,
        &["src/check.rs", "src/check/path.rs", "src/store.rs"],
        &[("src/check/path.rs", "src/store.rs")],
    );
    assert_eq!(text, "graph TD\n  check\n  store\n  check --> store\n");
}

/// Proves: two file edges between the same two groups draw one line.
#[test]
fn two_file_edges_between_the_same_groups_draw_one_line() {
    let text = mermaid(
        "src",
        1,
        &["src/check.rs", "src/check/path.rs", "src/store.rs"],
        &[
            ("src/check.rs", "src/store.rs"),
            ("src/check/path.rs", "src/store.rs"),
        ],
    );
    assert_eq!(text, "graph TD\n  check\n  store\n  check --> store\n");
}

/// Proves: depth 2 names a nested file `check/path` and leaves a shallower
/// file with its own shorter name.
#[test]
fn depth_two_names_a_nested_file_and_keeps_a_shallow_file_short() {
    let text = mermaid(
        "src",
        2,
        &["src/check.rs", "src/check/path.rs", "src/store.rs"],
        &[("src/check/path.rs", "src/store.rs")],
    );
    let expected = "graph TD\n  check\n  check/path\n  store\n  check/path --> store\n";
    assert_eq!(text, expected);
}

/// Proves: no file name such as `mod` is folded into its directory.
#[test]
fn a_mod_file_is_a_node_of_its_own_at_depth_two() {
    let text = mermaid("src", 2, &["src/check/mod.rs", "src/store.rs"], &[]);
    assert_eq!(text, "graph TD\n  check/mod\n  store\n");
}

/// Proves: depth 0 is refused with an error value.
#[test]
fn depth_zero_is_refused() {
    assert_eq!(
        ImportsQuery::new("src", 0).unwrap_err(),
        ImportsError::ZeroDepth
    );
}

/// Proves: an edge inside one group draws nothing.
#[test]
fn an_edge_inside_one_group_draws_nothing() {
    let text = mermaid(
        "src",
        1,
        &["src/check.rs", "src/check/path.rs"],
        &[("src/check.rs", "src/check/path.rs")],
    );
    assert_eq!(text, "graph TD\n  check\n");
}

/// Proves: an edge to or from a file outside the directory draws nothing and
/// the outside file is no node, while a group with no edge is still a node.
#[test]
fn an_edge_leaving_the_directory_draws_nothing_and_the_outside_file_is_no_node() {
    let text = mermaid(
        "src",
        1,
        &["src/a.rs", "lib/x.rs"],
        &[("src/a.rs", "lib/x.rs"), ("lib/x.rs", "src/a.rs")],
    );
    assert_eq!(text, "graph TD\n  a\n");
}

/// Proves: the directory `src` does not match the sibling `src2`.
#[test]
fn a_directory_does_not_match_a_sibling_that_shares_its_prefix() {
    let text = mermaid(
        "src",
        1,
        &["src/a.rs", "src2/x.rs"],
        &[("src/a.rs", "src2/x.rs")],
    );
    assert_eq!(text, "graph TD\n  a\n");
}

/// Proves: the directory `.` groups by the first segment of the whole
/// repository.
#[test]
fn the_repository_root_groups_by_the_first_segment() {
    let text = mermaid(
        ".",
        1,
        &["src/a.rs", "src/b.rs", "lib/c.rs", "build.rs"],
        &[("src/a.rs", "lib/c.rs"), ("build.rs", "src/b.rs")],
    );
    let expected = "graph TD\n  build\n  lib\n  src\n  build --> src\n  src --> lib\n";
    assert_eq!(text, expected);
}

/// Proves: nodes are sorted, then edges are sorted, whatever the input order.
#[test]
fn nodes_then_edges_are_sorted_whatever_the_input_order() {
    let text = mermaid(
        "src",
        1,
        &["src/z.rs", "src/b.rs", "src/m.rs"],
        &[
            ("src/z.rs", "src/b.rs"),
            ("src/m.rs", "src/b.rs"),
            ("src/b.rs", "src/m.rs"),
        ],
    );
    let expected = "graph TD\n  b\n  m\n  z\n  b --> m\n  m --> b\n  z --> b\n";
    assert_eq!(text, expected);
}

/// Proves: a directory with no file draws the heading alone.
#[test]
fn a_directory_with_no_file_draws_the_heading_alone() {
    assert_eq!(mermaid("src", 1, &[], &[]), "graph TD\n");
}

/// Proves: a view is empty exactly when no file lies below the directory.
#[test]
fn a_view_is_empty_only_when_no_file_lies_below_the_directory() {
    let query = ImportsQuery::new("src", 1).expect("a valid query");
    assert!(query.group(&files(&["lib/x.rs"]), &[]).is_empty());
    assert!(!query.group(&files(&["src/x.rs"]), &[]).is_empty());
}

/// Proves: the view holds the root, the depth, the sorted nodes, the sorted
/// edges and the Mermaid text as data.
#[test]
fn the_view_serializes_the_root_the_depth_the_nodes_the_edges_and_the_mermaid_text() {
    let query = ImportsQuery::new("./src/", 1).expect("a valid query");
    let view = query.group(
        &files(&["src/b.rs", "src/a.rs"]),
        &edges(&[("src/b.rs", "src/a.rs")]),
    );
    let json = serde_json::to_string(&view).expect("serialize the view");
    let expected = "{\"root\":\"src\",\"depth\":1,\"nodes\":[\"a\",\"b\"],\"edges\":[{\"from\":\"b\",\"to\":\"a\"}],\"mermaid\":\"graph TD\\n  a\\n  b\\n  b --> a\\n\"}";
    assert_eq!(json, expected);
}

/// Proves: the serialized `mermaid` is the text the view renders, for a node
/// that cannot stand bare and for the empty graph.
#[test]
fn the_serialized_mermaid_text_is_the_rendered_text() {
    let query = ImportsQuery::new("src", 1).expect("a valid query");
    let keyword = query.group(
        &files(&["src/interpolate.rs", "src/a.rs"]),
        &edges(&[("src/a.rs", "src/interpolate.rs")]),
    );
    let empty = query.group(&[], &[]);
    for view in [&keyword, &empty] {
        let json = serde_json::to_value(view).expect("serialize the view");
        assert_eq!(json["mermaid"], view.mermaid());
    }
    assert!(keyword.mermaid().contains("[\"interpolate\"]"));
    assert_eq!(empty.mermaid(), "graph TD\n");
}

/// Proves: `./src/` reads as `src` and `.` stays the repository root.
#[test]
fn a_leading_dot_slash_and_a_trailing_slash_are_dropped() {
    assert_eq!(ImportsQuery::new("./src/", 1).unwrap().directory(), "src");
    assert_eq!(
        ImportsQuery::new("src/./x", 1).unwrap().directory(),
        "src/x"
    );
    assert_eq!(ImportsQuery::new(".", 1).unwrap().directory(), ".");
    assert_eq!(ImportsQuery::new("./", 1).unwrap().directory(), ".");
}

/// Proves: an absolute path, a `..` segment, an empty segment and a
/// backslash are each refused with their own error value.
#[test]
fn an_unsafe_directory_is_refused_with_its_own_error() {
    let refused = |dir: &str| ImportsQuery::new(dir, 1).unwrap_err();
    assert_eq!(refused("/src"), ImportsError::AbsoluteDirectory);
    assert_eq!(refused("src/../lib"), ImportsError::ParentSegment);
    assert_eq!(refused(".."), ImportsError::ParentSegment);
    assert_eq!(refused("src//lib"), ImportsError::EmptySegment);
    assert_eq!(refused(""), ImportsError::EmptySegment);
    assert_eq!(refused("src\\lib"), ImportsError::Backslash);
}

/// Proves: each refusal names the DIR argument or the `--depth` flag.
#[test]
fn each_refusal_names_the_argument_it_refuses() {
    let depth = ImportsError::ZeroDepth.to_string();
    assert_eq!(depth, "--depth must be at least 1");
    for error in [
        ImportsError::AbsoluteDirectory,
        ImportsError::ParentSegment,
        ImportsError::EmptySegment,
        ImportsError::Backslash,
    ] {
        assert!(error.to_string().starts_with("DIR "), "{error}");
    }
}
