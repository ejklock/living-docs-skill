use crate::common::{call, connect, is_error, message, Era, Scratch};
use serde_json::json;

async fn replace_constitution_section(reference: &str) {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let made = json!({"operation": "new", "type": "constitution", "title": "Rules"});
    assert!(!is_error(&call(&client, "write", made).await));
    let text = scratch.read("constitution.md");
    let heading = text
        .lines()
        .find_map(|line| line.strip_prefix("## "))
        .unwrap()
        .to_string();
    let args = json!({
        "operation": "set", "reference": reference,
        "heading": heading, "text": "Fresh rule text."
    });
    let applied = call(&client, "write", args).await;
    assert!(!is_error(&applied), "{}", message(&applied));
    assert!(scratch.read("constitution.md").contains("Fresh rule text."));
}

#[tokio::test]
async fn write_then_check_set_section_addresses_the_constitution_by_token() {
    replace_constitution_section("constitution").await;
}

#[tokio::test]
async fn write_then_check_set_section_addresses_the_constitution_by_file_name() {
    replace_constitution_section("constitution.md").await;
}
