---
type: ADR
title: read consolidation gives the facts to rewrite an Accepted ADR and names what left its text
description: The binary finds Accepted ADRs with unmerged amendments, gathers the facts of one and compares its text with the last commit; the agent judges and rewrites with a guide topic.
owner: Evaldo Klock
status: Proposed
timestamp: 2026-12-24T10:42:43Z
---

# 0126. read consolidation gives the facts to rewrite an Accepted ADR and names what left its text

## Context

An Accepted ADR is edited in place ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)). Many are not: a later change is added as a note, a quote or a heading beside the old text, and the reader has to work out which of the two holds.

Measured on 2026-12-24, on three bundles with 213 Accepted ADRs:

- **48 carry an amendment as a note, a quote or a heading.** The `dated-note` advisory named 3 of them. It missed `> Amended by [ADR …]`, which has no date, and a dated heading such as `## Annotation 2026-10-15`.
- **Three were rewritten by an agent as a trial,** from 3,504 words to 1,856. Links, cited paths, headings and bold list items that left the text were then listed by a script. Every rejected alternative on that list had been reworded or moved into the decision, which only a reading against the old text could show. The script missed one: an option kept in a table, dropped on purpose because it concerned a removed mode.
- **The worst error was not mechanical.** One record said that a setting selects a second database. No part of the program honors it, and the record's own verification commands pass. Only reading and running the code showed it.
- **A changed file does not say which record to rewrite.** 82 of the 119 records that cite an existing code file cite one that changed after the record did. Two of the three rewritten records are not among them: one cited no code file that still exists, and the two files the other cited had not changed.

[ADR 0125](0125-each-decision-has-one-home-by-how-long-it-holds-and-a-closed-issue-keeps-none-in-force.md) rejects a `consolidate` verb because the work is judgement, which the binary does not do ([ADR 0001](0001-living-docs-cli.md)). That holds for the rewriting. Finding the records, gathering the facts and comparing two texts need no judgement.

## Decision

We will split the rewrite of an Accepted ADR: the binary finds the records, gathers the facts and names what left the text; the agent judges and writes.

| Step | Who | With |
|---|---|---|
| Find the records | binary | `check`, whose `dated-note` advisory names every form in use |
| Gather the facts of one record | binary | `read consolidation <TYPE/NNNN>`, new |
| Verify each statement in the code, then rewrite | agent | a guide topic, `consolidation` |
| Name what left the text | binary | the same `read consolidation` |
| Settle what the code and the record disagree on | owner | the agent's question |

**`dated-note` widens.** It also names a quote that opens with "Amended by" or "Amended", with no date, and a heading that opens with an amendment word and a date. "Annotation" joins the words. It stays an advisory on Accepted ADRs.

**`read consolidation <TYPE/NNNN>`** answers for one Accepted ADR and writes nothing. Any other record exits 2. It prints:

1. the lines that hold an amendment;
2. the cited paths that no longer exist, and the links to retired records;
3. the live records that link to it;
4. when the text differs from the record's last commit, what is in the commit and not in the text: headings, link targets, cited paths, the bold opening of list items and the first cell of table rows. The last two are how rejected alternatives are written. Two spellings of one link target count as the same.

It says "left the text", never "lost": the author answers for each item. The exit code is 0 whatever it finds. The MCP `read` tool gains the same operation ([ADR 0078](0078-an-mcp-front-serves-the-bundle-over-stdio-as-write-read-manage-and-check-tools-from-the-living-docs-mcp-subcommand.md)).

**The guide topic `consolidation`** tells the agent to read these facts, check each statement in the code and run what can be run, keep only what holds, keep the rejected alternatives, bring conflicts to the owner, and answer for each item that left the text. ADR 0125's topic for closed issues is a part of the same topic.

Rejected alternatives:

- **A verb that rewrites the record.** It would have to choose what still holds, which is the judgement ADR 0001 keeps out.
- **A guide topic alone, with no new operation.** The facts exist today in `check`, `read records --links-to` and git, but the comparison does not, and an agent that dropped something is the one least likely to notice.
- **A separate command that lists candidates.** `check` already names records by advisory kind.
- **Choosing records by changed code files.** It names 82 of 119 and misses two of the three that needed the work.
- **The drift skill ([ADR 0075](0075-doc-to-code-drift-is-an-advisory-skill-whose-llm-judge-runs-outside-the-binary-through-a-configurable-command.md)).** It asks a model whether the record matches the code. It neither prepares a rewrite nor compares two texts. An agent may run it first.
- **A `check` violation when an alternative leaves the text.** Dropping one can be right, and `check` would need the earlier text on every run.
- **`write set <ref> body`, to replace a whole body.** The author already edits the body as a file or by section.
- **A flag that compares with another commit.** The author compares before committing, and a reviewer has the diff of the pull request.

## Consequences

**Easier / gained:**
- Records that carry a loose amendment are named, instead of found by chance.
- A rewrite cannot drop a rejected alternative written as a bold list item or a table row without the comparison naming it.

**Harder / accepted trade-offs:**
- The wider advisory fires on 48 records in the three bundles measured.
- The comparison reads structure, not meaning: a rule deleted from the middle of a paragraph is not named, and a reworded item is named although nothing was lost.
- After the commit there is nothing left to compare.
- Finding a false statement still depends on the agent reading and running the code.

**Open until measured, before this is Accepted:**
- Whether the operation helps more than the guide topic with today's commands. Try both on a few of the 48 records, with a script in place of the operation, before any code.

**Follow-ups:**
- [Issue 0189](../issues/0189-check-names-an-amendment-left-beside-the-text-of-an-accepted-adr-in-every-form-in-use.md): the wider `dated-note`, which does not depend on the rest.
- An issue for the operation and the guide topic, opened when this is Accepted. The topic also waits for the trial of ADR 0125.

## Verification

**Implementation impact:** `living-docs-core/src/check/dated_note.rs`, a new `read` operation in `living-docs-core/src/commands/` and `cli/src/commands/`, a `DocStore` method that reads a record's text at its last commit, its adapter in `fs-store/src/git.rs`, the `read` tool in `mcp/src/tools.rs`, and `skills/living-docs/rules/`.

**Verification criteria:**
- `check` names an Accepted ADR with an undated `> Amended by` quote and one with a `## Annotation 2026-10-15` heading. It does not name a `## Verification 2026-10-24` heading, a dated list item or a Deprecated ADR.
- With a bold list item, a table row, a link and a cited path removed since the last commit, the operation names the four. With the same link written in another form, it does not name the link.
- An unchanged record, a record never committed and a bundle outside git print no comparison and exit 0; the last two say why.
- A closed issue, a Deprecated ADR and an unknown reference exit 2.
- The record's bytes are the same before and after the operation.
- The CLI's JSON and the MCP answer are equal for the same record.
