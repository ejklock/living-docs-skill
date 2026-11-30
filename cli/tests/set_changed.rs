mod common;

use common::mcp_session::Session;
use common::{living_docs, run_new, stdout_of, temp_bundle, write};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

fn issue(label: &str) -> (common::Scratch, PathBuf) {
    let docs = temp_bundle("set-changed", label);
    assert!(run_new(&docs, "issue", "T").status.success());
    let path = docs.join("issues/0001-t.md");
    (docs, path)
}

fn cli_set(docs: &Path, args: &[&str]) -> std::process::Output {
    living_docs()
        .args([
            "--docs-dir",
            docs.to_str().unwrap(),
            "--json",
            "write",
            "set",
        ])
        .args(args)
        .output()
        .unwrap()
}

fn cli_changed(docs: &Path, args: &[&str]) -> Value {
    let out = cli_set(docs, args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let answer: Value = serde_json::from_str(&stdout_of(&out)).unwrap();
    answer["changed"].clone()
}

fn cli_section(docs: &Path, text: &str) -> Value {
    write(docs, "v.txt", text);
    let from = docs.join("v.txt");
    cli_changed(
        docs,
        &[
            "0001",
            "section",
            "Decision",
            "--plain",
            "--from",
            from.to_str().unwrap(),
        ],
    )
}

fn mcp_changed(session: &mut Session, id: u64, arguments: &Value) -> Value {
    let result = session.call(id, "write", arguments);
    assert_eq!(result["isError"], json!(false), "got: {result}");
    result["structuredContent"]["changed"].clone()
}

#[test]
fn set_reports_changed_through_the_cli() {
    let (docs, path) = issue("cli");
    assert_eq!(
        cli_changed(&docs, &["issue/0001", "status", "closed"]),
        json!(true)
    );
    let after_first = fs::read(&path).unwrap();
    assert_eq!(
        cli_changed(&docs, &["issue/0001", "status", "closed"]),
        json!(false)
    );
    assert_eq!(fs::read(&path).unwrap(), after_first);
    assert_eq!(
        cli_changed(&docs, &["issue/0001", "description", "x"]),
        json!(true)
    );
}

#[test]
fn set_reports_changed_for_a_rename_and_nothing_for_a_refusal() {
    let (docs, _) = issue("rename");
    assert_eq!(
        cli_changed(&docs, &["issue/0001", "title", "Other"]),
        json!(true)
    );
    assert!(docs.join("issues/0001-other.md").exists());
    let refused = cli_set(&docs, &["issue/0001", "status", "bogus"]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(
        stdout_of(&refused).trim().is_empty(),
        "{}",
        stdout_of(&refused)
    );
}

#[test]
fn set_reports_changed_through_mcp() {
    let (docs, path) = issue("mcp");
    let mut session = Session::start(&docs);
    session.initialize();
    let retitle =
        json!({"operation": "set", "reference": "issue/0001", "key": "title", "value": "Other"});
    assert_eq!(mcp_changed(&mut session, 2, &retitle), json!(true));
    let renamed = docs.join("issues/0001-other.md");
    assert!(renamed.exists() && !path.exists());
    let set =
        json!({"operation": "set", "reference": "issue/0001", "key": "status", "value": "closed"});
    assert_eq!(mcp_changed(&mut session, 3, &set), json!(true));
    let after_first = fs::read(&renamed).unwrap();
    assert_eq!(mcp_changed(&mut session, 4, &set), json!(false));
    assert_eq!(fs::read(&renamed).unwrap(), after_first);
}

#[test]
fn section_with_current_text_reports_unchanged() {
    let (docs, path) = issue("section-cli");
    assert_eq!(cli_section(&docs, "new\n"), json!(true));
    let after_first = fs::read(&path).unwrap();
    assert_eq!(cli_section(&docs, "new\n"), json!(false));
    assert_eq!(fs::read(&path).unwrap(), after_first);
    assert_eq!(cli_section(&docs, "other\n"), json!(true));
}

#[test]
fn section_with_current_text_reports_unchanged_through_mcp() {
    let (docs, path) = issue("section-mcp");
    let mut session = Session::start(&docs);
    session.initialize();
    let set = |text: &str| json!({"operation": "set", "reference": "0001", "heading": "Decision", "text": text});
    assert_eq!(mcp_changed(&mut session, 2, &set("new\n")), json!(true));
    let after_first = fs::read(&path).unwrap();
    assert_eq!(mcp_changed(&mut session, 3, &set("new\n")), json!(false));
    assert_eq!(fs::read(&path).unwrap(), after_first);
    assert_eq!(mcp_changed(&mut session, 4, &set("other\n")), json!(true));
}

#[test]
fn set_reports_changed_in_its_help() {
    for format in ["--plain", "--json"] {
        let out = living_docs()
            .args(["write", "set", "--help", format])
            .output()
            .unwrap();
        assert!(out.status.success());
        let help = stdout_of(&out);
        assert!(
            help.contains("carries `changed`"),
            "{format} help does not describe the changed field: {help}"
        );
    }
}
