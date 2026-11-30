---
type: Research
title: Doc drift a living-docs bundle accumulated without a failing gate
description: "Field evidence from a consumer bundle: path, link and meaning drift in ADRs, issues, views and reference docs passed a pre-commit check with zero violations, plus seven write and check defects met while repairing it."
status: Draft
timestamp: 2026-11-29T11:32:10Z
---

# 0007. Doc drift a living-docs bundle accumulated without a failing gate

## Question

Why did a living-docs bundle in active use, with a pre-commit gate on `living-docs check`, accumulate path, link and meaning drift in ADRs, issues, views and reference docs without any gate failing, and which tooling defects showed up while repairing it?

The evidence comes from one consumer bundle, called corpus A here. This record holds only aggregates and the tooling defects; the corpus itself, with its paths and records, stays in the owner's private engine workspace. It states evidence and observations and proposes no solution: that is [issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md)'s work. An inference says it is one.

## Method

- corpus A: a monorepo with several packages; a bundle of about 390 records (55 ADRs, about 250 issues of which 200 closed, research, architecture views, a constitution, domain records and plain reference docs under `docs/`). Its pre-commit hook runs `living-docs check --plain docs`.
- CLI: `living-docs` 0.36.0 during the work, 0.37.0 at the end (`living-docs --version`).
- No drift tool found the drift. It surfaced as a side effect of four activities: a code review of refactor slices that noticed a view the diff made false; hand-written reference paragraphs at integration; a sweep of the Decision sections of the 200 closed issues, each checked against the code; and a triage of the 51 Accepted or Proposed ADRs against the code.
- Counts come from `living-docs check --json docs` and `--advisories` on 0.37.0 at the end of the repair.

## Findings

| Finding | Evidence | Confidence |
|---|---|---|
| `check` reported 0 violations for the whole period on 0.36.0 and 0.37.0 while the drift below existed; every mechanical finding is an advisory, and advisories never change the exit code | `living-docs check --help`; the pre-commit passed every commit | high |
| The only semantic tool, the `living-docs-drift` skill, judged 9 records (8 views and the constitution) and returned `no_drift` for all; it judged no ADR and no issue, where all the semantic drift was. The run read a temporary copy of the bundle, not the repository's own | the run's report header | high |
| Mechanical drift at the end: `path-missing` 24 (stale paths after a package rename, paths relative to a package root, mixed with templates, generated files, planned packages and paths cited as replaced), `anchor-missing` 19 (16 of them in plain reference docs), `moved-source` 3, `link-style` 11, `status-vocabulary` 3, `record-type` 1, `size` 24 | `check --advisories` | high |
| `path-missing` cannot tell a stale path from a deliberate non-path (a pattern, a planned path, a historical path), so the signal is buried in noise | the 24 findings classified by hand | medium |
| Six ADRs said something the code no longer did: table and key names, the module that hosts a middleware (the home the ADR had rejected), a removed route and guard, runtime versions, a distribution decision overtaken by a later ADR, an amendment marked "not agreed" that shipped. The owner amended three in place, deprecated one, kept one and left one open | the ADR triage | high |
| In every ADR case the code moved later through an issue whose Decision named the change, and no step asked whether an Accepted ADR still held | the ADR triage | medium (inference over six cases) |
| Four closed-issue Decisions state rules the code now contradicts (a storage key shape, a failure mode, a header name, a removed mechanism); nothing links the later issue that reversed each one back to it | the closed-issue sweep | high |
| An architecture view became false after a refactor (a section about open points, whose heading also counted three points over two bullets); a reference doc described a function's return shape and two guarantees that changed; docblocks in code overclaimed the same way | code review and integration | high |
| A plan inside an issue drifted as the work learned; a hand-kept index was not flagged until regenerated | the issue history | medium |

### Tooling defects met while repairing the drift

| # | Defect | Reproduction | Status |
|---|---|---|---|
| D1 | `write set … section X` appends a duplicate section (exit 0, success JSON) when the record only has an extended heading `X (…)` | scratch bundle, issue with only `### Decision (x)` → `write set issue/0001 section Decision` adds a second `### Decision` | issue 0172 |
| D2 | `write set … section Rules --from <file>` writes `## Rules` twice when the text starts with the heading line | scratch domain record; body `## Rules\n### A…` | issue 0172 |
| D3 | A record with two equal `##` headings cannot be repaired by `write set` (it replaces only the first) | scratch record with three `## Rules` blocks | issue 0172 |
| D4 | `check` reports no duplicate section heading | the record above passed `check` with `violations: []` | issue 0174 |
| D5 | `write set` rejects `docs/context/…` and `./context/…` paths of a domain record, and its message names the numbered-record rule | `living-docs write set docs/context/x/x.md section Rules …` | issue 0175 |
| D6 | `write set` refuses `docs/context/glossary.md`, so the glossary could only be edited by hand | the same path form as D5 | issue 0175 |
| D7 | `write set` always answers `"rewritten":[]`, also when it wrote, so a script cannot tell a no-op | every `write set` call | issue 0176 |

## Implications

Observations only; the decisions are issue 0173's.

1. **Gate versus advisory.** Everything that measures drift is an advisory, and the pre-commit blocks only violations.
2. **No code-to-doc dependency.** A code change cannot know which records describe the code it touches: records cite code, and nothing indexes the reverse direction.
3. **Drift judge scope and cadence.** The judge ran once, on 9 records, before the changes that broke the view, and never on ADRs or issues.
4. **Closed-issue Decisions read as rules.** Domain records give rules a home, but nothing moved rules there at close.
5. **Stale instructions to agents.** Hook texts in the consumer's environment told agents to run `living-docs set …`, a verb removed in 0.28 (`error: unrecognized subcommand 'set'`); agents followed them and failed.

## Open Questions

- Which advisory kinds are reliable enough to gate a commit on the records it touches, given that `path-missing` mixes stale paths with patterns, planned paths and historical paths?
- How can a code change surface the records that describe the code it touches?
- Should a closed issue Decision that the code now contradicts be marked, and how is the reversing issue linked to it?
- What scope and cadence make the semantic drift judge catch ADR and issue drift without running a model on every commit?
- Should reference docs outside the record types be covered by `check` or by the drift judge?

# References

- [Issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), which consumes this evidence.
- [Issue 0172](../issues/0172-make-write-set-section-refuse-a-heading-it-would-duplicate.md) (D1-D3), [issue 0174](../issues/0174-check-advises-on-a-heading-repeated-at-the-same-level-in-one-record.md) (D4), [issue 0175](../issues/0175-write-set-accepts-every-path-form-of-a-nested-record-and-names-the-rule-it-breaks.md) (D5-D6), [issue 0176](../issues/0176-write-set-reports-whether-it-changed-the-record.md) (D7).
- The full corpus evidence (paths, records, the advisory list) is kept in the owner's private engine workspace.
