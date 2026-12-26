---
type: Issue
title: The HTML renderer duplicates the record reader and link graph of read records
description: Share one crate-internal reader and inbound-link graph between read records and the HTML renderer
status: closed
timestamp: 2026-11-15T21:22:33Z
---

## 0132. The HTML renderer duplicates the record reader and link graph of read records

### Scope

The reading site kept its own copy of the record reader and of the inbound-link graph that `read records` uses, because the slice that wrote it could not touch those files. In: one reader and one graph for both. Kept: every output. Out: the reserved-file test that `manage fmt` keeps for itself.

### Decision

- One reader, `typed_records_with` in `living-docs-core/src/commands/in_force.rs`, and one graph, `living-docs-core/src/link_graph.rs`, serve `read records`, `--links-to`, `--impact` and the reading site, so they never disagree on which records exist and who links whom.

### Acceptance

- A1: the reading site and `read records` share the reader and the graph, and the duplicated functions are gone. Proof: `rg -n "fn (inbound_links|key_of|is_reserved)" living-docs-core/src` names one `key_of` and one `is_reserved`.
- A2: nothing a reader sees changes. Proof: over five real bundles, the sites written before and after hold the same bytes, and 478 `--links-to` and `--impact` queries give the same answers.
- A3: the tests pass. Proof: `cargo test -p living-docs-core --lib`, and CI for the workspace.
