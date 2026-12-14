//! The `imports` operation of the `read` tool, over a fixture repository that
//! is the served bundle's own directory.

use crate::common::{call, connect, data, is_error, message, snapshot, Client, Era, Scratch};
use serde_json::{json, Value};
use std::fs;

const SOURCES: [(&str, &str); 6] = [
    (
        "Cargo.toml",
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    ("src/lib.rs", "pub mod check;\npub mod store;\n"),
    (
        "src/check.rs",
        "pub mod path;\nuse crate::store::open;\npub fn run() { open(); }\n",
    ),
    ("src/check/path.rs", "pub fn p() {}\n"),
    ("src/store.rs", "pub mod engine;\npub fn open() {}\n"),
    ("assets/logo.txt", "not code\n"),
];

const DEPTH_ONE: &str = "graph TD\n  check\n  lib\n  store\n  check --> store\n";

const VIEW: &str = "---\ntype: Architecture View\ntitle: Modules\ndescription: The modules.\nkind: component\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# Modules\n\nProse before.\n\n## Drift instrument\n\nDrift caught by: the stamp.\n";

fn repository() -> Scratch {
    let scratch = Scratch::new();
    scratch.init_repo(&[]);
    let bundle = scratch.bundle();
    for (path, text) in SOURCES {
        let file = bundle.join(path);
        fs::create_dir_all(file.parent().expect("a parent")).expect("source dir");
        fs::write(file, text).expect("source file");
    }
    scratch
}

async fn imports(client: &Client, extra: Value) -> Value {
    let mut args = json!({"operation": "imports"});
    args.as_object_mut()
        .expect("object")
        .extend(extra.as_object().expect("object").clone());
    let result = call(client, "read", args).await;
    assert!(!is_error(&result), "{}", message(&result));
    data(&result)
}

async fn refused(client: &Client, args: Value) -> String {
    let result = call(client, "read", args.clone()).await;
    assert!(is_error(&result), "{args}: {result:?}");
    message(&result)
}

#[tokio::test]
async fn imports_answers_the_graph_of_a_directory_at_depth_one_by_default() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let answer = imports(&client, json!({"dir": "src"})).await;
    let expected = json!({
        "root": "src",
        "depth": 1,
        "nodes": ["check", "lib", "store"],
        "edges": [{"from": "check", "to": "store"}],
        "mermaid": DEPTH_ONE,
    });
    assert_eq!(answer, expected);
}

#[tokio::test]
async fn imports_groups_the_nodes_to_the_depth_given() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let answer = imports(&client, json!({"dir": "./src/", "depth": 2})).await;
    assert_eq!(answer["depth"], 2);
    assert_eq!(
        answer["nodes"],
        json!(["check", "check/path", "lib", "store"])
    );
}

#[tokio::test]
async fn imports_without_a_dir_is_refused_with_the_operation_the_parameter_and_an_example() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let text = refused(&client, json!({"operation": "imports"})).await;
    assert!(text.contains("read imports"), "{text}");
    assert!(text.contains("missing `dir`"), "{text}");
    assert!(
        text.contains(r#"Example call: {"operation":"imports","dir":"src"}"#),
        "{text}"
    );
}

#[tokio::test]
async fn imports_refuses_a_depth_of_zero_with_the_cores_reason() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let args = json!({"operation": "imports", "dir": "src", "depth": 0});
    let text = refused(&client, args).await;
    assert!(text.contains("depth must be at least 1"), "{text}");
}

#[tokio::test]
async fn imports_refuses_a_directory_the_core_or_the_repository_refuses() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for dir in ["/tmp", "src/../assets", "nowhere", "src/lib.rs"] {
        let args = json!({"operation": "imports", "dir": dir});
        let text = refused(&client, args).await;
        assert!(text.contains("DIR"), "{dir}: {text}");
    }
}

#[tokio::test]
async fn imports_parameters_are_refused_on_records_and_guide_before_any_effect() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let before = snapshot(&scratch.bundle());
    for (operation, name, value) in [
        ("records", "dir", json!("src")),
        ("records", "depth", json!(1)),
        ("guide", "dir", json!("src")),
        ("guide", "depth", json!(1)),
    ] {
        let args = json!({"operation": operation, name: value});
        let text = refused(&client, args).await;
        let named = text.contains(&format!("`{name}`")) && text.contains("is not a parameter");
        assert!(named, "{operation} {name}: {text}");
    }
    assert_eq!(snapshot(&scratch.bundle()), before);
}

#[tokio::test]
async fn records_and_guide_parameters_are_refused_on_imports() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for (name, value) in [
        ("topic", json!("x")),
        ("full", json!(true)),
        ("cites", json!("src")),
        ("skill", json!("living-docs")),
        ("list", json!(true)),
    ] {
        let args = json!({"operation": "imports", "dir": "src", name: value});
        let text = refused(&client, args).await;
        let named = text.contains(&format!("`{name}`")) && text.contains("is not a parameter");
        assert!(named, "{name}: {text}");
    }
}

#[tokio::test]
async fn imports_of_a_directory_with_no_parsed_file_answers_an_empty_graph_with_a_note() {
    let scratch = repository();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let answer = imports(&client, json!({"dir": "assets"})).await;
    assert_eq!(answer["nodes"], json!([]));
    assert_eq!(answer["edges"], json!([]));
    assert_eq!(answer["mermaid"], "graph TD\n");
    let note = answer["note"].as_str().expect("a note");
    assert!(note.contains("`assets`"), "{note}");
}

#[tokio::test]
async fn imports_mermaid_spliced_by_manage_view_leaves_a_bundle_check_accepts() {
    let scratch = repository();
    let bundle = scratch.bundle();
    fs::create_dir_all(bundle.join("architecture")).expect("architecture dir");
    fs::write(bundle.join("architecture/modules.md"), VIEW).expect("view record");
    fs::write(
        bundle.join("index.md"),
        "# Index\n\n- [architecture](architecture/index.md)\n",
    )
    .expect("root index");
    let client = connect(&bundle, Era::Initialize).await;
    call(&client, "manage", json!({"operation": "index"})).await;
    let graph = imports(&client, json!({"dir": "src", "depth": 2})).await;
    let splice = json!({
        "operation": "view",
        "view": "view/modules",
        "inputs": ["src/**/*.rs"],
        "command": "living-docs read imports src --depth 2 --plain",
        "mermaid": graph["mermaid"],
    });
    let spliced = call(&client, "manage", splice).await;
    assert!(!is_error(&spliced), "{}", message(&spliced));
    let report = data(&call(&client, "check", json!({})).await);
    assert_eq!(report["violations"], json!([]), "{report}");
}
