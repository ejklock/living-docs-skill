//! The `index-content` advisory: an `index.md` that is neither the bundle root
//! nor a generated type index lists documents. It may open with one paragraph
//! and list with entries or a table of links; any other block is advised once
//! per index, at its first line.

use serde_json::Value;

mod common;
use common::{living_docs, write};

const ENTRIES: &str = "# Reference\n\n* [X](x.md) - about X\n";

/// The `index-content` messages of a bundle whose `file` holds `text`, with
/// `check`'s exit code.
fn advised(label: &str, file: &str, text: &str) -> (Option<i32>, Vec<String>) {
    let bundle = common::temp_bundle("index-content", label);
    write(
        &bundle,
        "index.md",
        "---\nokf_version: \"0.1\"\n---\n\n# Index\n\nAn introduction.\n\n* [Reference](reference/index.md)\n",
    );
    write(&bundle, "reference/index.md", ENTRIES);
    write(
        &bundle,
        "reference/x.md",
        "---\ntype: Reference\ntitle: X\ndescription: About X.\n---\n# X\n",
    );
    write(&bundle, file, text);
    let output = living_docs()
        .args(["check", bundle.to_str().unwrap(), "--json", "--advisories"])
        .output()
        .expect("failed to run living-docs check");
    let json: Value = serde_json::from_slice(&output.stdout).expect("check --json prints JSON");
    let messages = json["advisories"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["kind"] == "index-content")
        .map(|a| format!("{}: {}", a["file"], a["message"]))
        .collect();
    (output.status.code(), messages)
}

fn in_reference(label: &str, text: &str) -> Vec<String> {
    advised(label, "reference/index.md", text).1
}

fn assert_named_at(label: &str, text: &str, place: &str) {
    let messages = in_reference(label, text);
    assert_eq!(messages.len(), 1, "{text:?}: {messages:?}");
    assert!(messages[0].contains(place), "{text:?}: {messages:?}");
    assert!(messages[0].contains("reference/index.md"), "{messages:?}");
}

#[test]
fn prose_in_a_hand_written_index_is_advised_at_its_line_and_the_exit_code_is_unchanged() {
    let text = format!("{ENTRIES}\nThe rules of this area.\n");
    let (code, messages) = advised("prose", "reference/index.md", &text);
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("line 5"), "{messages:?}");
    assert_eq!(code, Some(0));
}

#[test]
fn a_whole_document_is_advised_once_with_the_count_of_its_other_blocks() {
    let text = format!("{ENTRIES}\nOne.\n\n> Two.\n\n```\nthree\n```\n");
    assert_named_at("document", &text, "line 5 and in 2 more places");
}

#[test]
fn each_block_that_is_no_heading_and_no_entry_is_advised() {
    let links = "* [X](x.md) - about X";
    for (label, block, line) in [
        ("quote", "> Quoted.", "line 5"),
        ("code", "```\n* [X](x.md)\n```", "line 5"),
        (
            "table",
            "| a | b |\n|---|---|\n| [X](x.md) | c |\n| no link | d |",
            "line 8",
        ),
        ("html", "<div>text</div>", "line 5"),
        ("rule", "---", "line 5"),
        ("bullet", "* a bullet that lists no document", "line 5"),
        ("late-link", "* see [X](x.md)", "line 5"),
        ("inner", "* [X](x.md)\n\n  A second paragraph.", "line 7"),
        ("nested", "* [X](x.md)\n  * no link", "line 6"),
    ] {
        assert_named_at(label, &format!("# R\n\n{links}\n\n{block}\n"), line);
    }
}

#[test]
fn an_index_of_headings_and_entries_is_not_advised() {
    let text = "# One\n\n* [X](x.md) - a `code` word, **bold** and [a link](x.md),\n  wrapped here\n* **[X](x.md)**\n\n## Two\n\n- [X](x.md)\n\n- [X](x.md): loose\n  - [X](x.md) nested\n\n1. [X](x.md)\n\nThree\n=====\n";
    let messages = in_reference("listing", text);
    assert!(messages.is_empty(), "{messages:?}");
    assert!(in_reference("crlf", &ENTRIES.replace('\n', "\r\n")).is_empty());
    assert!(in_reference("empty-item", "# R\n\n*\n\n* [X](x.md)\n").is_empty());
}

#[test]
fn one_opening_paragraph_and_a_table_of_links_are_not_advised() {
    let opened = "# R\n\nWhat this area holds,\nin one paragraph.\n\n* [X](x.md)\n";
    assert!(in_reference("opened", opened).is_empty());
    let table =
        "# R\n\nIntro.\n\n| Document | About |\n|---|---|\n| [X](x.md) | X |\n| 2 | [X](x.md) |\n";
    assert!(in_reference("linked-table", table).is_empty());
}

#[test]
fn a_second_opening_paragraph_or_one_below_the_entries_is_advised() {
    assert_named_at("second", "# R\n\nOne.\n\nTwo.\n\n* [X](x.md)\n", "line 5");
    let sections = "# R\n\nOne.\n\n## A\n\nTwo.\n\n* [X](x.md)\n";
    assert_named_at("sections", sections, "line 7");
    let table = "# R\n\n| D |\n|---|\n| [X](x.md) |\n\nBelow.\n";
    assert_named_at("below-table", table, "line 7");
}

#[test]
fn prose_after_an_empty_item_is_advised() {
    assert_named_at("after-empty", "# R\n\n* [X](x.md)\n*\n\nProse.\n", "line 6");
}

#[test]
fn the_bundle_root_keeps_its_introduction() {
    let messages = in_reference("root", ENTRIES);
    assert!(messages.is_empty(), "{messages:?}");
}

#[test]
fn a_generated_type_index_keeps_its_preamble() {
    let text = "# Issues\n\nHow this project tracks its work.\n\n";
    let (_, messages) = advised("generated", "issues/index.md", text);
    assert!(messages.is_empty(), "{messages:?}");
}

#[test]
fn a_hand_written_index_below_a_type_directory_is_advised() {
    let text = "# Billing\n\nThe rules of billing.\n\nAnd one more.\n";
    let (_, messages) = advised("below", "context/billing/index.md", text);
    assert_eq!(messages.len(), 1, "{messages:?}");
}
