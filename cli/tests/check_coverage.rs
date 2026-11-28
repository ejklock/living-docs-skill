//! The `coverage-*` advisories: a bundle that lacks a constitution, an
//! architecture view or a domain record is told so, and the exit code stays 0.

use serde_json::Value;
use std::path::Path;

mod common;
use common::{living_docs, write};

const COVERAGE: [&str; 3] = ["coverage-constitution", "coverage-view", "coverage-domain"];

fn adr(number: u32) -> String {
    format!(
        "---\ntype: ADR\ntitle: Decision {number}\ndescription: Decision {number}.\nowner: Someone\nstatus: Accepted\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# {number:04}. Decision {number}\n\n## Context\n\nWhy.\n\n## Decision\n\nWhat.\n\n## Consequences\n\nSo.\n"
    )
}

fn record(doc_type: &str, title: &str) -> String {
    format!(
        "---\ntype: {doc_type}\ntitle: {title}\ndescription: {title}.\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# {title}\n\nBody.\n"
    )
}

/// A bundle of three Accepted ADRs, with the coverage records when asked.
fn bundle(label: &str, covered: bool) -> common::Scratch {
    let bundle = common::temp_bundle("check-coverage", label);
    write(&bundle, "index.md", "# Index\n\n- [adr](adr/index.md)\n");
    for number in 1..=3 {
        write(
            &bundle,
            &format!("adr/{number:04}-decision-{number}.md"),
            &adr(number),
        );
    }
    if covered {
        let sections = "\n## Product\n\nA tool.\n\n## Scope Boundaries\n\nSmall.\n\n## Non-negotiables\n\nNone.\n";
        write(
            &bundle,
            "constitution.md",
            &(record("Constitution", "Constitution") + sections),
        );
        write(
            &bundle,
            "architecture/map.md",
            &record("Architecture View", "Map"),
        );
        write(&bundle, "context/terms.md", &record("Context", "Terms"));
    }
    settle(&bundle);
    bundle
}

/// Gives the hand-written records the canonical frontmatter and indexes they
/// need, so only the coverage is left to judge.
fn settle(bundle: &Path) {
    let output = living_docs()
        .args(["manage", "fmt", "--plain", "--docs-dir"])
        .arg(bundle)
        .output()
        .expect("failed to run living-docs fmt");
    assert!(output.status.success(), "fmt failed");
    common::index_bundle(bundle);
}

fn run(bundle: &Path, flags: &[&str]) -> (Option<i32>, String) {
    let output = living_docs()
        .arg("check")
        .args(flags)
        .arg("--")
        .arg(bundle)
        .output()
        .expect("failed to run living-docs check");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

/// The coverage advisories of `check --json`, as `(file, kind)`.
fn json_coverage(bundle: &Path) -> Vec<(String, String)> {
    let (_, stdout) = run(bundle, &["--json"]);
    let json: Value = serde_json::from_str(&stdout).expect("check --json prints JSON");
    json["advisories"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            (
                a["file"].as_str().unwrap().to_owned(),
                a["kind"].as_str().unwrap().to_owned(),
            )
        })
        .filter(|(_, kind)| kind.starts_with("coverage-"))
        .collect()
}

fn json_kinds(bundle: &Path) -> Vec<String> {
    json_coverage(bundle).into_iter().map(|(_, k)| k).collect()
}

#[test]
fn a_bundle_lacking_all_coverage_passes_and_lists_the_three_advisories() {
    let bundle = bundle("lacking", false);
    let (code, summary) = run(&bundle, &["--plain"]);
    assert_eq!(code, Some(0), "{summary}");
    let (code, listed) = run(&bundle, &["--plain", "--advisories"]);
    assert_eq!(code, Some(0), "{listed}");
    for kind in COVERAGE {
        assert!(
            summary.to_lowercase().contains(kind),
            "summary lacks {kind}: {summary}"
        );
        assert!(
            listed.to_lowercase().contains(kind),
            "listing lacks {kind}: {listed}"
        );
    }
}

#[test]
fn the_advisory_listing_carries_each_message_and_the_json_anchors_them_on_the_root_index() {
    let bundle = bundle("messages", false);
    let (_, listed) = run(&bundle, &["--plain", "--advisories"]);
    for message in [
        "no constitution while 3 ADRs are in force",
        "no architecture view while 3 ADRs are Accepted",
        "no domain record while 3 ADRs and issues are in force",
    ] {
        assert!(
            listed.contains(message),
            "listing lacks {message}: {listed}"
        );
    }
    let index = bundle.join("index.md");
    for (file, kind) in json_coverage(&bundle) {
        assert_eq!(Path::new(&file), index, "{kind} is not on the root index");
    }
    let mut found = json_kinds(&bundle);
    found.sort();
    assert_eq!(
        found,
        ["coverage-constitution", "coverage-domain", "coverage-view"]
    );
}

#[test]
fn a_bundle_with_the_coverage_records_shows_none_of_the_advisories() {
    let bundle = bundle("covered", true);
    let (code, summary) = run(&bundle, &["--plain", "--advisories"]);
    assert_eq!(code, Some(0), "{summary}");
    assert!(
        COVERAGE
            .iter()
            .all(|kind| !summary.to_lowercase().contains(kind)),
        "{summary}"
    );
    assert_eq!(json_kinds(&bundle), Vec::<String>::new());
}
