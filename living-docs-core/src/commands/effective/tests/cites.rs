//! The rule that says whether a citation names the path the read was asked
//! about, and the refusal of an argument that is not a repository path.

use super::*;

fn matches(argument: &str, citation: &str) -> bool {
    Cites::parse(argument)
        .expect("the argument is a repository path")
        .matches(citation)
}

#[test]
fn a_citation_equal_to_the_argument_matches() {
    assert!(matches("pkg/src/x.ts", "pkg/src/x.ts"));
}

#[test]
fn a_package_relative_citation_matches_by_suffix_on_a_segment() {
    assert!(matches("pkg/src/x.ts", "src/x.ts"));
}

#[test]
fn a_citation_that_is_a_suffix_off_a_segment_boundary_does_not_match() {
    assert!(!matches("pkg/src/x.ts", "rc/x.ts"));
}

#[test]
fn a_citation_of_another_directory_does_not_match() {
    assert!(!matches("pkg/src/x.ts", "other/src/x.ts"));
}

#[test]
fn a_citation_below_the_argument_matches() {
    assert!(matches("pkg/src", "pkg/src/x.ts"));
}

#[test]
fn a_citation_of_the_argument_directory_matches() {
    assert!(matches("pkg/src", "pkg/src"));
}

#[test]
fn a_citation_of_the_argument_directory_with_a_trailing_slash_matches() {
    assert!(matches("pkg/src", "pkg/src/"));
}

#[test]
fn a_sibling_directory_sharing_the_prefix_does_not_match() {
    assert!(!matches("pkg/src", "pkg/srcs/x.ts"));
}

#[test]
fn a_package_relative_citation_is_not_matched_under_a_directory_argument() {
    assert!(!matches("pkg/src", "src/x.ts"));
}

#[test]
fn a_leading_dot_slash_and_a_trailing_slash_of_the_argument_are_dropped() {
    assert!(matches("./pkg/src/", "pkg/src/x.ts"));
    assert!(!matches("./pkg/src/", "pkg/srcs/x.ts"));
}

#[test]
fn an_argument_that_is_not_a_repository_path_is_refused() {
    for argument in ["/etc/passwd", "", "./", "pkg/../x.ts", ".."] {
        assert!(
            Cites::parse(argument).is_err(),
            "{argument:?} must be refused"
        );
    }
}

#[test]
fn a_cited_directory_matches_a_file_below_it() {
    assert!(matches("src/a/x.rs", "src/a/"));
    assert!(matches("src/a/x.rs", "src/"));
}

#[test]
fn a_cited_directory_matches_the_same_directory_argument() {
    assert!(matches("src/a", "src/a/"));
}

#[test]
fn a_cited_directory_matches_only_paths_below_it_from_the_root_it_is_written_from() {
    assert!(!matches("pkg/src/a/x.rs", "src/a/"));
}

#[test]
fn a_citation_without_a_trailing_slash_is_not_a_directory_of_a_file_argument() {
    assert!(!matches("src/a/x.rs", "src/a"));
}

#[test]
fn a_cited_directory_off_a_segment_boundary_or_elsewhere_does_not_match() {
    assert!(!matches("src/a/x.rs", "src/ab/"));
    assert!(!matches("src/a/x.rs", "rc/a/"));
    assert!(!matches("src/a/x.rs", "other/"));
}

#[test]
fn a_pattern_citation_matches_no_argument() {
    for citation in [
        "docs/adr/NNNN-title.md",
        "src/.../x.rs",
        "src/*/x.rs",
        "a/<b>/c",
    ] {
        for argument in [citation, "docs/adr", "docs", "src", "src/a/x.rs"] {
            assert!(
                !matches(argument, citation),
                "{citation:?} must match nothing, argument {argument:?}"
            );
        }
    }
}

#[test]
fn an_argument_that_can_match_nothing_is_refused() {
    for argument in [".", "src//a", "src/./a", "src\\a\\x.rs", "././a", ".//a"] {
        assert!(
            Cites::parse(argument).is_err(),
            "{argument:?} must be refused"
        );
    }
}

#[test]
fn a_leading_dot_slash_and_trailing_slashes_are_accepted_and_dropped() {
    assert!(matches("./src/a///", "src/a/x.rs"));
}

#[test]
fn a_refusal_names_the_reason() {
    let message = Cites::parse("/abs/x.rs").err().unwrap();
    assert!(message.contains("relative"), "{message}");
    let message = Cites::parse("a/../b").err().unwrap();
    assert!(message.contains(".."), "{message}");
    let message = Cites::parse("").err().unwrap();
    assert!(message.contains("empty"), "{message}");
}
