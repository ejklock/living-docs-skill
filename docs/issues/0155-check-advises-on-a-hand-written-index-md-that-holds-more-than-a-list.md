---
type: Issue
title: check advises on a hand-written index.md that holds more than a list
description: check advises, once per index, on an index.md written by hand below the bundle root that holds content other than a list of documents.
status: closed
timestamp: 2026-11-27T00:55:42Z
---

## 0155. check advises on a hand-written index.md that holds more than a list

## Context

OKF §6 reserves `index.md` for a directory listing: no frontmatter (only the bundle-root `index.md` may declare `okf_version`), and a body of sections whose entries are `* [Title](relative-url) - description`. `check` enforces the reserved name only as far as reachability (invariant 3) goes. It never reads what a hand-written `index.md` holds.

A consuming project (quality-gate-reports, 2026-11-26) kept whole documents in `index.md`: an 833-line console design spec in `docs/reference/admin-console/index.md`, the brand rules, a report proposal, and listings with prose paragraphs between the entries. `living-docs check docs` passed with no violation and no advisory on any of them. The project moved each document to a named concept with `type: Reference` and added its own CI check in a repository script, `scripts/verify-runner-docs.mjs`.

## Decision

- `check` advises, with the kind `index-content`, on a hand-written `index.md` that holds content which lists no document. One finding per index names the first line and counts the others. It is an advisory, as [ADR 0095](../adr/0095-a-new-check-rule-starts-as-an-advisory-and-becomes-a-violation-only-by-a-later-adr-that-counts-it-over-real-bundles.md) asks of a new rule. Not taken: a violation, which OKF would allow.
- The owner, 2026-12-25: an index may open with one paragraph and may list with a table of links, as the guide topic `semantic-index` teaches. Not taken: only headings and link entries, as OKF §6 reads, which would advise against what the guide asks for; waiting until the guide can change; the premise is wrong.
- The bundle-root `index.md` is not judged: `manage index` promises to keep its framing, and in each of the five bundles counted it opens with prose. A type's generated index is not judged, because the CLI owns its preamble.
- Frontmatter in an `index.md` was already a violation, so this issue adds nothing for it.

## Acceptance

Proof of all: `cargo test -p living-docs --test check_index_content`.

- A1: an `index.md` below the root with a second paragraph, or with prose after its entries, gets one finding at that line, and the exit code stays put.
- A2: a quote, a code block, HTML, a rule, an entry that does not open with a link and a table row without a link are found too.
- A3: an index of headings, one opening paragraph, link entries and a table of links gets none.
- A4: the bundle-root `index.md` and a generated type index get none.

## Scope

- In: `check` reads each hand-written `index.md` below the bundle root and advises on content that lists no document.
- Out: the bundle root, the indexes `manage index` generates, and `fmt` rewriting an index.
