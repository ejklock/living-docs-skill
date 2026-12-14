---
type: ADR
title: read imports prints the import graph of a directory as Mermaid
description: read imports <DIR> prints the import graph of the code under a directory as a sorted Mermaid graph, grouped by directory to --depth, with re-export edges drawn and test code left out.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-12-14T06:19:02Z
---

# 0124. read imports prints the import graph of a directory as Mermaid

## Context

[ADR 0122](0122-the-binary-links-the-ael-ast-crate-to-extract-a-repository-s-import-graph.md) links the `ael-ast` crate into the binary as the source of a repository's file-to-file import graph. Nothing yet turns that graph into text a view can hold. `manage view --splice` already writes Mermaid text from standard input into a view's stamped region ([ADR 0101](0101-generated-view-regions-carry-a-hash-of-their-inputs-stamped-by-manage-view-splice-and-checked-for-staleness.md)), so what is missing is a command that prints the text. [Issue 0181](../issues/0181-generate-a-module-view-from-the-import-graph-with-a-ready-made-extractor.md) carries the work.

Three facts shape the command. A graph with one node per file is unreadable past a few dozen files, and `living-docs-core` alone has about 420. The crate follows re-exports: when one file imports a name that a second file only re-exports from a third, it answers both targets. And the crate classifies a file as test code by its path (a `test`, `tests`, `bench` or `benches` directory, or a file stem such as `test_x`, `x_test`, `x.test` or `x.spec`), which leaves out this repository's own conventions: a sibling file named `tests.rs`, and a file whose stem ends in `_tests`, such as `scope_tests.rs`.

## Decision

We will add `read imports <DIR>`: it prints the import graph of the code under a directory on standard output, as a Mermaid `graph TD` or as data, and writes no file.

1. **Argument.** `DIR` is a directory, as a path from the repository root. An absolute path, a `..` segment or a path that is not a directory is refused with exit code 2.
2. **Nodes.** A node is a directory, or a file with its extension dropped, up to `--depth N` path segments below `DIR`; the default is 1. So `check.rs` and everything under `check/` are the one node `check` at depth 1, and `check/path_missing` is a node at depth 2.
3. **Edges.** An edge `a --> b` means a file of node `a` imports a file of node `b`. An import followed through a re-export counts like a direct one. An edge from a node to itself is dropped, and so is an import whose target lies outside `DIR` or outside the repository.
4. **Test code is left out.** A file the crate classifies as test code is not read, and neither is a file whose stem is `tests` or `test` or ends in `_tests`.
5. **Output.** Nodes, then edges, each sorted, so an unchanged tree gives the same bytes. The output mode follows the rule every data verb has ([ADR 0060](0060-the-cli-surface-is-a-contract-ten-intention-named-verbs-one-output-mode-per-stream-documented-exit-codes-and-help-written-for-an-agent.md)): the Mermaid text on a terminal or with `--plain`, and the root, the depth, the nodes, the edges and the same Mermaid text in a `mermaid` field as JSON when standard output is not a terminal or with `--json`. A pipe into the splice therefore passes `--plain`. The `read` tool of the MCP front answers the same JSON, so an agent with no shell passes its `mermaid` field to the `view` operation of `manage`.
6. **Languages.** Those the crate parses. A directory with no file it parses prints a graph with no node and exits 0, with a note on standard error.

The owner decided the read-plus-splice shape, the grouping, the re-export edges and the exclusion of test code on 2026-12-14.

Rejected alternatives:

- **A flag on `manage view` that generates and writes in one step.** `manage view` would gain a second input mode, and the graph could not be read without writing a file.
- **One node per file, or directories always at the first level.** The first is unreadable at this size; the second cannot show two levels in one diagram.
- **Direct edges only, or a flag for the re-export edges.** The session recommended direct edges only, since a facade file then still reads as a facade and the result matched an independent tool edge for edge. The owner chose to draw both without distinction: the diagram shows where code really comes from.
- **Mermaid on every stream unless `--json` is given.** The pipe into the splice would need no flag, but this would be the one data verb that answers an agent's pipe with text; the owner chose the common rule.
- **JSON without the Mermaid text, or a `plain` parameter on the MCP operation.** The first leaves an agent with no shell to write the diagram itself, which costs tokens and is not deterministic; the second gives one operation two shapes of answer and costs bytes in every session's tool list. The owner chose the `mermaid` field on 2026-12-14.
- **A flag that includes test code.** No one has asked to see test dependencies; a flag can be added without breaking a caller.
- **Trusting the crate's classification alone.** A sibling `tests.rs` or a `scope_tests.rs` would count as production code and draw edges production does not have: over this repository, 23 of 653 edges came from files named `*_tests.rs`.

## Consequences

**Easier / gained:**
- A module view is one pipeline: `living-docs read imports <DIR> --plain | living-docs manage view <VIEW> --splice`, with no second tool installed.
- The same command serves any repository in a language the crate parses.

**Harder / accepted trade-offs:**
- Re-export edges make a facade look like any other dependency, and they are the edges on which the result differs from a tool that reads only `use` statements.
- The rule for test code is two rules, the crate's and ours; a project with another naming convention sees its test edges drawn.
- A pipe into the splice that forgets `--plain` sends JSON: the splice writes it into the view and exits 0, and only `check` then refuses the view.
- A change of the default depth, or of which edges are drawn, makes every stamped view stale until it is regenerated.

**Follow-ups:**
- None beyond issue 0181.

## Verification

**Implementation impact:** a new `read` subcommand in the CLI, its rendering in `living-docs-core`, the port and adapter of ADR 0122, and the `read` tool of the MCP front.

**Verification criteria:**
- A test over a fixture repository asserts the exact Mermaid text at depth 1 and at depth 2, with a file and a directory of the same name merged into one node.
- A test asserts that an import through a re-export draws an edge, that a self-edge and an edge leaving `DIR` do not, and that a file in a `tests` directory a sibling `tests.rs` and a file named `x_tests.rs` draw none.
- A test runs the command twice and asserts identical bytes.
- A test asserts JSON on a pipe with no flag, Mermaid with `--plain`, and that a node named after a Mermaid keyword still gives a diagram `check` accepts.
- A test pipes the `--plain` output into `manage view --splice` and asserts that `check` accepts the view and that a second splice changes nothing.
