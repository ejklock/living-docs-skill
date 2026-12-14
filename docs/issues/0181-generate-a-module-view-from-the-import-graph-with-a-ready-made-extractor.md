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

In: `read imports <DIR>`, a read that prints the import graph of the code under a directory as Mermaid, built on the `ael-ast` crate linked into the binary (ADR 0122 and ADR 0124), in the CLI and in the MCP `read` tool; and a module view of this repository generated from it through `manage view --splice`.

Out: any rule in `check` built on the graph, a link from a record to a symbol, a flag on `manage view` that generates the text, a flag that includes test code, and extractors for languages the crate does not parse.

## Decision

- The owner, 2026-12-14: generate views from imports, and build nothing from scratch; search for tools that already give the syntax tree or the graph. Not taken in the same round: a declared forbidden-dependency rule; a review listing of Accepted decisions changed against a base.
- [Research 0008](../research/0008-ready-made-tools-that-give-an-import-graph-or-an-ast-for-generated-views-and-record-to-code-links.md): the mechanism exists and the binary runs no extractor; cargo-modules 0.28.0 prints the module `use` graph as DOT (296 edges over `living-docs-core` at depth 2, about one minute), so the work is a project script that turns sorted edges into Mermaid and groups them, as `scripts/crate-graph.sh` does for crates.
- The owner, 2026-12-14: confirmed the playback of the three slices (this baseline, the read of the records that cite a file in issue 0180, the generated module view in issue 0181); a symbol link and a forbidden-dependency rule stay out. The playback also kept a parser out of the binary; the owner's later choice below replaces that part.
- The owner asked, 2026-12-14, whether codegraph's way of mapping code and symbols, or its engine, could come here. Research 0008: the engine cannot be linked into the binary (a Node program with a native addon and a SQLite index), and its library returns file-to-file import pairs for more than thirty languages, so it was a second candidate extractor beside cargo-modules.
- The owner, 2026-12-14: adopt `ael-ast`, the syntax crate of the AEL project (`https://github.com/0xff-ai/ael`), as a dependency, and credit it: it extracts symbols and imports with tree-sitter and resolves each import to a repository file (Rust, TypeScript, C, Go and Python; about 11,700 lines; Apache-2.0; release 0.3.0-alpha.0). Not taken: porting the algorithms of a Node code-graph tool to Rust; copying the crate's code into the workspace; cargo-modules or a Node library as the only extractor.
- Trial of `ael-ast`, 2026-12-14 (research 0008): it found 1,940 of 1,940 relative imports in agent-memory's TypeScript and 53 of 53 module edges of `living-docs-core` that cargo-modules reports, cold in 3.1 s and 0.6 s. The measured precision supports the adoption.
- The owner, 2026-12-14: the crate is linked inside the `living-docs` binary, always. Not taken: a separate extractor binary of the workspace that the main binary never links (the session's recommendation: the crate is an alpha release, the trial binary that links it is 15 MB, and the guide says the binary runs no extractor); inside the binary behind a Cargo feature; the premise is wrong. [ADR 0122](../adr/0122-the-binary-links-the-ael-ast-crate-to-extract-a-repository-s-import-graph.md) records the adoption and what it reverses. The owner accepted it as written the same day, with the crate in a new adapter behind a core port and the version pinned exactly. Not taken: accepting any later alpha of the same minor version; reading it first.
- The owner, 2026-12-14: a new read prints the import graph as Mermaid and the existing `manage view --splice` writes it, as in `living-docs read imports living-docs-core/src --plain | living-docs manage view view/modules --splice`. Not taken: a flag on `manage view` that generates and writes in one step; both surfaces; the premise is wrong.
- The owner, 2026-12-14, on the read ([ADR 0124](../adr/0124-read-imports-prints-the-import-graph-of-a-directory-as-mermaid.md)):
  - Nodes are directories up to `--depth N` below the given directory, default 1. Not taken: directories always at the first level; one node per file.
  - An import followed through a re-export is drawn like a direct one. Not taken: direct edges only (the session's recommendation: a facade still reads as a facade, and the trial matched an independent tool on those edges); direct edges with a flag for the others.
  - Test code is left out, with no flag. Not taken: a flag that includes it; test code always in.
- Found by the session after that answer, 2026-12-14: the crate classifies test code by path (a `test`, `tests`, `bench` or `benches` directory, or a stem such as `x_test` or `x.spec`) and does not treat a sibling `tests.rs` as test code, which the question's own example assumed. Cheap choice by the session: the read also leaves out a file whose stem is `tests` or `test`. Not taken: the crate's classification alone.
- Cheap choices by the session, 2026-12-14: the command is `read imports <DIR>`; the graph is a Mermaid `graph TD`, as the crate view already is; an edge leaving the directory is dropped; the adapter crate of the workspace is named `import-graph`.
- Review of the adapter, 2026-12-14: approved. Its measurements over this repository: 653 edges among 177 files, in about 0.2 s, identical on three runs. The lock file goes from 274 packages to 434 (ADR 0122 holds the detail, the MPL-2.0 package included). Found by the review: files named `*_tests.rs` are source to the crate and gave 23 of the 653 edges. Cheap choice by the session: the rule for test code also covers a stem ending in `_tests`; ADR 0124 is edited in place. Not taken: leaving those files in the graph.
- Not done here, for the owner to place: `CLAUDE.md` still draws the architecture with one port and one adapter; the new port and the `import-graph` adapter are missing from it.
- Cheap choices by the session for the command, 2026-12-14, within ADR 0124: the port also answers the production files it read, so a directory whose files import nothing inside the given directory is still a node; `DIR` may be `.` for the whole repository; the repository root is the one the store already finds from the bundle, and the current directory stands in when there is none; a file shallower than the depth keeps its own shorter name, and no file name (`mod`, `index`, `lib`) is folded into its directory.
- Release binary before the adapter is linked, 2026-12-14, at commit `9338b9f`: 51,316,464 bytes (`cargo build --release -p living-docs`, unstripped, default profile).
- The owner, 2026-12-14: the command follows the output rule of every data verb, JSON on a pipe and Mermaid on a terminal or with `--plain`, so the pipe into the splice passes `--plain`. Not taken: Mermaid on every stream unless `--json` is given (what the first form of the command did); the premise is wrong.
- Review of the command, 2026-12-14: changes requested. A directory named after a Mermaid keyword the code did not list (`interpolate`, `_self`, `_blank`, `_parent`, `_top`) was printed bare and `check` then refused the view. Cheap choice by the session: whether a name can stand bare is decided by the project's own Mermaid validation, not by a list of words. Measured by the review over `living-docs-core/src`: 22 nodes and 59 edges at depth 1, 78 nodes and 323 edges at depth 2, about 0.7 s with a debug build.
- Re-review of the command, 2026-12-14: approved. A bare node name is now judged by the same Mermaid parser and options `check` runs; over some 90 hostile names (keywords, `o`/`x` edge prefixes, digits, unicode, quotes, punctuation) at depth 1 and 2, every spliced view passed `check` and no two names shared an identifier. Found by the review: a pipe that forgets `--plain` is written by the splice and only `check` refuses the view; ADR 0124 now says so. Not done here, for the owner to place: one shared parser call in `check::mermaid` for both uses (the two calls are identical today).
- Release binary with the adapter linked, 2026-12-14, after the command: 62,905,776 bytes against 51,316,464 at `9338b9f` (+11,589,312 bytes, +22.6%), same build command.
- The owner, 2026-12-14, on the MCP operation: the JSON of `read imports`, in the CLI and in the MCP `read` tool, gains a `mermaid` field with the text `--plain` prints, so an agent with no shell passes it to `manage`'s `view` operation; ADR 0124 is edited in place. Not taken: the CLI's JSON alone; a `plain` parameter on the MCP operation; the premise is wrong (no MCP operation in this issue).
- The owner, 2026-12-14: the tool-list byte budget rises to the size measured after the operation is added, once dead bytes and duplicated prose are trimmed. Measured before: 6,495 bytes of `tools/list` against a ceiling of 6,517. Not taken: keeping the ceiling and shortening other descriptions; the premise is wrong (the operation outside the compact list).
- Cheap choice by the session, 2026-12-14: the repository-root rule of the command (the bundle's repository, else the current directory's, else the current directory) moves to the store, so both fronts resolve `DIR` from the same root.
- Review of the MCP operation, 2026-12-14: approved. Measured: the compact `tools/list` went from 6,495 to 6,710 bytes (+215), and the ceiling is now 6,710. Not done here, for a later change: the core's refusals use the CLI's spelling (`--depth must be at least 1`) where the MCP parameter is `depth`, give no example call, and the MCP "not a directory" refusal lacks the `read imports:` prefix; the default depth 1 is written in both fronts; both fronts repeat the resolve, check and scan steps, pinned together by the parity test.

## Acceptance

1. `living-docs read imports <DIR>` prints a sorted Mermaid graph of the directories under `DIR` and their imports, as ADR 0124 states. Proof: the tests that assert the exact text at depth 1 and depth 2.
2. A view under `docs/architecture/` holds a stamped region generated from the import graph of `living-docs-core`, and `regen-views.sh --check` passes on an unchanged tree. Proof: the command's output.
3. A second run on unchanged code writes no byte. Proof: the splice reports no change.
4. The guide says the binary extracts the import graph itself and names the command. Proof: the guide test that reads the served topics.
5. `ATTRIBUTION.md` and `NOTICE` credit the `ael-ast` crate and its project, and the change that adds the dependency states the release binary's size before and after. Proof: the two files and the dated line in Decision.

## Plan

- S1: the workspace gains the `import-graph` adapter, which answers the sorted file-to-file import edges of a repository through a port of the core, with the crate pinned and credited | files: `Cargo.toml`, a new `import-graph` crate, `living-docs-core/src/store.rs` or a new port module beside it, `ATTRIBUTION.md`, `NOTICE` | after: none
- S2: `living-docs read imports <DIR> [--depth N]` prints the grouped graph as Mermaid or JSON in the CLI | files: `cli/src/args/sub.rs`, a new `cli/src/commands` module, a new rendering module in `living-docs-core/src/commands` | after: S1
- S3: the MCP `read` tool gains the operation `imports` with the CLI's answer | files: `mcp/src/args/flat/read.rs`, `mcp/src/args.rs`, `mcp/src/tools.rs` (at the 300-line cap, split first) | after: S2
- S4: this repository's module view is generated through the splice, kept fresh by `regen-views.sh`, and the guide names the command | files: a new view under `docs/architecture/`, `skills/living-docs/rules/architecture-diagrams.md`, `skills/living-docs/scripts/regen-views.sh` | after: S2
