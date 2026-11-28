//! `write new adr` names the coverage the bundle lacks on standard error,
//! once, and never changes the exit code or the JSON on standard output.

mod common;
use common::{living_docs, temp_bundle, write};
use std::path::Path;
use std::process::Output;

const HINT_PREFIX: &str = "living-docs write new: this bundle has no ";

fn record(doc_type: &str, title: &str) -> String {
    format!(
        "---\ntype: {doc_type}\ntitle: {title}\ndescription: {title}.\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# {title}\n\nBody.\n"
    )
}

fn covered_bundle(label: &str) -> common::Scratch {
    let bundle = temp_bundle("new-coverage-hint", label);
    let sections =
        "\n## Product\n\nA tool.\n\n## Scope Boundaries\n\nSmall.\n\n## Non-negotiables\n\nNone.\n";
    let constitution = record("Constitution", "Constitution") + sections;
    write(&bundle, "constitution.md", &constitution);
    write(
        &bundle,
        "architecture/map.md",
        &record("Architecture View", "Map"),
    );
    write(&bundle, "context/terms.md", &record("Context", "Terms"));
    let fmt = living_docs()
        .args(["manage", "fmt", "--plain", "--docs-dir"])
        .arg(&bundle)
        .output()
        .expect("run fmt");
    assert!(fmt.status.success(), "fmt failed");
    bundle
}

fn new_record(bundle: &Path, doc_type: &str, flags: &[&str]) -> Output {
    living_docs()
        .args(flags)
        .args(["--docs-dir"])
        .arg(bundle)
        .args(["write", "new", doc_type, "A choice"])
        .output()
        .expect("run write new")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn adr_on_a_bundle_without_a_constitution_hints_at_it_and_exits_zero() {
    let bundle = temp_bundle("new-coverage-hint", "bare");
    let output = new_record(&bundle, "adr", &["--plain"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    let stderr = stderr_of(&output);
    let hint: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with(HINT_PREFIX))
        .collect();
    assert_eq!(hint.len(), 1, "{stderr}");
    assert!(
        hint[0].contains("constitution (write new constitution)"),
        "{stderr}"
    );
    assert!(
        hint[0].ends_with("; run living-docs check --advisories"),
        "{stderr}"
    );
}

#[test]
fn adr_on_a_covered_bundle_prints_no_hint() {
    let bundle = covered_bundle("covered");
    let output = new_record(&bundle, "adr", &["--plain"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(
        !stderr_of(&output).contains(HINT_PREFIX),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn quiet_silences_the_hint() {
    let bundle = temp_bundle("new-coverage-hint", "quiet");
    let output = new_record(&bundle, "adr", &["--plain", "--quiet"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        !stderr_of(&output).contains(HINT_PREFIX),
        "{}",
        stderr_of(&output)
    );
}

#[test]
fn json_keeps_the_hint_off_standard_output() {
    let bundle = temp_bundle("new-coverage-hint", "json");
    let output = new_record(&bundle, "adr", &["--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains(HINT_PREFIX), "{stdout}");
    serde_json::from_str::<serde_json::Value>(&stdout).expect("stdout is JSON");
}

fn accepted_adr(number: u32) -> String {
    format!(
        "---\ntype: ADR\ntitle: Decision {number}\ndescription: Decision {number}.\nowner: Someone\nstatus: Accepted\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# {number:04}. Decision {number}\n\n## Context\n\nWhy.\n\n## Decision\n\nWhat.\n\n## Consequences\n\nSo.\n"
    )
}

#[test]
fn adr_on_a_bundle_lacking_every_coverage_prints_the_whole_line_in_the_rules_order() {
    let bundle = temp_bundle("new-coverage-hint", "three-gaps");
    for number in 1..=3 {
        let rel = format!("adr/{number:04}-decision-{number}.md");
        write(&bundle, &rel, &accepted_adr(number));
    }
    let fmt = living_docs()
        .args(["manage", "fmt", "--plain", "--docs-dir"])
        .arg(&bundle)
        .output()
        .expect("run fmt");
    assert!(fmt.status.success(), "fmt failed");
    common::index_bundle(&bundle);
    let output = new_record(&bundle, "adr", &["--plain"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    let stderr = stderr_of(&output);
    let hint: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with(HINT_PREFIX))
        .collect();
    assert_eq!(
        hint,
        ["living-docs write new: this bundle has no constitution (write new constitution), architecture view (write new view), domain record (write new domain); run living-docs check --advisories"],
        "{stderr}"
    );
}

#[test]
fn an_issue_on_a_bundle_lacking_coverage_prints_no_hint() {
    let bundle = temp_bundle("new-coverage-hint", "issue");
    let seeded = new_record(&bundle, "adr", &["--plain", "--quiet"]);
    assert_eq!(seeded.status.code(), Some(0), "{}", stderr_of(&seeded));
    let advisories = common::run_check_advisories(&bundle);
    let report = String::from_utf8_lossy(&advisories.stdout).to_lowercase();
    assert!(report.contains("coverage-constitution"), "{report}");
    let output = new_record(&bundle, "issue", &["--plain"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(
        !stderr_of(&output).contains(HINT_PREFIX),
        "{}",
        stderr_of(&output)
    );
}
