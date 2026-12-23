---
type: Issue
title: A session line test leaves its scratch directory behind
description: hook_exits_zero_and_stays_one_line_without_a_cli creates target/tmp/session-context-no-cli and never removes it.
status: closed
timestamp: 2026-11-27T20:46:57Z
---

## 0167. A session line test leaves its scratch directory behind

## Context

Found in the review of issue 0157 (2026-11-27). The test `hook_exits_zero_and_stays_one_line_without_a_cli` in `cli/tests/session_context_line.rs` creates `target/tmp/session-context-no-cli` and never removes it, and it rebuilds the script path by hand instead of using the file's run helper. It does no harm today.

## Decision

- The test takes `common::Scratch`, the workspace's scratch guard: it removes its whole root in `Drop`, so a failing assertion (a panic unwinding) still cleans up, and its directory name carries the pid, the clock and a per-process counter, so two runs never share a path. Not taken: `remove_dir_all` at the end of the test body — a failing assertion never reaches it, which is the leak this issue reports; a fixed name under `CARGO_TARGET_TMPDIR` — the other half of the same leak.
- The run without a `living-docs` binary now goes through this file's helpers, so the hook script's path is built in one place instead of a second time inside the test.
- Proof: `cargo test --test session_context_line` passes and leaves nothing under the system temp directory or `target/tmp` after the run.

## Acceptance

- The test removes its scratch directory, also when an assertion fails, and uses a unique path per run.

## Scope

In: `cli/tests/session_context_line.rs`. Out: the hook script.
