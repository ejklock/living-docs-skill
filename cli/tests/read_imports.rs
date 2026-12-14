//! `read imports <DIR>`: the import graph of the production code under a
//! directory as Mermaid or data, over fixture repositories each test builds
//! in its own scratch directory.

mod common;
#[path = "read_imports/fixture.rs"]
mod fixture;

use common::{write, Scratch};
use fixture::{
    check_report, imports, repository, repository_of, splice, text_of, tree, with_view, DEPTH_ONE,
    DEPTH_TWO, KEYWORD_MODULE, WEB,
};
use serde_json::{json, Value};
use std::path::Path;

const WEB_GRAPH: &str = "graph TD\n  a\n  b\n  a --> b\n";
const EMPTY_NOTE: &str = "living-docs read imports: no file the reader parses under `assets`";

#[test]
fn prints_the_mermaid_graph_at_depth_one_with_plain() {
    let repo = repository("depth-one");
    let output = imports(&repo, &["src", "--plain"]);
    assert_eq!(output.status.code(), Some(0), "{}", text_of(&output.stderr));
    assert_eq!(text_of(&output.stdout), DEPTH_ONE);
}

#[test]
fn prints_the_mermaid_graph_at_depth_two_with_plain() {
    let repo = repository("depth-two");
    let output = imports(&repo, &["src", "--depth", "2", "--plain"]);
    assert_eq!(output.status.code(), Some(0), "{}", text_of(&output.stderr));
    assert_eq!(text_of(&output.stdout), DEPTH_TWO);
}

fn assert_depth_one_document(stdout: &[u8]) {
    let document: Value = serde_json::from_slice(stdout).expect("one JSON document");
    let expected = json!({
        "root": "src",
        "depth": 1,
        "nodes": ["check", "facade", "lib", "store"],
        "edges": [{"from": "check", "to": "store"}, {"from": "facade", "to": "store"}],
        "mermaid": DEPTH_ONE,
    });
    assert_eq!(document, expected);
}

#[test]
fn the_mermaid_field_of_the_json_is_the_plain_output_of_the_same_run() {
    let repo = repository("mermaid-field");
    for (dir, depth) in [("src", "1"), ("src", "2"), ("web", "1"), ("assets", "1")] {
        let run = |flags: &[&str]| imports(&repo, &[&[dir, "--depth", depth], flags].concat());
        let plain = run(&["--plain"]).stdout;
        for flags in [&[][..], &["--json"][..]] {
            let document: Value = serde_json::from_slice(&run(flags).stdout).expect("one JSON");
            let mermaid = document["mermaid"].as_str().expect("a mermaid field");
            assert_eq!(mermaid.as_bytes(), plain, "{dir} {depth} {flags:?}");
        }
    }
}

#[test]
fn prints_the_json_document_when_no_flag_is_given_and_standard_output_is_a_pipe() {
    let output = imports(&repository("pipe"), &["./src/"]);
    assert_eq!(output.status.code(), Some(0), "{}", text_of(&output.stderr));
    assert_depth_one_document(&output.stdout);
}

#[test]
fn prints_the_json_document_with_the_json_flag() {
    let output = imports(&repository("json"), &["./src/", "--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", text_of(&output.stderr));
    assert_depth_one_document(&output.stdout);
}

#[test]
fn refuses_json_with_plain_and_prints_nothing() {
    let output = imports(&repository("both"), &["src", "--json", "--plain"]);
    assert_eq!(output.status.code(), Some(2), "{}", text_of(&output.stderr));
    assert!(output.stdout.is_empty());
}

#[test]
fn prints_an_import_through_a_re_export_as_an_edge() {
    let repo = repository("re-export");
    let text = text_of(&imports(&repo, &["src", "--depth", "2", "--plain"]).stdout);
    assert!(text.contains("  facade --> store/engine\n"), "{text}");
}

#[test]
fn prints_no_edge_for_test_code() {
    let repo = repository("test-code");
    let text = text_of(&imports(&repo, &["src", "--depth", "2", "--plain"]).stdout);
    for left_out in ["tests", "engine_tests", "it"] {
        assert!(!text.contains(left_out), "{left_out} in {text}");
    }
    assert!(!text.contains("--> facade"), "{text}");
}

#[test]
fn prints_the_typescript_graph_of_a_directory() {
    let repo = repository("typescript");
    assert_eq!(
        text_of(&imports(&repo, &["web", "--plain"]).stdout),
        WEB_GRAPH
    );
}

#[test]
fn prints_the_first_segments_of_the_whole_repository_for_a_dot() {
    let repo = repository("dot");
    let output = imports(&repo, &[".", "--plain"]);
    assert_eq!(text_of(&output.stdout), "graph TD\n  src\n  web\n");
}

#[test]
fn prints_an_empty_graph_in_both_modes_with_the_note_on_standard_error() {
    let repo = repository("empty");
    let plain = imports(&repo, &["assets", "--plain"]);
    assert_eq!(plain.status.code(), Some(0));
    assert_eq!(text_of(&plain.stdout), "graph TD\n");
    assert!(text_of(&plain.stderr).contains(EMPTY_NOTE));
    let data = imports(&repo, &["assets"]);
    assert_eq!(data.status.code(), Some(0));
    let document: Value = serde_json::from_slice(&data.stdout).expect("one JSON document");
    assert_eq!(document["nodes"], json!([]));
    assert_eq!(document["mermaid"], "graph TD\n");
    assert!(text_of(&data.stderr).contains(EMPTY_NOTE));
}

#[test]
fn prints_a_view_that_check_accepts_for_a_module_named_after_a_mermaid_keyword() {
    let repo = repository_of("keyword", &KEYWORD_MODULE);
    let bundle = with_view(&repo);
    let graph = imports(&repo, &["src", "--plain"]).stdout;
    assert!(
        text_of(&graph).contains("curve --> "),
        "{}",
        text_of(&graph)
    );
    let spliced = splice(&bundle, &graph);
    assert_eq!(
        spliced.status.code(),
        Some(0),
        "{}",
        text_of(&spliced.stderr)
    );
    assert_eq!(check_report(&bundle)["violations"], json!([]));
}

#[test]
fn prints_without_writing_a_file_in_the_repository() {
    let repo = repository("no-write");
    let before = tree(&repo);
    imports(&repo, &["src", "--depth", "2", "--plain"]);
    assert_eq!(tree(&repo), before);
}

#[test]
fn root_is_the_repository_found_from_the_current_directory_when_the_bundle_is_missing() {
    let repo = repository("root-sub");
    let subdirectory = repo.join("src");
    let output = imports(&subdirectory, &["src", "--plain"]);
    assert_eq!(
        text_of(&output.stdout),
        DEPTH_ONE,
        "{}",
        text_of(&output.stderr)
    );
    let relative = imports(&subdirectory, &["check", "--plain"]);
    assert_eq!(relative.status.code(), Some(2));
    assert!(text_of(&relative.stderr).contains("DIR"));
    assert!(relative.stdout.is_empty());
}

#[test]
fn root_is_the_current_directory_when_there_is_no_repository() {
    let plain = Scratch::new("read-imports-plain");
    for (path, contents) in WEB {
        write(&plain, path, contents);
    }
    let output = imports(&plain, &["web", "--plain"]);
    assert_eq!(text_of(&output.stdout), WEB_GRAPH);
}

fn refused(repo: &Path, args: &[&str], named: &str) {
    let output = imports(repo, args);
    let message = text_of(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{args:?}: {message}");
    assert!(message.contains(named), "{named:?} not in {message}");
    assert!(
        output.stdout.is_empty(),
        "{args:?} printed on standard output"
    );
}

#[test]
fn refuses_a_directory_that_does_not_exist() {
    refused(&repository("missing"), &["nowhere"], "DIR");
}

#[test]
fn refuses_a_directory_that_is_a_file() {
    refused(&repository("file"), &["src/lib.rs"], "DIR");
}

#[test]
fn refuses_an_absolute_path() {
    refused(&repository("absolute"), &["/tmp"], "DIR");
}

#[test]
fn refuses_a_parent_segment() {
    refused(&repository("parent"), &["src/../web"], "DIR");
}

#[test]
fn refuses_a_depth_of_zero() {
    refused(&repository("zero"), &["src", "--depth", "0"], "--depth");
}

#[test]
fn refuses_a_missing_directory_argument_with_the_usage_message() {
    let output = imports(&repository("usage"), &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text_of(&output.stderr).contains("Usage:"));
    assert!(output.stdout.is_empty());
}

#[test]
fn stable_output_is_identical_on_two_runs() {
    let repo = repository("stable");
    for flag in ["--plain", "--json"] {
        let first = imports(&repo, &["src", "--depth", "2", flag]).stdout;
        assert_eq!(imports(&repo, &["src", "--depth", "2", flag]).stdout, first);
    }
}

#[test]
fn stable_output_spliced_into_a_view_passes_check_and_a_second_splice_writes_no_byte() {
    let repo = repository("splice");
    let bundle = with_view(&repo);
    let graph = imports(&repo, &["src", "--depth", "2", "--plain"]).stdout;
    let spliced = splice(&bundle, &graph);
    assert_eq!(
        spliced.status.code(),
        Some(0),
        "{}",
        text_of(&spliced.stderr)
    );
    let report = check_report(&bundle);
    assert_eq!(report["violations"], json!([]), "{report}");
    let advisories = report["advisories"].as_array().unwrap();
    assert!(advisories.iter().all(|a| a["kind"] != "stale-view"));
    let before = tree(&repo);
    let again = imports(&repo, &["src", "--depth", "2", "--plain"]).stdout;
    assert_eq!(splice(&bundle, &again).status.code(), Some(0));
    assert_eq!(tree(&repo), before);
}
