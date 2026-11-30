---
type: Issue
title: Make write set section refuse a heading it would duplicate
description: write set … section appends a second section, with exit 0, when the record only has a heading that extends the asked one; it should refuse and name that heading.
status: closed
timestamp: 2026-11-29T04:59:42Z
---

## 0172. Make write set section refuse a heading it would duplicate

## Make `write set … section` refuse a heading it would duplicate

`living-docs write set <TYPE/NNNN> section "<heading>" --from <file>` replaces the body section whose heading matches exactly and appends a new section when none matches. When the record has a section whose heading only extends the asked one, the command appends a second section instead. It exits 0, prints the same success JSON as a replacement (`"rewritten":[]`), and `living-docs check` reports nothing. The record then holds two sections for one concept, and a later reader or tool takes the wrong one.

Reproduced with 0.36.0 on 2026-11-29 in a scratch bundle: an issue whose only decision heading is `### Decision (padrão da indústria)`; `living-docs write set issue/0001 section Decision --from in.md` → exit 0, and the file now ends with a new `### Decision` holding the text, after the untouched `### Decision (padrão da indústria)`. Found in a consumer bundle (corpus A) by an agent that promoted rules into domain records; it had to remove the duplicate by hand.

### Scope

In: the `section` key of `write set` (CLI and MCP `write` operation `set`), its tests and its help text, for three cases: a heading that only extends the asked one (D1 of research 0007), a `--from` text that opens with the asked heading (D2), and a record that already holds the asked heading more than once (D3). Out: other keys; how `check` validates a record's headings (issue 0174 adds the duplicate-heading advisory).

### Decision

- Exact-match replacement stays: a heading is the section's name, and two headings that differ are two sections.
- When no heading matches exactly but a heading of the same level starts with the asked heading followed by a space and `(`, the command refuses with exit 2, names the existing heading, and writes nothing. The caller passes the full heading to replace it, or a different name to append a genuinely new section.
- Not taken: matching by prefix and replacing the extended section (silently changes which section a script edits); keeping the append and only warning (the success JSON hides it from a script).
- D2 and D3 of research 0007 join this issue (issue 0173, 2026-11-29): both are the same section-writing code. Reproduced on 0.37.0 in a scratch bundle: a `--from` text opening with `### Decision` leaves two `### Decision` headings after one call; with three `### Decision` headings, `section Decision` replaces only the first and exits 0.
- D2: when the `--from` text's first non-blank line is the asked heading at the level the section uses, the command drops that line and replaces the section; the author meant that section. Not taken: refusing (the intent is unambiguous); writing the text as given (the duplicate).
- D3: when the asked heading occurs more than once at the same level, the command refuses with exit 2, names the line of each occurrence, and writes nothing; the repair is a hand edit of the body. Not taken: replacing the first (today, silent); replacing all (merges sections the author kept apart).
- The extended-heading refusal compares at the record's dominant heading level, the level an append would use, since the asked heading carries no level (session, 2026-11-29). A `### Decision (x)` nested under `##` sections in a record whose dominant level is `##` is not refused and `section Decision` appends `## Decision`; accepted, the reported case (an issue whose sections are `###`) is refused. Not taken: checking every level.

### Acceptance

- A1 — With only `### Decision (x)` present, `write set … section Decision` exits 2, names `Decision (x)`, and leaves the file byte for byte. Proof: a CLI test and an MCP test.
- A2 — `write set … section "Decision (x)"` still replaces that section, and `section Decision` on a record with an exact `### Decision` still replaces it. Proof: the existing tests plus one for the extended heading.
- A3 — A heading absent in every form (`section Notes` on a record with no `Notes…` heading) still appends. Proof: a test.
- A4 — The help text of `write set` states the refusals and the dropped leading heading.
- A5 — A `--from` text whose first non-blank line is `### Decision` replaces the single `### Decision` section and the record holds one `### Decision`; a text opening with a different heading, or with the same words at another level, is written as given. Proof: a CLI test and an MCP test.
- A6 — With `### Decision` present twice, `section Decision` exits 2, names both line numbers, and leaves the file byte for byte; with it present once, it replaces as before. Proof: a CLI test and an MCP test.
