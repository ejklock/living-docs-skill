---
type: ADR
title: "Refocus living-docs on a decision log: delete BDR, cut peripheral verbs and check advisories, and consolidate the rule corpus"
description: "Cut living-docs back to a decision log with a gate: fold status/describe/owner into set and remove brief/next/why/scorecard/seal, delete the BDR type, drop the LEAK/DIAGRAM/DUPLICATE/word-budget/traceability/seal check passes while keeping stale-proposed and promoting unfilled placeholders to violations, and consolidate the rule corpus around materiality."
owner: Evaldo Klock
status: Accepted
timestamp: 2026-09-11T15:57:55Z
---

# 0057. Refocus living-docs on a decision log: delete BDR, cut peripheral verbs and check advisories, and consolidate the rule corpus

## Context

The tool's job is to register and trace engineering decisions without confusing agents or humans. When this was decided, its own corpus showed it doing the opposite: 56 ADRs, zero BDRs, one PRD and a constitution still in `Draft`. Consumer corpora showed the failure inverted: one shipped an `ADR (how) + BDR (behavior)` pair per change, because that is exactly what the rules instructed.

Three defects compounded:

- **The always-loaded rules taught one-record-per-layer.** `templates/claude-hard-rules.md`, the block a consumer pastes into the project guide, so it is in every context, read `constitution → PRD → ADR (how) + BDR (behavior) → issues → code` and "a PR that changes behavior without a BDR is incomplete". Every change has a structural and a behavioral face, so a compliant agent wrote both. [ADR 0052](0052-materiality-criterion-for-the-doc-trail-a-record-earns-an-adr-bdr-when-the-decision-is-expensive-to-reverse-with-advisory-inflation-signals.md) added the materiality criterion but never edited this file.
- **The taxonomy assigned the same word to several records.** ADR was "why" and "how" and "how and why"; PRD was "what and why"; BDR was "what". Two types claimed "what", three claimed "why/how". An agent could not get a stable answer to "is this a what or a how?", so it wrote both. "Contract" and "how do we know it's done" each carried three or four distinct meanings across the rules.
- **Heavy templates, a hard stop and no cheap "no".** Under a default strict mode with refusal triggers phrased as hard stops, the cheapest compliant move was to write the record. [ADR 0055](0055-semantic-refusal-triggers-become-instruments-or-advisory-diagram-and-duplicate-checks-and-no-prose-only-hard-stops.md) diagnosed this ("a hard stop with no instrument over-produces") but answered by adding instruments, not by removing the stop.

ADRs 0049 to 0056, all written in one day, layered a second vocabulary on top of the confused first one: liveness, contract/narrative, materiality signals, inflation, consumption grades, LEAK/DIAGRAM/DUPLICATE and an FTS5-ranked `effective`. They were a well-intentioned response that added surface. The irreducible job is a **decision log with a gate**.

## Decision

We will keep living-docs a decision log with a gate, in four moves.

**Verb surface.** The peripheral verbs leave the tool. `status`, `describe` and `owner` are one operation, `write set <ref> <key> <value>`. `brief`, `next`, `why`, `scorecard` and `seal` are removed; the friction `seal` added is already covered by the pre-commit gate. The top level is now `write`, `read`, `manage` and `check` ([ADR 0076](0076-the-cli-groups-its-operations-under-write-read-and-manage-as-nested-subcommands-with-check-kept-top-level.md)), plus `mcp` ([ADR 0078](0078-an-mcp-front-serves-the-bundle-over-stdio-as-write-read-manage-and-check-tools-from-the-living-docs-mcp-subcommand.md)). There is no `supersede`, `migrate` or `search` ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md), [ADR 0059](0059-cut-living-docs-to-the-authoring-core-remove-the-database-read-model-web-front-public-export-migrate-json-authoring-and-the-write-gate-hook.md)).

**Record types.** There is no **BDR** type: the name "Behavior *Decision* Record" is itself the leak, its scenarios' home is the test suite, and no consumer corpus is served by making a behavior change require one. The types kept are ADR (a decision expensive to reverse, with its rejected alternatives), Issue (the diff; it carries a cheap decision inline), Research (dated external evidence) and Constitution (the singleton). PRD stays optional, without FR-N/NFR-N traceability coupling. The `View` type stays a type but leaves the doc trail: a view is updated in place, never a record in the trail. Domain records are a further type ([ADR 0099](0099-domain-records-are-a-registry-type-in-docs-context-nested-in-folders-by-bounded-context.md)).

**`check` advisories.** The LEAK, DIAGRAM, DUPLICATE, word-budget, requirement-traceability and provenance-seal passes are removed, and so are the contract/narrative and stale-impact liveness classes. The `stale-proposed` liveness advisory stays, because it has a real oracle and caught a true positive here; [ADR 0079](0079-stale-proposed-counts-only-an-issue-that-declares-it-implements-the-adr.md) defines which issue counts for it. An unfilled `{{PLACEHOLDER}}` is a violation, not an advisory: it is a mechanical defect, not a matter of taste. The materiality *criterion* is the rule that decides whether to write a record; its *signals* (the inflation and word-budget instrumentation) do not exist. Advisories of other kinds came later ([ADR 0095](0095-a-new-check-rule-starts-as-an-advisory-and-becomes-a-violation-only-by-a-later-adr-that-counts-it-over-real-bundles.md) sets how a new rule enters).

**Rule corpus.** The rule files are consolidated around materiality, and `claude-hard-rules.md` is written around it. The one rule an agent needs: *write an ADR when a future reader would pay to rediscover this choice; otherwise put the choice in the issue; write only the body; run `check`.*

An Accepted ADR is edited in place when the code moves, so a path it cites that later disappears is drift, not history ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)).

This ADR deprecates 0008, 0035, 0045 and 0049 to 0056. They are `Deprecated`, not `Superseded`: a supersede link was one-to-one and could not express one record replacing many honestly.

## Consequences

**Easier / gained:**

- One stable answer to "what kind of record is this?", and a smaller rule corpus. With no BDR type, the tool no longer manufactures the ADR and BDR pairing it was measuring as inflation.

**Harder / accepted trade-offs:**

- Downstream corpora with BDR records are left with a type the tool does not know, and no grace window is offered. No verb creates a BDR. `check` does not fail such a record: in a typed directory such as `docs/adr/` it gets a `record-type` advisory. This churn was accepted deliberately.
- Reverting eight ADRs written in one day, and three older ones, is itself an expensive-to-reverse decision, which is why it earns this ADR. The walk-back validates the core (ADR and the gate) while pruning the periphery.

**Follow-ups:**

- A status vocabulary unified across types is not decided here: ADR, PRD, Issue and Research each have their own, and the other types have none ([ADR 0029](0029-the-status-vocabulary-is-per-doc-type-sourced-from-one-doctypespec-field-not-one-global-list-validated-against-every-template-s-own-dialect.md)).

## Verification

**Implementation impact:** `cli/src/args.rs`, `cli/src/args/sub.rs`, `cli/src/commands/` (verb wrappers), `living-docs-core/src/doc_type.rs` (no BDR row), `living-docs-core/src/check/mod.rs` (pass list), `living-docs-core/src/check/liveness.rs`, `living-docs-core/src/check/placeholder.rs`, `living-docs-core/src/commands/set.rs`, `living-docs-core/src/commands/effective.rs`, `skills/living-docs/rules/` and `skills/living-docs/templates/`.

**Verification criteria:**

- `living-docs --help` lists no `brief`, `next`, `why`, `scorecard`, `seal`, `status`, `describe` or `owner` verb.
- `living-docs write set adr/NNNN status Accepted` sets the field.
- `living-docs write new bdr "x"` exits 2 as an unsupported type.
- An unfilled `{{PLACEHOLDER}}` in a record makes `check` exit non-zero, and `check` over this repository's `docs/` passes.
