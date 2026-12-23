---
type: ADR
title: read records --cites lists the live records that cite a repository path
description: read records --cites <PATH> lists the live records that cite a repository path in inline code, matching by the suffix rule of ADR 0121 and including everything below a directory.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-12-14T04:30:22Z
---

# 0123. read records --cites lists the live records that cite a repository path

## Context

An agent about to edit a file has no command that lists the decisions citing it. `read records --topic` matches words, and `--links-to` and `--impact` follow links between records, not citations of code. `check` already extracts the paths a record cites in inline code, and [ADR 0121](0121-check-advises-when-a-commit-changes-a-file-that-a-view-domain-record-constitution-or-prd-cites.md) defines when a cited path matches a repository path: by suffix, because a record often cites a path from a package root. [Issue 0185](../issues/0185-read-the-records-that-govern-a-file.md) carries the work.

## Decision

We will add `--cites <PATH>` to `read records`: it lists every live record that cites the path in inline code.

1. **Match.** A citation matches under the suffix rule of ADR 0121, so a record citing `src/x.ts` is listed for `pkg/src/x.ts`.
2. **Directory.** When the path is a directory, the read lists every record that cites the directory itself or any path below it.
3. **Scope.** Live records of every type; a retired record and a terminal issue are skipped. The advisory of ADR 0121 covers fewer types.
4. **No match.** The read prints no record and exits 0.

Rejected alternatives:

- **Exact match only for a directory.** An agent that wants the decisions over a module would call the read once per file.
- **The name `--governs`.** It promises more than the rule does: a record that cites a file does not necessarily govern it.
- **A subcommand of its own.** The answer is a list of records, which `read records` already prints with its filters and output modes.

## Consequences

**Easier / gained:**
- One command answers which decisions to read before an edit, with no syntax tree.
- The matcher is the one the `cited-path-changed` advisory needs, so that advisory can reuse it.

**Harder / accepted trade-offs:**
- A directory high in the tree gives a long list.
- The suffix rule can list a record that cites a same-named file in another package; the output shows the cited path so the reader can tell.
- A record that names a file without a path separator is not found, because the path extraction requires one.

**Follow-ups:**
- None beyond issue 0185.

## Verification

**Implementation impact:** the `read records` command and its help, and the path matcher shared with `check`.

**Verification criteria:**
- A test lists the record for a cited file and for a directory above it, and lists nothing for a path no record cites, with exit code 0.
- A test lists a record that cites `src/x.ts` for `pkg/src/x.ts`.
- A test shows a retired record is not listed.
