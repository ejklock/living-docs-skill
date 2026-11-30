---
type: Issue
title: write set accepts every path form of a nested record and names the rule it breaks
description: write set refuses docs/context/... and ./context/... paths of domain records and the glossary with a message about numbered records; it should accept those forms or name the nested-record rule.
status: closed
timestamp: 2026-11-29T12:25:58Z
---

## 0175. write set accepts every path form of a nested record and names the rule it breaks

`living-docs write set` resolves a domain record or the glossary only as `context/<dir>/<slug>.md` or `domain/<slug>`. The forms an agent copies from `git status` or a file listing fail: `docs/context/glossary.md` with "'context' is not a type directory", and `docs/context/registry/registry.md` or `./context/...` with "must be DIR/NNNN-slug.md directly under the bundle", a rule about numbered records that a domain record never follows (research 0007, defects D5 and D6; reproduced on 0.37.0 by the advisor of issue 0173 in a scratch bundle). In the consumer bundle the owner edited the glossary by hand because of it. D6 is D5: the glossary is a record (ADR 0099) and fails only on the path form.

### Scope

In: reference resolution of nested record types (`domain`, the glossary) for `write set`, and of every verb sharing that resolver, in the CLI and the MCP `write` operation; the refusal message. Out: numbered types, whose path forms issue 0056 settled.

### Decision

- Opened from issue 0173 (2026-11-29), defects D5 and D6 of research 0007, joined because D6 is D5.
- Accept the bundle-prefixed (`docs/context/...`), dot-relative (`./context/...`) and absolute forms of a nested record path that resolves inside the bundle, the same set issue 0056 accepts for numbered records. A path that resolves outside the bundle, or through a symlink out of it, is still refused.
- A refused nested path names the nested-record rule (a path below the type's directory, ending in `.md`), never the numbered-record rule.
- A cwd-relative `./docs/context/…` path resolves for nested types only; numbered records keep refusing it as before (session, 2026-11-29, review finding). The nested path is matched against the `.`-cleaned docs dir for a relative reference and against the original docs dir for an absolute one, so `--docs-dir .` keeps refusing paths outside the bundle. Not taken: canonicalizing absolute references in the shared resolver (changes numbered-record behavior).

### Acceptance

- A1 — `write set docs/context/glossary.md`, `./context/glossary.md`, `context/glossary.md` and the absolute path each edit the glossary; the same for `docs/context/registry/registry.md`. Proof: CLI tests and an MCP test.
- A2 — A path outside the bundle, a symlink out of it, and a missing file are refused with exit 2; the message for a nested type names the nested-record rule. Proof: CLI tests.
- A3 — Numbered-record references behave as before. Proof: the existing reference tests.
