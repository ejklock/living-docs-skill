//! A byte budget for what the server sends at discovery: the instructions and
//! the `tools/list` result, serialised as a client receives them.

use crate::common::{connect, Era, Scratch};

const INSTRUCTIONS_CEILING: usize = 600;
const TOOLS_LIST_CEILING: usize = 6_710;

/// The instructions with the served bundle's own path left off, the same
/// guidance bytes on every host: the ceiling holds what the server says, and
/// the scratch bundle's path under the host's temp directory is not part of it.
fn guidance_of(instructions: &str, bundle: &str) -> String {
    let unwrapped = format!("Bundle: {bundle}");
    instructions
        .replace(&unwrapped, "Bundle:")
        .replace(bundle, "")
}

#[tokio::test]
async fn the_instructions_stay_within_their_byte_budget() {
    for era in [Era::Discover, Era::Initialize] {
        let scratch = Scratch::new();
        let client = connect(&scratch.bundle(), era).await;
        let instructions = client
            .peer_info()
            .and_then(|info| info.instructions.clone())
            .expect("instructions");
        let guidance = guidance_of(&instructions, &scratch.bundle().display().to_string());
        let sent = serde_json::to_string(&guidance).expect("serialise");
        assert!(
            sent.len() <= INSTRUCTIONS_CEILING,
            "{guidance:?} measured without the bundle path: {} bytes over {INSTRUCTIONS_CEILING}",
            sent.len() - INSTRUCTIONS_CEILING
        );
    }
}

/// The host's real temp directory, so a ceiling that a longer path pushed past
/// fails here too instead of hiding behind a short scratch path.
#[tokio::test]
async fn the_instructions_budget_survives_the_host_temp_directory() {
    let bundle = std::env::temp_dir().join("living-docs-budget-host-bundle");
    std::fs::create_dir_all(&bundle).expect("bundle directory");
    let client = connect(&bundle, Era::Discover).await;
    let instructions = client
        .peer_info()
        .and_then(|info| info.instructions.clone())
        .expect("instructions");
    let guidance = guidance_of(&instructions, &bundle.display().to_string());
    assert!(
        !guidance.contains(&std::env::temp_dir().display().to_string()),
        "the measured guidance still names the host's temp directory: {guidance}"
    );
    let sent = serde_json::to_string(&guidance).expect("serialise");
    assert!(
        sent.len() <= INSTRUCTIONS_CEILING,
        "{} bytes over {INSTRUCTIONS_CEILING}",
        sent.len() - INSTRUCTIONS_CEILING
    );
}

/// The ceiling is a budget that holds, not a constant restating the current
/// text: guidance grown one byte past it is refused.
#[tokio::test]
async fn the_budget_refuses_guidance_beyond_the_ceiling() {
    for over in [0, 1] {
        let guidance = "x".repeat(INSTRUCTIONS_CEILING + over - 2);
        let sent = serde_json::to_string(&guidance).expect("serialise");
        let within = sent.len() <= INSTRUCTIONS_CEILING;
        assert_eq!(
            within, over == 0,
            "guidance serialised to {} bytes with {over} byte(s) past the ceiling: measured {within}",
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
