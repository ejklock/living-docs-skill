---
type: Issue
title: check flags a hand-written index.md that holds prose or frontmatter
description: check reports a hand-written index.md whose body is not an OKF listing, so a document never hides in a reserved file.
status: open
timestamp: 2026-11-27T00:55:42Z
---

## 0155. check flags a hand-written index.md that holds prose or frontmatter

## Context

OKF §6 reserves `index.md` for a directory listing: no frontmatter (only the bundle-root `index.md` may declare `okf_version`), and a body of sections whose entries are `* [Title](relative-url) - description`. `check` enforces the reserved name only as far as reachability (invariant 3) goes. It never reads what a hand-written `index.md` holds.

A consuming project (quality-gate-reports, 2026-11-26) kept whole documents in `index.md`: an 833-line console design spec in `docs/reference/admin-console/index.md`, the brand rules, a report proposal, and listings with prose paragraphs between the entries. `living-docs check docs` passed with no violation and no advisory on any of them. The project moved each document to a named concept with `type: Reference` and added its own CI check in a repository script, `scripts/verify-runner-docs.mjs`.

## Decision

- `check` reports a hand-written `index.md` that carries frontmatter (other than `okf_version` at the bundle root) or a non-blank line that is neither a heading nor a link entry. The index of a registry type that `manage index` generates is out of scope, because the CLI owns its preamble.
- Severity is open: an advisory first (kind `index-content`) is the cheap path; a violation matches OKF §11, where a reserved file that does not follow §6 is non-conformant.
- The generated indexes write a prose preamble today (for example the `docs/adr/index.md` intro paragraph). Decide whether the generator keeps it, as a CLI-owned exception, or moves it into a concept.

## Acceptance

- A `docs/reference/x/index.md` with a prose paragraph gets a finding at that line.
- A `docs/reference/x/index.md` that opens with a frontmatter block gets a finding at line 1.
- The bundle-root `index.md` with `okf_version` gets none.
- A generated registry index gets none.
- An index with only headings and `* [..](..) - ..` entries gets none.

## Scope

- `check` reads each hand-written `index.md` of the bundle and reports frontmatter or a line that is not a heading or a link entry.
- Out: the indexes `manage index` generates, and `fmt` rewriting an index.
