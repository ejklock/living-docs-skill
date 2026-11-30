---
type: Issue
title: write set reports whether it changed the record
description: write set answers the same JSON whether it wrote or changed nothing, so a script cannot tell a no-op; the answer gains a changed field.
status: closed
timestamp: 2026-11-29T12:25:58Z
---

## 0176. write set reports whether it changed the record

`living-docs write set` answers `{"path","key","value","rewritten","indexed"}`. `rewritten` lists the other files a renumber or retitle rewrote (`living-docs-core/src/commands/set.rs:29`), so it is empty on almost every call, and a second identical call answers the same JSON as the first. A script cannot tell whether the record changed (research 0007, defect D7; the consumer read the empty `rewritten` as "nothing written").

### Scope

In: a `changed` boolean in the success JSON of `write set`, in the CLI and the MCP `write` operation `set`; its help text. Out: renaming or removing `rewritten`; other verbs.

### Decision

- Opened from issue 0173 (2026-11-29), defect D7 of research 0007. `rewritten` behaves as documented; the gap is a field for the target itself.
- `changed` is true when the target record's bytes differ after the call, false otherwise; a call that writes identical bytes reports false. Not taken: reusing `rewritten` to include the target (breaks its meaning for scripts that read it).
- A no-op `write set` still rewrites identical bytes and refreshes the index; only `changed` reports that nothing moved (session, 2026-11-29). A rename by `title` or `number` always counts as changed. Not taken: skipping the write and the index refresh on a no-op, which would leave the file's mtime alone but changes every verb's write path (a possible follow-up).

### Acceptance

- A1 — The first `write set issue/0001 status closed` answers `changed: true`; an identical second call answers `changed: false` and leaves the file byte for byte. Proof: a CLI test and an MCP test.
- A2 — `write set … section` with the section's current text answers `changed: false`. Proof: a test.
- A3 — The help of `write set` documents the field. Proof: the help completeness test.
