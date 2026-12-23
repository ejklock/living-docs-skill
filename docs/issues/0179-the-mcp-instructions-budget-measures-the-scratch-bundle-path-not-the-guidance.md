---
type: Issue
title: The MCP instructions budget measures the scratch bundle path, not the guidance
description: The byte budget for the MCP server's discovery instructions serialises the text with the bundle path embedded, so the same server passes on one machine and fails on another whose temp directory is longer.
status: closed
timestamp: 2026-12-10T01:03:29Z
---

## 0179. The MCP instructions budget measures the scratch bundle path, not the guidance

Two MCP defects a host outside the CI container exposes, both at the discovery and event surface of the front.

The first is the byte budget. The server embeds the bundle root in its discovery instructions (`Bundle: <docs_dir>`) and `mcp/tests/stdio_server/budget.rs` serialises the whole string against a fixed 600-byte ceiling. The test scratch bundle lives under the operating system's temp directory, so the measured length carries the host's `$TMPDIR` and pid: on a host with a long temp directory the test fails (`613 bytes over 600` under macOS `/var/folders/…`), on a short one it passes, with the guidance text byte for byte the same.

The second is the listener lifecycle. For a bundle directory that does not exist yet, the watcher is never attached, and a listener whose filter asks for `resourcesListChanged` without naming a resource is refused registration. So a client whose acknowledgement carries `resourcesListChanged: true` hears nothing when the bundle appears, nor when the server itself writes a record into it: the task that would have noticed has no watcher and no wake that would make it re-check, and the write's wake has no task to reach.

### Scope

In: the MCP server's discovery-instructions byte budget and how the text it measures is kept free of the host's temp path; and the resource-change listener's lifecycle over `subscriptions/listen`, so a bundle that appears after the listen and a server write into it both reach the listener. Out: the instructions wording, which `discovery.rs` pins; the `tools/list` ceiling, which measures a path-free payload; ADR 0111's rule that the watcher does not run without a subscriber, and its rejection of polling the bundle as the event source.

### Decision

- The ceiling holds the guidance a client reads, measured the same way on every host: the instructions with the bundle root left off, because what the ceiling guards is what the server says, not where the bundle sits. Not taken: raising the number (wrong again on any host with a different temp path, and it loosens the budget silently by whatever the path grows); shrinking the scratch path (a fixture shape that fits one machine's temp directory only).
- The bundle path stays in the instructions and stays asserted in `discovery.rs`, so a client still learns which bundle it is talking to.
- A filter that asks for `resourcesListChanged` and names no resource registers as a listener of list changes. `rmcp` renders any built filter with `resourceSubscriptions: []`, so an empty list is a client asking for the record set alone, never a client asking for nothing. Not taken: requiring a URI to name first (the record cannot be read before the bundle exists, which [ADR 0109](../adr/0109-living-docs-mcp-starts-without-a-bundle-and-resolves-it-per-tool-call.md) says the server must survive).
- While the task holds no watcher it asks for one once a second, and stops asking the moment it holds one; it never rebuilds a watcher it already has, so a bundle that vanishes mid-session keeps the watch on the inode it attached to. Not taken: a second poll loop that always runs (a second event source working when nothing changes, against the rejected alternative in [ADR 0111](../adr/0111-records-are-mcp-resources-and-change-events-reach-subscribers-from-server-writes-and-a-bundle-file-watcher.md)); the wake-only re-check (nothing wakes a task whose watcher never attached, which is how this was missed).
- Delivery still rides the server's next answer to that client: `rmcp` 3.12 sends a listen notification only after a response or a request has crossed the connection, so a bundle a person creates by hand reaches the listener at its next call rather than on its own. Changes: A2.

### Acceptance

- A1 — The discovery-instructions budget passes with the guidance wording unchanged on a host whose temp directory is long, and refuses guidance grown past the ceiling. Proof: `cargo test -p living-docs-mcp --test stdio_server budget` on this host's `/var/folders/…` temp directory (4 green; it failed `613 bytes over 600` before) and with `TMPDIR=/tmp`.
- A2 — A listener of record-list changes established on a bundle directory that does not exist yet is notified, at the server's next answer to it, of a record the server writes into the bundle that appeared in between. Proof: `cargo test -p living-docs-mcp --test stdio_server events::late_bundle`, red before the fix (`left: None`, `right: Some(ListChanged)`).
- A3 — A listener that names record URIs, and a `resources/subscribe` subscriber on the older revision, still get exactly the events they asked for and nothing else. Proof: `cargo test -p living-docs-mcp --test stdio_server events:: legacy_subscriptions -- --test-threads=1` (16 and 8 green).

