---
type: Issue
title: Stop doc drift that a consumer bundle accumulated without a failing gate
description: Analyse research 0007 (drift a consumer bundle accumulated with zero check violations) and decide, per drift class and per tooling defect, how living-docs prevents or surfaces it.
status: open
timestamp: 2026-11-29T11:32:21Z
---

## 0173. Stop doc drift that a consumer bundle accumulated without a failing gate

## Stop doc drift that a consumer bundle accumulated without a failing gate

A consumer bundle (corpus A, about 390 records, pre-commit on `living-docs check`) accumulated drift for weeks while every commit passed with zero violations: stale cited paths and anchors (advisories only), ADR and closed-issue text that the code contradicts (invisible to `check`), architecture views and reference docs that a code change made false, and a drift-judge run whose scope missed every ADR and issue. Repairing it met seven `write set` and `check` defects. The evidence, with reproductions and the full advisory list, is [research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md).

### Scope

In: analysing the findings of research 0007 and proposing, as decisions in this issue, how living-docs prevents or surfaces each drift class (mechanical, ADR meaning, closed-issue meaning, views and reference docs) and fixes the defects D2 to D7. D1 is issue 0172. Out: repairing the consumer bundle (done in that repository).

### Decision

- Opened at the request of the consumer's owner on 2026-11-29, with research 0007 as input. The analysis and the proposed solutions are this issue's work; no solution is chosen yet.
- The owner, 2026-11-29: the design includes a port for a curator engine, an engine that helps keep records current (any implementation, not yet chosen). The advisor judged this issue and proposed a design (verdict changes_requested); its findings feed the decisions below.
- A. How an Accepted ADR changes when the code diverges — the owner, 2026-11-29: the ADR is edited in place. Not taken: text untouched with supersede, Deprecated or an "amends N" ADR (the advisor's and the session's recommendation; ADR 0057 and 0075 hold that a cited path is history); an `amended_by` key with a callout. Needs an ADR that amends 0057 and 0075 and states what `supersede` is still for.
- B. What gates — the owner, 2026-11-29: promote by kind through ADRs under ADR 0095: `anchor-missing` becomes a violation; `path-missing` becomes a violation in views, domain records and the constitution. Not taken: every finding stays an advisory; a per-kind switch (rejected at ADR 0095). Under A, whether `path-missing` also gates ADRs is reopened (the advisor proposed to stop advising there).
- C. Reverse index from a code path to the records that cite it — the owner, 2026-11-29: a `cited-path-changed` advisory, built only if the probe of the consumer bundle (slice S1) shows a true positive. Not taken: stamped globs on view regions only; declared `covers:` globs (rejected at ADR 0096).
- D. Curator engine — the owner, 2026-11-29: the engine is a port whose implementation is open: it may be deterministic, and it may be replaced by another LLM, a deep-learning model or anything else, to be defined. The contract must not assume an LLM. Not taken as framed: the verdict only (ADR 0075 today); schema v2 beside the drift skill as the only home; a trait in core with a `curate` verb; `read curation` and `write apply` operations. Where the port lives follows from this answer and is still open.
- E. `supersede` — the owner, 2026-11-29: after measurements over long and varied projects, the owner decided to remove `supersede` from the CLI (`write supersede`) and from the MCP `write` tool, following decision A (an ADR is edited in place). An ADR records the removal before any code and states what happens to the existing `superseded_by` links, the retired-record callout (ADR 0058), the index lineage (ADR 0065) and `read records` lineage collapse. Not taken: keeping `supersede` as the way an ADR changes.
- D, refined — the owner, 2026-11-29: the curator port gets at least two adapters, one backed by an LLM and one deterministic. Whether a useful deterministic adapter is possible is researched first (algorithms, papers, ready packages that could become part of it), then the advisor designs the port with that evidence.
- Where the curator engine is built — the owner, 2026-11-29: its research, prototype and measurements live in the owner's private engine workspace, outside this repository, under the boundary of 2026-11-28 (this repository ships only deterministic features, and an engine reaches it as a finished artefact once a measurement justifies it and an ADR records it). This issue keeps the gates (B, C) and the removal of `supersede` (E). The port contract is designed and recorded in the engine workspace (owner, 2026-11-29); this repository records its own contract ADR only when it receives an adapter as a finished artefact. Not taken: a separate private repository for the curator; building the engine here.
- S1 probe, 2026-11-29 (read-only, corpus A): decision C has its true positive. An architecture view cited, inside its open-points section, a source file by a path relative to its package root; a later refactor commit changed that file and made the section false. The probe evidence (record, line, commit) is kept in the owner's private engine workspace. The citation is relative to a package root, so the advisory matches a cited path to a changed path by suffix; an exact match from the repository root would miss it.
- S1 probe, judge scope: the 2026-11-26 drift report ran over `/tmp/tmp.m2sPXmJXL5/docs` (its header, `.living-docs/drift/2026-11-26-drift-report.md:6`), a temporary copy, not the repository's bundle; the driver lists ADRs and issues (`drift.sh:157,171-179`). Inference: the copy held only the 9 judged records; the temporary directory is gone, so this is not verifiable.
- Defects routed, 2026-11-29: D2 and D3 joined issue 0172 (both reproduced on 0.37.0); D4 is issue 0174 (an advisory under ADR 0095); D5 and D6 are issue 0175; D7 is issue 0176. A3's stale texts live in se-configs (`hooks/record-decision.sh:136,139`, `hooks/clean-merged-worktrees.sh:299`, an installed `.living-docs/hooks/session-context.sh:37`); this repository adds a hint on a removed top-level verb and a note when an installed hook differs from the embedded one.
- E, legacy data — the owner, 2026-11-29: the write path leaves (`write supersede` and the MCP `supersede` operation); a decision is retired with `write set … status Deprecated`. The 38 existing `Superseded` records (15 here, 23 across three consumer bundles) stay valid and read: the status, `superseded_by`, the callout, index and read lineage and `supersede-cycle` keep working for them. Not taken: migrating them with `manage fmt` to `Deprecated` plus a body link; removing the status and the reading too.
- B, `path-missing` on ADRs — the owner, 2026-11-29: `anchor-missing` becomes a violation now; `path-missing` becomes a violation on every live record, ADRs included, once it adopts the DOCER rule (the path existed when the record was last edited and is gone now), which separates drift from patterns, planned paths and generated files. Not taken: gating views, domain records and the constitution only; gating every live record now with no filter (24 findings in the consumer, about half noise).
- Wave 1 integrated on task/ek-0173-doc-drift, uncommitted (2026-11-29): issues 0172 and 0175, slices S9 and S10. S10 counts an installed `.githooks/pre-commit` as living-docs' own only when it contains `living-docs` and `doc-gate` (every release from v0.8.0 to v0.37.0 does), so a hand-written hook is never reported stale. Proof: `cargo test --workspace --no-fail-fast` 2457 passed (outside the sandbox; `check_changed_views` fails only inside it, on unmodified code too), `make test-drift-skill`, `se-gates check` pass.

### Acceptance

- A1 — Each drift class of research 0007 §Findings has a decision here: prevented by a gate, surfaced by a tool on a named cadence, or accepted, with its reason.
- A2 — Each defect D2 to D7 is fixed or has its own issue.
- A3 — The instruction texts that agents receive name the real verbs (`living-docs write set`, not `living-docs set`).

### Plan

- S1: probe the consumer bundle for a cited-path-changed true positive and the judge's scope | files: none (read-only) | after: none — done, see Decision.
- S2: ADR removing `supersede` from the CLI and MCP and stating what replaces its links, callout, index lineage and read lineage (decisions A, E) | files: `docs/adr/` | after: none — drafted as ADR 0119, Proposed.
- S3: ADR promoting `anchor-missing`, and `path-missing` on live records, to violations under ADR 0095 (decision B) | files: `docs/adr/` | after: S1 — drafted as ADR 0120, Proposed.
- S4: ADR for the `cited-path-changed` advisory with suffix matching (decision C) | files: `docs/adr/` | after: S1 — drafted as ADR 0121, Proposed.
- S5: `anchor-missing` is a violation | files: `living-docs-core/src/check/`, `cli/src/args/help.rs`, tests | after: S3
- S6: `path-missing` adopts the DOCER rule (the path existed at the record's last edit, from git history) and gates every live record, ADRs included | files: `living-docs-core/src/check/`, tests | after: S3
- S7: `cited-path-changed` advisory fed by `--changed-inputs-from` and the pre-commit hook | files: `living-docs-core/src/check/`, `skills/living-docs/hooks/pre-commit`, `cli/src/args/help.rs`, tests | after: S4
- S8: remove `write supersede` and the MCP `supersede` operation as S2 decides, including the `write new` instruction text that names `write supersede` | files: `cli/src/`, `living-docs-core/src/commands/`, `mcp/`, skills and guides, tests | after: S2
- S9: drift skill: adherence mode stops answering `no_drift` when every cited path moved (`drift.sh:287`, `prompt.md:30`), a `--records` scope, and ADRs judged as living records under A | files: `skills/living-docs-drift/` | after: S2
- S10: a hint on a removed top-level verb (`living-docs set` → `living-docs write set`) and a note under `check --advisories` when an installed hook differs from the embedded one | files: `cli/src/args/`, `cli/src/commands/check.rs`, tests | after: none
- Outside this repository: an se-configs issue for the stale hook texts and a reinstall of its hooks (A3).
