---
type: ADR
title: Each decision has one home by how long it holds, and a closed issue keeps none in force
description: A rule in force lives in an ADR or a domain rule, a small session choice in its commit body, and closing an issue asks where its decisions went; existing bundles are consolidated once by a guide.
owner: Evaldo Klock
status: Proposed
timestamp: 2026-12-23T11:44:31Z
---

# 0125. Each decision has one home by how long it holds, and a closed issue keeps none in force

## Context

Three texts tell an agent to write every mid-work choice in the active issue's Decision section: the session line, `SKILL.md` and the opt-in decision prompt. [ADR 0057](0057-refocus-living-docs-on-a-decision-log-delete-bdr-cut-peripheral-verbs-and-check-advisories-and-consolidate-the-rule-corpus.md) set that home for a cheap choice. When the issue closes, `read` withholds it ([ADR 0083](0083-read-withholds-every-retired-record-closed-and-done-issues-included-and-read-all-brings-them-back.md)), with the decisions that still hold inside. The domain guide says to move a rule out at close, but nothing asks for it.

Measured on 2026-12-22 and 2026-12-23, on three bundles:

- Their retired issues hold 1,200 decision items in 57,276 words. One pass judged 246 to be rules still in force, 240 already stated in an ADR, and 704 to be replaced, finished work or shown by the code; 10 needed the owner. The 246 fit in 190 rules and 7,427 words. A second reader of the same model checked 108 items and found 13 minor losses and no real one. The owner has not read the rules.
- On three small tasks, one run each, the present texts put every choice in the issue. With the sentence below, the owner's decisions and the ones another slice reads stayed in the issue and the rest went to the commit. Total words did not fall (766 before, 872 after): the sentence moves text out of the records that need upkeep, it does not shorten it.
- In tasks picked because the easy path breaks a recorded decision, agents kept it in 0 of 12 runs without records and 12 of 12 with them.

Nobody has measured whether a person reads these records.

## Decision

We will give each decision one home, chosen by how long it must hold:

| What it is | Home | Ends |
|---|---|---|
| Expensive to reverse | an ADR | `Deprecated` |
| A rule in force that a competent person could break by choosing otherwise | a `###` rule in a domain record, with the option not taken and the issue it came from, as plain text | edited or deleted in place |
| A decision of the owner, or a choice another slice or issue must obey, while the work is open | the issue's Decision section | when the issue closes |
| Any other choice of the session | the body of the commit that carries it, one line with the option not taken | never; nobody maintains it |

- **One sentence in every text that teaches this:** "A choice goes in the body of the commit that carries it, one line with the option not taken. It goes in the issue's Decision only when the owner made it, or when another slice or issue must obey it; name which."
- **At close,** the author writes each Decision item that still holds as a domain rule or an ADR. The issue is then history: its text stays as it was and no one edits it again.
- **`write set <issue> status closed` asks.** When the issue's Decision section has text, the response adds one fixed question: does any of it still hold, and is it in an ADR or a domain rule? It names no item, judges nothing and leaves the exit code unchanged, as `write new adr` does ([ADR 0105](0105-write-new-adr-asks-whether-the-decision-contradicts-a-record-in-force.md)).
- **An existing bundle is consolidated once,** by an agent that follows a guide topic and writes with `write new domain`. It edits no closed issue and brings the owner only the conflicts, the promised work never done and the items it cannot judge.
- **A domain record groups its rules by the part of the subject a reader looks for.** Each group is a `##` heading and each rule a `###` heading that states what holds. Under it come one to three sentences when needed, then `Not taken:` and `Source:` (who decided, and the issue) as two bullets; `Not taken:` is left out when nothing was recorded. The markdown is the only source. A person may read it in the site `manage html` writes, which nobody edits.
- **The guide limits a domain rule** to 60 words and a record to 25 rules, and keeps out how the code works, file lists, module descriptions and delivery history.

This replaces the clause of ADR 0057 that puts a cheap choice in the issue. Materiality still decides what earns an ADR.

Rejected alternatives:

- **Change nothing.** Rules in force stay inside records that `read` hides, and the Decision section keeps growing.
- **Only ADRs, no issues.** An ADR needs Context and Consequences, too much for each of 190 rules, and open work still needs a scope and a plan.
- **Replace each closed item with a link to its rule,** as the domain guide says today. Tried in a scratch bundle on 0.40.0: renaming or deleting the rule then fails `check` on the closed issue, so closed issues would need upkeep forever.
- **A standing `check` advisory for closed issues with decisions.** It would fire on every issue closed before this decision.
- **An advisory on rule length.** ADR 0057 removed word budgets; the guide's limit alone held in 190 of 190 rules.
- **A page made by hand for people,** with a numbered drawing of the screen. One was made on 2026-12-23 and read well, but someone would have to redraw it at each change of the screen.
- **A `consolidate` verb that judges and rewrites.** That work is judgement, which the binary does not do ([ADR 0001](0001-living-docs-cli.md)). For an Accepted ADR, [ADR 0126](0126-an-accepted-adr-is-consolidated-by-an-agent-that-follows-a-guide-topic-on-the-records-check-names.md) measured an operation that gathers the facts and compares the texts, and it did not give a better one.
- **A formal proof for each decision.** Most are choices of design or taste with nothing to prove. A rule that has an executable check cites its path.

## Consequences

**Easier / gained:**
- A person reads one page per subject to learn what holds.
- Closed issues need no upkeep, and an agent finds a rule in force without opening them.

**Harder / accepted trade-offs:**
- Closing an issue costs a judgement, and the question can be ignored.
- A small choice is found by searching commits. A session that asked for a reason found it in 8 of 8 cases where the issue did not hold it; one that edits without asking was not tested.
- An old closed issue still shows a replaced decision to an agent that greps the tree.

**Open until measured, before this is Accepted:**
- Whether the owner uses the rule pages.
- What the session does with its own choice that is a lasting rule. 65 of the 246 items name no owner, and the sentence would leave such a choice in the commit.
- The trial in one bundle, which ends on 2027-01-05 at the earliest.

**Follow-ups:**
- [Issue 0188](../issues/0188-the-reading-site-shows-a-record-s-groups-names-the-rules-and-drops-an-empty-status.md): the site shows the groups; today every heading of a body has one size.
- An issue for the texts, the question at close and the guide topic, opened when this is Accepted.
- Accept [ADR 0099](0099-domain-records-are-a-registry-type-in-docs-context-nested-in-folders-by-bounded-context.md), which this decision depends on.

## Verification

**Implementation impact:** `skills/living-docs/hooks/session-context.sh`, `skills/living-docs/hooks/decision-prompt.sh`, `skills/living-docs/SKILL.md`, `skills/living-docs/rules/` (domain, issue-workflow, doc-trail, procedure, adr-conventions), `skills/living-docs/templates/`, the `write set` response in the CLI and the MCP server, `README.md`, `CLAUDE.md`.

**Verification criteria:**
- Closing an issue whose Decision section has text prints the question once; an issue without that section, or any other status, prints nothing; the exit code and the record's bytes are the same in both.
- The session line, the skill and the decision prompt carry the sentence, and no text under `skills/` still sends every mid-work choice to the issue.
- A closed issue that names a rule in plain text passes `check` after the rule is renamed or deleted.
