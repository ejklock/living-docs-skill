---
type: Issue
title: check names a missing bundle by its bare name and ignores paths after the first
description: living-docs check prints the bundle root as given rather than resolved, and check_bundle silently drops every path after the first.
status: closed
timestamp: 2026-11-27T20:46:35Z
---

## 0166. check names a missing bundle by its bare name and ignores paths after the first

## Context

Found in the review of issue 0158 (2026-11-27). `living-docs --docs-dir <absolute file> check` prints `bundle root not found: fileroot`, the bare name, while `manage fmt` prints the absolute path. `check_bundle` (`cli/src/commands/check.rs` near line 238) takes only the first of several path arguments and ignores the rest without saying so.

## Decision

- The refusal names the bundle root exactly as the caller gave it, before `resolve_target` narrows a path to its enclosing bundle, so `check` and `manage fmt` print the same string for the same argument. The original repro (`--docs-dir <absolute file>`) now prints that absolute path. Not taken: printing the bundle root `resolve_target` derived (it is a path the caller never passed, and `manage fmt` does not print it).
- More than one positional path is refused with exit 2, naming every path given. `check` gates one bundle, so a silent first-wins pick is a wrong verdict the caller cannot see. Not taken: checking every root in one run (one report per root would change `check`'s exit code and JSON shape for a call that has one bundle in mind anyway).
- The narrowings stay where they are: several records of one bundle go through `--changed-files`, several files through `--mermaid-only`, and the refusal names the latter so the sweep is still reachable.
- Proof: `cli/tests/check_bundle_paths.rs` — the `check`/`manage fmt` messages compared for one missing path, a second path named in the refusal, a single missing path still refused with exit 2.

## Acceptance

- `check` names a missing bundle root the same way `manage fmt` does.
- `check` with more than one path either checks each or refuses the extra ones with a message; it never drops them silently.

## Scope

In: `cli/src/commands/check.rs` path handling and its message. Out: other verbs.
