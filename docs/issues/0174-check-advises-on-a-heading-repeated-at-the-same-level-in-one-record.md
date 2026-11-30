---
type: Issue
title: check advises on a heading repeated at the same level in one record
description: A record holding the same heading twice at one level passes check with no finding; check reports it as an advisory naming each line.
status: closed
timestamp: 2026-11-29T12:25:58Z
---

## 0174. check advises on a heading repeated at the same level in one record

`living-docs check` reports nothing when one record holds the same heading twice at the same level. A domain record in a consumer bundle held three `## Rules` blocks and passed with `violations: []` (research 0007, defect D4); `write set … section` then edits only the first (issue 0172, D3), so the record silently diverges from what a reader of the later blocks sees.

### Scope

In: a `check` finding for a heading text repeated at the same level within one record body, on every registry type; its help line in `check --help`; its tests. Out: repeated `###` headings under different parent sections (a `### A` under two different `##` is legitimate); repairing the record (a hand edit of the body); promoting the finding to a violation, which follows ADR 0095's promotion path once a consumer bundle shows its counts.

### Decision

- Opened from issue 0173 (2026-11-29), defect D4 of research 0007.
- The finding starts as an advisory under ADR 0095, kind `duplicate-heading`; the advisor's review of issue 0173 found that issue 0172 scopes `check` out, so this is its own issue.
- Two headings are the same when their text matches exactly and they share a level and a parent section. Not taken: comparing case-insensitively (a heading is a section's name, as issue 0172 decides).

### Acceptance

- A1 — A record with `## Rules` twice at the top level gets one `duplicate-heading` advisory naming both lines; the exit code does not change. Proof: a check test.
- A2 — `### A` under two different `##` sections gets no finding; `## Rules` and `## Rules (x)` get no finding. Proof: a check test.
- A3 — `check --help` lists the kind. Proof: the help completeness test.
