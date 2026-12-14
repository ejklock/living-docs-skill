---
type: Issue
title: Symbol anchors that fail check when a cited symbol changes
description: Measure whether a deterministic link from a live record to a code symbol would catch drift the path rules miss; five bundles show no such case, so nothing is built.
status: closed
timestamp: 2026-12-14T03:34:48Z
---

## 0178. Symbol anchors that fail check when a cited symbol changes

## Context

living-docs links a record to code only by a cited path: `check` fails on a path that is gone and advises on a path a commit changes. A record that cites a symbol stays silent when the symbol is renamed or its signature changes while the file remains. On 2026-12-14 the owner asked whether a link to the symbol itself, resolved against the code, would close that gap.

## Scope

In: measuring, over real bundles, whether a live record cites a symbol that is gone from a file that still exists, the one case only a symbol link would catch.

Out: a per-file read of the records that govern a file, generated architecture views from imports, typed architecture rules such as a forbidden dependency, and any symbol resolution in `check`.

## Decision

- The owner, 2026-12-14: the question is a cited symbol that changed. Not taken: a read of the records that govern a file (the session's recommendation, no AST needed); generated views; typed rules.
- The owner, 2026-12-14: a true positive comes first. The session probes bundles read-only for a live record that became false and that only a symbol link would catch; without one, nothing is built. Not taken: building directly.
- Constraint found by the session: ADR 0032 decided tree-sitter symbol anchors and `covers:` globs and is Deprecated with no successor, and ADR 0096 rejected `covers:` globs and symbol presence by word search. A design here would need an ADR that states what changed since.
- The owner asked, 2026-12-14, whether lcov could tell living-docs about the code. The session's answer, from the format and not from a run: it lists functions and hit counts from a test run, with no signatures or imports, and it is a build artefact outside git; it fits at most an optional advisory on a cited path with zero coverage.
- Probe of this repository's bundle, 2026-12-14 (read-only, `rg` over `docs/` against the tracked code): no true positive that only a symbol link would catch. The `path › symbol` form has 10 citations, all in closed issues and none in a live record. Loosely, the 93 live records hold 161 distinct symbol-like names in backticks and 82 have no whole-word match in the code: about 55 are external names in research notes; the rest sit in Accepted ADRs and describe the state the ADR itself replaced (ADR 0026, 0027 and 0079; `links_terminal_issue` left in commit `be159a3`, which implements ADR 0079) or a rejected alternative (ADR 0013, 0110). One is real drift: ADR 0030 says `brief.rs`'s `is_title_heading_placeholder` matches the heading placeholder, and both the file and the function are gone. No rule in `check` catches it today: `path-missing` examines only a token with a `/` (`living-docs-core/src/check/path_missing.rs`, `path_of`), and it reports a path only when it existed at the record's last commit. `brief.rs` left in commit `80dd237` (2026-09-11) and ADR 0030 was last changed by a link rewrite in `c860490` (2026-11-16), so the history rule would stay silent even for a bare file name.
- What the probe shows about a design: live records name symbols in free prose, not in an anchor form, so a gate needs either a declared anchor syntax or it inherits this noise; and a record's Context names the code before the decision, which a rule must not count as drift.
- The owner, 2026-12-14: probe larger projects, quality-gate-reports and others. Not taken: se-configs only (the session's recommendation); stopping after this repository.
- Probe of the four largest bundles on the owner's machine, 2026-12-14 (read-only; relent 561 records, agent-memory 479, quality-gate-reports 465, se-configs 376; 586 live records in all): no true positive. Live records hold 11 `path › symbol` citations (0, 1, 9 and 1). One resolves. Ten name a path that is gone, and none names a file that is present with the symbol absent. The eight in quality-gate-reports are files moved by a package reorganisation; `check` 0.39.0 already reports each as `path-missing`, and in seven the symbol still lives in the moved file. Across the five bundles probed, a symbol link would have caught nothing the path rule misses. Limit: a symbol was resolved by a whole-word search, not an AST, so a signature change under an unchanged name was not measured.
- Observation, not measured as drift: authors cite code by `path:line` far more than by `path › symbol` (609, 211, 268 and 304 citations over all records of the four bundles, against 6, 7, 73 and 4). A line number moves on any edit of the file; whether those citations mislead a reader is a separate question from this issue.
- The owner, 2026-12-14: close this issue without building a symbol link, and fix the one real drift. Not taken: measuring the `path:line` citations. The session had proposed a path rule that resolves a bare file name; the check above shows that rule would not report ADR 0030, so it is not opened as work.
- Found while checking that: a bulk rewrite of a record (a link sweep, `manage fmt`) moves the commit that `path-missing` takes as the record's last edit, so a path that left before the rewrite is never reported. ADR 0120 already states this for a rename or renumber; a bulk rewrite has the same effect.

## Acceptance

1. A probe report names, per bundle, how many live records cite a symbol and how many of those citations no longer resolve, with at least one true positive or the statement that none exists. Met: the Decision section holds the counts for five bundles and states that none exists.
