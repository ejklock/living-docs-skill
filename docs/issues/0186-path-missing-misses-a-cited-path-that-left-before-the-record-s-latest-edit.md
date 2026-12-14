---
type: Issue
title: path-missing misses a cited path that left before the record's latest edit
description: Measure the stale cited paths that path-missing hides when a record is edited after the path left, and decide whether its history baseline changes.
status: closed
timestamp: 2026-12-14T03:46:43Z
---

## 0186. path-missing misses a cited path that left before the record's latest edit

## Context

`path-missing` reports a cited path only when it existed at the commit that last changed the record and is gone now ([ADR 0120](../adr/0120-anchor-missing-becomes-a-check-violation-and-path-missing-judges-a-cited-path-by-its-history-before-it-gates.md)). Any later edit of the record moves that commit: a link sweep, `manage fmt`, a typo fix, a new Decision bullet. A path that left the repository before that edit then counts as "never existed" and is never reported, although the record cited it while it existed. [Issue 0187](0187-symbol-anchors-that-fail-check-when-a-cited-symbol-changes.md) met the case on ADR 0030, which cited a file removed two months before a link rewrite touched the record.

## Scope

In: measuring how many stale cited paths the rule hides, and deciding whether the history baseline of `path-missing` changes.

Out: bare file names without a `/`, package-root-relative paths resolved by suffix, and symbol resolution.

Not yet specified: the new baseline, if any. Candidates are the commit where the citation entered the record, and any commit at which the record cited the path while it existed. Either amends ADR 0120 and needs an ADR before code.

## Decision

- Opened by the owner on 2026-12-14 as a measurement first.
- Measurement, 2026-12-14 (read-only script over five bundles: this repository, relent, agent-memory, quality-gate-reports and se-configs, `check` 0.39.0). A citation counts as hidden when a live record names, in inline code, a root-relative path with a `/` that is missing today and unreported, git shows a commit that deleted it, the record's last commit is later than that deletion, and the record's text at the parent of the deleting commit already held the path.

  | Bundle | `path-missing` reported | Hidden citations | Records holding them |
  | --- | --- | --- | --- |
  | this repository | 5 | 10 | 7 |
  | relent | 71 | 43 | 21 |
  | agent-memory | 7 | 218 | 49 |
  | quality-gate-reports | 87 | 18 | 6 |
  | se-configs | 23 | 13 | 11 |

  In all, 302 hidden against 193 reported.
- Reading of a sample of 14 hidden citations from four of the bundles (the session's judgment, one sentence each): 13 state the path as present or list it under Implementation impact, and 1 names it as legacy code on purpose. The count is an upper bound: a record edited to say that a path was removed still matches.
- Limits of the script: it matches a path from the repository root only, so a package-root-relative citation is not counted; a record renamed since the deletion is skipped; it does not use the tool's own extractor, so the totals can differ from a count made inside `check`.
- The owner, 2026-12-14: the baseline changes to the commit where the citation entered the record, the earliest commit of the record whose text holds the cited path. ADR 0120 is edited in place and names the three baselines not taken: the record's last commit (the rule until now); any commit of the record that held the citation; any path the repository ever tracked.
- The owner, 2026-12-14: confirmed the playback of the three slices (this baseline, the read of the records that cite a file in issue 0185, the generated module view in issue 0184); a symbol link and a forbidden-dependency rule stay out.
- Review of the baseline change, 2026-12-14: approved, with two findings the session sends back for repair. A citation that exists only in an uncommitted edit of a committed record was answered as "history unavailable" and reported by existence today; under the rule of ADR 0120 that citation enters the record now, while the path is already missing, so the answer is that the path was absent and nothing is reported. An uncommitted record and a shallow clone keep the "history unavailable" answer. The history search also drops git's `--reverse` option, which prints nothing together with a user's `log.follow` setting, and passes `--no-follow`, so the answer does not depend on that setting. Decided by the session as a cheap choice; not taken: leaving the "history unavailable" report for an uncommitted citation.
- Known limit, unchanged by this work: a record renamed after its cited path was deleted gets no advisory, because the record's history is not followed across the rename.
- Recount, 2026-12-14, with a release build of the changed tree against the installed `check` 0.39.0, over the same five bundles (`check --json --advisories -- docs`, one run each, read-only):

  | Bundle | Records | `path-missing` before | After | Records holding them, after | Run time before | After |
  | --- | --- | --- | --- | --- | --- | --- |
  | this repository | 322 | 5 | 16 | 12 | 0.9 s | 1.6 s |
  | relent | 561 | 71 | 112 | 39 | 2.7 s | 6.4 s |
  | agent-memory | 479 | 7 | 219 | 53 | 4.9 s | 19.2 s |
  | quality-gate-reports | 466 | 87 | 99 | 39 | 3.3 s | 6.3 s |
  | se-configs | 376 | 23 | 32 | 26 | 3.2 s | 3.5 s |

  In all, 478 reported against 193, a rise of 285 where the script predicted 302. The run time grows with the number of cited paths missing today, since each one costs a search through its record's history: on the largest bundle, relent, 2.7 s becomes 6.4 s, and the worst case, agent-memory, goes from 4.9 s to 19.2 s. Limits: one run per binary, not a benchmark; the two binaries differ in version as well as in this change; the count for this repository includes the uncommitted records of this session. [Issue 0183](0183-measure-the-git-program-calls-against-a-git-library.md) carries the cost of the git calls.

## Acceptance

1. A record citing a path that existed when the citation was written and was deleted later gets `path-missing` after a later commit edits the record. Proof: the test that builds that history. Met: the `later_edit` tests of `cli/tests/check_path_missing_history.rs`.
2. A record that cites a path which did not exist when the citation was written gets none. Proof: the test that runs it. Met: the `not_advised` tests of the same file and the `uncommitted` tests of `cli/tests/check_path_missing_entry_commit.rs`.
3. A recount over the same five bundles is recorded here, with the `check` run time on the largest one, before the rule gates, as ADR 0095 requires. Met: the recount table in Decision.

## Plan

- S1: `path-missing` judges a cited path at the commit where the citation entered the record | files: `fs-store/src/git.rs`, `fs-store/src/lib.rs`, `living-docs-core/src/check/path_missing.rs`, `living-docs-core/src/check/kinds.rs`, `living-docs-core/src/store.rs`, `cli/tests/check_path_missing_history.rs` | after: none
- S2: recount over the five bundles with the `check` run time, recorded in Decision | files: none (read-only) | after: S1
