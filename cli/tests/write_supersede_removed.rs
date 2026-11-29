//! `write supersede` is gone from the CLI and the MCP `write` tool and both
//! point to `write set <ref> status Deprecated`; records that are already
//! `Superseded` keep reading, indexing and checking as before.

mod common;

use common::mcp_session::Session;
use common::{living_docs, run_check, run_new, stdout_of, temp_bundle, write, Scratch};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

const HINT: &str = "write set adr/0001 status Deprecated";

fn two_adrs(label: &str) -> Scratch {
    let docs = temp_bundle("write-supersede-removed", label);
    for title in ["Old Decision", "New Decision"] {
        assert!(run_new(&docs, "adr", title).status.success());
    }
    docs
}

fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    files.sort();
    files
}

fn cli(docs: &Path, args: &[&str]) -> Output {
    living_docs()
        .args(["--docs-dir", docs.to_str().unwrap()])
        .args(args)
        .output()
        .expect("failed to run living-docs")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn cli_write_supersede_exits_two_naming_the_deprecation_and_changes_nothing() {
    let docs = two_adrs("cli-refused");
    let before = snapshot(&docs);

    let output = cli(&docs, &["write", "supersede", "adr/0001", "adr/0002"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert!(stderr_of(&output).contains(HINT), "{}", stderr_of(&output));
    assert!(snapshot(&docs) == before, "the refused call changed a file");
}

#[test]
fn cli_write_supersede_without_references_names_the_placeholder() {
    let docs = two_adrs("cli-placeholder");

    let output = cli(&docs, &["write", "supersede"]);

    assert_eq!(output.status.code(), Some(2));
    let stderr = stderr_of(&output);
    assert!(
        stderr.contains("write set <ref> status Deprecated"),
        "{stderr}"
    );
}

#[test]
fn cli_write_help_lists_no_supersede_operation_in_text_or_json() {
    let docs = two_adrs("cli-help");

    let text = cli(&docs, &["write", "--help", "--plain"]);
    assert_eq!(text.status.code(), Some(0));
    let listed = stdout_of(&text);
    assert!(!listed.contains("write supersede"), "{listed}");
    assert!(!listed.contains("  supersede "), "{listed}");

    let json = cli(&docs, &["write", "--help", "--json"]);
    assert_eq!(json.status.code(), Some(0));
    let document: Value = serde_json::from_slice(&json.stdout).unwrap();
    let names: Vec<&str> = document["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|command| command["name"].as_str())
        .collect();
    assert_eq!(names, ["new", "set"]);
    assert!(!stdout_of(&json).contains("write supersede"));
}

#[test]
fn mcp_write_tool_lists_no_supersede_operation() {
    let docs = two_adrs("mcp-schema");
    let mut session = Session::start(&docs);
    session.initialize();

    let listed = session.request(2, "tools/list", &json!({}));

    let tools = listed["result"]["tools"].as_array().unwrap();
    let write = tools.iter().find(|tool| tool["name"] == "write").unwrap();
    let schema = write["inputSchema"].to_string();
    assert!(schema.contains("\"new\""), "{schema}");
    assert!(!schema.contains("supersede"), "{schema}");
    assert!(
        !write["description"].as_str().unwrap().contains("supersede"),
        "{write}"
    );
}

#[test]
fn mcp_write_supersede_is_an_error_naming_the_deprecation_and_changes_nothing() {
    let docs = two_adrs("mcp-refused");
    let before = snapshot(&docs);
    let mut session = Session::start(&docs);
    session.initialize();
    let arguments = json!({"operation": "supersede", "old": "adr/0001", "new": "adr/0002"});

    let answer = session.request(
        2,
        "tools/call",
        &json!({"name": "write", "arguments": arguments}),
    );

    let text = answer.to_string();
    assert!(
        answer["result"]["isError"] == json!(true) || answer["error"].is_object(),
        "{text}"
    );
    assert!(text.contains("status Deprecated"), "{text}");
    assert!(snapshot(&docs) == before, "the refused call changed a file");
}

#[test]
fn mcp_write_supersede_in_any_key_order_names_the_deprecation() {
    let docs = two_adrs("mcp-sorted-keys");
    let before = snapshot(&docs);
    let mut session = Session::start(&docs);
    session.initialize();
    let arguments = json!({"new": "adr/0002", "old": "adr/0001", "operation": "supersede"});
    let sorted = serde_json::to_string(&arguments).unwrap();
    assert!(
        sorted.find("\"new\"") < sorted.find("\"operation\""),
        "{sorted}"
    );
    let text = format!(
        r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"write","arguments":{sorted}}}}}"#
    );
    let call: Value = serde_json::from_str(&text).unwrap();

    let answer = session.request(3, "tools/call", &call["params"]);

    let shown = answer.to_string();
    assert_eq!(answer["result"]["isError"], json!(true), "{shown}");
    assert!(shown.contains("status Deprecated"), "{shown}");
    assert!(snapshot(&docs) == before, "the refused call changed a file");
}

fn adr(number: u32, status: &str, links: &str, callout: &str) -> String {
    format!(
        "---\ntype: ADR\ntitle: Decision {number}\ndescription: Decision {number}.\nowner: Someone\nstatus: {status}\ntimestamp: 2026-11-20T10:00:00Z\n{links}---\n\n{callout}# {number:04}. Decision {number}\n\n## Context\n\nWhy.\n\n## Decision\n\nWhat.\n\n## Consequences\n\nSo.\n"
    )
}

const CALLOUT: &str =
    "> **SUPERSEDED — do not act on this record.** Replaced by [0002](0002-decision-2.md).\n\n";

fn legacy_bundle(label: &str) -> Scratch {
    let bundle = temp_bundle("write-supersede-removed", label);
    write(&bundle, "index.md", "# Index\n\n- [adr](adr/index.md)\n");
    let old = adr(1, "Superseded", "superseded_by: 0002\n", CALLOUT);
    write(&bundle, "adr/0001-decision-1.md", &old);
    let new = adr(2, "Accepted", "supersedes: 0001\n", "");
    write(&bundle, "adr/0002-decision-2.md", &new);
    for verb in ["fmt", "index"] {
        let settled = cli(&bundle, &["manage", verb, "--plain"]);
        assert!(settled.status.success(), "{}", stderr_of(&settled));
    }
    bundle
}

#[test]
fn legacy_superseded_record_passes_check_and_its_index_row_names_the_successor() {
    let bundle = legacy_bundle("legacy-check");

    let verdict = run_check(&bundle);

    assert!(verdict.status.success(), "{}", stdout_of(&verdict));
    let index = fs::read_to_string(bundle.join("adr/index.md")).unwrap();
    let row = index.lines().find(|l| l.contains("0001-decision-1.md"));
    assert!(row.is_some_and(|row| row.contains("0002")), "{index}");
}

#[test]
fn legacy_chain_collapses_to_the_head_with_a_lineage_line() {
    let bundle = legacy_bundle("legacy-lineage");

    let stdout = stdout_of(&cli(&bundle, &["read", "records", "--plain"]));

    assert!(stdout.contains("0002"), "{stdout}");
    assert!(!stdout.contains("0001-decision-1"), "{stdout}");
    assert!(stdout.contains("supersedes 0001"), "{stdout}");
}

#[test]
fn legacy_supersede_cycle_still_yields_its_finding() {
    let bundle = temp_bundle("write-supersede-removed", "legacy-cycle");
    write(&bundle, "index.md", "# Index\n\n- [adr](adr/index.md)\n");
    let first = adr(
        1,
        "Superseded",
        "supersedes: 0002\nsuperseded_by: 0002\n",
        "",
    );
    let second = adr(
        2,
        "Superseded",
        "supersedes: 0001\nsuperseded_by: 0001\n",
        "",
    );
    write(&bundle, "adr/0001-decision-1.md", &first);
    write(&bundle, "adr/0002-decision-2.md", &second);
    assert!(cli(&bundle, &["manage", "fmt", "--plain"]).status.success());
    common::index_bundle(&bundle);

    let output = cli(&bundle, &["check", "--json"]);

    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let kinds: Vec<&str> = json["advisories"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|advisory| advisory["kind"].as_str())
        .collect();
    assert!(kinds.contains(&"supersede-cycle"), "{json}");
}

#[test]
fn retire_status_superseded_is_refused_naming_the_deprecation() {
    let docs = two_adrs("retire-refused");
    let before = snapshot(&docs);

    let output = cli(&docs, &["write", "set", "adr/0001", "status", "Superseded"]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(&output));
    assert!(
        stderr_of(&output).contains("status Deprecated"),
        "{}",
        stderr_of(&output)
    );
    assert!(snapshot(&docs) == before, "the refused call changed a file");
}

#[test]
fn retire_deprecating_an_accepted_adr_succeeds_and_writes_the_callout() {
    let docs = two_adrs("retire-deprecate");
    let accepted = cli(&docs, &["write", "set", "adr/0001", "status", "Accepted"]);
    assert!(accepted.status.success(), "{}", stderr_of(&accepted));

    let output = cli(&docs, &["write", "set", "adr/0001", "status", "Deprecated"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    let text = fs::read_to_string(docs.join("adr/0001-old-decision.md")).unwrap();
    assert!(text.contains("status: Deprecated"), "{text}");
    assert!(text.contains("> **DEPRECATED"), "{text}");
}

#[test]
fn retire_new_instruction_and_retitle_refusal_never_name_write_supersede() {
    let docs = two_adrs("retire-messages");
    let created = cli(&docs, &["write", "new", "adr", "Third Decision", "--json"]);
    assert!(created.status.success(), "{}", stderr_of(&created));
    assert!(
        !stdout_of(&created).contains("write supersede"),
        "{}",
        stdout_of(&created)
    );

    let legacy = legacy_bundle("retire-retitle");
    let retitled = cli(&legacy, &["write", "set", "adr/0001", "title", "Renamed"]);
    assert_eq!(retitled.status.code(), Some(2), "{}", stderr_of(&retitled));
    assert!(
        !stderr_of(&retitled).contains("write supersede"),
        "{}",
        stderr_of(&retitled)
    );
}
