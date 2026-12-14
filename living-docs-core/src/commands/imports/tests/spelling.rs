use super::mermaid;
use crate::check::compile_mermaid_only;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

const KEYWORDS: [&str; 15] = [
    "interpolate",
    "_self",
    "_blank",
    "_parent",
    "_top",
    "end",
    "graph",
    "subgraph",
    "style",
    "class",
    "click",
    "default",
    "linkStyle",
    "classDef",
    "direction",
];

/// Whether the project's own Mermaid validation accepts `diagram` inside a
/// fenced block of a markdown file.
fn validation_accepts(diagram: &str) -> bool {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let serial = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "core-imports-mermaid-{}-{serial}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create the scratch directory");
    let file = dir.join("view.md");
    fs::write(&file, format!("```mermaid\n{diagram}```\n")).expect("write the scratch view");
    let report = compile_mermaid_only(&[file]);
    fs::remove_dir_all(&dir).expect("remove the scratch directory");
    report.ok && report.diagrams == 1
}

/// The keywords whose graph, built by `build` from the keyword, the
/// validation refuses.
fn refused_keywords(build: impl Fn(&str) -> String) -> Vec<&'static str> {
    KEYWORDS
        .into_iter()
        .filter(|name| !validation_accepts(&build(name)))
        .collect()
}

/// Proves: a name holding `/`, `-` or `.` is drawn as it is and the project's
/// Mermaid validation accepts it.
#[test]
fn a_name_with_a_slash_a_hyphen_or_a_dot_is_valid_mermaid() {
    let text = mermaid(
        "src",
        2,
        &["src/my-mod/a.rs", "src/v1.2/b.rs", "src/c.rs"],
        &[
            ("src/my-mod/a.rs", "src/v1.2/b.rs"),
            ("src/c.rs", "src/my-mod/a.rs"),
        ],
    );
    let expected = "graph TD\n  c\n  my-mod/a\n  v1.2/b\n  c --> my-mod/a\n  my-mod/a --> v1.2/b\n";
    assert_eq!(text, expected);
    assert!(validation_accepts(&text), "{text}");
}

/// Proves: plain names stay bare in the text.
#[test]
fn plain_names_are_drawn_bare() {
    let paths = [
        "src/check/path_missing.rs",
        "src/store.rs",
        "src/fs-store.rs",
        "src/a.b.rs",
    ];
    let pairs = [("src/check/path_missing.rs", "src/store.rs")];
    let text = mermaid("src", 2, &paths, &pairs);
    let expected = "graph TD\n  a.b\n  check/path_missing\n  fs-store\n  store\n  check/path_missing --> store\n";
    assert_eq!(text, expected);
}

/// Proves: a Mermaid keyword as a node alone and as both ends of an edge
/// gives text the validation accepts.
#[test]
fn a_keyword_node_alone_and_at_both_ends_of_an_edge_is_valid_mermaid() {
    let alone = |name: &str| mermaid("src", 1, &[&format!("src/{name}.rs")], &[]);
    assert_eq!(refused_keywords(alone), Vec::<&str>::new(), "alone");
    let linked = |name: &str| {
        let file = format!("src/{name}.rs");
        let pairs = [(file.as_str(), "src/z.rs"), ("src/z.rs", file.as_str())];
        mermaid("src", 1, &[&file, "src/z.rs"], &pairs)
    };
    assert_eq!(refused_keywords(linked), Vec::<&str>::new(), "linked");
}

/// Proves: a keyword as the first segment of a deeper name gives text the
/// validation accepts.
#[test]
fn a_keyword_as_the_first_segment_of_a_deeper_name_is_valid_mermaid() {
    let deeper = |name: &str| {
        let file = format!("src/{name}/x.rs");
        let pairs = [(file.as_str(), "src/z.rs"), ("src/z.rs", file.as_str())];
        mermaid("src", 2, &[&file, "src/z.rs"], &pairs)
    };
    assert_eq!(refused_keywords(deeper), Vec::<&str>::new());
}

/// Proves: a name that is not drawn bare is declared with its own identifier,
/// and no two different names share one.
#[test]
fn two_different_names_never_share_an_identifier() {
    let mut paths: Vec<String> = KEYWORDS
        .iter()
        .map(|name| format!("src/{name}.rs"))
        .collect();
    paths.extend(["src/a b.rs", "src/a_b.rs", "src/a.b.rs", "src/a-b.rs"].map(String::from));
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let text = mermaid("src", 1, &paths, &[]);
    let declared: Vec<&str> = text.lines().skip(1).map(str::trim).collect();
    let identifiers: BTreeSet<&str> = declared
        .iter()
        .map(|line| line.split('[').next().unwrap_or(line))
        .collect();
    assert_eq!(identifiers.len(), declared.len(), "{text}");
    assert!(validation_accepts(&text), "{text}");
}

/// Proves: a name that Mermaid reads as a keyword, one holding a space or
/// starting with a dot is drawn with a safe identifier and its own label, and
/// the validation accepts the graph.
#[test]
fn a_keyword_a_spaced_name_and_a_dotted_start_are_valid_mermaid() {
    let paths = [
        "src/end/a.rs",
        "src/my dir/b.rs",
        "src/.hidden/c.rs",
        "src/d.rs",
    ];
    let pairs = [
        ("src/end/a.rs", "src/my dir/b.rs"),
        ("src/my dir/b.rs", "src/.hidden/c.rs"),
        ("src/d.rs", "src/end/a.rs"),
    ];
    let text = mermaid("src", 2, &paths, &pairs);
    assert!(text.contains("[\"end/a\"]"), "{text}");
    assert!(text.contains("[\"my dir/b\"]"), "{text}");
    assert!(text.contains("[\".hidden/c\"]"), "{text}");
    assert_eq!(text.matches(" --> ").count(), 3, "{text}");
    assert!(validation_accepts(&text), "{text}");
}

/// Proves: two names that differ only in their unsafe characters stay two
/// nodes.
#[test]
fn names_that_differ_only_in_unsafe_characters_stay_distinct() {
    let text = mermaid("src", 1, &["src/a b.rs", "src/a_b.rs", "src/a.b.rs"], &[]);
    assert_eq!(text.matches('\n').count(), 4, "{text}");
    assert!(validation_accepts(&text), "{text}");
}

/// Proves: a quote in a name cannot break out of its label.
#[test]
fn a_quote_in_a_name_stays_inside_its_label() {
    let text = mermaid("src", 1, &["src/a\"b.rs"], &[]);
    assert!(validation_accepts(&text), "{text}");
}
