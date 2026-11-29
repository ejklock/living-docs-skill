---
type: ADR
title: check advises on missing constitution, architecture view and domain coverage without failing
description: The session line and MCP instructions teach when each optional record type fits, and check adds non-blocking COVERAGE-CONSTITUTION, COVERAGE-VIEW and COVERAGE-DOMAIN advisories.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-28T00:32:25Z
---

# 0117. check advises on missing constitution, architecture view and domain coverage without failing

## Context

The owner observed on 2026-11-27 that the authoring model writes architecture views, domain records, research notes and the constitution only when told to (issue 0165). The session line and the MCP instructions teach ADRs, issues and the Decision section, but not when the other types fit; that is an inference about the cause. Scaffolding the optional records when a bundle is created was rejected: an unfilled slot fails `check`, and the ADR conventions' materiality rule forbids a record per layer.

## Decision

We will teach when each optional type fits at the point of use, and `check` will report missing coverage as advisories that never fail the gate.

- **Teaching.** The session line and the MCP discovery instructions name each type's trigger: an architecture change, an architecture view; a domain term or business rule, a domain record; external evidence behind a choice, a research note; scope and non-negotiables, the constitution.
- **Advisories.** `check` adds three advisory kinds, counted from the records in force:
  - `COVERAGE-CONSTITUTION`: the bundle has at least one ADR and no constitution.
  - `COVERAGE-VIEW`: the bundle has at least 3 Accepted ADRs and no architecture view.
  - `COVERAGE-DOMAIN`: the bundle has at least 3 ADRs or issues and no domain record.
  
  The thresholds are constants in one place. Research notes get no advisory: whether a choice rests on external evidence cannot be read from the records.
- **At the point of writing.** `write new adr` prints one line on standard error naming a missing neighbour type, the same rule as the advisory; `--quiet` silences it.
- **Never blocking.** The advisories leave the exit code unchanged, like the existing advisory kinds, and appear in the advisory summary and under `--advisories`.

Rejected alternatives:
- **Teaching only.** No output change, but nothing signals a bundle that never adopted a type.
- **Scaffolding the optional records at bundle creation.** The types would exist, but as unfilled slots that fail `check` or records written for their own sake.
- **Blocking findings.** A gate would force records with nothing to say.

## Consequences

- A bundle that never wrote a constitution, a view or a domain record is told so on every `check`, without failing.
- The advisory summary of `check` gains up to three lines, a change to its output contract that scripts reading it may notice.
- The thresholds are a judgement call; tuning them is a one-line change recorded in an issue.

## Verification

- A fixture lacking each coverage gets its advisory, one that has it gets none, and the exit code is the same in both.
- The session line and MCP instruction tests pin the per-type triggers.
- A test of `write new adr` on a bundle without a view finds the suggestion on standard error, and none under `--quiet`.
