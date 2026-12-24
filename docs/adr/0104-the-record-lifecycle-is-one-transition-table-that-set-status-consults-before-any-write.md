---
type: ADR
title: The record lifecycle is one transition table that set status consults before any write
description: Set status consults one lifecycle table and refuses any status change on a superseded record; check reports a cycle of successor links.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-23T15:41:19Z
---

# 0104. The record lifecycle is one transition table that set status consults before any write

## Context

A record's status vocabulary is per doc type ([ADR 0029](0029-the-status-vocabulary-is-per-doc-type-sourced-from-one-doctypespec-field-not-one-global-list-validated-against-every-template-s-own-dialect.md)), but a vocabulary alone states no rule about which transitions are legal. An implicit lifecycle let calls exit 0 and leave the log wrong: successor links that contradict each other, a cycle in which no record is in force, and a decision dropped from the in-force view (issue 0154).

A stateful component to hold the lifecycle was rejected. Git stays the log and the CLI stays stateless ([ADR 0001](0001-living-docs-cli.md), [ADR 0059](0059-cut-living-docs-to-the-authoring-core-remove-the-database-read-model-web-front-public-export-migrate-json-authoring-and-the-write-gate-hook.md)).

No verb writes a supersede link or sets `Superseded` ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)). Records that already carry those links stay valid and are read.

## Decision

We will hold the record lifecycle's transition rule in the core (`living-docs-core/src/lifecycle.rs`), consulted by `write set status` before any file is written. A refused transition exits 2, names the rule it breaks and changes no file. The refusal of a superseded record also names the record, and its successor when `superseded_by` gives one.

- `write set <record> status <value>` is legal when the value is in the type's vocabulary and the record is not superseded. A record is superseded when its status is `Superseded` or its `superseded_by` names a successor.
- Every move inside the vocabulary stays legal, reopening included (`Deprecated → Accepted` for an ADR, `closed → open` for an issue).
- `Superseded` is never set this way.
- A superseded record refuses every status, since a new status would leave its link describing a replacement that no longer holds.
- A record that superseded another may be set to `Deprecated`: retiring a decision with no replacement is an ordinary move, so a chain may end in a retired record.
- `check` reports a cycle of `superseded_by` links, which a hand edit can still produce, as the advisory `supersede-cycle` ([ADR 0095](0095-a-new-check-rule-starts-as-an-advisory-and-becomes-a-violation-only-by-a-later-adr-that-counts-it-over-real-bundles.md)). A chain ending in a retired record is not reported.

The table is a contract: each refusal is part of its verb's exit-code behavior, and loosening or tightening a row is decided in this ADR, edited in place, before the code changes.

## Consequences

- A script that sets a status on a superseded record breaks loudly instead of writing a wrong log.
- Undoing a supersede is not a status change. It stays a hand edit of both records, followed by `manage fmt` and `manage index`, and `check` then judges it.
- The CLI never decides which decision is right. It refuses only transitions that would make the log contradict itself.

## Verification

- `cli/tests/lifecycle_refusals.rs` and `cli/tests/set_status_superseded.rs` hold the refusals and the legal moves through the binary.
- `cli/tests/check_supersede_cycle.rs` holds the `supersede-cycle` advisory.
- The exhaustive write-sequence test (`fs-store/tests/write_sequences.rs`) is the fitness function. It judges that no accepted status change targets a record that had a successor, that every supersede chain stays acyclic, and that a refused step changes no file.
