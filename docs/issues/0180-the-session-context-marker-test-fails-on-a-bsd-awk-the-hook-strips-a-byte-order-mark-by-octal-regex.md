---
type: Issue
title: The session-context marker test fails on a BSD awk, the hook strips a byte order mark by octal regex
description: has_okf_marker strips one leading byte order mark with an octal regex the macOS awk does not interpret, so the two-byte-order-mark case prints the session line where the test expects silence.
status: closed
timestamp: 2026-12-10T01:11:35Z
---

## 0180. The session-context marker test fails on a BSD awk, the hook strips a byte order mark by octal regex

`has_okf_marker` in `skills/living-docs/hooks/session-context.sh` tolerates one leading UTF-8 byte order mark by rewriting the first line with `sub(/^ï»¿/, "")`. The awk shipped with macOS (awk version 20200816) does not read those octal escapes as bytes inside a regex, so the mark stays on the line, the first line no longer equals `---`, the awk exits without finding `okf_version:`, and in plugin mode the hook prints its session line. The suite reads that as the wrong verdict in both directions: `plugin_mode_is_silent_for_two_byte_order_marks_before_the_frontmatter` fails on macOS (it wants the second mark left alone, and the first one is not stripped at all here), while the cases that want a mark tolerated — `plugin_mode_accepts_a_byte_order_mark_marker_under_posix_awk` and its `behind_a_byte_order_mark` sibling — pass on the very host they name, and never ran on the awk they name. The CI container runs `make cli-test` under a Linux awk with `TMPDIR=/tmp`, so the whole family is green there and this never surfaced.

Reproduced on macOS with the script from `c635fe8` and no test harness in the way: a `docs/index.md` opening with two byte order marks before `---
okf_version: \"0.1\"
---`, run as `LIVING_DOCS_PLUGIN=1 CLAUDE_PROJECT_DIR=<repo> bash skills/living-docs/hooks/session-context.sh`, prints the session line; the spec in the hook's own comment says the file is a bundle root only when one mark is followed by `---`.

### Scope

In: how `has_okf_marker` recognises the byte order mark and the closing of the frontmatter block, and tests that pin each form the hook claims to tolerate — no mark, one mark, a mark on a later line, CRLF, a byte order mark before the frontmatter, and two marks refused. Out: the session line's text, what plugin mode decides to print once a bundle is recognised, and the rest of the hook.

### Decision

- The mark is dropped by its bytes: `LC_ALL=C` on the awk, `index($0, bom) == 1` with the mark built by `sprintf("%c%c%c", 239, 187, 191)`, then `substr($0, 4)`. Every awk compares those bytes the same way, so the hook needs no awk beyond the one it already starts. Not taken: a `sed`/`head -c` pre-pass (a second process at every session start, against the hook's cost rule of starting nothing it does not need); requiring the GNU awk (a session that prints nothing at all on a host without it, which is most macOS hosts).
- One mark is tolerated and a second is not, because the first line must read `---` after one mark is gone; that is the rule the hook's own comment states and the suite now pins.
- The octal escapes are dropped entirely rather than kept beside the byte test, so there is one way the mark is read and no second spelling to drift.

### Acceptance

- A1 — With one leading byte order mark before the frontmatter the hook prints its one session line; with two it prints nothing. Proof, on this host's `awk version 20200816` (macOS): `cargo test --test session_context_plugin_mode` — 20 green where `plugin_mode_is_silent_for_two_byte_order_marks_before_the_frontmatter` failed before — and the script driven by hand on files with no mark, one mark, two marks, CRLF. Not proved here: the same run on the CI's GNU awk, absent from this host and unreachable while the Docker dev image is down; `make cli-test` in CI is that run.
- A2 — Every other form the hook claims still holds: no mark, CRLF line endings, a mark on a line inside the frontmatter, a non-bundle `docs/` that gets no output, and a bundle that is a regular file. Proof: `cargo test --test session_context_plugin_mode` and `cargo test --test session_context_line`, both green.

