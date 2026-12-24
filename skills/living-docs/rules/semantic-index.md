# Semantic Index Organization

Documentation is organized by **meaning, not by accident of growth**. When a body of knowledge is large, it is split into semantically coherent files, each with a single concern, all reachable from one index. The index is the entry point; the group files are the content.

This applies to any large doc — most commonly the domain/module **context** (vocabulary, kept as domain records: `read guide domain`), but equally to research, ADR collections, or any directory that accumulates files.

## The indexing contract

1. **Every directory has an `index.md`** — the OKF reserved directory listing (§6), for collections (ADRs/issues/research) and split single docs (context) alike. It lists every file with a one-line description and carries **no frontmatter** (the sole exception: the bundle-root `docs/index.md`, which may declare `okf_version: "0.1"`).
2. **Every file is reachable from an index, and from the bundle-root `docs/index.md`** linked by the project guide. No orphans.
3. **One concept, one file.** Each group file owns a coherent slice of the vocabulary or content. A concept appears in exactly one group file; other files cross-reference it. Every group/concept file opens with OKF frontmatter carrying a non-empty `type`.
4. **The index carries no content** — only intro framing + a table/list of pointers. Content lives in the group files, never duplicated into the index.
5. **Links resolve.** Every pointer in an index points to a file that exists; write relative links (`../adr/0007-x.md`); `check` advises a `/`-rooted link (`rules/check.md` lists every advisory kind). Check after every split or move.

## When and how to split a large doc

Split when a doc passes ~200 lines or starts mixing unrelated concerns.

1. **Map sections → groups.** Lay out a source map: each section of the old file → exactly one new group file. Decide group boundaries by *meaning* (write-path vs read-path, domain concepts vs storage shapes), not by length.
2. **Content-preserving move.** Move vocabulary verbatim. Do not reword, add, or drop terms during a split — that conflates two changes and makes the diff unreviewable. Reword in a *separate* later change if needed.
3. **One concept lands once.** If two sections discuss the same concept, pick its home and cross-reference from the other.
4. **Build the index** — for `docs/context/` run `living-docs manage index domain`, which generates it by folder from each record's title and description (never hand-kept; see `read guide domain`). For another directory, an intro paragraph + a TOC table linking every group file with a one-line description.
5. **Cut over.** Repoint the live pointers (project guide's Docs index, maintenance rules) to the new index. Delete the old monolith. Leave *historical* mentions (in ADR/issue "Consequences") untouched — they are history.
6. **Completeness review.** Diff the old content against the union of new files: every term present exactly once, nothing lost or duplicated, all index links resolve, old file removed.

## Reading the corpus — the in-force view, not the raw index

The corpus keeps every record (edited in place, retired with `Deprecated`, never deleted; older `Superseded` records remain): right for history, wrong as the thing an agent reads. An `index.md` lists **everything**, including superseded links and stale records, and leaves supersede-chain resolution to the reader — who then plans on whichever record they opened first.

**Agents read `living-docs read records`, never `index.md` directly** (ADR 0050). It compiles the in-force view: active records only (superseded, deprecated, closed and done records withheld; `--all` includes them and marks each one `[retired: <status>]`, or `retired` and `status` in JSON), supersede chains collapsed to the head with a one-line lineage (`supersedes 0131 via 0133`), grouped **constitution and PRDs first, then ADRs, then the rest** by number, so the reader orients before drilling in.

- `living-docs read records` — the whole active view (title + description per record).
- `living-docs read records --topic <terms>` — only records where every term starts a word in the title, description, or body (case- and accent-insensitive: `acao` finds `Ação`), ranked by hits in the title first, then the description, then the body; when nothing live matches, the answer says so and states how many records are in force, that a word match is not a conflict check (a record using other words may still govern the topic), and points at `living-docs read records` without `--topic` to list them, with a `grep` hint. In text this is the stderr line; in JSON and in the MCP `read` tool the result keeps `withheld` and `records` and adds `in_force` and `note` (only on an empty topic result). An empty search is never evidence of no conflict.
- `living-docs read records --contract` — each record's contract sections only (an issue's Scope, Decision and Acceptance; its Plan and Outcome stay out). Each type's tiers live in the registry (ADR 0064).
- `living-docs read records --full` — full record bodies instead of the one-line index entries.

`index.md` remains the generated on-disk artifact and the human/browser entry point; `read records` is the agent's read surface over the same records.

A raw record opened directly still carries its own stop signal: a body that opens with a `SUPERSEDED` or `DEPRECATED` callout is history. Follow the successor link or discard the record; never plan on it; read `living-docs read records` to see what is in force.

## Heading discipline

Each group file is a standalone document: it leads with a single `#` H1 title, then `##` sections. Do not carry over `##`-as-top-level headings from the section you extracted — promote them to H1 so the file reads as its own document.

## Anti-patterns

- An index that duplicates content from the group files — now there are two homes and they will drift.
- Splitting by line count into arbitrary "part 1 / part 2" files instead of by meaning.
- Rewording vocabulary during a split — bundles two changes, breaks the content-preserving guarantee.
- A group file with two unrelated concerns because "it was already there."
