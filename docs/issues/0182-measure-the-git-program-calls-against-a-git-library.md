---
type: Issue
title: Measure the git program calls against a git library
description: Measure what the seven git program calls cost in a check run and whether a git library covers each of them, so the owner can choose between a library and the calls as they are.
status: open
timestamp: 2026-12-14T04:25:22Z
---

## 0182. Measure the git program calls against a git library

## Context

living-docs reads git by running the `git` program: seven call sites in production code, five in `fs-store/src/git.rs`, one in `cli/src/doc_gate.rs` and one in `living-docs-core/src/check/mermaid.rs`. No git library is linked. Each call starts a process and parses its text output, and `check` depends on a `git` program on the host. On 2026-12-14 the owner asked whether a ready-made git crate would serve better than these calls.

The `path-missing` baseline of [issue 0179](0179-path-missing-misses-a-cited-path-that-left-before-the-record-s-latest-edit.md) adds a search through a record's history for the commit where a citation entered, one more call per cited path that is missing today. Its recount over five bundles measures what `check` costs with the calls as they are.

## Scope

In: measuring what the git calls cost in a `check` run over a large bundle, and whether a git library covers each of the seven calls, the history search by content included.

Out: any change to the calls before that measurement; the `path-missing` baseline itself, which issue 0179 owns.

Not yet specified: which library, and whether every call moves or only the ones on the hot path.

## Decision

- The owner, 2026-12-14: open this issue and measure after the recount of issue 0179. Not taken: switching to the `gix` crate now; keeping the calls as they are without measuring; the premise is wrong.
- Not verified by the session: whether `gix` offers the history search by content that `git log -S` gives. The `ael-ast` crate that issue 0181 adopts already depends on `gix` 0.91, so that library enters the dependency tree with it either way.

## Acceptance

1. A measurement names, for the largest bundle probed in issue 0179, the wall time of `check` and the share spent in `git` processes. Proof: the command and its output in this issue.
2. A table lists the seven calls and, for each, whether the candidate library covers it, with the documentation page that shows it. Proof: the table in this issue.
3. The owner chooses between a library and the calls as they are, with the two results above in view. Proof: the dated line in Decision.
