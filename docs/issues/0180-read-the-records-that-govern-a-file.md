---
type: Issue
title: Read the records that govern a file
description: A read that takes a repository path and lists the live records citing it, so an agent reads the governing decisions before editing.
status: open
timestamp: 2026-12-14T03:58:53Z
---

## 0180. Read the records that govern a file

## Context

An agent about to edit a file has no command that lists the decisions citing it. `read records --topic` matches words, and `--links-to` and `--impact` follow links between records, not citations of code. `check` already extracts the paths a record cites in inline code (`living-docs-core/src/check/path_missing.rs`). The `cited-path-changed` advisory of [ADR 0121](../adr/0121-check-advises-when-a-commit-changes-a-code-path-that-a-live-record-cites.md), which needs the same match between a cited path and a repository path, is Accepted and not yet in the code.

## Scope

In: `read records --cites <PATH>`, which prints the live records that cite a repository path, matching a citation written from a package root by suffix, as ADR 0121 defines, and listing everything below a directory.

Out: symbol resolution, any gate, and the `cited-path-changed` advisory itself, which reuses the matcher in its own slice.

## Decision

- The owner, 2026-12-14: build this read. Not taken in the same round: a declared forbidden-dependency rule; a review listing of Accepted decisions changed against a base.
- It needs no syntax tree ([research 0008](../research/0008-ready-made-tools-that-give-an-import-graph-or-an-ast-for-generated-views-and-record-to-code-links.md)).
- The owner, 2026-12-14: confirmed the playback of the three slices (this baseline, the read of the records that cite a file in issue 0180, the generated module view in issue 0181).
- The owner, 2026-12-14: the flag is `--cites` on `read records`, and a directory argument lists the records citing the directory or anything below it ([ADR 0123](../adr/0123-read-records-cites-lists-the-live-records-that-cite-a-repository-path.md)). Not taken: exact match only for a directory; the name `--governs`; the premise is wrong.

## Acceptance

1. Given a path that a live record cites in inline code, the read prints that record; given a path no record cites, it prints none and exits 0. Proof: the tests that run both.
2. A record citing `src/x.ts` is listed for `pkg/src/x.ts` when the suffix match of ADR 0121 holds. Proof: the test that runs it.
3. A retired record is not listed. Proof: the test that runs it.
4. Given a directory, the read prints the records that cite the directory or any path below it. Proof: the test that runs it.
