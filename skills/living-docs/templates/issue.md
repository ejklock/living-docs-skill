---
type: Issue
title: <Issue title>
description: <One sentence — the change and its motivation.>
status: open
timestamp: <ISO 8601 datetime>
---

## <Issue title>

{{SUMMARY: the change and why; link the ADR or PRD it implements with a relative link, e.g. Implements [ADR NNNN](../adr/NNNN-slug.md)}}

### Scope

{{SCOPE: what is included; for a removal or refactor, what is explicitly kept}}

### Decision

{{DECISION: any cheap-to-reverse choice made here, with the option not taken; remove the section when the issue decides nothing}}

### Acceptance

- A1 — {{ACCEPTANCE_CRITERION: an observable, testable condition of the whole issue; at close it names its proof}}

### Plan

{{PLAN: the approach first (how, unsliced, citing the A bullets); then, once sliced, the ledger: `S<n>: behavior | files: … | after: …`, each with its nested criteria `S<n>.C<m> (A<k>): behavior with deciding and hostile cases`, and `proof: <command> @ <commit>` once delivered; Plan is detail tier, so `read records --contract` omits it; a one-commit change with an obvious approach removes this section}}
