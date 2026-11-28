---
type: Issue
title: An issue's Plan holds each slice's criteria and their proofs
description: Acceptance stays the issue's user-visible contract with A ids and proofs, and Plan nests each slice's criteria with deciding cases and proofs, so coder briefs copy the issue instead of holding the only spec.
status: open
timestamp: 2026-11-28T12:09:40Z
---

## 0168. An issue's Plan holds each slice's criteria and their proofs

## An issue's Plan holds each slice's criteria and their proofs

The fine acceptance criteria of a sliced issue (deciding and hostile cases, proof commands) were born in the coder briefs under `.git/se-configs/briefs/`, outside the bundle, and never returned to the issue, so an issue's Acceptance went stale (issue 0163 still named the root `index.md` frontmatter key after ADR 0114 replaced it) and nothing tied a brief criterion to what the issue promised (owner, 2026-11-28).

### Scope

In: the issue section guide (`skills/living-docs/rules/issue-workflow.md`) and the issue template (`skills/living-docs/templates/issue.md`); the template is compiled into the binary and the guide is served by `read guide`, so the change ships in the next release and its notes name it. The Acceptance, Plan, Decision, description and Scope of the open issues 0163, 0164 and 0165. Out: any change to `check`, the registry or the verb surface; the brief tooling and its gate, which live in se-configs; closed issues.

### Decision

- Acceptance stays the user-observable contract of the whole issue: bullets `A1..An`, seven at most, one observable outcome each, each naming its proof when the issue closes (a test or command through the real caller, or the slice criteria that prove it). Every behaviour a bullet or the Decision states has a criterion, its own proof, or a line in Scope Out; an eighth bullet raises the split question, answered in the Decision (owner, 2026-11-28, on the advisor's design). Not taken: a higher cap or none, since merging bullets to fit is what hides obligations.
- Plan opens with the approach: the technical specification of how the issue is done, unsliced, citing the `A` bullets it serves and the contracts slices share; an approach expensive to reverse becomes an ADR. When slicing is known, the ledger follows: one `S<n>: <behavior> | files: … | after: …` line per slice and, nested under it before its first dispatch, its criteria `S<n>.C<m> (A<k>): behavior with its deciding and hostile cases`; after a hand-back passes review each gains `proof: <the brief's command> @ <commit>`. An issue with an obvious approach and one slice has no Plan, and its Acceptance bullets carry the proofs (owner, 2026-11-28).
- The coder brief of task `<issue>-S<n>` copies `S<n>.C<m>` as its criterion `C<m>` with the same text and adds the proof command; a later round keeps those ids. A repair criterion, one that names nothing a caller or user can observe (a gate finding, module order, a lint), takes the id `R<m>` and stays in the brief; a review finding that changes observable behaviour is a criterion change and goes to the Plan first. Tests never cite the ids (session, 2026-11-28).
- A change made during execution (an owner decision, a brief fix, a review finding that changes behaviour) enters the issue at the highest layer it alters and is carried down in the same commit, before the next brief of any slice: a new or reversed Decision bullet rewrites the bullet it replaces in place, so no two bullets in force contradict, and ends with `Changes: <A ids, S ids, description, Scope>` or `Changes: none`; the same edit fixes those layers, and a delivered criterion whose behaviour changes loses its `proof:` line. A bullet that contradicts an Accepted ADR amends or supersedes the ADR first. The session alone edits the issue; the coder reports `plan_wrong` or a deviation; the reviewer receives the issue's contract tier and the slice's Plan lines beside the brief and marks any finding that changes observable behaviour (owner, 2026-11-28).
- Older bundles adopt the format when an open issue gets its first brief; closed issues are never rewritten (issue-workflow rule on historical bodies, ADR 0064).
- Not taken: every slice criterion in Acceptance (option A, applied briefly to 0163 and 0165), which bloated the contract tier and dropped an issue-level rule; an issue as a folder with slice files, which fails `check` today, touches about 22 source files and an ADR for issues of median 35 lines; a `plan` verb, which breaks the four-verb surface of ADRs 0076 and 0078 while `write set <ref> section Plan` already writes the layer; a registered `Verification` section or a `spec` record type, which ADR 0064 and ADR 0057 argue against; a `check` advisory for unproven bullets, which reopens ADR 0057 (advisor, 2026-11-28).

### Acceptance

- A1 — the issue guide and template describe Acceptance as the contract with `A` ids and proofs, Plan as the approach followed by the slice ledger with nested `S<n>.C<m> (A<k>)` criteria and proofs, the `R<m>` repair ids, and the change rule with its `Changes:` line. Proof: `grep -n 'S<n>.C<m>' skills/living-docs/rules/issue-workflow.md skills/living-docs/templates/issue.md` and `grep -n 'Changes:' skills/living-docs/rules/issue-workflow.md`.
- A2 — issues 0163, 0164 and 0165 follow the format: Acceptance as `A` bullets, a Plan that opens with the approach, every delivered criterion with its proof, a description and Scope that match their Decision, and no two Decision bullets in force that contradict. Proof: `living-docs check` passes and the three files read as described.
- A3 — the gate that checks brief criteria against the issue's Plan is requested from the se-configs session, which owns `brief-lint` and `brief-new`. Proof: the message sent, named in the Outcome.
- A4 — an issue measures cost and benefit per delivered slice (tokens, rounds, criteria, defects review caught that the suite and gate missed) before further process work. Proof: the issue number, named in the Outcome.

### Outcome

- se-configs took the brief gate (A3): its ADR 0062 (Accepted) and issue 0232 (open, not yet built), received 2026-11-28 from the se-configs session; the slice checks run when a task resolves to a living-docs issue whose Plan has `S<n>.C<m>` lines, and every brief gains `<source_acceptance>` with `ac="A<k>"` on each criterion. The session reported that the resolution rule must read the leading `NNNN-` of `<issue>-S<n>` task ids before the branch, since one branch carries several issues.
