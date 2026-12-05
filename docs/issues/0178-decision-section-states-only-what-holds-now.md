---
type: Issue
title: Decision section states only what holds now
description: The texts that teach recording a mid-work choice say to append the new bullet, so Decision sections become a diary; they now say to keep, rewrite or drop, then add.
status: closed
timestamp: 2026-12-05T12:03:40Z
---

## 0178. Decision section states only what holds now

Three texts tell an agent how to record a mid-work choice in the active issue's Decision section: the session-context hook line (`skills/living-docs/hooks/session-context.sh`), the opt-in decision prompt (`skills/living-docs/hooks/decision-prompt.sh`) and the skill (`skills/living-docs/SKILL.md`). Each says `write set issue/NNNN section Decision --from -` replaces the whole section, "so pass its current bullets plus the new one". Agents read that as append-only: a changed answer arrives as a new bullet ("replaces the item above") and the section becomes a diary a reader must replay. `skills/living-docs/rules/issue-workflow.md` already states the opposite rule: the bullet a change reverses is rewritten in place, so no two bullets in force contradict. History belongs in git.

### Scope

In: the sentence about the Decision section in the three texts above, and the tests that pin it (`cli/tests/session_context_line.rs`, `cli/tests/decision_prompt.rs`, the MCP guide test). Out: installed copies in other repositories (a reinstall updates them), the issue-workflow rule (already right), a `check` rule for append-only Decision sections.

### Decision

- The three texts say the same thing: pass the section as it should read now; keep the bullets that still hold, rewrite or drop a bullet the new choice replaces, then add the new one; git history keeps the earlier text. Not taken: a pointer to `read guide issue` instead of the rule, which a hook reader would not follow.

### Acceptance

- A1 — The session-context hook line and the decision prompt tell the agent to keep the bullets that still hold, rewrite or drop the one the new choice replaces, then add the new one, and no longer say "plus the new one". Proof: `cli/tests/session_context_line.rs` and `cli/tests/decision_prompt.rs`.
- A2 — The guide served by `read guide` (from `SKILL.md`) carries the same rule and not the old phrase. Proof: the MCP guide test in `mcp/tests/stdio_server/discovery.rs`.
- A3 — No production text teaches the old rule: `git grep "plus the new one" -- skills` finds nothing (the tests hold the phrase only in their negative asserts). Proof: the command.
