---
type: ADR
title: Accepted ADRs are living records edited in place, and supersede leaves the write surface while existing Superseded records stay readable
description: An Accepted ADR is edited in place when the code moves; write supersede and the MCP supersede operation are removed, a decision is retired with status Deprecated, and the 38 existing Superseded records stay valid and read.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-29T12:30:26Z
---

# 0119. Accepted ADRs are living records edited in place, and supersede leaves the write surface while existing Superseded records stay readable

## Context

[ADR 0057](0057-refocus-living-docs-on-a-decision-log-delete-bdr-cut-peripheral-verbs-and-check-advisories-and-consolidate-the-rule-corpus.md) and [ADR 0075](0075-doc-to-code-drift-is-an-advisory-skill-whose-llm-judge-runs-outside-the-binary-through-a-configurable-command.md) treat an Accepted ADR as history: it describes the code at the moment of its decision, a path it cites that later disappears is not drift, and a changed decision is a new ADR linked by `write supersede`. Field evidence says owners do not work that way. In a consumer bundle of 55 ADRs ([research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md)), the owner amended three ADRs in place when a triage found the code had moved, and only one stale ADR took the lifecycle route. After measurements over long and varied projects, the owner decided on 2026-11-29 that an ADR is edited in place and that `supersede` leaves the CLI and the MCP server ([issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), decisions A and E).

`supersede` is wide: 142 source files mention it, and 38 records carry `status: Superseded` with `superseded_by` today (15 in this repository, 23 across three consumer bundles; `grep -rl '^status: Superseded' docs`). The callout ([ADR 0058](0058-retired-records-declare-themselves-a-cli-written-callout-in-the-body-successor-bearing-index-rows-and-effective-as-the-agent-read-verb.md)), the successor in index rows ([ADR 0065](0065-mutation-verbs-leave-the-bundle-indexed-new-set-and-supersede-regenerate-the-touched-type-index-in-the-same-run.md)), lineage in `read records`, the `supersede-cycle` and `moved-source` findings ([ADR 0044](0044-moved-source-review-queue-check-emits-a-warn-level-finding-when-a-linked-record-is-superseded-or-demoted.md)) and the lifecycle table ([ADR 0104](0104-the-record-lifecycle-is-one-transition-table-that-set-status-and-supersede-consult-before-any-write.md)) all read it.

## Decision

We will treat an Accepted ADR as a living record, edited in place through `write set … section` when the code it governs moves, and remove the supersede write path while the existing Superseded data stays valid and read.

- **Living ADR.** A record in force describes the code as it is now, ADRs included. Editing an Accepted ADR's body is the normal repair for drift; git history keeps what it said before. This amends ADR 0057's and ADR 0075's "a path an ADR cites is history".
- **Write path removed.** `write supersede` leaves the CLI and the `supersede` operation leaves the MCP `write` tool. A removed verb is not aliased ([ADR 0076](0076-the-cli-groups-its-operations-under-write-read-and-manage-as-nested-subcommands-with-check-kept-top-level.md)); its usage error names the replacement.
- **Retiring a decision.** A decision that no longer holds is retired with `write set <ref> status Deprecated`; when another record replaces it, the author links the replacement in the body. `Deprecated` keeps the retired-record callout of ADR 0058 and the `moved-source` finding of ADR 0044.
- **Legacy data stays valid and read.** `Superseded` stays in every type's accepted statuses for records that already carry it, with `superseded_by` and `supersedes`. The callout, the successor in index rows, `read records` lineage and the `supersede-cycle` finding keep working for them. No verb sets `Superseded` any more; ADR 0104's lifecycle table drops the supersede transition and keeps refusing a status change on a `Superseded` record.

Rejected alternatives:

- **Keep the ADR immutable and changed only by supersede** (ADR 0057, 0075). Rejected by the owner: the field shows owners amend in place, and a log whose rule nobody follows hides drift instead of preventing it.
- **Migrate the 38 records with `manage fmt`** to `Deprecated` plus a body link, then drop the reading code. It rewrites data in four repositories and removes lineage readers rely on, for no gain to new records.
- **Remove the status and the reading too.** The 38 records would fail `check` (status outside the vocabulary) until edited by hand.

## Consequences

**Easier / gained:**
- One way to repair a drifting ADR, the same as every other living record; the gate of issue 0173 decision B can cover ADRs.
- The write surface shrinks by one verb and one MCP operation, and ADR 0104's supersede rules no longer bind new work.

**Harder / accepted trade-offs:**
- An ADR's past wording lives only in git history; a reader who wants the decision as first taken runs `git log -p` on the file.
- The reading code for `Superseded` stays for legacy records, so the 142-file footprint shrinks only on the write side.
- A script calling `write supersede` breaks with exit 2.

**Follow-ups:**
- Issue 0173 slice S8 removes the write path; slice S9 updates the drift skill (ADRs judged in anchors mode, not adherence mode).
- The skill corpus and guides that teach `supersede` are rewritten in S8.

## Verification

**Implementation impact:** `cli/src/commands/supersede.rs`, `cli/src/args/write.rs`, `cli/src/args/help.rs`, `living-docs-core/src/commands/` (supersede and the lifecycle table), the MCP `write` tool schema, `skills/living-docs/` guides and templates, `skills/living-docs-drift/`.

**Verification criteria:**
- `living-docs write supersede adr/0001 adr/0002` exits 2 and its stderr names `write set <ref> status Deprecated`; the MCP `write` tool lists no `supersede` operation.
- A bundle holding a `Superseded` record with `superseded_by` passes `check`, shows the callout and index successor, and `read records` collapses its chain as before.
- `write set <ref> status Superseded` is refused; `write set <ref> status Deprecated` on an Accepted ADR succeeds and writes the callout.
- `living-docs read guide --plain` no longer teaches `supersede` as the way to change a decision.

# References

- [Issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), decisions A and E.
- [Research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md), §3.2.
