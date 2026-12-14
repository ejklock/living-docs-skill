---
type: ADR
title: Uniform brace markers for body placeholders
description: "Body placeholders in the registered templates are brace-delimited slots, {{NAME}} or {{NAME: hint}}, that a tool finds by name and check fails on when left unfilled."
owner: Evaldo Klock
status: Accepted
timestamp: 2026-08-03T16:46:20Z
---

# 0030. Uniform brace markers for body placeholders

## Context

Body placeholders in the record templates once used angle brackets that carried their own hint text, such as `<the choice, in active voice — specific and testable>`. A tool that fills a placeholder by exact-string or regex replacement had to match that prose punctuation verbatim, and one character of mismatch broke the edit. [Issue 0022](../issues/0022-template-placeholders-are-fragile-for-programmatic-editing.md) hit this while living-docs was the issue tracker of a heavily automated repository.

Two placeholders are outside this decision. The frontmatter `title` and `description` are filled by `write new` and `write set`. The `NNNN-<slug>` link path is a single word with no punctuation inside.

## Decision

We will write every body placeholder in the registered templates as a brace-delimited slot, `{{NAME}}` or `{{NAME: hint}}`.

1. **Marker syntax.** `NAME` is a short `SCREAMING_SNAKE_CASE` slug, as in `{{DECISION}}`. Names need not be unique: a repeated list item or table cell may reuse one.
2. **The hint lives in the slot.** A slot may carry its authoring hint after the name, as in `{{CONTEXT: the forces at play}}`, so the guidance leaves the record when the author fills the slot. A tool finds a slot by its `{{NAME` prefix and never has to match the hint text.
3. **An unfilled slot fails the gate.** `check` reports a record whose body still holds a slot. A slot shown inside code formatting is ignored, so a record that documents the syntax is not flagged.
4. **Frontmatter placeholders and `NNNN-<slug>` link paths are unchanged**, as Context states.
5. **The title heading keeps its angle brackets.** `# NNNN. <Short decision title>` is filled by `write new` from the title and the allocated number (`fill_heading` in `living-docs-core/src/commands/new/fill.rs`), so neither an author nor an outside tool edits it.

A fitness function asserts that no registered template body holds an angle-bracket span with a space inside, so a template edit cannot bring the fragile form back.

Rejected alternatives:

- **Keep the angle-bracket placeholders.** They are the fragility issue 0022 reports.
- **A bare `{{NAME}}` token with the hint as prose or a comment beside it.** This was the first form of this decision. A hint outside the slot does not leave with it, so it stays in the filled record.

## Consequences

**Easier / gained:**
- A tool locates a slot by a stable `{{NAME` prefix, whatever hint follows it.
- The convention is checked by a test over the templates and by `check` over the records, not only documented.
- A filled record carries no leftover authoring guidance.

**Harder / accepted trade-offs:**
- A hint may hold punctuation, so a tool that matches the whole slot text, hint included, is as fragile as before; it must match by name.
- A record that quotes a slot outside code formatting fails `check`.

**Follow-ups:**
- None open. `write new --body` and `write set <TYPE/NNNN> section` fill a body without editing a slot.

## Verification

**Implementation impact:** the templates under `skills/living-docs/templates/`, `living-docs-core/src/check/placeholder.rs` (the unfilled-slot violation), `living-docs-core/src/commands/new/fill.rs` (the title heading) and `living-docs-core/src/doc_type/template_tests.rs` (the fitness function).

**Verification criteria:**
- The fitness test iterates the registered doc types and fails when a template body, outside comments and code, holds an angle-bracket span with a space inside.
- A record whose body holds `{{NAME}}` or `{{NAME: hint}}` outside code formatting fails `check`.
- A record scaffolded by `write new` has its title heading filled.

# References

<!-- Optional (OKF §8). External sources backing claims in Context. -->
[1] [Issue 0022](../issues/0022-template-placeholders-are-fragile-for-programmatic-editing.md) — the fragility problem this ADR resolves.
[2] [ADR 0029](0029-the-status-vocabulary-is-per-doc-type-sourced-from-one-doctypespec-field-not-one-global-list-validated-against-every-template-s-own-dialect.md) — same "unify a scaffold contract across registered types, backed by a fitness function" pattern.
