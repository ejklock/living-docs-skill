---
type: Issue
title: Generate a module view from the import graph with a ready-made extractor
description: A module view of this repository generated from the real use graph by cargo-modules through the stamped region, with no parser in the binary.
status: open
timestamp: 2026-12-14T03:58:53Z
---

## 0181. Generate a module view from the import graph with a ready-made extractor

## Context

The only generated view in this repository is the crate graph. The module layout inside a crate, where a contributor decides which module a change belongs to, has no view, and a hand-drawn one would drift. The stamped-region mechanism already splices an external extractor's Mermaid into a view and checks it in CI (`skills/living-docs/rules/architecture-diagrams.md`).

## Scope

In: a read that prints a repository's file-to-file import graph as Mermaid, built on the `ael-ast` crate linked into the binary (ADR 0122), and a module view of this repository generated from it through `manage view --splice`.

Out: any rule in `check` built on the graph, a link from a record to a symbol, a flag on `manage view` that generates the text, and extractors for languages the crate does not parse.

Not yet specified: the read's arguments beyond the root directory, how it groups files into modules, and whether it draws re-export and test-only edges. These are settled before the slice that builds the read.

## Decision

- The owner, 2026-12-14: generate views from imports, and build nothing from scratch; search for tools that already give the syntax tree or the graph. Not taken in the same round: a declared forbidden-dependency rule; a review listing of Accepted decisions changed against a base.
- [Research 0008](../research/0008-ready-made-tools-that-give-an-import-graph-or-an-ast-for-generated-views-and-record-to-code-links.md): the mechanism exists and the binary runs no extractor; cargo-modules 0.28.0 prints the module `use` graph as DOT (296 edges over `living-docs-core` at depth 2, about one minute), so the work is a project script that turns sorted edges into Mermaid and groups them, as `scripts/crate-graph.sh` does for crates.
- The owner, 2026-12-14: confirmed the playback of the three slices (this baseline, the read of the records that cite a file in issue 0180, the generated module view in issue 0181); a symbol link and a forbidden-dependency rule stay out. The playback also kept a parser out of the binary; the owner's later choice below replaces that part.
- The owner asked, 2026-12-14, whether codegraph's way of mapping code and symbols, or its engine, could come here. Research 0008: the engine cannot be linked into the binary (a Node program with a native addon and a SQLite index), and its library returns file-to-file import pairs for more than thirty languages, so it was a second candidate extractor beside cargo-modules.
- The owner, 2026-12-14: adopt `ael-ast`, the syntax crate of the AEL project (`https://github.com/0xff-ai/ael`), as a dependency, and credit it: it extracts symbols and imports with tree-sitter and resolves each import to a repository file (Rust, TypeScript, C, Go and Python; about 11,700 lines; Apache-2.0; release 0.3.0-alpha.0). Not taken: porting the algorithms of a Node code-graph tool to Rust; copying the crate's code into the workspace; cargo-modules or a Node library as the only extractor.
- Trial of `ael-ast`, 2026-12-14 (research 0008): it found 1,940 of 1,940 relative imports in agent-memory's TypeScript and 53 of 53 module edges of `living-docs-core` that cargo-modules reports, cold in 3.1 s and 0.6 s. The measured precision supports the adoption.
- The owner, 2026-12-14: the crate is linked inside the `living-docs` binary, always. Not taken: a separate extractor binary of the workspace that the main binary never links (the session's recommendation: the crate is an alpha release, the trial binary that links it is 15 MB, and the guide says the binary runs no extractor); inside the binary behind a Cargo feature; the premise is wrong. [ADR 0122](../adr/0122-the-binary-links-the-ael-ast-crate-to-extract-a-repository-s-import-graph.md) records the adoption and what it reverses. The owner accepted it as written the same day, with the crate in a new adapter behind a core port and the version pinned exactly. Not taken: accepting any later alpha of the same minor version; reading it first.
- The owner, 2026-12-14: a new read prints the import graph as Mermaid and the existing `manage view --splice` writes it, as in `living-docs read imports living-docs-core/src | living-docs manage view view/modules --splice`. Not taken: a flag on `manage view` that generates and writes in one step; both surfaces; the premise is wrong.

## Acceptance

1. A view under `docs/architecture/` holds a stamped region generated from the module `use` graph of `living-docs-core`, and `regen-views.sh --check` passes on an unchanged tree. Proof: the command's output.
2. A second run on unchanged code writes no byte. Proof: the splice reports no change.
3. The guide names the extractor and its output for Rust at module level. Proof: the guide test that reads the served topics.
