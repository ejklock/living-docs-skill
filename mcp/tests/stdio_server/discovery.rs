use crate::common::{call, connect, data, is_error, message, Era, Scratch};
use rmcp::model::ProtocolVersion;
use serde_json::{json, Value};

fn operations(schema: &Value) -> Vec<String> {
    schema
        .pointer("/properties/operation/enum")
        .and_then(Value::as_array)
        .map(|names| {
            names
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test]
async fn lists_the_four_tools_in_a_fixed_order_with_their_operations() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    for _ in 0..2 {
        let tools = client.list_all_tools().await.expect("tools/list");
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        assert_eq!(names, ["write", "read", "manage", "check"]);
        let schema = |name: &str| {
            let tool = tools.iter().find(|tool| tool.name == name).expect("tool");
            Value::Object((*tool.input_schema).clone())
        };
        assert_eq!(operations(&schema("write")), ["new", "set"]);
        assert_eq!(operations(&schema("read")), ["records", "guide", "imports"]);
        assert_eq!(
            operations(&schema("manage")),
            ["index", "fmt", "view", "export_view"]
        );
        assert!(schema("check").is_object());
    }
}

async fn instructions_of(scratch: &Scratch, era: Era) -> String {
    let client = connect(&scratch.bundle(), era).await;
    client
        .peer_info()
        .expect("handshake result retained")
        .instructions
        .clone()
        .expect("instructions")
}

async fn guide_text() -> String {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let result = call(&client, "read", json!({"operation": "guide"})).await;
    data(&result)["content"]
        .as_str()
        .expect("guide content")
        .to_string()
}

#[tokio::test]
async fn protocol_eras_discover_carries_the_category_and_one_clause_per_tool() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Discover).await;
    let info = client.peer_info().expect("discover result retained");
    assert_eq!(info.protocol_version, ProtocolVersion::V_2026_07_28);
    let text = instructions_of(&scratch, Era::Discover).await;
    let instructions = text.to_lowercase();
    assert!(
        instructions.starts_with("living-docs decision log"),
        "{text}"
    );
    for word in ["adr", "issues", "research", "constitution", "architecture"] {
        assert!(instructions.contains(word), "no {word} in: {text}");
    }
    for tool in ["write", "read", "manage", "check"] {
        let clause = format!("- `{tool}`:");
        assert_eq!(instructions.matches(&clause).count(), 1, "{text}");
    }
    assert!(instructions.contains("`guide`"), "{text}");
    assert!(instructions.contains(&scratch.bundle().display().to_string().to_lowercase()));
    let length = text.chars().count();
    assert!(length <= 700, "{length} chars: {text}");
    assert_eq!(text, instructions_of(&scratch, Era::Initialize).await);
}

#[tokio::test]
async fn protocol_eras_initialize_handshake_still_lists_tools() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let info = client.peer_info().expect("initialize result retained");
    assert_eq!(info.protocol_version, ProtocolVersion::V_2025_11_25);
    assert_eq!(client.list_all_tools().await.expect("tools/list").len(), 4);
}

#[tokio::test]
async fn guide_teaches_recording_a_mid_work_choice_in_the_active_issue_decision_section() {
    let guide = guide_text().await.to_lowercase();
    for phrase in [
        "active issue's decision section",
        "operation `set`",
        "heading `decision`",
        "keep the bullets that still hold, rewrite or drop a bullet the new choice replaces, then add the new one",
        "only when a future reader would pay to rediscover",
    ] {
        assert!(guide.contains(phrase), "no {phrase} in the guide");
    }
    assert!(!guide.contains("plus the new one"));
    assert!(!guide.contains("write an adr for every"));
}

#[tokio::test]
async fn guide_teaches_recording_a_mid_work_decision_and_the_adr_materiality_test() {
    let guide = guide_text().await.to_lowercase();
    for phrase in [
        "mid-work choice",
        "decision section",
        "`write` with operation `set`",
        "expensive to reverse",
        "adr",
        "read before deciding",
    ] {
        assert!(guide.contains(phrase), "no {phrase} in the guide");
    }
}

#[tokio::test]
async fn instructions_say_a_missing_bundle_is_created_by_write_new() {
    let scratch = Scratch::new();
    let instructions = instructions_of(&scratch, Era::Discover).await;
    assert!(
        instructions.contains("`new` creates a missing bundle"),
        "{instructions}"
    );
}

#[tokio::test]
async fn the_guide_teaches_the_trigger_of_each_optional_record_type_as_a_paragraph() {
    let sentence = "Optional record types have triggers: an architecture change earns a `view`, a domain term or business rule a `domain` record, external evidence behind a choice a `research` note, and scope and non-negotiables the `constitution`; `check` advises when one is missing.";
    let guide = guide_text().await;
    assert!(
        guide.split("\n\n").any(|paragraph| paragraph == sentence),
        "no paragraph {sentence} in the guide"
    );
}

#[tokio::test]
async fn the_manage_description_is_short_and_names_each_operation_once() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let tools = client.list_all_tools().await.expect("tools/list");
    let tool = tools
        .iter()
        .find(|tool| tool.name == "manage")
        .expect("manage");
    let description = tool.description.clone().expect("description");
    assert!(description.chars().count() <= 300, "{description}");
    for operation in ["index", "fmt", "view", "export_view"] {
        let named = format!("`{operation}`");
        assert_eq!(description.matches(&named).count(), 1, "{description}");
    }
}

#[tokio::test]
async fn an_export_view_refusal_names_the_reason_and_gives_a_correct_example_call() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let args = json!({"operation": "export_view", "view": "architecture/missing", "format": "tla"});
    let result = call(&client, "manage", args).await;
    assert!(is_error(&result), "{result:?}");
    let text = message(&result);
    assert!(text.contains("no record found"), "{text}");
    let (_, example) = text.split_once("Example call: ").expect(&text);
    let sent: Value = serde_json::from_str(example.trim()).expect(&text);
    assert_eq!(
        sent,
        json!({"operation": "export_view", "view": "architecture/<state-view>", "format": "tla"})
    );
}
