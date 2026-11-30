use serde_json::Value;
use std::path::Path;

mod common;
use common::{living_docs, write};

fn write_bundle(bundle: &Path, body: &str) {
    write(
        bundle,
        "index.md",
        "# Index\n\n- [Issues](issues/index.md)\n",
    );
    write(bundle, "issues/index.md", "# Issues\n\n- [Y](0001-y.md)\n");
    write(
        bundle,
        "issues/0001-y.md",
        &format!("---\ntype: Reference\ntitle: Y\ndescription: Holder.\n---\n# Y\n\n{body}\n"),
    );
    common::index_bundle(bundle);
}

fn check_json(bundle: &Path) -> (Option<i32>, Value) {
    let output = living_docs()
        .args(["check", bundle.to_str().unwrap(), "--json", "--advisories"])
        .output()
        .expect("failed to run living-docs check");
    let json = serde_json::from_slice(&output.stdout).expect("check --json prints JSON");
    (output.status.code(), json)
}

fn duplicate_messages(json: &Value) -> Vec<String> {
    json["advisories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["kind"] == "duplicate-heading")
        .map(|a| a["message"].as_str().unwrap().to_owned())
        .collect()
}

fn write_domain_bundle(bundle: &Path, body: &str) {
    write(bundle, "index.md", "# Index\n");
    write(
        bundle,
        "context/billing.md",
        &format!(
            "---\ntype: Context\ntitle: Billing\ndescription: Holder.\n---\n# Billing\n\n{body}\n"
        ),
    );
    common::index_bundle(bundle);
}

fn messages_for(label: &str, body: &str) -> (Option<i32>, Vec<String>) {
    let bundle = common::temp_bundle("duplicate-heading", label);
    write_bundle(&bundle, body);
    let (code, json) = check_json(&bundle);
    (code, duplicate_messages(&json))
}

#[test]
fn duplicate_heading_is_advised_with_every_line_and_the_exit_code_is_unchanged() {
    let (code, messages) = messages_for("twice", "## Rules\n\na\n\n## Rules\n\nb");
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("## Rules"), "{}", messages[0]);
    assert!(
        messages[0].contains('8') && messages[0].contains("12"),
        "{}",
        messages[0]
    );
    assert_eq!(code, Some(0));

    let (_, messages) = messages_for("thrice", "## Rules\n\n## Rules\n\n## Rules");
    assert_eq!(messages.len(), 1, "{messages:?}");
    for line in ["8", "10", "12"] {
        assert!(messages[0].contains(line), "{}", messages[0]);
    }

    let (_, messages) = messages_for("nested", "## A\n\n### Decision\n\n### Decision");
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("### Decision"), "{}", messages[0]);
    assert!(messages[0].ends_with("on lines 10, 12"), "{}", messages[0]);
}

#[test]
fn duplicate_heading_is_advised_in_a_domain_record() {
    let bundle = common::temp_bundle("duplicate-heading", "domain");
    write_domain_bundle(&bundle, "## Rules\n\na\n\n## Rules\n\nb");
    let (code, json) = check_json(&bundle);
    let messages = duplicate_messages(&json);
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].ends_with("on lines 8, 12"), "{}", messages[0]);
    assert_eq!(code, Some(0));
}

#[test]
fn duplicate_heading_is_advised_when_one_copy_has_trailing_spaces() {
    let (_, messages) = messages_for("trailing", "## Rules\n\n## Rules  ");
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].ends_with("on lines 8, 10"), "{}", messages[0]);
}

#[test]
fn not_a_duplicate_across_parents_extensions_fences_or_case() {
    let cases = [
        ("parents", "## P\n\n### A\n\n## Q\n\n### A"),
        ("extended", "## Rules\n\n## Rules (x)"),
        ("fenced", "## Rules\n\n```\n## Rules\n```"),
        ("case", "## Rules\n\n## rules"),
    ];
    for (label, body) in cases {
        let (code, messages) = messages_for(label, body);
        assert!(messages.is_empty(), "{label}: {messages:?}");
        assert_eq!(code, Some(0), "{label}");
    }
}
