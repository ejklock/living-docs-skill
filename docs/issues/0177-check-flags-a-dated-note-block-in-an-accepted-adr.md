---
type: Issue
title: check flags a dated note block in an Accepted ADR
description: An Accepted ADR is edited in place; check reports a Note (YYYY-MM-DD) block so agents stop copying the precedent.
status: closed
timestamp: 2026-12-01T11:36:16Z
---

## 0177. check flags a dated note block in an Accepted ADR

## Context

On 2026-12-01, in quality-gate-reports, agents added dated "> Note (YYYY-MM-DD)" blocks to Accepted ADRs, against the rule that an Accepted ADR is edited in place and git history keeps the earlier text. Fourteen Accepted ADRs carried such blocks, and each new agent read them as the project's convention and added more. `living-docs check` passed on every one of them.

## Scope

- `living-docs check` reports a dated note block (a blockquote or paragraph opening with "Note (YYYY-MM-DD)" or "Update (YYYY-MM-DD)") in the body of an ADR whose status is Accepted.
- The finding names the file and line and states the rule: edit the Accepted ADR in place; git history keeps the earlier text.
- The finding is an advisory (kind `dated-note`), as ADR 0095 requires of a new rule.
- The same block opened by "Updated", "Amended", "Amendment", "Correction" or "Corrected" counts too: real bundles hold those forms.
- Out of scope: Deprecated or Superseded ADRs, and dated bullets inside sections the template defines as dated (such as an issue's Decision).

## Acceptance

1. A fixture ADR with status Accepted and a "> Note (2026-11-20)" block gets a `dated-note` advisory naming file, line and rule, and `living-docs check` still exits 0. Proof: the test that runs it.
2. The same block in a Deprecated ADR, and a dated bullet in an issue's Decision section, raise nothing. Proof: the test that runs them.
