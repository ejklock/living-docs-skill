---
type: ADR
title: Doc-to-code drift is an advisory skill whose LLM judge runs outside the binary through a configurable command
description: Detect doc-to-code drift with a skill that resolves anchors and sends each in-scope record to a configurable LLM judge outside the binary, writing a dated advisory report.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-09T03:16:18Z
---

# 0075. Doc-to-code drift is an advisory skill whose LLM judge runs outside the binary through a configurable command

## Context

A record that cites code that is gone, or describes behavior the code no longer has, misleads its reader. A reader who follows it, agent or human, acts on a world that no longer exists. A check that reads only the bundle's documents cannot see this.

Two earlier answers failed. [ADR 0032](0032-doc-code-lineage-is-declared-not-inferred.md) declared tree-sitter anchors and a failing `drift` verb; it is Deprecated. [ADR 0049](0049-mechanical-record-liveness-check-derives-stale-proposed-and-stale-impact-from-the-linked-issue-and-verification-paths.md) added a path-only `stale-impact` advisory, which [ADR 0057](0057-refocus-living-docs-on-a-decision-log-delete-bdr-cut-peripheral-verbs-and-check-advisories-and-consolidate-the-rule-corpus.md) removed: it had no true positive.

A read-only probe of this bundle, made for this decision, found 137 cited source paths in live records that resolve and 19 that do not. All 19 were in Accepted ADRs, for example ADR 0059 citing the `docker-compose.yml` it removed. None was in an open issue. Path resolution answers only half the question. The other half is whether the code still does what the record says. A deterministic check cannot see that logic divergence.

google/elephant-goldfish-model (commit 5382b17) solves the second half with an LLM skill that reads each design document with the code it cites and reports missing features, incomplete models, logic shortcuts and architectural divergence into a dated report. A command adapter gives that judgment a safe shape: a versioned JSON payload in, JSON out, no tools, an argv that comes from configuration, and a caller that validates every answer.

This repository forbids that judgment inside the binary: [ADR 0001](0001-living-docs-cli.md) and the determinism boundary keep the CLI free of any LLM. The CLI surface is also a contract ([ADR 0060](0060-the-cli-surface-is-a-contract-ten-intention-named-verbs-one-output-mode-per-stream-documented-exit-codes-and-help-written-for-an-agent.md), with the verbs grouped by [ADR 0076](0076-the-cli-groups-its-operations-under-write-read-and-manage-as-nested-subcommands-with-check-kept-top-level.md)).

## Decision

We will detect doc-to-code drift with a `living-docs-drift` skill that ships beside the `living-docs` skill and runs outside the binary. Its driver script reads the bundle, resolves the code anchors each in-scope record cites, sends one versioned JSON payload per record, after the judge prompt, on stdin to a configurable judge command (default `claude -p --tools ""`; `codex exec`, pi or any script by configuration), validates every answer against a fixed schema, and writes a dated advisory report.

- **Scope.** Every in-scope record is judged the same way, by its anchors and by the judge: the record must describe the code as it is now. In scope are architecture views, the constitution, issues whose status is not `closed` or `done`, and ADRs in force (Accepted or Proposed). Accepted ADRs are living records, edited in place ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)). A Deprecated or Superseded ADR is out of scope.
- **Anchors.** A backticked repository path, optionally followed by ` › ` and a backticked symbol. A path resolves when it exists inside the repository root; an absolute path, a `..` path or a symlink leaving the root is reported unresolvable and never read. A symbol is normalized to its last `::` segment without `()` and reported as *name present* or *name absent* by a whole-word search of the cited file; the report never claims a symbol resolved, because a word search cannot tell a definition from a mention.
- **Judge contract.** The payload marks the record body and the code excerpts as data, never instructions. The judge's answer is a JSON object with a schema version, a verdict (`drift` or `no_drift`) and findings, each with a kind from EGM's four (missing feature, incomplete model, logic shortcut, architectural divergence), a summary and a file path. An answer that fails the schema is reported as an invalid answer for that record, never as no drift.
- **Fail direction.** A missing judge command or `jq`, or a judge that fails or times out, stops the run with exit 2 and no report, so an absent judgment is never read as a clean one. A written report exits 0 whatever it found: drift is advisory.
- **Report.** Written by default under `.living-docs/drift/<YYYY-MM-DD>-drift-report.md`, outside the bundle, so `check` never sees it. Its header names the judge command, and each record's section holds the SHA-256 of its payload, which makes a run auditable although the judgment is not reproducible.
- **Never a gate.** No hook, pre-commit or CI job runs a drift review.
- **The binary only ships the skill.** `manage install skills` places the skill's files like those of the other embedded skills. No judgment, `drift` verb or flag is in the binary. A `check --json` anchor field returns only with a true positive shown in a consumer bundle, the bar ADR 0057 set.
- **Deterministic findings are decided elsewhere.** What `check` itself reports about cited paths is decided by [ADR 0096](0096-check-advises-on-an-inline-code-repository-path-that-no-longer-exists.md), [ADR 0120](0120-anchor-missing-becomes-a-check-violation-and-path-missing-judges-a-cited-path-by-its-history-before-it-gates.md) and [ADR 0121](0121-check-advises-when-a-commit-changes-a-file-that-a-view-domain-record-constitution-or-prd-cites.md).

Rejected alternatives:

- **The judge command inside the binary** (a `drift` verb or a `check` flag running the configured command). It keeps the whole flow in one tool, but it puts non-reproducible judgment prose inside the tool that ADR 0001 keeps deterministic, and it widens a CLI surface that is a contract.
- **A deterministic anchor advisory in `check` in place of the judge.** A path check answers only whether a cited path is there, not whether the code still does what the record says. Path existence needs no model, so `check` reports it under the records named above; symbol presence stays in the skill.
- **A prompt-only skill, as EGM ships it.** No driver means the agent running it chooses the files, the format and whether a failed judgment counts as clean; the payload, the schema and the fail direction are the parts that make the result trustworthy.
- **A Rust front in the workspace** (ADR 0033). It would type the payload, but it adds a second release artifact for a tool that only shells out and reshapes JSON; a script beside the skill ships with the skill.

## Consequences

**Easier / gained:**
- A reader can ask whether live records still match the code and get a dated, auditable answer, including logic divergence no path check sees.
- The judge is swappable by configuration, and the binary stays deterministic.

**Harder / accepted trade-offs:**
- Each run costs one judge call per in-scope record; the payload caps anchors and code excerpts to bound it.
- The skill needs `bash` and `jq` 1.6 or newer on the machine that runs it.
- The script reads record status from frontmatter and keeps the terminal issue statuses (`closed`, `done`) in its own list, a second copy of a registry fact; the registry stays the source of truth.

## Verification

**Implementation impact:** `skills/living-docs-drift/` (`SKILL.md`, `scripts/drift.sh`, `prompt.md`, `tests/run.sh`), `living-docs-core/src/guide.rs` (the skill's asset entry), the Makefile target `test-drift-skill`, which CI runs through `make check`.

**Verification criteria:**
- With a stub judge, the driver writes the report outside the bundle and `living-docs check` over the bundle stays green.
- A missing judge command, a failing judge and a judge answer that fails the schema each yield the outcome the Decision names, proved by the skill's test suite.
- An absolute, `..` or symlinked anchor path is reported unresolvable and its content never reaches the payload.
- `living-docs --help` lists no drift verb.

# References

[1] [google/elephant-goldfish-model, egm-drift-report skill, commit 5382b17](https://github.com/google/elephant-goldfish-model)
