---
type: Issue
title: Configure the manage html output path in the bundle root and refresh it from the pre-commit hook
description: manage html takes its output directory, locale and theme from docs/living-docs.json, and the pre-commit hook regenerates the committed site and stages it.
status: closed
timestamp: 2026-11-27T19:27:33Z
---

## 0163. Configure the manage html output path in the bundle root and refresh it from the pre-commit hook

## Context

`living-docs manage html` writes `.living-docs/html/index.html` unless `--out` names another path (ADR 0090, "Output"). The se-hub project wants the page inside its bundle (`docs/html/index.html`) and regenerated without passing `--out` every time; `living-docs check` already accepts that file inside the bundle (reported by the se-hub session, 25 docs green). The request reached this session on 2026-11-27 from the se-hub session, which reports these owner decisions; they are not yet confirmed in this repository:

1. The output path is per-bundle config in the bundle-root `index.md` frontmatter, beside `okf_version` (for example `html_out: html/index.html`, relative to the bundle root). No new config file, no environment variable.
2. `manage html` without `--out` uses that key when present; `--out` still overrides; without the key the default stays `.living-docs/html/index.html`.
3. The pre-commit hook written by `manage install hooks` regenerates the page when the key is present; output is deterministic (ADR 0090), so an unchanged bundle writes no byte.
4. No `--watch`: a watcher reopens the live-reload alternative ADR 0090 rejected (ADR 0059's long-running process).

## Decision

- Config lives in a `living-docs.json` file at the bundle root (`docs/living-docs.json`), with a published JSON Schema, not in the root `index.md` frontmatter (owner, 2026-11-27); the root index keeps only the `okf_version` marker, and `check` ignores the file because it is not a record. This replaces decision 1 relayed by the se-hub session. Not taken: a `living-docs.json` at the repository root (ambiguous with more than one bundle); the frontmatter key.
- The default output moves inside the bundle, to `docs/html/index.html` (owner, 2026-11-27), replacing ADR 0090's `.living-docs/html/index.html`; this needs a superseding or amending ADR. Not taken: keeping the default outside the bundle. Open with it: whether that file is ignored by the project's `.gitignore` or committed by the pre-commit hook.
- With issue 0164's one-file-per-type output, the configured and default output is a directory (`docs/html/`), not a file (owner, 2026-11-27).
- `docs/html/` is committed: the pre-commit hook written by `manage install hooks` regenerates it when `docs/living-docs.json` configures `html` and stages the result, so the reading copy in git always matches the records (owner, 2026-11-28). Because the output is deterministic, a commit that changes no record leaves `docs/html/` byte-identical and stages nothing. Not taken: outside git and regenerated on demand, with the folder ignoring itself; outside git with the hook regenerating locally. Cost accepted: each record change also changes its type page in the diff, and the repository grows with the rendered pages.
- To measure before the hook ships: the render time in process for the largest Klock bundle (relent, 262 diagrams; `merman-cli` took 24 s for 403 diagrams with one process per diagram), since the hook runs it on every commit that touches the bundle.
- The output path in `living-docs.json` is a relative path contained in the bundle (no `..`, no absolute path), refused otherwise (session, 2026-11-28). A new ADR supersedes ADR 0090 as a whole, since the single file, the default path and the Mermaid rendering all change.

- Settings values, from the review of the first slice (session, 2026-11-28): a palette colour also refuses `"`, `'`, `\` and `/*`, so it can sit in an SVG attribute and a stylesheet unescaped; the font keeps `"` (`"Segoe UI"`) and is escaped where the site writes it; `html.out` must name at least one directory under the bundle root (`.` is refused, so the site never lands among the records); the loader keeps its walk over the serialized defaults, which reports the JSON path of an unknown key with no new dependency, over serde's `deny_unknown_fields`, which loses that path; the schema carries the `html.out` rule as a pattern, tested against the Rust rule.
- A palette colour or the font with unbalanced parentheses is refused too, because an open `(` in a value swallows the rest of `theme.css` (found while building the site, session, 2026-11-28); the rule lands with issue 0164's S3, which already edits the settings defaults. Changes: S1.C2.

- Measured render time for the hook (S2.C4): rendering the relent bundle (262 diagrams) with the site renderer of issue 0164 at 3615ea2, release build on the development host, takes 4.0 s; this repository's bundle takes 0.06 s (session, 2026-11-28). Within the 10 s budget, so the hook can regenerate on every commit that touches the bundle. Changes: none.
- How the hook learns the site directory (session, 2026-11-28, planning S2): `manage html` gains `--only-if-configured`, which writes and prints nothing and exits 0 when the settings carry no `html` key, and otherwise renders as usual and prints the directory; the hook stages exactly that directory. The CLI stays the only reader of `living-docs.json`. Not taken: parsing the JSON in the shell hook (fragile against escaped strings); a separate settings verb. Changes: S2 files, approach.
- What the hook renders and when (session, 2026-11-28): the working tree, as the hook's `check` already reads it; when a bundle file outside the site directory has unstaged changes, the hook says in one line that the site follows the working copy. The render runs only after `check` passes, so a refused commit leaves no site staged. Not taken: rendering from the index through a temporary checkout on every commit.

## Acceptance

- A1 — a bundle may carry `living-docs.json` at its root with the locale, the html output directory and the theme; every key is optional, and invalid content is refused naming the key, against the published schema (ADR 0114). Proof: the criteria of S1 in Plan.
- A2 — `manage html` without `--out` writes to the configured `html.out`, `--out` overrides it, and without the key the default directory applies; an invalid `living-docs.json` fails the command with the key and exit 1. Proof: the criteria of issue 0164's `manage html` slice (S4).
- A3 — the pre-commit hook regenerates the site and stages it when `living-docs.json` configures `html`, stages nothing when no record changed, and fails the commit naming the key when the settings are invalid. Proof: the criteria of S2 in Plan.

## Scope

In: `docs/living-docs.json` and its schema (ADR 0114); `manage html` reading the output directory from it, with `--out` overriding; the pre-commit hook written by `manage install hooks` regenerating and staging the site (ADR 0115). Out: a watcher or a server; the site itself (issue 0164).

## Plan

Approach: the core parses `living-docs.json` once per verb through the `DocStore` port into typed settings, walking the serialized defaults so an unknown key is reported with its JSON path, with no new dependency; `manage html` reads the output directory from it, and the pre-commit hook, a shell script, calls `manage html --only-if-configured` after `check` passes and stages the directory it prints.

- S1: `living-docs.json` is parsed into typed settings with defaults and refusals, and the schema describes the same keys | files: `living-docs-core/src/settings.rs`, `schema/living-docs.schema.json` | after: none
  - S1.C1 (A1): a missing file, `{}` and every left-out key load the defaults (locale `en`, no `html`, the Klock palette by key); `{"html":{}}` gives the output `html`; a partial palette changes only the colours it names; a contained `html.out` (`site`, `out/html`, `./html`) is accepted. proof: `cargo test -p living-docs-core settings::tests::defaults` @ 6e1b0a0
  - S1.C2 (A1): refused with the key path and a reason: an unknown key at any depth, a wrong type, an unsupported locale, malformed JSON, a non-string `$schema`, an `html.out` that is absolute, escaping, empty, a drive path or the bundle root, a colour holding `; { } < > " ' \ /*` or a line break, a font holding `; { } < >` or a line break, a colour or font with unbalanced parentheses, a read error other than not-found. proof: `cargo test -p living-docs-core settings::tests::refuses` @ 3615ea2
  - S1.C3 (A1): the schema names exactly the settings keys with `additionalProperties: false`, carries the published `$id`, and its patterns agree with the Rust rules on shared accept and refuse tables. proof: `cargo test -p living-docs-core settings::tests::schema` @ 6e1b0a0
- S2: the pre-commit hook regenerates `docs/html/` and stages it when the settings configure `html` | files: `skills/living-docs/hooks/pre-commit`, `.githooks/pre-commit`, `cli/src/commands/html.rs`, `cli/src/args/manage.rs`, `cli/src/args/help.rs`, `cli/tests/manage_html.rs`, `cli/tests/pre_commit_html.rs` | after: 0164-S4
  - S2.C1 (A3): with `html` configured and a staged record change, the hook runs `manage html` and stages exactly the site directory; with no `html` key it runs nothing; unrelated unstaged changes stay unstaged.
  - S2.C2 (A3): a commit whose staged paths hold no file of the bundle skips the render; a commit that changes a record but leaves every page byte-identical stages nothing new.
  - S2.C3 (A3): an invalid `living-docs.json` fails the commit with the key and the reason and stages nothing; a diagram that cannot render does not fail the commit (the page shows its source).
  - S2.C4 (A3): `manage html` over the largest Klock bundle (relent, 262 diagrams) completes within 10 s with a release build on the development host, and the measured time is written in the Decision; above that, the hook is held and the owner decides.
