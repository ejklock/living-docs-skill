---
type: ADR
title: An Accepted ADR is consolidated by an agent that follows a guide topic, on the records check names
description: check names Accepted ADRs with a loose amendment; an agent rewrites each one by a guide topic, checking every statement in the code, and a second agent checks the text. No new operation.
owner: Evaldo Klock
status: Proposed
timestamp: 2026-12-24T10:42:43Z
---

# 0126. An Accepted ADR is consolidated by an agent that follows a guide topic, on the records check names

## Context

An Accepted ADR is edited in place ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)). Many are not: a later change is added as a note, a quote or a heading beside the old text, and the reader has to work out which of the two holds. On 2026-12-24, in three bundles with 213 Accepted ADRs, 48 carried such an amendment.

The first design had the binary do part of the work, in a new operation named `read consolidation`. It would list the facts of one ADR before the rewrite, and name what left the text after it. A trial on this repository compared it, as a script, with a written procedure alone:

- Four ADRs that carry an amendment (0027, 0075, 0078 and 0104) were each rewritten twice, by separate agents of one model: one with the procedure, one with the procedure and the script. A third agent compared the two texts with the code, without knowing which was which.
- **The script changed nothing that was measured.** Each group left 4 false statements in its four texts, and neither lost a rule or a rejected alternative without saying so. The agents with the script used about 10% more tokens. The rule fixed before the trial asked for a better text in three of the four.
- **An amendment is a sign of a record that is out of date as a whole.** The four committed texts held one or two amendments each. The agents reported 8 to 12 false statements in each, for example an operation that had been removed.
- It was one run for each text, so a small gain is not ruled out.

An earlier rewrite in another bundle showed the same: the worst error was a setting that no part of the program honors, and only reading and running the code found it.

## Decision

We will consolidate an Accepted ADR with an agent that follows a guide topic, on the records that `check` names. The binary gains no operation for it.

- **`check` names the records.** The `dated-note` advisory covers every form of amendment in use ([issue 0189](../issues/0189-check-names-an-amendment-left-beside-the-text-of-an-accepted-adr-in-every-form-in-use.md)).
- **A guide topic, `consolidation`, gives the procedure the trial used:**
  1. Read the record, the records its amendments name and the records that link to it.
  2. Check every statement the code can confirm or deny, and run what can be run. A statement not checked is not confirmed.
  3. Write each amendment into the text it amended. Drop the amendment, the delivery history and what no longer holds.
  4. Keep every rejected alternative with its reason, every accepted cost that still holds, and the reason for the decision.
  5. Correct the title and the description when they state something false.
  6. Compare with the committed text, and say for each item that left where it went or why it no longer holds.
  7. Where the code and the record disagree about what was decided, write what the code does and list the conflict for the owner.
- **Another agent checks the new text against the code** before it is committed. In the trial it found a false statement in seven of the eight texts.
- **The topic also holds the procedure for closed issues** of [ADR 0125](0125-each-decision-has-one-home-by-how-long-it-holds-and-a-closed-issue-keeps-none-in-force.md).

Rejected alternatives:

- **`read consolidation`, the operation described above.** It cost tokens and code and gave no better text.
- **A verb that rewrites the record.** It would have to choose what still holds, which is judgement, and the binary does not judge ([ADR 0001](0001-living-docs-cli.md)).
- **Choosing records by changed code files.** In the three bundles, 82 of the 119 records that cite an existing code file cite one that changed after the record did. That is too many to act on, and it missed two of the first three records found to need the work.
- **The drift skill ([ADR 0075](0075-doc-to-code-drift-is-an-advisory-skill-whose-llm-judge-runs-outside-the-binary-through-a-configurable-command.md)) in place of the procedure.** It reports whether a record matches the code and rewrites nothing. An agent may run it first.
- **A `check` violation for an amendment.** A new rule starts as an advisory ([ADR 0095](0095-a-new-check-rule-starts-as-an-advisory-and-becomes-a-violation-only-by-a-later-adr-that-counts-it-over-real-bundles.md)), and 48 records would fail at once.

## Consequences

**Easier / gained:**
- Records that need the work are named, instead of found by chance.
- The rewrite corrects the whole record, not only the amendment.
- No new operation to build, teach and keep.

**Harder / accepted trade-offs:**
- Each record costs an agent's reading of the code, about 100,000 tokens in the trial, and a second agent's check.
- An Accepted ADR that is out of date and carries no amendment is not named.
- Nothing mechanical stops a rewrite that drops a rejected alternative. The report of step 6 and the second agent are the guard.

**Follow-ups:**
- An issue for the guide topic, opened when this is Accepted. It waits for the trial of ADR 0125, which holds every change to the teaching texts.

## Verification

**Implementation impact:** `living-docs-core/src/check/dated_note.rs` and `skills/living-docs/rules/`.

**Verification criteria:**
- `check` names an Accepted ADR with an undated `> Amended by` quote and one with a `## Annotation 2026-10-15` heading, and still exits 0.
- `living-docs read guide consolidation` prints the seven steps and the second agent's check.
