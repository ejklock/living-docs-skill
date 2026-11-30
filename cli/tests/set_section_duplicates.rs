mod common;

use common::mcp_session::Session;
use common::{living_docs, run_new, temp_bundle, write};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

fn issue_ending_with(label: &str, tail: &str) -> (common::Scratch, PathBuf) {
    let docs = temp_bundle("set-duplicates", label);
    assert!(run_new(&docs, "issue", "T").status.success());
    let path = docs.join("issues/0001-t.md");
    let text = fs::read_to_string(&path).unwrap();
    let head = text.split_once("### Decision").unwrap().0;
    fs::write(&path, format!("{head}{tail}")).unwrap();
    (docs, path)
}

fn set_section(docs: &Path, heading: &str, content: &str) -> Output {
    write(docs, "v.txt", content);
    living_docs()
        .args(["--docs-dir", docs.to_str().unwrap(), "write", "set"])
        .args(["0001", "section", heading, "--plain", "--from"])
        .arg(docs.join("v.txt"))
        .output()
        .unwrap()
}

fn mcp_set_section(docs: &Path, heading: &str, text: &str) -> serde_json::Value {
    let mut session = Session::start(docs);
    session.initialize();
    session.call(
        2,
        "write",
        &json!({"operation": "set", "reference": "0001", "heading": heading, "text": text}),
    )
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn count(text: &str, line: &str) -> usize {
    text.lines().filter(|found| *found == line).count()
}

#[test]
fn extended_heading_alone_is_refused_by_the_cli_and_writes_nothing() {
    let (docs, path) = issue_ending_with("ext-cli", "### Decision (x)\n\nold\n");
    let before = fs::read_to_string(&path).unwrap();
    let out = set_section(&docs, "Decision", "new\n");
    assert_eq!(out.status.code(), Some(2), "got: {}", stderr_of(&out));
    assert!(
        stderr_of(&out).contains("Decision (x)"),
        "{}",
        stderr_of(&out)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn extended_heading_alone_is_refused_by_the_mcp_tool_and_writes_nothing() {
    let (docs, path) = issue_ending_with("ext-mcp", "### Decision (x)\n\nold\n");
    let before = fs::read_to_string(&path).unwrap();
    let result = mcp_set_section(&docs, "Decision", "new\n");
    assert_eq!(result["isError"], json!(true), "got: {result}");
    assert!(result.to_string().contains("Decision (x)"), "got: {result}");
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn extended_heading_named_in_full_is_replaced() {
    let (docs, path) = issue_ending_with("ext-full", "### Decision (x)\n\nold\n");
    let out = set_section(&docs, "Decision (x)", "new\n");
    assert!(out.status.success(), "{}", stderr_of(&out));
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("### Decision (x)\n\nnew\n"), "{text}");
    assert!(!text.contains("old"));
}

#[test]
fn extended_heading_sibling_leaves_the_exact_heading_to_replace() {
    let (docs, path) = issue_ending_with(
        "ext-both",
        "### Decision\n\nold\n\n### Decision (x)\n\nkeep\n",
    );
    let out = set_section(&docs, "Decision", "new\n");
    assert!(out.status.success(), "{}", stderr_of(&out));
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("### Decision\n\nnew\n"), "{text}");
    assert!(text.contains("### Decision (x)\n\nkeep\n"), "{text}");
}

#[test]
fn extended_heading_needs_a_space_before_the_parenthesis() {
    let (docs, path) = issue_ending_with("ext-nospace", "### Decision(x)\n\nold\n");
    let out = set_section(&docs, "Decision", "new\n");
    assert!(out.status.success(), "{}", stderr_of(&out));
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("### Decision(x)\n\nold\n"), "{text}");
    assert!(text.trim_end().ends_with("Decision\n\nnew"), "{text}");
}

#[test]
fn repeated_heading_is_refused_by_the_cli_naming_both_lines() {
    let (docs, path) = issue_ending_with("rep-cli", "### Decision\n\na\n\n### Decision\n\nb\n");
    let before = fs::read_to_string(&path).unwrap();
    let lines: Vec<usize> = before
        .lines()
        .enumerate()
        .filter(|(_, line)| *line == "### Decision")
        .map(|(index, _)| index + 1)
        .collect();
    assert_eq!(lines.len(), 2);
    let out = set_section(&docs, "Decision", "new\n");
    assert_eq!(out.status.code(), Some(2), "got: {}", stderr_of(&out));
    for line in &lines {
        assert!(
            stderr_of(&out).contains(&line.to_string()),
            "{}",
            stderr_of(&out)
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn repeated_heading_is_refused_by_the_mcp_tool_and_writes_nothing() {
    let (docs, path) = issue_ending_with("rep-mcp", "### Decision\n\na\n\n### Decision\n\nb\n");
    let before = fs::read_to_string(&path).unwrap();
    let result = mcp_set_section(&docs, "Decision", "new\n");
    assert_eq!(result["isError"], json!(true), "got: {result}");
    let lines: Vec<usize> = before
        .lines()
        .enumerate()
        .filter(|(_, line)| *line == "### Decision")
        .map(|(index, _)| index + 1)
        .collect();
    assert_eq!(lines.len(), 2);
    for line in &lines {
        assert!(
            result.to_string().contains(&format!("{line}")),
            "got: {result}"
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}

#[test]
fn leading_heading_of_the_text_is_dropped_by_the_mcp_tool() {
    let (docs, path) = issue_ending_with("lead-mcp", "### Decision\n\nold\n");
    let result = mcp_set_section(&docs, "Decision", "\n### Decision\n\nbody\n");
    assert_eq!(result["isError"], json!(false), "got: {result}");
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(count(&text, "### Decision"), 1, "{text}");
    assert!(text.contains("### Decision\n\nbody\n"), "{text}");
}

#[test]
fn repeated_heading_at_different_levels_is_replaced() {
    let (docs, path) = issue_ending_with(
        "rep-nested",
        "## Decision\n\nouter\n\n### Decision\n\ninner\n",
    );
    let out = set_section(&docs, "Decision", "new\n\n### Decision\n\nkept\n");
    assert!(out.status.success(), "{}", stderr_of(&out));
    let text = fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("## Decision\n\nnew\n\n### Decision\n\nkept\n"),
        "{text}"
    );
}

#[test]
fn leading_heading_of_the_text_is_dropped() {
    let (docs, path) = issue_ending_with("lead-drop", "### Decision\n\nold\n");
    let out = set_section(&docs, "Decision", "\n\n### Decision\n\nbody\n");
    assert!(out.status.success(), "{}", stderr_of(&out));
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(count(&text, "### Decision"), 1, "{text}");
    assert!(text.contains("### Decision\n\nbody\n"), "{text}");
}

#[test]
fn leading_heading_of_another_level_or_name_is_written_as_given() {
    for lead in ["## Decision", "### Notes"] {
        let (docs, path) = issue_ending_with("lead-keep", "### Decision\n\nold\n");
        let out = set_section(&docs, "Decision", &format!("{lead}\n\nbody\n"));
        assert!(out.status.success(), "{}", stderr_of(&out));
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text.contains(&format!("### Decision\n\n{lead}\n\nbody\n")),
            "{text}"
        );
    }
}

#[test]
fn set_help_states_the_refusals_and_the_dropped_leading_heading() {
    for mode in ["--plain", "--json"] {
        let out = living_docs()
            .args(["write", "set", "--help", mode])
            .output()
            .unwrap();
        let help = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(help.contains("twice at one level"), "{mode}: {help}");
        assert!(help.contains("`Name (…)`"), "{mode}: {help}");
        assert!(
            help.contains("leading copy of the heading"),
            "{mode}: {help}"
        );
    }
}

#[test]
fn leading_heading_case_absent_in_every_form_is_appended() {
    let (docs, path) = issue_ending_with("append", "### Decision\n\nold\n");
    let out = set_section(&docs, "Notes", "fresh\n");
    assert!(out.status.success(), "{}", stderr_of(&out));
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.trim_end().ends_with("### Notes\n\nfresh"), "{text}");
}
