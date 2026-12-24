use super::*;
use crate::test_support::MapStore;

fn record(kind: &str, status: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: T\nstatus: {status}\n---\n\n# T\n\n{body}\n")
}

/// The messages `check_dated_notes` gives one record at `path`.
fn advised_at(path: &str, text: &str) -> Vec<String> {
    let (store, all_md) = MapStore::seeded(&[(path, text)]);
    let mut reporter = Reporter::new();
    check_dated_notes(&store, &all_md, &mut reporter);
    assert!(reporter.violations.is_empty());
    reporter
        .advisories
        .into_iter()
        .inspect(|advisory| assert_eq!(advisory.kind, kinds::DATED_NOTE))
        .map(|advisory| advisory.message)
        .collect()
}

fn advised(body: &str) -> Vec<String> {
    advised_at("bundle/adr/0001-t.md", &record("ADR", "Accepted", body))
}

#[test]
fn a_dated_note_is_named_with_its_line_and_the_rule() {
    let found = advised("Prose.\n\n> Note (2026-11-20): the parser moved.");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("line 11"), "{found:?}");
    assert!(found[0].contains("in place"), "{found:?}");
}

#[test]
fn every_way_agents_open_a_dated_note_is_found() {
    for opening in [
        "Note (2026-11-28, by the owner): x",
        "Note 2026-11-28: x",
        "**Note (2026-11-28)** x",
        "> **Update 2026-11-28.** x",
        "_Updated on 2026-11-28_: x",
        "Update: 2026-11-28 x",
        "Amended 2026-11-28: x",
        "Amendment (2026-11-28) x",
        "> **Correction (2026-11-28):** x",
        "> **Corrected on 2026-11-28** x",
        "NOTE — 2026-11-28 — x",
        "> [!NOTE]\n> Update (2026-11-28): x",
    ] {
        assert_eq!(advised(opening).len(), 1, "{opening}");
    }
}

#[test]
fn prose_that_only_holds_a_date_or_the_word_is_not_a_note() {
    for text in [
        "Note that the parser changed on 2026-11-28.",
        "Notes (2026-11-28) live elsewhere.",
        "Measured on 2026-11-28 over three bundles.",
        "The parser moved. Note (2026-11-28) x",
        "> Amended by [the next decision](0002-x.md).",
        "Note (2026): x",
        "- Update (2026-11-28): a dated bullet",
        "- Update (2026-11-28): a loose bullet\n\n- Another",
        "```\nNote (2026-11-28): x\n```",
        "### Update (2026-11-28)",
    ] {
        assert!(advised(text).is_empty(), "{text}");
    }
}

#[test]
fn only_an_accepted_decision_is_judged() {
    let body = "Note (2026-11-28): x";
    for (path, kind, status) in [
        ("bundle/adr/0001-t.md", "ADR", "Proposed"),
        ("bundle/adr/0001-t.md", "ADR", "Deprecated"),
        ("bundle/adr/0001-t.md", "ADR", "Superseded"),
        ("bundle/issues/0001-t.md", "Issue", "open"),
        ("bundle/research/0001-t.md", "Research", "Accepted"),
        ("bundle/prd/0001-t.md", "PRD", "Accepted"),
    ] {
        assert!(
            advised_at(path, &record(kind, status, body)).is_empty(),
            "{kind} {status}"
        );
    }
    assert_eq!(
        advised_at("bundle/adr/0001-t.md", &record("ADR", "accepted", body)).len(),
        1
    );
}

#[test]
fn each_note_of_a_record_is_its_own_advisory() {
    let found = advised("Note (2026-11-28): a\n\nProse.\n\nUpdate (2026-11-29): b");
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found[0].contains("line 9") && found[1].contains("line 13"),
        "{found:?}"
    );
}
