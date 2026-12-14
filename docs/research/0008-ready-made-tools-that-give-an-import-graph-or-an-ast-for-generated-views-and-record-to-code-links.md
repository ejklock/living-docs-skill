---
type: Research
title: Ready-made tools that give an import graph or an AST for generated views and record-to-code links
description: "Survey of 2026-12-14: which existing tools give an import graph or a syntax tree, what the stamped-region mechanism already covers, and what a parser inside the binary would cost."
status: Draft
timestamp: 2026-12-14T03:58:53Z
---

# 0008. Ready-made tools that give an import graph or an AST for generated views and record-to-code links

## Question

Which existing tools or libraries give living-docs an import graph or a syntax tree, so that a module view is generated and a record is linked to code without writing a parser here? It feeds [issue 0181](../issues/0181-generate-a-module-view-from-the-import-graph-with-a-ready-made-extractor.md) and [issue 0180](../issues/0180-read-the-records-that-govern-a-file.md).

## Method

Web search and page reads on 2026-12-14 (fifteen queries, the project pages of the tools below, and the crates.io registry API for version, licence and download counts). Four were run here: a trial program over `ael-ast`, cartog 0.37.0 on a scratch copy, `cargo modules dependencies` 0.28.0 over `living-docs-core`, and `codegraph status` 1.6.7 over this repository; the source of codegraph was cloned and read at commit `6b9839f`. The guide `skills/living-docs/rules/architecture-diagrams.md` was read for what already exists. No other tool was executed, so the other rows rest on their own documentation.

## Findings

| Finding | Evidence | Confidence |
|---|---|---|
| living-docs already generates a view from an external extractor: a stamped region written by `manage view --splice`, a runner (`regen-views.sh --check`) and a `stale-view` advisory. The binary runs no extractor. | `skills/living-docs/rules/architecture-diagrams.md`, section "Generated views" | high |
| The guide already names dependency-cruiser (TypeScript and JavaScript), deptrac (PHP), `cargo metadata` with `jq` (Rust crates) and tbls (SQL) as extractors. Only the crate graph is in use in this repository. | the same guide; `docs/architecture/crates.md`; `scripts/crate-graph.sh` | high |
| cargo-modules prints the `use` graph between the modules of one crate as Graphviz DOT. Over `living-docs-core` at depth 2 it took about one minute and printed 296 edges; it prints DOT only, so a script has to turn the edges into Mermaid and group them. It is a cargo subcommand under MPL-2.0 and needs the toolchain. | run on 2026-12-14; [1] | high |
| dependency-cruiser and deptrac print Mermaid themselves; deptrac labels each layer edge with a count. Both also hold rules about forbidden dependencies. | [2] [3] | medium |
| arborist-metrics is a Rust library over tree-sitter with one optional Cargo feature per language (twelve languages). It reports cognitive and cyclomatic complexity and SLOC per function, with the function name and line range. It extracts no imports and no symbols beyond that. Version 0.1.3, MIT or Apache-2.0. | [4] | medium |
| Arborist MCP is a different project: a tree-sitter symbol index behind an MCP server with a Python gateway and a Rust core, one star, no release, no stated licence. | [5] | medium |
| tree-sitter (0.27.3) with one grammar crate per language is what these tools share. `tree-sitter-tags` (0.27.3) turns a grammar's `tags.scm` query into definitions and references with name and kind. Neither resolves an import to a file. | crates.io registry, 2026-12-14 | medium |
| `ast-grep-core` (0.51.4, MIT) is an embeddable pattern matcher over tree-sitter; `oxc_parser` and `oxc_resolver` (MIT) parse JavaScript and TypeScript and resolve a specifier to a file, tsconfig paths included. Each covers one job, and none builds a module graph for several languages. | crates.io registry; [6] | medium |
| codegraph 1.6.7 (MIT) parses with tree-sitter, one extractor file per language for more than thirty languages, resolves imports and names in a separate pass, and stores nodes and edges in SQLite. Over this repository its index holds 423 files, 8,078 nodes (1,614 of them imports) and 19,881 edges. | `codegraph status`, run on 2026-12-14; [9], `AGENTS.md` section Architecture | high |
| Its engine is not a library a Rust binary can link: about 233,000 lines of TypeScript on Node 22.5 or later, plus a native kernel of about 147,000 lines of Rust built as a Node addon (`crate-type = ["cdylib"]`, `publish = false`). | [9], `codegraph-kernel/Cargo.toml` and a line count of `src/` at commit `6b9839f` | high |
| Its command line prints JSON for `files`, `query`, `impact`, `affected` and `cycles`, and no command prints the file-to-file import edges. The Node library does: `getFileImportPairs()` and `getFileDependencyPairs()` return source and target file pairs. | [9], `src/bin/codegraph.ts` and `src/index.ts` | high |
| cartog 0.37.0 (MIT, Rust) indexes seventeen languages with tree-sitter into SQLite and records calls, imports, inherits and type references; it has a `deps` command for file-level imports and prints JSON, and Mermaid for some commands. It links edges across files by name, and its own page reports 25 to 37 percent of edges resolved without its optional LSP layer. Its crates `cartog-core` and `cartog-languages` are published; the page documents only the CLI and the MCP server. | [10]; crates.io registry, 2026-12-14 | medium |
| cartog 0.37.0 was then run on a scratch copy of this repository's Rust sources: it indexed 413 files in 6.6 s and resolved 15,427 of 39,887 edges. Its `deps` command lists the names a file imports with their line (`refusal_message L8`), not the files they come from, so it gives no file-to-file graph. Its release binary is 92 MB. | run on 2026-12-14 | high |
| gossiphs 0.11.6 (Apache-2.0, Rust library) relates files for nine languages from tree-sitter definitions and references refined by git co-change; it leaves scope analysis out on purpose and calls itself early and experimental. | [11] | medium |
| Per language there are maintained Rust libraries: `deno_graph` builds a JavaScript and TypeScript module graph behind a caller-supplied loader and resolver, `oxc_resolver` resolves Node specifiers with tsconfig paths, `mago-syntax` and `mago-names` parse PHP and resolve its names, and the `ra_ap_*` crates are rust-analyzer's own. Apart from `ael-ast` above, which is an alpha, no maintained Rust library found here resolves imports to files across several languages. | [12]; [6]; crates.io registry, 2026-12-14 | medium |
| `ael-ast` 0.3.0-alpha.0 (Apache-2.0, Rust library of the AEL project) extracts symbols, imports and signatures with tree-sitter in one pass per file and resolves each import to a repository file, for Rust, C, TypeScript and TSX, Go and Python. Its docblock states it depends on neither the project's spec language nor its rule engine. About 11,700 lines of source and 3,400 of tests; it depends on `gix`, `oxc_resolver`, `rayon` and five grammar crates, and needs Rust 1.95 and edition 2024. Published on 2026-12-14 with no downloads yet; it has no PHP. | [13], `crates/ael-ast/src/lib.rs` and `Cargo.toml` at commit `9267956`; crates.io registry, 2026-12-14 | high |
| A trial program of about thirty lines over `ael-ast` (build the index, resolve every import, print file pairs) found every relative import written in the tracked TypeScript sources of agent-memory, 1,940 of 1,940, and every edge cargo-modules reports between the top-level modules of `living-docs-core`, 53 of 53. It ran cold, with no stored index, in 0.6 s over this repository (420 files) and 3.1 s over agent-memory (1,058 files). Its extra edges are imports followed through a re-exporting file to the defining file (2,338 in agent-memory; one case read: a test importing `../src/index.js`) and, here, test-only modules that the cargo-modules run left out (14). | run on 2026-12-14, trial sources and outputs under the session's scratch directory | high |
| The same comparison for codegraph's import pairs, from an index already built: 1,756 of 1,940 in agent-memory (90.5 percent; the missed ones include re-exports of an index file) and 47 of 53 here, or 53 of 53 with its dependency pairs. | run on 2026-12-14 through the library's `getFileImportPairs()` and `getFileDependencyPairs()` | high |
| stack-graphs, the tree-sitter name-resolution library, was archived on 2025-09-09; its last release is 0.10.0 of 2024-12-13. | [7] | medium |
| SCIP indexers exist per language (rust-analyzer, scip-typescript, scip-python, scip-php and others) and emit one symbol format. Each is a separate installed tool. | [8] | medium |

## Implications

- A module view from imports needs no new code in the binary: it is one more extractor behind the stamped region. Issue 0181 can add a Rust module-level row with cargo-modules and a project script, as `scripts/crate-graph.sh` does for crates.
- A parser inside the binary would be tree-sitter plus a grammar crate per language, which is what every multi-language tool found here does. Nothing found offers import resolution across languages as one embeddable library, so that path means writing a resolver per language. The probe in issue 0178 found no case that needs it.
- arborist-metrics shows the packaging to copy if that day comes: one Cargo feature per grammar, so a build carries only the languages it needs.
- codegraph can serve as one extractor for every stack it parses, behind the same stamped region: a project script in Node asks the library for the import pairs and prints Mermaid. It costs Node and a built index in CI, where cargo-modules costs the Rust toolchain and covers Rust only. Bringing its engine into the binary is ruled out by its size and by the constitution's self-contained binary with no database.
- Reading the records that govern a file (issue 0180) needs no syntax tree: it matches a cited path against the given path.

## Open Questions

- Whether cargo-modules prints its edges in a stable order between runs was not checked; the script has to sort them either way.
- Whether the import pairs codegraph returns come out in a stable order, and how long a cold index takes in CI, were not measured.
- In this repository 1,077 of 4,355 imports resolved to neither a repository file nor an external package in the trial; they were not classified (standard-library paths are the likely bulk, an inference).
- The trial binary is 15 MB in release mode; what the crate adds to an existing binary was not measured.
- No ready extractor for Python or Go was run or read closely enough to name in the guide.
- How large a module graph stays readable as one view in this repository was not measured; the guide's heuristic is about 25 nodes.

# References

[1] [cargo-modules](https://github.com/regexident/cargo-modules). Available at: https://github.com/regexident/cargo-modules. Accessed on: 2026-12-14.
[2] [dependency-cruiser](https://github.com/sverweij/dependency-cruiser). Available at: https://github.com/sverweij/dependency-cruiser. Accessed on: 2026-12-14.
[3] [Deptrac](https://deptrac.github.io/deptrac/). Available at: https://deptrac.github.io/deptrac/. Accessed on: 2026-12-14.
[4] [arborist-metrics](https://github.com/StrangeDaysTech/arborist-metrics). Available at: https://github.com/StrangeDaysTech/arborist-metrics. Accessed on: 2026-12-14.
[5] [Arborist MCP](https://github.com/arborist-mcp/arborist-mcp-dev). Available at: https://github.com/arborist-mcp/arborist-mcp-dev. Accessed on: 2026-12-14.
[6] [oxc-resolver](https://github.com/oxc-project/oxc-resolver). Available at: https://github.com/oxc-project/oxc-resolver. Accessed on: 2026-12-14.
[7] [stack-graphs](https://github.com/github/stack-graphs). Available at: https://github.com/github/stack-graphs. Accessed on: 2026-12-14.
[8] [SCIP Code Intelligence Protocol](https://github.com/scip-code/scip). Available at: https://github.com/scip-code/scip. Accessed on: 2026-12-14.
[9] [codegraph](https://github.com/colbymchenry/codegraph). Available at: https://github.com/colbymchenry/codegraph. Accessed on: 2026-12-14.
[10] [cartog](https://github.com/jrollin/cartog). Available at: https://github.com/jrollin/cartog. Accessed on: 2026-12-14.
[11] [gossiphs](https://github.com/williamfzc/gossiphs). Available at: https://github.com/williamfzc/gossiphs. Accessed on: 2026-12-14.
[12] [deno_graph](https://github.com/denoland/deno_graph). Available at: https://github.com/denoland/deno_graph. Accessed on: 2026-12-14.
[13] [AEL](https://github.com/0xff-ai/ael). Available at: https://github.com/0xff-ai/ael. Accessed on: 2026-12-14.
