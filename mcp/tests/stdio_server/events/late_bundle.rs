//! The watcher's lifecycle over `subscriptions/listen`: a bundle that appears
//! after the listen, and a server write into it, both reach the listener.

use super::{next_event, Event, FIRST};
use crate::common::{call, connect, is_error, message, Era, Scratch, BODY};
use rmcp::model::SubscriptionFilter;
use std::fs;

/// A filter that asks for resource list changes and subscribes to no resource.
///
/// The SDK's builder only ever sets `resourceSubscriptions` to a list it
/// renders as `[]`, which decodes as the empty list, never as the field being
/// absent. A client that wants the record set alone sends the field off, so the
/// filter is built with the builder and that one field cleared.
fn list_only_filter() -> SubscriptionFilter {
    let mut filter = SubscriptionFilter::builder()
        .resources_list_changed()
        .build();
    filter.resource_subscriptions = None;
    filter
}

/// The listener of list changes is established for a bundle that does not exist
/// yet, so it is told when a record appears in it; ADR 0111 gives the watcher
/// the bundle's existence as its only precondition, and the task re-asks for it
/// while the bundle is missing.
#[tokio::test]
async fn resource_events_lifecycle_notice_a_record_written_into_a_bundle_created_after_the_listen()
{
    let scratch = Scratch::new();
    let bundle = scratch.outside().join("late");
    let client = connect(&bundle, Era::Discover).await;
    let mut listener = client.listen(list_only_filter()).await.expect("listen");

    fs::create_dir_all(&bundle).expect("create the bundle");
    let created = call(
        &client,
        "write",
        serde_json::json!({
            "operation": "new", "type": "adr", "title": "Use postgres",
            "description": "A decision.", "owner": "Eve", "body": BODY
        }),
    )
    .await;
    assert!(
        !is_error(&created),
        "write new refused: {}",
        message(&created)
    );

    assert_eq!(
        next_event(&mut listener, FIRST + FIRST).await,
        Some(Event::ListChanged),
        "the record the server wrote into the bundle that arrived later is reported"
    );
}
