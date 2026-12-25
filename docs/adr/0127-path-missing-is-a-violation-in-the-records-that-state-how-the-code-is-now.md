---
type: ADR
title: path-missing is a violation in the records that state how the code is now
description: A path that git shows was there and that no file of the repository ends with today fails check in a view or domain record; everywhere else path-missing stays an advisory.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-12-25T18:59:31Z
---

# 0127. path-missing is a violation in the records that state how the code is now

## Context

[ADR 0120](0120-anchor-missing-becomes-a-check-violation-and-path-missing-judges-a-cited-path-by-its-history-before-it-gates.md) made `path-missing` judge a cited path by git history, and left its promotion to a violation to an ADR that counts it over real bundles, as [ADR 0095](0095-a-new-check-rule-starts-as-an-advisory-and-becomes-a-violation-only-by-a-later-adr-that-counts-it-over-real-bundles.md) requires. The plan was to gate every live record, on the condition that the findings left were stale paths.

Counted on 2026-12-25 with `living-docs check --json --advisories -- docs` on 0.42.0, over the five bundles of [issue 0186](../issues/0186-path-missing-misses-a-cited-path-that-left-before-the-record-s-latest-edit.md):

| Record type | Findings | What the text does |
|---|---|---|
| ADR | 218 | 97 are only in the Implementation impact line, which lists what the decision touched |
| Issue | 111 | work, part of it naming a file on purpose because the work removes it |
| Research | 93 | dated evidence, append-only |
| PRD | 10 | a requirement, append-only once accepted |
| Constitution | 6 | the foundational scope, only amended once ratified |
| View, domain record | 141 | states how the code is now, edited in place |
| **All** | **579** | |

The condition does not hold for every live record. An ADR is written before its code, so one that decides to remove a file names it while it exists, and would fail as soon as the decision is carried out. ADR 0107 and ADR 0119 of this repository are two cases.

Of the 141, 54 name a path that some file of the repository still ends with. In one bundle those are paths written from a package root, and the text is correct. The other 87 are in 19 records of three bundles. All 87 were read in their sentence: 86 state as present a file that is gone, and 1 says that the file is gone.

## Decision

We will make `path-missing` a violation in a live architecture view or domain record, when git history shows that the path existed when the record first named it and no file of the repository ends with it today.

- **No file ends with it** is read from the files git tracks, except those deleted from disk, and the new files it does not ignore, on a path-component boundary. A tracked file that a sparse checkout leaves out counts as present. A cited directory counts as present when some file lies below a directory that ends with it. The last commit is not used: in the commit that removes a file, it still holds the file.
- **Everything else stays an advisory:** any other record type, a path that some file still ends with, and a finding without history (a shallow clone, a record not committed yet).
- **The message** opens with `path-missing:`, as `anchor-missing:` does.

Rejected alternatives:

- **Every live record, as ADR 0120 planned.** 438 findings in ADRs, issues, research, PRDs and constitutions would fail, many in text that is correct. A gate that fails on correct text gets bypassed.
- **Views and domain records, with no look at today's files.** It fails 54 more findings, the correct package-root paths among them.
- **Keep the advisory.** 86 false statements passed every commit of three bundles.
- **Correct the bundles first and count again.** It asks for up to 201 records to be edited, most of them for text that is not wrong.
- **The constitution and PRDs too, as `cited-path-changed` does** ([ADR 0121](0121-check-advises-when-a-commit-changes-a-file-that-a-view-domain-record-constitution-or-prd-cites.md)). The text of a ratified constitution or an accepted PRD is not edited, so an amendment would leave the violation standing. Letting a stale path be corrected in place would change a rule that consumer projects follow.

## Consequences

**Easier / gained:**
- A commit that removes a file fails while a view or a domain record still names it, when the hook judges the whole bundle, which is its default. The exception is a file whose top-level directory goes with it (below).

**Harder / accepted trade-offs:**
- Three of the five bundles turn red on upgrade, with 82, 3 and 2 violations, until the records are corrected or the hook judges only changed records.
- A domain record that names a removed file on purpose fails. The author drops the sentence or writes the path without inline code.
- A file moved to another package keeps the end of its path, so a citation the move made stale is only advised. 49 of the 54 may be this case.
- An ADR or a constitution that names a removed file is only advised.
- A path below a removed top-level directory is not reported at all, as [ADR 0096](0096-check-advises-on-an-inline-code-repository-path-that-no-longer-exists.md) accepts.
- Files inside a submodule are not seen, since git lists it as one entry. A file moved into one counts as gone, and a clone that does not fetch the submodule can fail where the full one passes.
- CI on a shallow clone does not fail on it. The job needs the full history.

## Verification

**Implementation impact:** `living-docs-core/src/check/path_missing.rs`, `living-docs-core/src/store.rs`, `fs-store/src/git.rs`, `fs-store/src/lib.rs` and `skills/living-docs/rules/check.md`.

**Verification criteria:** `cli/tests/check_path_missing_gate.rs` asserts each case.
- A removed path cited by a view or a domain record makes `check` exit 1, the removal committed or not.
- The same citation in an ADR, an issue, a research note, a PRD or a constitution is an advisory.
- A path that a file of another package ends with, a shallow clone and a path that never existed give no violation.
