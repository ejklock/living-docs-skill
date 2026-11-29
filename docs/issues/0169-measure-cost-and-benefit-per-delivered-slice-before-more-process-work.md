---
type: Issue
title: Measure cost and benefit per delivered slice before more process work
description: A per-slice table of tokens, rounds, criteria and review-caught defects decides whether the dispatch process pays for itself before any further process change.
status: open
timestamp: 2026-11-28T12:40:38Z
---

## 0169. Measure cost and benefit per delivered slice before more process work

## Measure cost and benefit per delivered slice before more process work

The process around living-docs (briefs, full and narrow reviews, advisor rounds) grew faster than the delivered work: since v0.36.0 the html-site branch carried 4 feature commits against 6 docs commits and four advisor rounds on issue format, and 138 of the last 300 commits are docs (advisor, 2026-11-28). The owner asked whether the project became a token sink. No number answers it today: the briefs record only the token cap, not the usage.

### Scope

In: a table per delivered slice of the html-site branch and of tasks 0157 to 0162 with tokens used (session, coders, reviewers, advisors), rounds, criteria count, and defects found by review that the suite and the gate missed; the source of the token counts. Out: changing the process before the numbers exist.

### Decision

- Count the benefit beside the cost: a review that caught a defect the suite and `se-gates check` missed is the return on its tokens (advisor, 2026-11-28). Not taken: tokens alone.
- Reuse the design of issue 0153 and Research 0006 for the measurement and its write-up.

### Acceptance

- A1 — a research record holds the per-slice table and names where each token count came from; a slice with no token source says so. Proof: the research record's path.
- A2 — the record states, from the table, which review and brief steps paid for themselves and which did not, and proposes the process change it supports, if any. Proof: the research record's conclusion.
