---
type: Issue
title: Measure the git program calls against a git library
description: check spent up to 12.9 of 14.2 seconds repeating one history search per cited path; the owner kept the git program and each record's history is now read once.
status: closed
timestamp: 2026-12-14T04:25:22Z
---

## 0183. Measure the git program calls against a git library

## Context

living-docs reads git by running the `git` program, in `fs-store/src/`, `cli/src/doc_gate.rs` and `living-docs-core/src/check/mermaid.rs`. Each call starts a process and parses its text output, and `check` depends on a `git` program on the host. On 2026-12-14 the owner asked whether a ready-made git crate would serve better than these calls.

The `path-missing` baseline of [issue 0186](0186-path-missing-misses-a-cited-path-that-left-before-the-record-s-latest-edit.md) looks for the commit where a citation entered the record. It ran one `git log -S` per cited path that is missing today, and each one walked the repository's history again.

## Scope

In: what the git calls cost in a `check` run over a large bundle; whether a git library covers each call, the history search by content included; and the change the owner chooses from those two results.

Out: the `path-missing` rule itself, which issue 0186 owns. Its findings stay the same.

## Decision

- The owner, 2026-12-14: open this issue and measure after the recount of issue 0186. Not taken: switching to the `gix` crate now; keeping the calls as they are without measuring; the premise is wrong.
- The owner, 2026-12-25, with the measurement and the table below in view: keep the `git` program and read each record's history once. Not taken: moving the calls to the `gix` crate, which has no search by content, so the slowest part would be written and kept by hand; leaving the calls as they were; the premise is wrong.

## Acceptance

1. A measurement names, for the largest bundle probed in issue 0186, the wall time of `check` and the share spent in `git` processes. Proof: the first table of Measurement.
2. A table lists the calls and, for each, whether the candidate library covers it, with the documentation page that shows it. Proof: the second table of Measurement.
3. The owner chooses between a library and the calls as they are, with the two results above in view. Proof: the bullet of 2026-12-25 in Decision.
4. `check` reads a record's history once, however many missing paths it cites. Proof: `cargo test -p living-docs --test check_path_missing_reads`.
5. Each answer equals the one of `git log -S`, whatever the user's git settings. Proof: `cargo test -p fs-store --lib record_history`.

## Measurement

2026-12-25, release builds before and after the change, `living-docs check docs` over the five bundles of issue 0186. Time inside `git` is the sum that `GIT_TRACE2_EVENT` records at the exit of each process, in one more run with the trace on.

| Bundle | `check` before | In `git` | Of it `git log -S` | `check` after |
|---|---|---|---|---|
| agent-memory, 486 files, the slowest | 14.2 s | 13.4 s | 12.9 s in 363 calls | 4.2 s |
| quality-gate-reports, 507 files | 3.7 s | 2.9 s | 2.5 s in 126 calls | 1.9 s |
| relent, 561 files, the largest | 3.0 s | 1.6 s | 1.2 s in 169 calls | 1.7 s |
| se-configs, 388 files | 1.8 s | 1.1 s | 0.8 s in 165 calls | 1.1 s |
| this repository, 339 files | 1.3 s | 0.8 s | 0.7 s in 39 calls | 0.9 s |

- The cost is the repeated walk, not the process: a call that walks nothing takes 1 to 4 ms.
- `check --json --advisories docs` printed the same bytes before and after on all five.

What `gix` 0.91 offers for each call, read in [its `Repository` type](https://docs.rs/gix/0.91.0/gix/struct.Repository.html) and in the crate's source:

| Call | In `gix` |
|---|---|
| `config --get` | yes, `config_snapshot` |
| `rev-parse --is-shallow-repository` | yes, `is_shallow` |
| `ls-tree -r -t` | yes, a tree traversal |
| `ls-files` for tracked and new files | in parts, `index_or_empty` and `dirwalk` |
| `ls-files --deleted` | in parts, `status` |
| `ls-files -- '*.md'` | in parts, `index_or_empty` and a pathspec |
| `rev-parse --git-path hooks` | no direct call; `core.hooksPath` is readable from the configuration |
| `log --diff-filter=A --follow` | no; `rev_walk` walks commits, and the path filter and the rename following are left to the caller |
| `log -S` | no; the crate's source names no search by content |

