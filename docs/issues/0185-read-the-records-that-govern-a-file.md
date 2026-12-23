---
type: Issue
title: Read the records that govern a file
description: A read that takes a repository path and lists the live records citing it, so an agent reads the governing decisions before editing.
status: closed
timestamp: 2026-12-14T03:58:53Z
---

## 0185. Read the records that govern a file

## Context

An agent about to edit a file has no command that lists the decisions citing it. `read records --topic` matches words, and `--links-to` and `--impact` follow links between records, not citations of code. `check` already extracts the paths a record cites in inline code (`living-docs-core/src/check/path_missing.rs`). The `cited-path-changed` advisory of [ADR 0121](../adr/0121-check-advises-when-a-commit-changes-a-file-that-a-view-domain-record-constitution-or-prd-cites.md), which needs the same match between a cited path and a repository path, is Accepted and not yet in the code.

## Scope

In: `read records --cites <PATH>`, which prints the live records that cite a repository path, matching a citation written from a package root by suffix, as ADR 0121 defines, and listing everything below a directory.

Out: symbol resolution, any gate, and the `cited-path-changed` advisory itself, which reuses the matcher in its own slice.

## Decision

- The owner, 2026-12-14: build this read. Not taken in the same round: a declared forbidden-dependency rule; a review listing of Accepted decisions changed against a base.
- It needs no syntax tree ([research 0008](../research/0008-ready-made-tools-that-give-an-import-graph-or-an-ast-for-generated-views-and-record-to-code-links.md)).
- The owner, 2026-12-14: confirmed the playback of the three slices (this baseline, the read of the records that cite a file in issue 0185, the generated module view in issue 0184).
- The owner, 2026-12-14: the flag is `--cites` on `read records`, and a directory argument lists the records citing the directory or anything below it ([ADR 0123](../adr/0123-read-records-cites-lists-the-live-records-that-cite-a-repository-path.md)). Not taken: exact match only for a directory; the name `--governs`; the premise is wrong.
- Cheap choices by the session, 2026-12-14, within ADR 0123:
  - A citation `C` matches the argument `P` in four cases, the first three being the rule of ADR 0121: `P` equals `C`; `P` ends with `/C` (the suffix rule); `C` ends in `/` and `P` lies below that directory; or `C` lies below `P` taken as a directory. Examples: `--cites fs-store/src/git.rs` lists a record citing `fs-store/src/git.rs`, `src/git.rs` or `fs-store/src/`; `--cites fs-store/src` lists a record citing `fs-store/src/git.rs`; `--cites store/src` lists neither, since a match starts on a path segment. A citation written from a package root is not matched under a directory argument. A citation that is a pattern (it holds `NNNN` or `...`) matches nothing, as in ADR 0121. The first form of this rule left out the cited directory and the pattern clause; the review of the first slice found that a file query missed five live records of this repository, and the rule was corrected before any commit.
  - `--cites` excludes `--topic`, `--links-to` and `--impact`, as those three already exclude one another; `--all` lists retired records too, as for every other read.
  - Each listed record shows the citations that matched, so a reader can tell a same-named file in another package apart.
  - The argument is a path from the repository root: a leading `./` and a trailing `/` are dropped, and an absolute path, one with a `.`, `..` or empty segment, or one with a backslash is refused with exit code 2, so an argument that can match nothing is never answered with an empty list. The path need not exist, so a deleted file can be asked about.

## Acceptance

1. Given a path that a live record cites in inline code, the read prints that record; given a path no record cites, it prints none and exits 0. Proof: the tests that run both. Met: the `lists` tests of `cli/tests/read_cites.rs`.
2. A record citing `src/x.ts` is listed for `pkg/src/x.ts` when the suffix match of ADR 0121 holds. Proof: the test that runs it. Met: the unit tests of `living-docs-core/src/commands/effective/tests/cites.rs`.
3. A retired record is not listed. Proof: the test that runs it. Met: the `retired` tests of `cli/tests/read_cites.rs`.
4. Given a directory, the read prints the records that cite the directory or any path below it. Proof: the test that runs it. Met: the directory cases of the `lists` tests, and the same answer over MCP in `cli/tests/mcp_parity.rs`.

## Plan

- S1: `read records --cites <PATH>` lists the live records citing the path, with the matching citations, in the CLI | files: `living-docs-core/src/commands/effective.rs`, `living-docs-core/src/commands/effective/cites.rs`, `living-docs-core/src/check/path_missing.rs`, `cli/src/args/sub.rs`, `cli/src/commands/read.rs`, `cli/src/args/help.rs` | after: none | done in commit `afa332b`
- S2: the MCP `read` tool takes `cites` with the same answer as the CLI | files: `mcp/src/args/flat.rs`, `mcp/src/args.rs`, `mcp/src/tools.rs`, `cli/tests/mcp_parity.rs` | after: S1 | done in commit `213457b`
- S3: the skill, its session hook text and the README tell an agent to run `read records --cites` before editing a file | files: `skills/living-docs/SKILL.md`, `skills/living-docs/rules/procedure.md`, `skills/living-docs/rules/delegated-exploration.md`, `skills/living-docs/hooks/session-context.sh`, `README.md` | after: S2 | done
