---
type: ADR
title: check advises when a commit changes a code path that a live record cites
description: A cited-path-changed advisory names each live record whose inline-code path matches a staged path by suffix, and the pre-commit hook runs check on commits that touch only code.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-29T12:31:58Z
---

# 0121. check advises when a commit changes a code path that a live record cites

## Context

A record cites code by inline-code paths, but nothing maps a changed code file back to the records that describe it. In corpus A, a refactor commit (2026-11-29) changed `<pkg-root>/src/adapters/<file>.ts`, and an architecture view's open-points section cited it as `src/adapters/<file>.ts`, relative to the package root, and became false; a reviewer caught it by reading the diff ([issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), slice S1; [research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md) §2.1). That is the true positive [ADR 0075](0075-doc-to-code-drift-is-an-advisory-skill-whose-llm-judge-runs-outside-the-binary-through-a-configurable-command.md) asked for before a deterministic anchor finding returns. It is not the `stale-impact` advisory [ADR 0057](0057-refocus-living-docs-on-a-decision-log-delete-bdr-cut-peripheral-verbs-and-check-advisories-and-consolidate-the-rule-corpus.md) removed: that fired on a path that vanished from an ADR treated as history; this fires on a living record whose cited path a commit changes.

Two facts shape it. The citation is relative to a package root, so an exact match from the repository root misses it. And the distributed pre-commit hook returns before running `check` when no staged path is inside the bundle (`skills/living-docs/hooks/pre-commit:45`), so a code-only commit, the case that matters, is never checked. `check --changed-inputs-from` already reads the staged paths for the `stale-view` advisory of [ADR 0101](0101-generated-view-regions-carry-a-hash-of-their-inputs-stamped-by-manage-view-splice-and-checked-for-staleness.md) (`living-docs-core/src/check/report.rs:120`).

## Decision

We will add a `cited-path-changed` advisory: for each path read from `--changed-inputs-from`, `check` names every live record that cites a matching path in inline code, with the line of the citation, and the pre-commit hook runs `check` whenever a staged path matches a citation, not only when the bundle changed.

- **Match.** A cited path matches a changed path when they are equal, or when the changed path ends with `/` followed by the cited path (a path-component boundary). A cited directory (ending in `/`) matches any changed path below it. A pattern (`NNNN`, `*`, `...`, `<…>`) matches nothing.
- **Scope.** Live records of every registry type, ADRs included ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)); retired records and terminal issues are skipped. A record staged in the same commit still gets the advisory: the author sees which citation the change touched.
- **Advisory, never a violation.** A cited file changes for reasons that leave the record true; the advisory asks the author to re-read, as ADR 0095 requires of a new rule.
- **Hook.** The hook passes every staged path to `--changed-inputs-from` and runs `check` when the bundle changed or any staged path is outside it; the cost on a code-only commit is one `check` run.

Rejected alternatives:

- **Stamped input globs on view regions only** ([ADR 0101](0101-generated-view-regions-carry-a-hash-of-their-inputs-stamped-by-manage-view-splice-and-checked-for-staleness.md), today). It covers generated regions; the view section in corpus A was prose.
- **Declared `covers:` globs in frontmatter.** Rejected in [ADR 0096](0096-check-advises-on-an-inline-code-repository-path-that-no-longer-exists.md): the author maintains a second copy of what the body already cites.
- **Exact match from the repository root.** It misses the one true positive found.

## Consequences

**Easier / gained:**
- A code change surfaces the records that describe the changed file at commit time, deterministically, before any judge runs; the curator engine can take these advisories as its task list.

**Harder / accepted trade-offs:**
- A hot file cited by many records yields an advisory on most commits touching it; the count per commit is measured in the slice.
- Suffix matching can match a different file with the same tail in another package; the advisory names both paths so the author can tell.
- Every code-only commit now runs `check`.

**Follow-ups:**
- Issue 0173 slice S7 implements the advisory and the hook change.

## Verification

**Implementation impact:** `living-docs-core/src/check/` (the citation extraction shared with `path-missing`, `report.rs`, `kinds.rs`), `skills/living-docs/hooks/pre-commit`, `cli/src/args/help.rs`.

**Verification criteria:**
- A fixture that mirrors the corpus A case (a view citing `src/adapters/x.ts` and a staged change to `pkg/runner/src/adapters/x.ts`) yields a `cited-path-changed` advisory on the view naming the line of the citation; the private replay of corpus A reproduces it.
- `src/x.ts` cited and `pkg/src/x.ts` changed: advisory; `src/x.ts` cited and `pkg/src/xx.ts` changed: none; `docs/issues/NNNN-slug.md` cited: never matches.
- A commit staging only `pkg/src/x.ts`, cited by a live record, runs `check` from the hook and prints the advisory; the exit code is unchanged.

# References

- [Issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), decision C and slice S1.
- [Research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md).
