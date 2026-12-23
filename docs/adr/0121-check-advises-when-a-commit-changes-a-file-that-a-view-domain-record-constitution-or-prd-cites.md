---
type: ADR
title: check advises when a commit changes a file that a view, domain record, constitution or PRD cites
description: A cited-path-changed advisory names each live view, domain record, constitution or PRD whose inline-code citation matches a changed file, with the line; the pre-commit hook prints it and never fails on it.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-29T12:31:58Z
---

# 0121. check advises when a commit changes a file that a view, domain record, constitution or PRD cites

## Context

A record cites code by inline-code paths, but nothing maps a changed code file back to the records that describe it. In corpus A, a refactor commit (2026-11-29) changed `<pkg-root>/src/adapters/<file>.ts`, and an architecture view's open-points section cited it as `src/adapters/<file>.ts`, relative to the package root, and became false; a reviewer caught it by reading the diff ([issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), slice S1; [research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md) §2.1). That is the true positive [ADR 0075](0075-doc-to-code-drift-is-an-advisory-skill-whose-llm-judge-runs-outside-the-binary-through-a-configurable-command.md) asked for before a deterministic anchor finding returns. It is not the `stale-impact` advisory [ADR 0057](0057-refocus-living-docs-on-a-decision-log-delete-bdr-cut-peripheral-verbs-and-check-advisories-and-consolidate-the-rule-corpus.md) removed: that fired on a path that vanished from an ADR treated as history; this fires on a living record whose cited path a commit changes.

Two facts shape it. The citation is relative to a package root, so an exact match from the repository root misses it. And the case that matters is a commit that changes only code, where no record is staged. The distributed pre-commit hook already passes every staged path to `check --changed-inputs-from`, for the `stale-view` advisory of [ADR 0101](0101-generated-view-regions-carry-a-hash-of-their-inputs-stamped-by-manage-view-splice-and-checked-for-staleness.md).

Most citations are in records that hold a moment, not the code of today. Over the last 120 commits of three projects (living-docs, herdr-workspaces, qa-walkthrough), an advisory on every live record and every cited directory would have fired in 118, 120 and 120 commits, naming a median of 16, 5 and 10 records: an author stops reading it. Limited to cited files outside the bundle, in the records that state how the code is now, it fires in 3, 0 and 42.

## Decision

We will add a `cited-path-changed` advisory: `check` names every live architecture view, domain record, constitution and PRD that cites, in inline code, a file read from `--changed-inputs-from`, with the line of each citation.

- **Match.** A cited path matches a changed path when they are equal, or when the changed path ends with `/` followed by the cited path (a path-component boundary). A cited directory (ending in `/`) and a pattern (`NNNN`, `*`, `...`, `<…>`) match nothing, and neither does a changed record of the bundle.
- **Scope.** The live records that state how the code is now. ADRs, issues and research notes are left out; `read records --cites <PATH>` ([ADR 0123](0123-read-records-cites-lists-the-live-records-that-cite-a-repository-path.md)) lists them on request. A record staged in the same commit still gets the advisory: the author sees which citation the change touched.
- **Advisory, never a violation.** A cited file changes for reasons that leave the record true; the advisory asks the author to re-read, as ADR 0095 requires of a new rule.
- **Output.** One advisory per record. The text report always lists it in full, because a later `check --advisories` does not know which paths changed.

Rejected alternatives:

- **Stamped input globs on view regions only** ([ADR 0101](0101-generated-view-regions-carry-a-hash-of-their-inputs-stamped-by-manage-view-splice-and-checked-for-staleness.md), today). It covers generated regions; the view section in corpus A was prose.
- **Declared `covers:` globs in frontmatter.** Rejected in [ADR 0096](0096-check-advises-on-an-inline-code-repository-path-that-no-longer-exists.md): the author maintains a second copy of what the body already cites.
- **Exact match from the repository root.** It misses the one true positive found.
- **Every live record, cited directories included.** It fires on almost every commit, as measured above.
- **Every live record, cited files only.** It fires in 48, 62 and 74 of the 120 commits, mostly on ADRs and issues that the change leaves true.
- **No advisory, only `read records --cites`.** It depends on the author remembering to ask.

## Consequences

**Easier / gained:**
- A code change surfaces the records that describe the changed file at commit time, deterministically, before any judge runs; the curator engine can take these advisories as its task list.

**Harder / accepted trade-offs:**
- A project whose views cite hot files still sees it often: one commit in three in qa-walkthrough, naming a median of two records.
- An ADR that a code change makes false is not named at commit; `read records --cites` and the drift report stay the ways to find it.
- Suffix matching can match a different file with the same tail in another package; the advisory names both paths so the author can tell.

**Follow-ups:**
- None beyond issue 0173, slice S7.

## Verification

**Implementation impact:** `living-docs-core/src/check/cited_path.rs`, `cli/src/commands/check.rs` and `cli/src/commands/check/render.rs`.

**Verification criteria:**
- A view citing `src/adapters/x.ts` and a changed `pkg/runner/src/adapters/x.ts` give one `cited-path-changed` advisory on the view, naming the line of the citation.
- `src/x.ts` cited and `pkg/src/x.ts` changed: advisory; `src/x.ts` cited and `pkg/src/xx.ts` changed: none; `src/` cited: none; an ADR, an issue or a research note citing the file: none.
- A commit staging only `pkg/src/adapters/x.ts`, cited by a domain record, prints the advisory from the hook in both modes and exits 0; a commit of code no such record cites prints nothing.

# References

- [Issue 0173](../issues/0173-stop-doc-drift-that-a-consumer-bundle-accumulated-without-a-failing-gate.md), decision C and slice S1.
- [Research 0007](../research/0007-doc-drift-a-living-docs-bundle-accumulated-without-a-failing-gate.md).
