---
type: Issue
title: Teach when each optional record type fits and advise on missing coverage in check
description: The session line and MCP instructions say when a view, domain record, research note or constitution fits, write new adr suggests the missing neighbour, and check gains non-blocking coverage advisories.
status: closed
timestamp: 2026-11-27T19:32:31Z
---

## 0165. Teach when each optional record type fits and advise on missing coverage in check

## Context

The owner observed on 2026-11-27 that the authoring model uses the optional record types (architecture views, domain records, research notes, the constitution, a PRD) only when told to. The session line and the MCP instructions teach ADRs, issues and the Decision section, but not when the other types fit; this is an inference about the cause. Scaffolding optional records when a bundle is created was considered and rejected: an unfilled slot fails `check`, and the ADR conventions' materiality rule forbids manufacturing a record per layer.

## Decision


- Teach at the point of use and add coverage advisories (owner, 2026-11-27): the session line and the MCP discovery instructions name the trigger for each type (an architecture change: a view; a domain term or business rule: a domain record; external evidence behind a choice: a research note; scope and non-negotiables: the constitution); `write new adr` suggests a neighbour record that is missing; `check` gains non-blocking advisories for missing coverage. Not taken: teaching only, without advisories; scaffolding optional records when the bundle is created.
- The new advisory kinds change `check`'s output contract, so an ADR records them before code.
- The MCP instructions no longer carry the teaching sentence: issue 0170 trims them to what picks a tool and moves the authoring rules to the guide the `read` tool serves (session, 2026-11-28). Changes: A3, S2.C2 (its proof dropped until issue 0170's S1 delivers it).

## Acceptance


- A1 — ADR 0117 names each coverage advisory kind, its trigger and why it never fails the gate. Proof: `docs/adr/0117-check-advises-on-missing-constitution-architecture-view-and-domain-coverage-without-failing.md`, Accepted in 59e9db3.
- A2 — `check` advises on a bundle that lacks a constitution, an architecture view or a domain record by ADR 0117's rules, and its exit code never changes because of them. Proof: the criteria of S1 in Plan.
- A3 — the session line and the guide served over MCP teach when each optional record type fits, and `write new adr` names the coverage the bundle lacks. Proof: the criteria of S2 in Plan.

## Scope

In: the session hook line, `mcp/src/instructions.rs`, `write new adr`'s ask, `check` advisories, an ADR. Out: creating records automatically.

## Plan



Approach: one core function, `check::missing_coverage`, counts the records in force by registry type and returns the missing coverage; the `check` pass reports each as an advisory anchored on the bundle-root index, and the `write new` front formats the same result as one standard-error hint, so there is one rule for both.

- S1: `check` reports `coverage-constitution`, `coverage-view` and `coverage-domain` advisories by ADR 0117's rules, leaving the exit code unchanged | files: `living-docs-core/src/check/coverage.rs`, `living-docs-core/src/check/mod.rs`, `living-docs-core/src/check/kinds.rs` | after: none
  - S1.C1 (A2): `coverage-constitution` fires from 1 ADR in force without a constitution, stays silent with none or with a constitution, and ignores a retired ADR. proof: `cargo test -p living-docs-core check::coverage::tests::constitution` @ b1bf342
  - S1.C2 (A2): `coverage-view` fires from 3 Accepted ADRs without an architecture view and stays silent with 2, with Proposed ones, or with a view. proof: `cargo test -p living-docs-core check::coverage::tests::view` @ b1bf342
  - S1.C3 (A2): `coverage-domain` fires from 3 ADRs or issues without a domain record and stays silent with 2 or with a domain record; a store whose listing fails yields nothing and no panic. proof: `cargo test -p living-docs-core check::coverage::tests::domain` @ b1bf342
  - S1.C4 (A2): through the binary the advisories leave the exit code at 0, appear in the summary, under `--advisories` with their message text, and in `--json` anchored on the bundle-root `index.md`. proof: `cargo test -p living-docs --test check_coverage --test check_advisory_summary` @ b1bf342
  - S1.C5 (A2): each message names the missing type and the triggering count, singular for one ADR, and no threshold number is restated outside the rule. proof: `cargo test -p living-docs-core check::coverage` @ b1bf342
- S2: the session line and the MCP instructions name each optional type's trigger, and `write new adr` prints the missing-coverage hint on standard error | files: `skills/living-docs/hooks/session-context.sh`, `mcp/src/instructions.rs`, `cli/src/commands/new.rs` | after: S1
  - S2.C1 (A3): the hook still prints exactly one line, and it holds the exact teaching sentence. proof: `cargo test -p living-docs --test session_context_line` @ fed2c7b
  - S2.C2 (A3): the skill text served by `read` with operation `guide` holds the teaching sentence, and the MCP instructions point to the guide (delivered by issue 0170's S1). proof: `cargo test -p living-docs-mcp --test stdio_server discovery` @ 028d353
  - S2.C3 (A3): `write new adr` prints one standard-error line naming every missing coverage in the rule's order with its `write new` type; nothing for an issue on a bundle that lacks a constitution, under `--quiet`, or on stdout with `--json`. proof: `cargo test -p living-docs --test new_coverage_hint` @ fed2c7b
