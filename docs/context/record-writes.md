---
type: Context
title: Record writes
description: How a record write quotes a value, and what it refuses or undoes.
timestamp: 2026-12-23T18:21:11Z
---

# Record writes

## How a value is written

### Zero-padded digits stay unquoted

`supersedes`, `superseded_by` and `blocked_by` write `0005` plain, because every reader of a bundle uses YAML 1.2.

- **Not taken:** quote and migrate with `manage fmt`, which would fail `check` in every existing bundle; let `check` accept both forms, which loosens the byte-exact rule.
- **Source:** owner, issue 0131.

### A blocked_by item that YAML reads as another type is quoted

`blocked_by +4` writes `"+4"`, so it reads back as text, and `check` advises that the item is not a number.

- **Not taken:** refuse such items; defer the case.
- **Source:** owner, issue 0135.

### A number is quoted in labels and plain in blocked_by

`labels 12` writes `["12"]`, since a label is text. An integer in `blocked_by` stays plain, since it is an issue number.

- **Not taken:** refuse numeric labels and document it.
- **Source:** owner, issue 0147.

## What a write refuses or undoes

### A replaced section must carry each same-named child heading

`write set section` compares child headings by level and text, ignoring case, and counts repeats. Two children named `Example` need two copies, and the refusal names the missing one.

- **Not taken:** leave repeated children out of the rule; track them in another issue.
- **Source:** owner, issue 0113.

### A renumber undoes everything when the callout write fails

The rename, the link rewrites and the retired-record callout share one journal, so any failing write restores the bundle.

- **Not taken:** keep the rename and name it in the error.
- **Source:** owner, issue 0145.

### A record write is a plain overwrite

There is no temporary file and rename. A rename can hide the record from a concurrent listing for an instant, changes the file's owner and breaks a hard link.

- **Not taken:** atomic rename with these costs documented; atomic rename with a retried listing.
- **Source:** owner, issue 0149.
