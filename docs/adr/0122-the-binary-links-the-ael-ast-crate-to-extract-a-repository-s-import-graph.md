---
type: ADR
title: The binary links the ael-ast crate to extract a repository's import graph
description: living-docs depends on the ael-ast crate, linked into the binary in every build behind a core port, as the one source of a repository's import graph for generated module views.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-12-14T04:27:09Z
---

# 0122. The binary links the ael-ast crate to extract a repository's import graph

## Context

living-docs can keep a generated diagram fresh, but it cannot produce one. `manage view --splice` writes Mermaid text from standard input into a view's stamped region, and `check` compares the stamp ([ADR 0101](0101-generated-view-regions-carry-a-hash-of-their-inputs-stamped-by-manage-view-splice-and-checked-for-staleness.md)). The text comes from an extractor the project installs and runs itself, and the guide says so: "The `living-docs` binary runs no extractor" (`skills/living-docs/rules/architecture-diagrams.md`). A project in a language with no named extractor, or one that will not install a second tool, has no module view.

[Issue 0181](../issues/0181-generate-a-module-view-from-the-import-graph-with-a-ready-made-extractor.md) asks for a module view generated from the import graph, under the owner's constraint that nothing is built from scratch. [Research 0008](../research/0008-ready-made-tools-that-give-an-import-graph-or-an-ast-for-generated-views-and-record-to-code-links.md) compared the ready-made candidates. One of them is a Rust library: `ael-ast`, the syntax crate of the AEL project (`https://github.com/0xff-ai/ael`, Apache-2.0, published on crates.io). It parses Rust, TypeScript and TSX, C, Go and Python with tree-sitter, extracts symbols and imports, and resolves each import to a file of the repository. Its own description says it depends on neither AEL's graph nor its specification language.

The session ran it on 2026-12-14 at release 0.3.0-alpha.0 (research 0008):

| Measure | Result |
|---|---|
| Relative imports found in a TypeScript repository of 1,058 files | 1,940 of 1,940, cold in 3.1 s |
| Top-level module edges of `living-docs-core` that cargo-modules reports | 53 of 53, cold in 0.6 s over 420 files |
| Imports of this repository left unresolved | 1,077 of 4,355, not classified; the standard library is the likely bulk (an inference) |
| Size of a trial binary that links only the crate | 15 MB |

Two earlier decisions touch this ground. [ADR 0032](0032-doc-code-lineage-is-declared-not-inferred.md) decided tree-sitter symbol anchors for doc-to-code lineage and is Deprecated. [ADR 0096](0096-check-advises-on-an-inline-code-repository-path-that-no-longer-exists.md) rejected symbol presence as a check. Both concern linking a record to a symbol; [issue 0178](../issues/0178-symbol-anchors-that-fail-check-when-a-cited-symbol-changes.md) measured that such a link catches nothing in five bundles. This decision does not reopen them.

The constitution says the CLI binary stays self-contained, with no host tools. The workspace links no C code today and pins Rust 1.96.0; the crate needs Rust 1.95 and compiles five tree-sitter grammars from C.

## Decision

We will depend on the `ael-ast` crate and link it into the `living-docs` binary, in every build, as the one source of a repository's import graph.

1. **Use.** The crate answers one question for living-docs: which repository file imports which. A generated module view is built from that answer. `check` gains no rule from it, and no record is linked to a symbol.
2. **Placement.** The dependency lives in a new adapter crate of the workspace, behind a port that `living-docs-core` declares. The core stays free of I/O and of the crate's types.
3. **Pin.** The version requirement is exact (`=0.3.0-alpha.0`). An upgrade is a deliberate change that reruns the fitness functions below.
4. **Determinism.** The adapter returns edges sorted, so the same tree gives the same bytes whatever order the crate parses files in.
5. **Languages.** The view covers the languages the crate parses. A repository in another language, PHP for one, keeps the path of ADR 0101: its own extractor and `manage view --splice`.
6. **Credit.** `ATTRIBUTION.md` and `NOTICE` name the crate, its project and its license in the change that adds the dependency.
7. **What this reverses.** The guide's sentence that the binary runs no extractor is rewritten in the same change: the binary extracts the import graph itself and runs no other extractor.

The owner decided the adoption and the placement on 2026-12-14.

Rejected alternatives:

- **A separate extractor binary of the workspace, which the main binary never links.** The session recommended it: the crate is an alpha release, it brings C code and a larger binary into the program that runs at every commit, and the guide's rule would stand. The owner chose one binary. A second binary is also one more artefact to build and install for each of the four release targets.
- **Inside the binary behind a Cargo feature.** Two builds of one program behave differently, and the released one has to pick a side anyway.
- **A project script over cargo-modules, as `scripts/crate-graph.sh` does for crates.** It covers Rust only and took about one minute for one crate.
- **The library of a Node code-graph tool.** It found 1,756 of the same 1,940 TypeScript imports and cannot be linked into a Rust binary; it would be a host tool.
- **Porting that tool's algorithms to Rust, or copying the crate's source into the workspace.** Both make living-docs the maintainer of about 11,700 lines of extraction code, which the owner's constraint excludes.
- **Writing the extraction on tree-sitter directly.** The same constraint excludes it; import resolution per language is the expensive part and the crate already has it.

## Consequences

**Easier / gained:**
- A project gets a module view with no second tool to install, in five languages.
- The binary stays self-contained: the graph comes from linked code, not from a host program.
- The same answer can later serve the read of the records that govern a file, when a record cites a module.

**Harder / accepted trade-offs:**
- The program that gates every commit now carries an alpha dependency. A defect or an abandoned upstream is ours to work around; the exact pin limits the surprise to upgrades.
- Building living-docs needs a C compiler on every release target, which it did not before: the tree-sitter runtime, its five grammars and `blake3` compile C in their build scripts.
- The binary grows; the trial suggests an order of 15 MB before any sharing with what is already linked. The real number is measured in the change that adds the dependency.
- The lock file grows from 274 packages to 434: 160 new entries, among them 50 `gix` crates, tree-sitter with five grammars, `oxc_resolver` and `rayon`. Eight crates now sit in two major versions side by side.
- One new package, `uluru`, reached through `gix-pack`, is under MPL-2.0, a file-level copyleft license; the rest offer MIT, Apache-2.0 or an equally permissive choice. The repository enforces no license policy.
- Extra edges need a rule: the crate follows re-exports and sees test-only modules, so the view must say whether it draws them.
- No PHP, and no language the crate does not parse.

**Follow-ups:**
- Issue 0181 carries the implementation and the command surface that asks for the view.
- [Issue 0182](../issues/0182-measure-the-git-program-calls-against-a-git-library.md) measures the `git` program calls against a library, now that `gix` enters the tree.

## Verification

**Implementation impact:** the workspace manifest and a new adapter crate; a port in `living-docs-core`; the release workflow, if a target lacks a C compiler; `skills/living-docs/rules/architecture-diagrams.md`; `ATTRIBUTION.md` and `NOTICE`.

**Verification criteria:**
- A test over a fixture repository with Rust and TypeScript files asserts the exact sorted list of file-to-file import edges the adapter returns.
- A test runs the extraction twice over the same fixture and asserts identical bytes.
- A test fails when `living-docs-core` names a type of the crate, so the port stays the only seam.
- The manifest pins the crate with an exact requirement, and `cargo tree` shows one version of it.
- The four release targets build, and the change that adds the dependency states the release binary's size before and after.

# References

[1] [AEL, the project that publishes `ael-ast`](https://github.com/0xff-ai/ael)
[2] [Research 0008](../research/0008-ready-made-tools-that-give-an-import-graph-or-an-ast-for-generated-views-and-record-to-code-links.md), the comparison of ready-made extractors and the trial numbers.
