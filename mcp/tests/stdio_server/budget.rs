//! A byte budget for what the server sends at discovery: the instructions and
//! the `tools/list` result, serialised as a client receives them.

use crate::common::{connect, Era, Scratch};

const INSTRUCTIONS_CEILING: usize = 600;
const TOOLS_LIST_CEILING: usize = 6_710;

#[tokio::test]
async fn the_instructions_stay_within_their_byte_budget() {
    for era in [Era::Discover, Era::Initialize] {
        let scratch = Scratch::new();
        let client = connect(&scratch.bundle(), era).await;
        let instructions = client
            .peer_info()
            .and_then(|info| info.instructions.clone())
            .expect("instructions");
        let sent = serde_json::to_string(&instructions).expect("serialise");
        assert!(
            sent.len() <= INSTRUCTIONS_CEILING,
            "{} bytes over {INSTRUCTIONS_CEILING}",
            sent.len()
        );
    }
}

#[tokio::test]
async fn the_read_tool_description_names_the_imports_operation() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let tools = client.list_all_tools().await.expect("tools/list");
    let read = tools.iter().find(|tool| tool.name == "read").expect("read");
    let description = read.description.as_deref().expect("a description");
    assert!(description.contains("`imports`"), "{description}");
}

#[tokio::test]
async fn the_tools_list_stays_within_its_byte_budget() {
    let scratch = Scratch::new();
    let client = connect(&scratch.bundle(), Era::Initialize).await;
    let tools = client.list_all_tools().await.expect("tools/list");
    let sent = serde_json::to_string(&tools).expect("serialise");
    assert!(
        sent.len() <= TOOLS_LIST_CEILING,
        "{} bytes over {TOOLS_LIST_CEILING}",
        sent.len()
    );
}
