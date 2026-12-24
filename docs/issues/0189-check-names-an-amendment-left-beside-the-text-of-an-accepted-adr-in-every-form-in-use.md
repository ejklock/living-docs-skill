---
type: Issue
title: check names an amendment left beside the text of an Accepted ADR in every form in use
description: dated-note also names an undated Amended by quote and a dated amendment heading; it named 3 of 48 records that carry one.
status: closed
timestamp: 2026-12-24T11:18:07Z
---

## 0189. check names an amendment left beside the text of an Accepted ADR in every form in use

The `dated-note` advisory names an amendment left beside the text of an Accepted ADR only when it opens with a date. On 2026-12-24, in three bundles with 213 Accepted ADRs, 48 carried such an amendment and the advisory named 3. It misses a quote that opens with "Amended by" and no date, and a dated heading such as `## Annotation 2026-10-15`. This is the first step of [ADR 0126](../adr/0126-an-accepted-adr-is-consolidated-by-an-agent-that-follows-a-guide-topic-on-the-records-check-names.md) and does not depend on the rest of it.

### Scope

In: `check` also names, in an Accepted ADR, a quote that opens with "Amended" or "Amended by", dated or not, and a heading that opens with an amendment word and a date. "Annotation" joins the amendment words.

Out: `read consolidation`, the guide topic, and rewriting the records the advisory names.

### Decision

- The kind keeps the name `dated-note`, although an "Amended by" quote needs no date. Not taken: a new kind, which gives one rule two names.
- Only "Amended" counts without a date, and only in a quote. Not taken: "Updated", "Corrected" and "Note" without a date, which open honest sentences.
- A quote inside a list item counts, because this repository's ADR 0078 holds two. The text of a list item does not.

### Acceptance

- A1: the two forms are named with their line, and the check still exits 0. Proof: `a_quote_that_says_it_was_amended_needs_no_date` and `a_heading_that_opens_with_an_amendment_word_and_a_date_is_a_note` in `living-docs-core/src/check/dated_note/tests.rs`.
- A2: "Amended contracts need a notary", an "Amendment log" heading, a `## Verification 2026-10-24` heading and a dated list item are not named. Proof: `prose_that_only_holds_a_date_or_the_word_is_not_a_note`, same file.
- A3: over the three bundles measured, the advisory names 48 records and each line it names is an amendment. Proof: a run of the new binary on each bundle, and every line read.
