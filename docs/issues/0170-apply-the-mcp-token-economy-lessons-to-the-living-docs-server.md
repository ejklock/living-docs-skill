---
type: Issue
title: Apply the MCP token-economy lessons to the living-docs server
description: The MCP server's instructions and tool descriptions shrink to what an agent needs to pick a tool, the authoring rules move to the guide, resources/list pages, a byte budget guards the result, and write set reaches the constitution.
status: closed
timestamp: 2026-11-28T13:34:42Z
---

## 0170. Apply the MCP token-economy lessons to the living-docs server

## Apply the MCP token-economy lessons to the living-docs server

The owner asked on 2026-11-28 to apply the lessons on building MCP servers cheap in context (agent-memory lesson 4597, sources: Claude Code MCP docs and Anthropic's "Writing effective tools for AI agents") and the papercut that `write set` cannot address the constitution (lesson 4544). Measured on 2026-11-28 with the release build over this bundle: server instructions 1,884 characters that open with the bundle path rather than what the server is, repeat each tool's operation list and carry authoring rules; `tools/list` 8,268 bytes for 4 tools, the `manage` description 592 characters with the `export_view` refusals in prose; `resources/list` 35,036 bytes in one unpaginated page; no test bounds any of it.

### Scope


In: `mcp/src/instructions.rs`, the tool descriptions in `mcp/src/tools.rs`, the resources listing in `mcp/src/lib.rs` and `mcp/src/records.rs`, a byte-budget test, the skill text that receives the authoring rules (`skills/living-docs/SKILL.md`), and reference resolution of singleton records in `living-docs-core/src/commands/reference.rs` for both fronts; the flat input schemas and their server-side validation (ADR 0118). Out: new tools or operations.

### Decision



- Each grouped tool takes one flat parameter set with `operation` as an enum, validated by the server (ADR 0118; owner, 2026-11-28, after measuring 6,807 bytes of `oneOf` schemas against 4,025 flat). The owner first kept the `oneOf` of ADR 0078 and reversed it the same day once the measurement showed the flat schema is smaller. Not taken: the `oneOf` schemas; one tool per operation. Changes: Scope, A6, S4.
- The server instructions say what the server is in searchable words and give one clause per tool saying when to pick it; the authoring rules (record a mid-work choice in the active issue's Decision, the ADR materiality test, the optional record types' triggers) move to the skill the `read` tool's `guide` operation serves, and the instructions point there (session, 2026-11-28). Changes: issue 0165 A3 and S2.C2.
- `resources/list` pages with a cursor, skills first then records in bundle order, at a fixed page size (session, 2026-11-28).
- The budget test fixes the measured sizes after the trim as ceilings; a feature that needs room re-measures and resets them in the same commit (lesson 4597 rule 8).

- A refused call (missing or foreign parameter, unknown key or operation) comes back as a tool error result, the channel rmcp 3.12 already uses for its own argument failures, not as a JSON-RPC invalid-params error, so every refusal reaches a client the same way; each refusal carries an example call that succeeds when sent to a seeded bundle (session, 2026-11-28, after review). Changes: none.

### Acceptance


- A1 — the server instructions open with what the server is and give one clause per tool, at most 700 characters, and the authoring rules are reachable through the guide. Proof: the criteria of S1.
- A2 — each tool description says what it does and when to pick it, with operational refusals in the error that reports them. Proof: the criteria of S1.
- A3 — `resources/list` returns pages with a cursor and every skill and record appears exactly once across the pages. Proof: the criteria of S2.
- A4 — a test fails when the instructions or the compact `tools/list` exceed their measured budget. Proof: the criteria of S1.
- A5 — `write set` addresses the constitution and the other unnumbered singleton records by their type token or path, through the CLI and over MCP. Proof: the criteria of S3.
- A6 — each grouped tool's input schema is one flat parameter set with an `operation` enum and no combinator, and a call missing an operation's parameter, or carrying another operation's, fails with an error that names both and gives an example. Proof: the criteria of S4.

### Plan






Approach: trim text, not behaviour. The instructions and descriptions shrink by moving content to where an agent reads it on demand (the guide, the error), measured before and after; listing pagination uses rmcp's cursor on `resources/list`; the singleton reference is resolved once in core so both fronts gain it. A budget test serialises the instructions and the `tools/list` result exactly as a client receives them.

- S1: the instructions and tool descriptions follow lesson 4597, the authoring rules move to the skill, and a byte budget guards them | files: `mcp/src/instructions.rs`, `mcp/src/tools.rs`, `skills/living-docs/SKILL.md`, `mcp/tests/stdio_server/` | after: none
  - S1.C1 (A1): the instructions start with the server's category and search words ("living-docs records: ADRs, issues, …"), give one clause per tool, name the guide for the authoring rules, and are at most 700 characters; both protocol eras serve the same text. proof: `cargo test -p living-docs-mcp --test stdio_server discovery` @ 028d353
  - S1.C2 (A1): the skill text served by `read` with operation `guide` holds the three authoring rules the instructions dropped, including the optional types' teaching sentence of issue 0165 word for word. proof: `cargo test -p living-docs-mcp --test stdio_server discovery` @ 028d353
  - S1.C3 (A2): the `manage` description is at most 300 characters and names each operation once; `export_view` on a composite, concurrent, non-state or unknown view still fails with an error that names the reason and gives a correct example call. proof: `cargo test -p living-docs-mcp --test stdio_server export_view` @ 028d353
  - S1.C4 (A4): a test serialises the instructions and the `tools/list` result as sent and fails when either exceeds its ceiling, set to the measured size after this slice. proof: `cargo test -p living-docs-mcp --test stdio_server budget` @ 028d353
- S2: `resources/list` is paginated | files: `mcp/src/lib.rs`, `mcp/src/records.rs`, `mcp/tests/stdio_server/` | after: none
  - S2.C1 (A3): with more resources than one page, the first call returns one page and a `nextCursor`; following the cursors returns every skill and record exactly once, in a stable order; the last page has no cursor; an unknown or malformed cursor is an invalid-params error. proof: `cargo test -p living-docs-mcp --test stdio_server records` @ dd9c01d
- S3: `write set` addresses singleton records | files: `living-docs-core/src/commands/reference.rs`, its tests, `cli/tests/`, `mcp/tests/stdio_server/` | after: none
  - S3.C1 (A5): `write set constitution section "<heading>" --from -` and the MCP `write` operation `set` with reference `constitution` or `constitution.md` replace the section; a missing constitution is a not-found error; an unknown token still names the accepted forms. proof: `cargo test -p living-docs --test set_singleton` @ e80fcab
- S4: the grouped tools take flat input schemas validated by the server | files: `mcp/src/tools.rs`, the argument types it uses, `mcp/tests/stdio_server/` | after: S1
  - S4.C1 (A6): `tools/list` shows `write`, `read` and `manage` with no `oneOf`, `anyOf`, `allOf` or `$ref`, an `operation` enum equal to each tool's operations and `required` equal to `["operation"]`, every parameter described once. proof: `cargo test -p living-docs-mcp --test stdio_server flat_schema` @ 2baa7f6
  - S4.C2 (A6): for every operation, a call missing a parameter the operation needs fails with an error naming the operation, the parameter and an example call; a call carrying a parameter of another operation is refused the same way; every valid call of the existing suite still succeeds unchanged. proof: `cargo test -p living-docs-mcp --test stdio_server flat_schema` @ 2baa7f6
  - S4.C3 (A4): the byte budget set by S1 is re-measured and lowered to the flat size in the same commit. proof: `cargo test -p living-docs-mcp --test stdio_server budget` @ 2baa7f6
