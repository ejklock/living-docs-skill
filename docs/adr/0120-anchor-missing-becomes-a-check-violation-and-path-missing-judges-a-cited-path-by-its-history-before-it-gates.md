---
type: ADR
title: anchor-missing becomes a check violation, and path-missing judges a cited path by its history before it gates
description: anchor-missing is a violation over counts from four bundles; path-missing reports a path only when it existed at the commit where the citation entered the record and is gone now.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-29T12:31:20Z
---

# 0120. anchor-missing becomes a check violation, and path-missing judges a cited path by its history before it gates

## Context

Every drift finding `check` makes is an advisory, and advisories never change the exit code, so a consumer bundle with a pre-commit gate accumulated weeks of broken links and stale paths with zero violations ([research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md)). [ADR 0095](0095-a-new-check-rule-starts-as-an-advisory-and-becomes-a-violation-only-by-a-later-adr-that-counts-it-over-real-bundles.md) lets an advisory become a violation only by a later ADR that counts it over real bundles. Counts on 2026-11-29 with `living-docs check --json docs` on 0.37.0:

| Bundle | `anchor-missing` | `path-missing` |
|---|---|---|
| living-docs (this repository) | 0 | 106 |
| corpus A | 19 | 15 |
| two other consumer bundles | 0 | 81 |

`anchor-missing` has an exact oracle: the fragment matches a heading of the target or it does not; the 19 are links to renamed or never-present headings, 16 of them in plain reference docs ([research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md)). `path-missing` ([ADR 0096](0096-check-advises-on-an-inline-code-repository-path-that-no-longer-exists.md)) cannot tell a stale path from a template (`docs/issues/NNNN-slug.md`), a planned package, a generated file or a path written relative to a package root, so most of its findings are noise. A stale-reference detector that flags a reference only when the element existed at the document's last edit and is gone now separates them (DOCER, Tan, Wagner and Treude; the evidence is summarised in the owner's engine research of 2026-11-29). With Accepted ADRs now living records ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)), a stale path in an ADR is drift too. The owner chose this split on 2026-11-29 ([issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), decision B).

## Decision

We will promote `anchor-missing` to a violation now, and make `path-missing` judge a cited path by its history before it gates.

- **`anchor-missing` is a violation** on every markdown file of the bundle it inspects today. The counts above are the ADR 0095 count: one bundle has findings, all true. A brownfield bundle keeps committing through the changed-only hook mode ([ADR 0081](0081-the-distributed-pre-commit-hook-is-the-only-copy-and-environment-variables-opt-it-into-changed-only-and-owner-checks.md)).
- **`path-missing` reports a path only when the path existed in the repository at the commit where the citation entered the record and does not exist now**, both read from git. That commit is the earliest one in the record's history whose text holds the cited path, so a later edit of the record (a link sweep, `manage fmt`, a new bullet) does not move it. A path that did not exist at that commit (a template, a planned or generated path) is not reported. A path written relative to a package root resolves when exactly one tracked file at that commit ends with it on a path-component boundary. Without git history (a shallow clone, a file not yet committed), the finding falls back to today's existence check and says so.
- **Promotion of `path-missing`.** [ADR 0127](0127-path-missing-is-a-violation-in-the-records-that-state-how-the-code-is-now.md) makes it a violation in the records that state how the code is now, over a recount under this rule. In every other record it stays an advisory.

Rejected alternatives:

- **Every finding stays an advisory** (today). Research 0007 shows the gate passing every commit of a drifting bundle.
- **Gate `path-missing` on every live record, ADRs included.** This was the plan until the recount: most findings outside views and domain records are in text that is still correct ([ADR 0127](0127-path-missing-is-a-violation-in-the-records-that-state-how-the-code-is-now.md)).
- **Promote `path-missing` now with no filter.** About half of the consumer's findings are patterns, planned or generated paths; a gate that fails on them gets bypassed.
- **A per-kind switch in each project.** Rejected in ADR 0095.
- **Judge the path at the commit that last changed the record.** This was the first form of the rule. Any later edit of the record moves that commit past the removal, and the path then counts as never having existed: over five bundles it hid 302 citations against 193 reported ([issue 0186](../issues/0186-path-missing-misses-a-cited-path-that-left-before-the-record-s-latest-edit.md)).
- **Judge the path at any commit of the record that held the citation.** It also reports a path cited as a plan, created and removed later; it costs more history reads per record and was not measured.
- **Report any cited path that the repository ever tracked.** It needs no record history, and it reports a record written after the removal that names the removed path on purpose.

## Consequences

**Easier / gained:**
- A broken link fails at commit in every bundle that arms the hook.
- `path-missing` stops reporting templates and planned paths, and finds package-root-relative paths that resolve.

**Harder / accepted trade-offs:**
- Corpus A turns red on 19 links until fixed or until its hook runs changed-only.
- `path-missing` reads git history per record; on a large bundle that cost is measured in the slice before promotion.

**Follow-ups:**
- Issue 0173 slice S5 promotes `anchor-missing`; slice S6 implements the history rule; slice S13 promotes `path-missing`.

## Verification

**Implementation impact:** `living-docs-core/src/check/` (the anchor and path checks, `kinds.rs`, `report.rs`), `cli/src/args/help.rs`, the check rule text in the skill guide.

**Verification criteria:**
- A record linking `other.md#missing` makes `check` exit 1 naming the link; the same link with an existing heading passes.
- A record citing a path that existed when the citation was written and was deleted later gets `path-missing`, and still gets it after a later commit edits the record; a record citing `docs/issues/NNNN-slug.md` gets none; a record citing `src/x.ts` where exactly one tracked file ends with `/src/x.ts` gets none.
- `check --help` describes both rules.

# References

- [Issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), decision B and slice S1.
- [Research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md), §3.1 and Appendix A.
- W. Tan, C. Wagner, C. Treude, "Detecting outdated code element references in software repository documentation", Empirical Software Engineering (DOCER).
