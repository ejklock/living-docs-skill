---
type: ADR
title: Each grouped MCP tool takes one flat parameter set with operation as an enum, validated by the server
description: The write, read and manage MCP tools drop their oneOf schemas for one flat parameter set with an operation enum, each parameter described once, and the server validates each operation's parameters with an actionable error; supersedes the schema bullet of ADR 0078.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-28T13:49:12Z
---

# 0118. Each grouped MCP tool takes one flat parameter set with operation as an enum, validated by the server

## Context

ADR 0078 groups the MCP front's operations under four tools (`write`, `read`, `manage`, `check`) at parity with the CLI, and gives each grouped tool a `oneOf` schema over its operations, accepting that "a model may call wrongly more often than a flat one" and that the cost would be measured. On 2026-11-28 the owner asked to apply the lessons on MCP servers cheap in context (agent-memory lesson 4597, from the Claude Code MCP documentation and Anthropic's "Writing effective tools for AI agents"): a grouped tool takes one flat parameter set with an `operation` field, each parameter described once. Lesson 301 adds that Codex and Pi render a union member that carries a nested combinator as an untyped object, hiding its required fields. Measured on this bundle with the release build: the three grouped tools' input schemas take 6,807 bytes as `oneOf` and 4,025 bytes as an equivalent flat set, about a third of the 8,268-byte `tools/list` (issue 0170). Clients without tool search (Pi, OpenCode) load the whole list every session; Claude Code loads a schema when the tool is searched.

## Decision

We will give each grouped MCP tool one flat input schema: an `operation` property whose `enum` lists the tool's operations, and every parameter of every operation as a sibling property, each described once, with only `operation` required.

- **Same surface.** The four tools, their operation names and their parameter names stay as ADR 0078 and ADR 0076 set them, so a call that is valid today stays valid.
- **Validation moves to the server.** The server checks the parameters each operation needs and refuses a missing or foreign one with an error that names the operation, the parameter and a correct example call; the error is the place an agent learns the per-operation rule.
- **Shared names.** A parameter several operations use (such as `view` in `manage`) is one property whose description covers its uses.
- **Budget.** The byte budget test of issue 0170 measures the flat schemas and fixes the new ceiling.

This supersedes only the schema bullet of ADR 0078; the rest of ADR 0078 stands.

Rejected alternatives:
- **Keep `oneOf`** (ADR 0078 as accepted). The schema states each operation's required parameters, but it costs about 2.8 KB more per `tools/list`, renders untyped in Codex and Pi, and ADR 0078 itself expected more wrong calls from it.
- **One tool per operation.** Flat schemas with no server-side validation, but the owner chose one vocabulary across the CLI and MCP in ADR 0078, and eleven tools cost more context than four.

## Consequences

- `tools/list` shrinks by about a third, and Codex and Pi show every parameter typed.
- The schema no longer tells a client which parameters an operation needs; a wrong call costs one round trip and returns an error that teaches the rule.
- The per-operation validation becomes server code with its own tests, one place per tool.

## Verification

- A test lists the tools and asserts each grouped tool's schema has no `oneOf`, `anyOf`, `allOf` or `$ref`, an `operation` enum equal to the tool's operations, and `required` equal to `["operation"]`.
- For each operation, a call missing a parameter the operation needs fails with an error naming the operation, the parameter and an example, and a call with a parameter of another operation is refused the same way.
- The existing MCP suite, which calls every operation with valid arguments, passes unchanged.
