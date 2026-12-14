//! Every MCP tool operation against its `living-docs <verb> --json` twin:
//! the same files left behind and the same JSON returned. Rows read as
//! documented on `common::parity::parse`.

mod common;

use common::parity::{assert_parity, parse};
use serde_json::json;

const WRITE: &[&str] = &[
    r#"write new adr | write new adr Queue-choice --owner alice --description Pick-a-queue --body {body} | write | {"operation":"new","type":"adr","title":"Queue-choice","owner":"alice","description":"Pick-a-queue","body":"{body}"}"#,
    r#"write new view with a kind | write new view Gears --kind component --description gears | write | {"operation":"new","type":"view","title":"Gears","kind":"component","description":"gears"}"#,
    r#"write set field | write set adr/0001 status Accepted | write | {"operation":"set","reference":"adr/0001","key":"status","value":"Accepted"}"#,
    r#"write set section | write set adr/0001 section Context --from {body} | write | {"operation":"set","reference":"adr/0001","heading":"Context","text":"{body}"}"#,
    r#"write set section dropping a child heading | write set adr/0001 section Context --from {body} | write | {"operation":"set","reference":"adr/0001","heading":"Context","text":"{body}"} | nested,fails"#,
    r#"write set unknown reference | write set adr/9999 status Accepted | write | {"operation":"set","reference":"adr/9999","key":"status","value":"Accepted"} | fails"#,
];

const READ_RECORDS: &[&str] = &[
    r#"read records | read records | read | {"operation":"records"}"#,
    r#"read records topic | read records --topic cache | read | {"operation":"records","topic":"cache"}"#,
    r#"read records full | read records --full | read | {"operation":"records","full":true}"#,
    r#"read records contract | read records --contract | read | {"operation":"records","contract":true}"#,
    r#"read records links_to | read records --links-to adr/0001 | read | {"operation":"records","links_to":"adr/0001"}"#,
    r#"read records impact | read records --impact adr/0001 | read | {"operation":"records","impact":"adr/0001"}"#,
    r#"read records cites a path no record cites | read records --cites src/nowhere.rs | read | {"operation":"records","cites":"src/nowhere.rs"}"#,
];

const READ_GUIDE: &[&str] = &[
    r#"read guide list | read guide --list | read | {"operation":"guide","list":true}"#,
    r#"read guide default skill | read guide | read | {"operation":"guide"}"#,
    r#"read guide topic | read guide adr | read | {"operation":"guide","topic":"adr"}"#,
    r#"read guide named skill | read guide living-docs-drift | read | {"operation":"guide","skill":"living-docs-drift"}"#,
    r#"read guide unknown topic | read guide no-such-topic | read | {"operation":"guide","topic":"no-such-topic"} | fails"#,
];

const MANAGE: &[&str] = &[
    r#"manage index one type | manage index adr | manage | {"operation":"index","type":"adr"} | stale,shows=adr/index.md"#,
    r#"manage index every type | manage index | manage | {"operation":"index"} | stale,shows=adr/index.md,shows=architecture/index.md"#,
    r#"manage fmt check only | manage fmt --check | manage | {"operation":"fmt","check_only":true} | noncanonical,report"#,
    r#"manage fmt writing | manage fmt | manage | {"operation":"fmt"} | noncanonical"#,
];

const CHECK: &[&str] = &[
    r#"check clean bundle | check | check | {} | canonical,shows="ok":true"#,
    r#"check unfilled slot | check | check | {} | report,shows="ok":false,shows=unfilled"#,
];

const MISSING: &[&str] = &[
    r#"read records on a missing bundle | read records | read | {"operation":"records"} | missing,untouched,shows="records":[]"#,
    r#"manage index on a missing bundle | manage index | manage | {"operation":"index"} | missing,untouched,shows="files":[]"#,
    r#"check on a missing bundle | check | check | {} | missing,fails"#,
    r#"manage fmt on a missing bundle | manage fmt | manage | {"operation":"fmt"} | missing,fails"#,
    r#"write new adr creates the bundle | write new adr First --owner o --description d | write | {"operation":"new","type":"adr","title":"First","owner":"o","description":"d"} | missing,shows=adr/0001-first.md"#,
    r#"manage fmt on a bundle root that is a file | manage fmt | manage | {"operation":"fmt"} | fileroot,fails"#,
];

#[cfg(unix)]
const WRITE_WITH_UNWRITABLE_INDEX: &[&str] = &[
    r#"write new adr keeps the record when the index refresh fails | write new adr Two --owner o --description d | write | {"operation":"new","type":"adr","title":"Two","owner":"o","description":"d"} | readonly,partial"#,
];

#[cfg(unix)]
#[test]
fn write_with_an_unwritable_index_matches_the_cli() {
    assert_parity(&parse(WRITE_WITH_UNWRITABLE_INDEX));
}

#[test]
fn write_operations_match_the_cli() {
    assert_parity(&parse(WRITE));
}

#[test]
fn read_records_match_the_cli() {
    assert_parity(&parse(READ_RECORDS));
}

#[test]
fn read_guide_matches_the_cli() {
    assert_parity(&parse(READ_GUIDE));
}

#[test]
fn manage_operations_match_the_cli() {
    assert_parity(&parse(MANAGE));
}

#[test]
fn check_operations_match_the_cli() {
    assert_parity(&parse(CHECK));
}

#[test]
fn operations_on_a_missing_bundle_match_the_cli() {
    assert_parity(&parse(MISSING));
}

fn write_retired_bundle(docs: &std::path::Path) {
    common::retired_bundle::write_bundle(docs);
    common::retired_bundle::write_linkers(docs);
}

fn cli_records(docs: &std::path::Path, flags: &[&str]) -> serde_json::Value {
    let mut command = common::living_docs();
    command.args(["--docs-dir", docs.to_str().unwrap()]);
    command.args(["read", "records", "--json"]);
    command.args(flags);
    serde_json::from_slice(&command.output().unwrap().stdout).unwrap()
}

#[test]
fn read_records_all_matches_the_cli_on_retired_records() {
    let cli_docs = common::temp_bundle("mcp-parity", "retired-cli");
    let mcp_docs = common::temp_bundle("mcp-parity", "retired-mcp");
    write_retired_bundle(&cli_docs);
    write_retired_bundle(&mcp_docs);
    let mut session = common::mcp_session::Session::start(&mcp_docs);
    session.initialize();

    for (id, (arguments, flags, (listed, withheld))) in (2u64..).zip(retired_cases()) {
        let cli = cli_records(&cli_docs, &flags);
        let mcp = session.call(id, "read", &arguments)["structuredContent"].clone();
        assert_eq!(cli, mcp, "{arguments}");
        let count = cli["records"].as_array().unwrap().len();
        assert_eq!((count, cli["withheld"].as_u64()), (listed, Some(withheld)));
    }
}

/// A live decision citing `src/a/x.rs`, one citing `src/a/z.rs` and a
/// superseded one citing `src/a/x.rs`, as (file, title, status, cited path).
const CITING: [(&str, &str, &str, &str); 3] = [
    ("adr/0001-a.md", "Alpha", "Accepted", "src/a/x.rs"),
    ("adr/0002-b.md", "Beta", "Accepted", "src/a/z.rs"),
    ("adr/0003-c.md", "Gamma", "Superseded", "src/a/x.rs"),
];

fn write_citing_bundle(docs: &std::path::Path) {
    for (file, title, status, cited) in CITING {
        let text = format!(
            "---\ntype: ADR\ntitle: {title}\ndescription: d\nstatus: {status}\n---\n\nSee `{cited}`.\n"
        );
        common::write(docs, file, &text);
    }
}

type CitingCase = (serde_json::Value, Vec<&'static str>, usize);

/// Each MCP call with the CLI flags that mean the same, and the number of
/// records the citing bundle yields for it.
fn citing_cases() -> Vec<CitingCase> {
    let call = |extra: serde_json::Value| {
        let mut call = json!({"operation": "records"});
        call.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        call
    };
    vec![
        (
            call(json!({"cites": "src/a/x.rs"})),
            vec!["--cites", "src/a/x.rs"],
            1,
        ),
        (call(json!({"cites": "src/a"})), vec!["--cites", "src/a"], 2),
        (
            call(json!({"cites": "src/a/x.rs", "all": true})),
            vec!["--cites", "src/a/x.rs", "--all"],
            2,
        ),
        (
            call(json!({"cites": "src/nowhere.rs"})),
            vec!["--cites", "src/nowhere.rs"],
            0,
        ),
    ]
}

#[test]
fn read_records_cites_matches_the_cli() {
    let cli_docs = common::temp_bundle("mcp-parity", "cites-cli");
    let mcp_docs = common::temp_bundle("mcp-parity", "cites-mcp");
    write_citing_bundle(&cli_docs);
    write_citing_bundle(&mcp_docs);
    let mut session = common::mcp_session::Session::start(&mcp_docs);
    session.initialize();

    for (id, (arguments, flags, listed)) in (2u64..).zip(citing_cases()) {
        let cli = cli_records(&cli_docs, &flags);
        let mcp = session.call(id, "read", &arguments)["structuredContent"].clone();
        assert_eq!(cli, mcp, "{arguments}");
        let count = cli["records"].as_array().unwrap().len();
        assert_eq!(count, listed, "{arguments}");
    }
}

type RetiredCase = (serde_json::Value, Vec<&'static str>, (usize, u64));

/// Each MCP call with the CLI flags that mean the same, and the listed and
/// withheld counts the retired bundle yields for it.
fn retired_cases() -> Vec<RetiredCase> {
    let links = "adr/0001";
    vec![
        (json!({"operation": "records"}), vec![], (6, 6)),
        (
            json!({"operation": "records", "all": false}),
            vec![],
            (6, 6),
        ),
        (
            json!({"operation": "records", "all": true}),
            vec!["--all"],
            (12, 0),
        ),
        (
            json!({"operation": "records", "links_to": links}),
            vec!["--links-to", links],
            (1, 6),
        ),
        (
            json!({"operation": "records", "links_to": links, "all": true}),
            vec!["--links-to", links, "--all"],
            (2, 0),
        ),
    ]
}

const SOURCES: [(&str, &str); 6] = [
    (
        "Cargo.toml",
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
    ),
    ("src/lib.rs", "pub mod check;\npub mod store;\n"),
    ("src/check.rs", "pub mod path;\nuse crate::store::open;\n"),
    ("src/check/path.rs", "pub fn p() {}\n"),
    ("src/store.rs", "pub fn open() {}\n"),
    ("assets/logo.txt", "not code\n"),
];

/// A repository holding [`SOURCES`] and a `docs` bundle.
fn imports_repository(label: &str) -> common::Scratch {
    let repo = common::Scratch::with_subdir(&format!("mcp-parity-imports-{label}"), "repo");
    for (path, text) in SOURCES {
        common::write(&repo, path, text);
    }
    common::write(&repo, "docs/index.md", "# Index\n");
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .arg(&*repo)
        .status();
    assert!(init.expect("git runs").success());
    repo
}

/// Each MCP `imports` call with the CLI arguments that mean the same, and
/// whether both fronts refuse it.
fn imports_cases() -> Vec<(serde_json::Value, Vec<&'static str>, bool)> {
    let call = |dir: &str| json!({"operation": "imports", "dir": dir});
    let mut deeper = call("src");
    deeper["depth"] = json!(2);
    let mut cases = vec![
        (call("src"), vec!["src"], false),
        (deeper, vec!["src", "--depth", "2"], false),
        (call("assets"), vec!["assets"], false),
    ];
    for dir in ["/tmp", "src/../assets", "nowhere", "src/lib.rs"] {
        cases.push((call(dir), vec![dir], true));
    }
    cases
}

#[test]
fn read_imports_matches_the_cli() {
    let cli_repo = imports_repository("cli");
    let mcp_repo = imports_repository("mcp");
    let mut session = common::mcp_session::Session::start(&mcp_repo.join("docs"));
    session.initialize();
    for (id, (arguments, flags, refused)) in (2u64..).zip(imports_cases()) {
        let mut command = common::living_docs();
        command.current_dir(&cli_repo);
        command.args(["--docs-dir", "docs", "read", "imports", "--json"]);
        let cli = command.args(&flags).output().unwrap();
        let mut mcp = session.call(id, "read", &arguments);
        assert_eq!(mcp["isError"] == json!(true), refused, "{arguments}");
        assert_eq!(!cli.status.success(), refused, "{arguments}");
        if refused {
            continue;
        }
        let cli: serde_json::Value = serde_json::from_slice(&cli.stdout).unwrap();
        let mut graph = mcp["structuredContent"].take();
        let note = graph.as_object_mut().unwrap().remove("note");
        assert_eq!(note.is_some(), cli["nodes"] == json!([]), "{arguments}");
        assert_eq!(cli, graph, "{arguments}");
    }
}
