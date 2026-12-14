use crate::common::{call, connect, data, is_error, message, new_adr, Era, Scratch, BODY};
use serde_json::{json, Value};

#[tokio::test]
async fn check_reports_as_data_for_a_clean_bundle() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    new_adr(&client, "Use postgres", BODY).await;
    let result = call(&client, "check", json!({})).await;
    assert!(!is_error(&result));
    let report = data(&result);
    assert_eq!(report["ok"], true);
    assert_eq!(report["violations"], json!([]));
}

#[tokio::test]
async fn check_reports_as_data_an_unfilled_slot_without_a_tool_error() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let args = json!({"operation": "new", "type": "adr", "title": "Use postgres", "owner": "Eve"});
    call(&client, "write", args).await;
    let result = call(&client, "check", json!({})).await;
    assert_eq!(result.is_error, Some(false));
    let report = data(&result);
    assert_eq!(report["ok"], false);
    let files: Vec<&str> = report["violations"]
        .as_array()
        .expect("violations")
        .iter()
        .filter_map(|violation| violation["file"].as_str())
        .collect();
    assert!(
        files
            .iter()
            .any(|file| file.ends_with("0001-use-postgres.md")),
        "{files:?}"
    );
}

fn numbers(result: &Value) -> Vec<i64> {
    result["records"]
        .as_array()
        .expect("records")
        .iter()
        .filter_map(|record| record["number"].as_i64())
        .collect()
}

async fn records(client: &crate::common::Client, extra: Value) -> Value {
    let mut args = json!({"operation": "records"});
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let result = call(client, "read", args).await;
    assert!(!is_error(&result), "{}", message(&result));
    data(&result)
}

#[tokio::test]
async fn read_records_filters_by_topic() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    new_adr(&client, "Use postgres", BODY).await;
    new_adr(
        &client,
        "Pick a queue",
        &BODY.replace("The forces at play.", "Kafka throughput."),
    )
    .await;
    let found = records(&client, json!({"topic": "kafka"})).await;
    assert_eq!(numbers(&found), [2]);
}

#[tokio::test]
async fn read_records_withholds_a_deprecated_record() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    new_adr(&client, "Use postgres", BODY).await;
    new_adr(&client, "Use sqlite", BODY).await;
    let args = json!({"operation": "set", "reference": "adr/0001", "key": "status", "value": "Deprecated"});
    call(&client, "write", args).await;
    let found = records(&client, json!({})).await;
    assert_eq!(numbers(&found), [2]);
    assert_eq!(found["withheld"], 1);
}

#[tokio::test]
async fn read_records_links_to_returns_the_records_that_link_it() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    new_adr(&client, "Use postgres", BODY).await;
    let linking = BODY.replace(
        "We will use it.",
        "We will use it, per [the first](/adr/0001-use-postgres.md).",
    );
    new_adr(&client, "Follow up", &linking).await;
    new_adr(&client, "Unrelated", BODY).await;
    let found = records(&client, json!({"links_to": "adr/0001"})).await;
    assert_eq!(numbers(&found), [2]);
}

async fn citing_bundle(client: &crate::common::Client) {
    new_adr(client, "Use postgres", BODY).await;
    let citing = BODY.replace("We will use it.", "We will use it in `src/a/x.rs`.");
    new_adr(client, "Follow up", &citing).await;
}

#[tokio::test]
async fn read_records_cites_returns_the_citing_record_with_its_citations() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    citing_bundle(&client).await;
    let file = records(&client, json!({"cites": "src/a/x.rs"})).await;
    assert_eq!(numbers(&file), [2]);
    assert_eq!(file["records"][0]["cites"], json!(["src/a/x.rs"]));
    let directory = records(&client, json!({"cites": "src/a"})).await;
    assert_eq!(numbers(&directory), [2]);
    let nowhere = records(&client, json!({"cites": "src/b"})).await;
    assert_eq!(numbers(&nowhere), Vec::<i64>::new());
}

async fn refused(client: &crate::common::Client, extra: Value) -> String {
    let mut args = json!({"operation": "records"});
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let result = call(client, "read", args).await;
    assert!(is_error(&result), "{extra}: {result:?}");
    message(&result)
}

#[tokio::test]
async fn read_records_cites_with_a_conflicting_parameter_is_refused() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    citing_bundle(&client).await;
    for other in [
        json!({"topic": "kafka"}),
        json!({"links_to": "adr/0001"}),
        json!({"impact": "adr/0001"}),
    ] {
        let mut extra = json!({"cites": "src/a"});
        extra
            .as_object_mut()
            .unwrap()
            .extend(other.as_object().unwrap().clone());
        let text = refused(&client, extra).await;
        let name = other.as_object().unwrap().keys().next().unwrap().clone();
        assert!(text.contains("cites") && text.contains(&name), "{text}");
        assert!(text.contains("exclude"), "{text}");
    }
}

#[tokio::test]
async fn read_records_cites_carries_the_cores_reason_for_a_path_it_refuses() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    citing_bundle(&client).await;
    let cases = [
        ("/etc/hosts", "relative to the repository root"),
        ("src/../x.rs", "`..` segment"),
        ("", "empty"),
        ("src\\a", "backslash"),
    ];
    for (path, reason) in cases {
        let text = refused(&client, json!({"cites": path})).await;
        assert!(text.contains(reason), "{path:?}: {text}");
        assert!(text.contains("cites"), "{path:?}: {text}");
    }
}

#[tokio::test]
async fn read_records_cites_is_not_a_parameter_of_the_guide() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let result = call(
        &client,
        "read",
        json!({"operation": "guide", "cites": "src/a"}),
    )
    .await;
    assert!(is_error(&result), "{result:?}");
    let text = message(&result);
    assert!(
        text.contains("`cites`") && text.contains("is not a parameter of it"),
        "{text}"
    );
}
