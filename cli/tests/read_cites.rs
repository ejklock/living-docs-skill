//! `read records --cites` through the binary: which live records cite a
//! repository path, and which arguments the read refuses.

mod common;

use common::{living_docs, stdout_of, temp_bundle, write};
use serde_json::Value;
use std::path::Path;
use std::process::Output;

fn record(doc_type: &str, title: &str, status: &str, body: &str) -> String {
    format!(
        "---\ntype: {doc_type}\ntitle: {title}\ndescription: d\nstatus: {status}\n---\n\n{body}\n"
    )
}

fn adr(title: &str, body: &str) -> String {
    record("ADR", title, "Accepted", body)
}

/// One live decision per row (file name, title, body), citing files and
/// directories in the ways the read must tell apart.
const LIVE: [(&str, &str, &str); 9] = [
    ("adr/0008-h.md", "Eta", "Owns everything in `lib/core/`."),
    (
        "adr/0009-i.md",
        "Theta",
        "Titles follow `docs/adr/NNNN-title.md`.",
    ),
    (
        "adr/0010-j.md",
        "Iota",
        "Touch `app/zeta.rs` before `app/alpha.rs`.",
    ),
    ("adr/0001-a.md", "Alpha", "Edits `src/a/x.rs` first."),
    ("adr/0002-b.md", "Beta", "Owns the `src/a` directory."),
    ("adr/0003-c.md", "Gamma", "Lives in `src/ab/x.rs`."),
    ("adr/0004-d.md", "Delta", "See `pkg/lib.rs:42:7`."),
    ("adr/0005-e.md", "Epsilon", "Run `./pkg/main.rs`."),
    (
        "adr/0006-f.md",
        "Zeta",
        "```\nsrc/fenced/z.rs\n```\n\nNo inline path.",
    ),
];

fn bundle(label: &str) -> common::Scratch {
    let dir = temp_bundle("read-cites", label);
    for (path, title, body) in LIVE {
        write(&dir, path, &adr(title, body));
    }
    dir
}

/// The live bundle plus a superseded decision and a closed issue, both citing `src/a/x.rs`.
fn bundle_with_retired(label: &str) -> common::Scratch {
    let dir = bundle(label);
    let body = "Once cited `src/a/x.rs`.";
    write(
        &dir,
        "adr/0007-g.md",
        &record("ADR", "Old rule", "Superseded", body),
    );
    write(
        &dir,
        "issue/0001-h.md",
        &record("Issue", "Shut work", "closed", body),
    );
    dir
}

fn read(dir: &Path, args: &[&str]) -> Output {
    living_docs()
        .args(["--docs-dir", dir.to_str().unwrap(), "read", "records"])
        .args(args)
        .output()
        .expect("failed to run living-docs read")
}

fn json_of(output: &Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_str(&stdout_of(output)).unwrap()
}

fn titles(value: &Value) -> Vec<String> {
    value["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["title"].as_str().unwrap().to_string())
        .collect()
}

fn cites_of(value: &Value, title: &str) -> Vec<String> {
    let record = value["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["title"] == title)
        .unwrap();
    record["cites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn lists_the_record_citing_a_file_with_its_matching_citation() {
    let dir = bundle("file");
    let value = json_of(&read(&dir, &["--cites", "src/a/x.rs", "--json"]));
    assert_eq!(titles(&value), ["Alpha"]);
    assert_eq!(cites_of(&value, "Alpha"), ["src/a/x.rs"]);
}

#[test]
fn lists_nothing_and_exits_zero_for_a_path_no_record_cites() {
    let dir = bundle("none");
    let output = read(&dir, &["--cites", "src/nowhere/x.rs", "--json"]);
    assert_eq!(output.status.code(), Some(0));
    let value = json_of(&output);
    assert!(titles(&value).is_empty(), "{value}");
    assert_eq!(value["withheld"], 0);
}

#[test]
fn lists_the_records_citing_a_directory_or_a_path_below_it_but_not_a_sibling_prefix() {
    let dir = bundle("directory");
    let value = json_of(&read(&dir, &["--cites", "src/a", "--json"]));
    assert_eq!(titles(&value), ["Alpha", "Beta"]);
    assert_eq!(cites_of(&value, "Alpha"), ["src/a/x.rs"]);
    assert_eq!(cites_of(&value, "Beta"), ["src/a"]);
}

#[test]
fn lists_a_record_whose_citation_carries_a_line_suffix() {
    let dir = bundle("line");
    let value = json_of(&read(&dir, &["--cites", "pkg/lib.rs", "--json"]));
    assert_eq!(titles(&value), ["Delta"]);
    assert_eq!(cites_of(&value, "Delta"), ["pkg/lib.rs"]);
}

#[test]
fn lists_a_record_whose_citation_starts_with_dot_slash() {
    let dir = bundle("dot-slash");
    let value = json_of(&read(&dir, &["--cites", "pkg/main.rs", "--json"]));
    assert_eq!(titles(&value), ["Epsilon"]);
}

#[test]
fn lists_a_record_for_the_package_prefixed_path_of_its_citation() {
    let dir = bundle("suffix");
    let value = json_of(&read(&dir, &["--cites", "pkg/src/a/x.rs", "--json"]));
    assert_eq!(titles(&value), ["Alpha"]);
}

#[test]
fn lists_no_record_for_a_path_that_only_a_fenced_block_holds() {
    let dir = bundle("fenced");
    let value = json_of(&read(&dir, &["--cites", "src/fenced/z.rs", "--json"]));
    assert!(titles(&value).is_empty(), "{value}");
}

#[test]
fn lists_the_record_and_the_matching_citation_in_plain_text() {
    let dir = bundle("plain");
    let output = read(&dir, &["--cites", "src/a/x.rs", "--plain"]);
    assert!(output.status.success(), "{output:?}");
    let text = stdout_of(&output);
    assert!(text.contains("Alpha"), "{text}");
    assert!(text.contains("src/a/x.rs"), "{text}");
    assert!(!text.contains("Beta"), "{text}");
}

#[test]
fn lists_records_without_a_cites_field_when_the_flag_is_not_given() {
    let dir = bundle("absent");
    let value = json_of(&read(&dir, &["--json"]));
    for record in value["records"].as_array().unwrap() {
        assert!(record.get("cites").is_none(), "{record}");
    }
}

#[test]
fn lists_a_record_citing_a_directory_with_a_trailing_slash_for_a_file_below_it() {
    let dir = bundle("cited-directory");
    let value = json_of(&read(&dir, &["--cites", "lib/core/engine.rs", "--json"]));
    assert_eq!(titles(&value), ["Eta"]);
    assert_eq!(cites_of(&value, "Eta"), ["lib/core/"]);
}

#[test]
fn lists_no_record_for_a_directory_when_the_citation_is_a_pattern() {
    let dir = bundle("pattern");
    let value = json_of(&read(&dir, &["--cites", "docs/adr", "--json"]));
    assert!(titles(&value).is_empty(), "{value}");
}

#[test]
fn lists_every_matching_citation_of_a_record_in_document_order() {
    let dir = bundle("document-order");
    let value = json_of(&read(&dir, &["--cites", "app", "--json"]));
    assert_eq!(titles(&value), ["Iota"]);
    assert_eq!(cites_of(&value, "Iota"), ["app/zeta.rs", "app/alpha.rs"]);
}

#[test]
fn retired_withheld_counts_every_retired_record_of_the_bundle() {
    let dir = bundle("withheld-all");
    let body = "Cites `src/a/x.rs`.";
    let shut = record("Issue", "Shut work", "closed", body);
    write(&dir, "issue/0001-h.md", &shut);
    let other = record("ADR", "Old rule", "Superseded", "Cites `lib/else.rs`.");
    write(&dir, "adr/0011-k.md", &other);
    let value = json_of(&read(&dir, &["--cites", "src/a/x.rs", "--json"]));
    assert_eq!(titles(&value), ["Alpha"]);
    assert_eq!(value["withheld"], 2);
}

#[test]
fn retired_records_that_cite_the_path_are_withheld_and_counted() {
    let dir = bundle_with_retired("withheld");
    let value = json_of(&read(&dir, &["--cites", "src/a/x.rs", "--json"]));
    assert_eq!(titles(&value), ["Alpha"]);
    assert_eq!(value["withheld"], 2);
}

#[test]
fn retired_records_that_cite_the_path_are_listed_with_all() {
    let dir = bundle_with_retired("all");
    let value = json_of(&read(&dir, &["--cites", "src/a/x.rs", "--all", "--json"]));
    assert_eq!(titles(&value), ["Alpha", "Old rule", "Shut work"]);
    assert_eq!(value["withheld"], 0);
}

fn refused(args: &[&str]) -> Output {
    let dir = bundle("refuses");
    read(&dir, args)
}

fn assert_conflict(output: &Output, other: &str) {
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(stdout_of(output).is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("--cites") && stderr.contains(other),
        "{stderr}"
    );
}

#[test]
fn refuses_cites_together_with_topic() {
    assert_conflict(&refused(&["--cites", "src/a", "--topic", "x"]), "--topic");
}

#[test]
fn refuses_cites_together_with_links_to() {
    let output = refused(&["--cites", "src/a", "--links-to", "adr/0001"]);
    assert_conflict(&output, "--links-to");
}

#[test]
fn refuses_cites_together_with_impact() {
    let output = refused(&["--cites", "src/a", "--impact", "adr/0001"]);
    assert_conflict(&output, "--impact");
}

fn assert_bad_path(path: &str) {
    let output = refused(&["--cites", path, "--json"]);
    assert_eq!(output.status.code(), Some(2), "{path:?}: {output:?}");
    assert!(stdout_of(&output).is_empty(), "{path:?}: {output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let prefix = "living-docs read records: --cites:";
    assert!(stderr.starts_with(prefix), "{path:?}: {stderr}");
}

#[test]
fn refuses_an_absolute_path() {
    assert_bad_path("/etc/passwd");
}

#[test]
fn refuses_an_empty_path() {
    assert_bad_path("");
}

#[test]
fn refuses_a_path_that_can_match_nothing() {
    for path in [".", "src//a", "src/./a", "src\\a\\x.rs"] {
        assert_bad_path(path);
    }
}

#[test]
fn refuses_a_path_with_a_parent_segment() {
    assert_bad_path("src/../secret.rs");
}
