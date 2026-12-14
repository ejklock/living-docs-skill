//! The grouped tools publish one flat input schema each, and the server refuses a
//! call whose parameters do not fit its operation.

use crate::common::{call, connect, is_error, message, new_adr, Client, Era, Scratch, BODY};
use serde_json::{json, Value};
use std::fs;

const OPERATIONS: [(&str, &[&str]); 3] = [
    ("write", &["new", "set"]),
    ("read", &["records", "guide", "imports"]),
    ("manage", &["index", "fmt", "view", "export_view"]),
];

/// One operation: its tool, name, a valid call, the parameters it needs and
/// one parameter only another operation takes.
type Case = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
);

const CASES: [Case; 9] = [
    (
        "write",
        "new",
        r#"{"type":"adr","title":"T"}"#,
        &["type", "title"],
        "heading",
    ),
    (
        "write",
        "set",
        r#"{"reference":"adr/0001","key":"status","value":"accepted"}"#,
        &["reference"],
        "title",
    ),
    ("read", "records", "{}", &[], "skill"),
    ("read", "guide", "{}", &[], "full"),
    ("read", "imports", r#"{"dir":"src"}"#, &["dir"], "skill"),
    ("manage", "index", "{}", &[], "check_only"),
    ("manage", "fmt", "{}", &[], "type"),
    (
        "manage",
        "view",
        r#"{"view":"view/x","inputs":["a"],"mermaid":"graph TD"}"#,
        &["view", "inputs", "mermaid"],
        "format",
    ),
    (
        "manage",
        "export_view",
        r#"{"view":"view/x","format":"tla"}"#,
        &["view", "format"],
        "inputs",
    ),
];

fn keys(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                found.push(key.clone());
                keys(inner, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| keys(item, found)),
        _ => {}
    }
}

async fn schema_of(client: &Client, tool: &str) -> Value {
    let tools = client.list_all_tools().await.expect("tools/list");
    let tool = tools.iter().find(|t| t.name == tool).expect("tool listed");
    Value::Object((*tool.input_schema).clone())
}

#[tokio::test]
async fn the_grouped_tools_publish_a_flat_schema_without_combinators() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for (tool, operations) in OPERATIONS {
        let schema = schema_of(&client, tool).await;
        let mut found = Vec::new();
        keys(&schema, &mut found);
        for banned in ["oneOf", "anyOf", "allOf", "$ref"] {
            assert!(!found.iter().any(|k| k == banned), "{tool} uses {banned}");
        }
        assert_eq!(schema["required"], json!(["operation"]), "{tool}");
        assert_eq!(
            schema["properties"]["operation"]["enum"],
            json!(operations),
            "{tool}"
        );
        for (name, property) in schema["properties"].as_object().expect("properties") {
            let described = property["description"]
                .as_str()
                .is_some_and(|d| !d.is_empty());
            assert!(
                name == "operation" || described,
                "{tool}.{name} has no description"
            );
        }
    }
}

async fn refusal(client: &Client, tool: &'static str, arguments: Value) -> String {
    let result = call(client, tool, arguments).await;
    assert!(is_error(&result), "expected a refusal, got {result:?}");
    message(&result)
}

fn call_of(operation: &str, valid: &str, extra: Option<&str>) -> Value {
    let mut call: Value = serde_json::from_str(valid).expect("valid json");
    call["operation"] = json!(operation);
    if let Some(extra) = extra {
        call[extra] = match extra {
            "full" | "check_only" => json!(true),
            "inputs" => json!(["a"]),
            "format" => json!("tla"),
            _ => json!("x"),
        };
    }
    call
}

#[tokio::test]
async fn a_call_missing_a_needed_parameter_is_refused_with_an_example() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for (tool, operation, valid, required, _) in CASES {
        for missing in required {
            let mut call = call_of(operation, valid, None);
            call.as_object_mut().expect("object").remove(*missing);
            let text = refusal(&client, tool, call).await;
            let named = text.contains(operation) && text.contains(&format!("`{missing}`"));
            assert!(named, "{tool} {operation} without {missing}: {text}");
            assert!(text.contains("Example call"), "{tool} {operation}: {text}");
            assert!(
                text.contains(&format!("\"operation\":\"{operation}\"")),
                "{text}"
            );
        }
    }
}

#[tokio::test]
async fn a_call_carrying_another_operations_parameter_is_refused_with_an_example() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for (tool, operation, valid, _, foreign) in CASES {
        let text = refusal(&client, tool, call_of(operation, valid, Some(foreign))).await;
        let named = text.contains(operation) && text.contains(&format!("`{foreign}`"));
        assert!(named, "{tool} {operation} with {foreign}: {text}");
        assert!(text.contains("Example call"), "{tool} {operation}: {text}");
    }
}

#[tokio::test]
async fn an_unknown_key_or_operation_is_refused() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let text = refusal(
        &client,
        "manage",
        json!({"operation": "fmt", "bogus": true}),
    )
    .await;
    assert!(text.contains("bogus"), "{text}");
    let text = refusal(&client, "write", json!({"operation": "erase"})).await;
    for valid in ["new", "set"] {
        assert!(text.contains(valid), "{text}");
    }
}

/// The optional parameters of each operation.
const OPTIONAL: [(&str, &str, &[&str]); 9] = [
    (
        "write",
        "new",
        &["description", "kind", "owner", "body", "dir"],
    ),
    ("write", "set", &["key", "value", "heading", "text"]),
    (
        "read",
        "records",
        &[
            "topic", "full", "contract", "all", "links_to", "impact", "cites",
        ],
    ),
    ("read", "guide", &["skill", "topic", "list"]),
    ("read", "imports", &["depth"]),
    ("manage", "index", &["type"]),
    ("manage", "fmt", &["check_only"]),
    ("manage", "view", &["command"]),
    ("manage", "export_view", &[]),
];

const FLAT_STATE: &str = "stateDiagram-v2\n[*] --> pending\npending --> paid: pay\npaid --> [*]\n";

/// A bundle holding two ADRs, a plain architecture view and a flat state view.
async fn seeded() -> (Scratch, Client) {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    new_adr(&client, "Use postgres", BODY).await;
    new_adr(&client, "Use redis", BODY).await;
    let dir = scratch.bundle().join("architecture");
    fs::create_dir_all(&dir).expect("architecture dir");
    let views = [
        ("overview", "component", "graph TD\nA --> B\n"),
        ("order-lifecycle", "state", FLAT_STATE),
    ];
    for (slug, kind, fence) in views {
        let record = format!(
            "---\ntype: Architecture View\ntitle: {slug}\ndescription: A view.\nkind: {kind}\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# {slug}\n\n```mermaid\n{fence}```\n\n## Drift instrument\n\nDrift caught by: the check.\n"
        );
        fs::write(dir.join(format!("{slug}.md")), record).expect("view record");
    }
    fs::create_dir_all(scratch.bundle().join("src")).expect("src dir");
    fs::write(scratch.bundle().join("src/main.rs"), "fn main() {}\n").expect("input file");
    scratch.init_repo(&[]);
    scratch.commit_all("2020-01-02T05:04:05+0200");
    (scratch, client)
}

fn sample(name: &str) -> Value {
    match name {
        "full" | "contract" | "all" | "list" | "check_only" => json!(true),
        "depth" => json!(2),
        _ => json!("x"),
    }
}

#[tokio::test]
async fn every_operations_example_call_succeeds_as_given() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for (tool, operation, valid, _, foreign) in CASES {
        let text = refusal(&client, tool, call_of(operation, valid, Some(foreign))).await;
        let example = text
            .split("Example call: ")
            .nth(1)
            .expect("an example call");
        let example: Value = serde_json::from_str(example).expect("the example is JSON");
        let (_seeded, client) = seeded().await;
        let result = call(&client, tool, example.clone()).await;
        assert!(
            !is_error(&result),
            "{tool} {operation} example {example}: {}",
            message(&result)
        );
    }
}

#[tokio::test]
async fn the_read_schema_describes_what_cites_lists() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let schema = schema_of(&client, "read").await;
    let description = schema["properties"]["cites"]["description"]
        .as_str()
        .expect("cites is published with a description");
    assert!(description.starts_with("`records`:"), "{description}");
    assert!(description.contains("cite"), "{description}");
    assert!(description.contains("below"), "{description}");
}

#[tokio::test]
async fn every_operation_accepts_each_of_its_own_optional_parameters() {
    let (_scratch, client) = seeded().await;
    for (tool, operation, optional) in OPTIONAL {
        let (_, _, valid, _, _) = CASES.iter().find(|c| c.1 == operation).expect("case");
        for name in optional {
            let mut args = call_of(operation, valid, None);
            args[*name] = sample(name);
            let text = message(&call(&client, tool, args).await);
            assert!(
                !text.contains("is not a parameter of it"),
                "{tool} {operation} {name}: {text}"
            );
        }
    }
}
