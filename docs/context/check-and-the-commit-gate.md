---
type: Context
title: Check and the commit gate
description: What check judges, what it leaves out, and what the pre-commit hook runs.
timestamp: 2026-12-23T18:21:11Z
---

# Check and the commit gate

## What the check judges

### A mixed supersedes list is judged entry by entry

In `supersedes: [0001, abc]` the one-way link rule judges `0001`, in both link directions, and leaves `abc` unjudged.

- **Not taken:** report the mixed list as its own violation; skip the whole list.
- **Source:** owner, issue 0095.

### A link to a missing heading fails in retired records too

`anchor-missing` judges Superseded and Deprecated records like any other.

- **Not taken:** exempt them, as `path-missing` does.
- **Source:** owner, issue 0150.

### Stamping refuses a glob that matches only ignored files

`manage view --splice` names the glob and stops. `check` keeps hashing what the walk finds.

- **Not taken:** stay silent and hash nothing; read the git index to include tracked files, which goes against ADR 0101.
- **Source:** owner, issue 0151.

## What the check leaves out

### Research has no required section

Its format belongs to the `research-artifacts` skill, and required headings would fail valid research written more freely.

- **Not taken:** require Question and Findings.
- **Source:** issue 0054, which does not say who decided.

### Check reads no clock

Records made false by an outdated outside premise were too rare in real bundles to justify a date rule. Reopen only with a count that shows otherwise.

- **Not taken:** an opt-in `revisit` date that raises an advisory once due.
- **Source:** the count the owner set as the condition, issue 0153.

### A symbol citation is not checked

A record that cites a symbol gets no finding when the symbol changes. Build the check only after a live record is found false that a symbol link alone would have caught; five bundles gave none.

- **Not taken:** build it at once; measure `path:line` citations.
- **Source:** owner, issue 0187.

### The hint about missing hooks appears only under --advisories

A plain `check` says nothing about hooks that are not armed.

- **Not taken:** print it on every run; print it once a day, which needs a timestamp stored outside the bundle.
- **Source:** owner, issue 0141.

## The pre-commit hook

### A commit prints only what it has to act on

By default the hook judges the whole bundle. A failing check prints the full report. A passing one prints only the advisories of the staged files, of the views they feed and of the records that cite them, or nothing.

- **Not taken:** print the report on every commit; stay silent on every pass, which hides a stale view; stay silent only when the bundle has no advisory.
- **Source:** owner, issue 0151, extended to the default mode on 2026-12-23.

### The repository build runs before the binary on PATH

The hook uses the release build of the repository when there is one, then `PATH`.

- **Not taken:** `PATH` first, where an older global binary would judge a newer bundle.
- **Source:** owner, issue 0111.

### A staged path outside the bundle only brings advisories

These paths arrive on standard input. They match the input globs of views and the citations ADR 0121 covers, and never bring in a violation.

- **Not taken:** pass every staged path as `--changed-files`, which pulled in old violations and overflowed the argument list; ignore paths outside the bundle; a capped list.
- **Source:** owner, issue 0151.
