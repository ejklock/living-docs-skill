---
type: ADR
title: An MCP front serves the bundle over stdio as write, read, manage and check tools from the living-docs mcp subcommand
description: Add a workspace crate mcp, served by living-docs mcp over stdio, exposing write, read, manage and check tools grouped as ADR 0076 groups the CLI, at parity with the CLI and dual-era on the MCP protocol; Streamable HTTP is left as a follow-up.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-11T21:51:26Z
---

# 0078. An MCP front serves the bundle over stdio as write, read, manage and check tools from the living-docs mcp subcommand

## Context

[Issue 0027](../issues/0027-mcp-front-expose-the-ten-authoring-verbs-as-mcp-tools-over-the-md-tree.md) proposed an MCP front and was closed as won't do. An agent drives the CLI through its shell, the CLI is the agent contract ([ADR 0060](0060-the-cli-surface-is-a-contract-ten-intention-named-verbs-one-output-mode-per-stream-documented-exit-codes-and-help-written-for-an-agent.md)), and no consumer needed a second surface. [Issue 0111](../issues/0111-mcp-front-serve-the-bundle-over-stdio-as-write-read-manage-and-check-tools-from-living-docs-mcp.md) supersedes it and implements this decision.

The owner then reported that models did not use living-docs to its potential, in Claude Code, in Codex and in clients without a shell. Four failures were named:

- A client without a shell could not reach the CLI at all.
- Models did not find the verbs.
- Models wrote record files by hand instead of using `new` and `set`.
- Models decided without reading what was already decided.

The surfaces that taught the tool explained each failure. The session hook taught only the write verbs. It was a Claude Code `SessionStart` hook, so Codex and other harnesses started a session without it. The skill was a router, so a verb was found only after two hops. `check` ran at commit and in CI, and nothing acted inside the session.

A client without a shell is the consumer that issue 0027 found missing, so its premise no longer holds.

The MCP specification revision 2026-07-28 removed the `initialize` handshake, so every request carries its version in `_meta`. It made `server/discover` mandatory, with an optional `instructions` field of guidance for the model. It deprecated Roots in favor of server configuration. It moved Tasks to the `io.modelcontextprotocol/tasks` extension (SEP-2663). It replaced `resources/subscribe` with `subscriptions/listen`. A client that speaks only the earlier `initialize` revision fails against a server that speaks only 2026-07-28 [1][2]. The official Rust SDK, `rmcp`, implements 2026-07-28 and declares compatibility with 2025-11-25 [3].

## Decision

We will serve an MCP front from a workspace crate `mcp`, through the `living-docs mcp` subcommand of the same binary, over the stdio transport. The crate depends on `living-docs-core` and on the adapters `fs-store` and `import-graph`, never on `cli`. It exposes four tools grouped as [ADR 0076](0076-the-cli-groups-its-operations-under-write-read-and-manage-as-nested-subcommands-with-check-kept-top-level.md) groups the CLI:

| Tool | `operation` | CLI path |
|---|---|---|
| `write` | `new`, `set` | `write new\|set` |
| `read` | `records`, `guide`, `imports` | `read records\|guide\|imports` |
| `manage` | `index`, `fmt`, `view`, `export_view` | `manage index\|fmt`, `manage view --splice`, `manage view --export` |
| `check` | none | `check` |

- **Parity with the CLI.** Each tool calls the same `core` entry point as its CLI path, so an MCP call and the equivalent CLI command leave the same bytes on disk and return the same data. An empty `read imports` graph also carries a `note`, which the CLI writes to standard error. `export_view` returns the module as text. Record prose arrives as a string parameter, which is how [ADR 0066](0066-record-prose-enters-through-a-file-or-stdin-new-body-and-set-from-replace-argv-for-body-and-field-values.md) keeps it out of argv in a protocol with no argv.
- **Flat schemas.** Each grouped tool takes one flat parameter set with an `operation` enum, and the server validates the parameters of each operation ([ADR 0118](0118-each-grouped-mcp-tool-takes-one-flat-parameter-set-with-operation-as-an-enum-validated-by-the-server.md)).
- **The gate reports as data.** `check` returns its report (`ok`, violations, advisories) as a result, not as a tool error. `check` at commit and in CI stays the only enforcement.
- **The bundle comes from the launch.** `living-docs mcp --docs-dir <path>` fixes one bundle per server entry, rooted as [ADR 0073](0073-the-filesystem-store-is-rooted-at-the-bundle-and-refuses-any-read-write-or-rename-that-resolves-outside-it.md) roots the store. No tool takes a path to another bundle. The server starts without the bundle and resolves it on each tool call, and `write new` creates it ([ADR 0109](0109-living-docs-mcp-starts-without-a-bundle-and-resolves-it-per-tool-call.md)).
- **The server says what it is at discovery.** The `instructions` field names the bundle, gives one clause per tool in the ADR 0076 vocabulary, including the read-before-deciding rule, forbids writing a record file directly, and points to the `guide` for the authoring rules. The session hook `session-context.sh` states the authoring contract and teaches the read verbs.
- **Dual-era protocol.** The server serves revision 2026-07-28 and answers the 2025-11-25 `initialize` handshake, so clients that have not moved to the stateless revision still connect.
- **Skills, records and long checks.** The server publishes the embedded skills over the MCP skills extension and as `skill://` resources ([ADR 0110](0110-the-mcp-server-publishes-the-embedded-skills-over-the-mcp-skills-extension-with-skill-resources-as-fallback.md)). Records are resources, and their changes reach `subscriptions/listen` listeners ([ADR 0111](0111-records-are-mcp-resources-and-change-events-reach-subscribers-from-server-writes-and-a-bundle-file-watcher.md)) and, on the `initialize` revision, `resources/subscribe` subscribers. `check` runs as a task on a large bundle when the client declared the Tasks extension ([ADR 0112](0112-the-mcp-check-tool-runs-as-a-task-on-a-bundle-above-a-measured-record-threshold.md)).
- **Out of the front.** `install`, `uninstall` and `completions` place files on a host and stay CLI-only. `manage html` is CLI-only too: it generates files for a person to read. The Streamable HTTP transport is not part of this decision.

Rejected alternatives:

- **Keep the CLI as the only surface and fix the teaching** (the existing pattern). Rejected: it leaves the client without a shell with no path, and a hook reaches only the harness that runs it.
- **A read-only MCP front** (`read`, `guide`, `check`). Rejected: a client without a shell can then consult the bundle but never author it.
- **One tool per operation.** It was recommended for its flat schemas and rejected by the owner, who chose one vocabulary across the CLI and the MCP front. More tools also cost more context than four.
- **A separate `living-docs-mcp` binary.** Rejected: a second release asset, npm bin and version site for no consumer that needs them apart.
- **Client Roots or a per-call `docs_dir` to find the bundle.** Rejected: revision 2026-07-28 deprecates Roots and points to server configuration, and a per-call path puts the bundle root in the public schema.
- **Ship Streamable HTTP in the first slice.** Rejected: every operation is local, and HTTP waits for a web client that needs it.

## Consequences

**Easier / gained:**
- A client without a shell (Claude Desktop) authors and reads a bundle.
- Every MCP client sees the four tools with typed schemas and the server instructions, without depending on a skill trigger or a harness hook.
- `check` violations reach the model as structured data.

**Harder / accepted trade-offs:**
- The tool schemas are a second public contract next to the CLI's JSON shapes. An operation or a parameter is added, never renamed, and leaves only with an ADR that records the removal, as the `supersede` operation left the `write` tool ([ADR 0119](0119-accepted-adrs-are-living-records-edited-in-place-and-supersede-leaves-the-write-surface-while-existing-superseded-records-stay-readable.md)).
- The binary gains an async runtime (`tokio`) and `rmcp`; build time and binary size grow.
- A flat schema does not say which parameters an operation needs. A wrong call costs one round trip and returns an error that teaches the rule.
- The MCP front does not stop a model with file tools from writing a record by hand; `check` remains what catches it.

**Follow-ups:**
- An issue for the Streamable HTTP transport with its own ADR, opened when the owner needs a web client (claude.ai, ChatGPT).

## Verification

**Implementation impact:** `Cargo.toml` (workspace members), the `mcp/` crate, `cli/src/args.rs` and `cli/src/commands/mcp.rs` (the subcommand), `scripts/check-version.sh` (the crate's version site), `skills/living-docs/hooks/session-context.sh`, `skills/living-docs/SKILL.md`, `README.md`, `npm/README.md`.

**Verification criteria:**
- An `rmcp` client test over stdio lists exactly `write`, `read`, `manage` and `check`, in a fixed order, with their operations (`mcp/tests/stdio_server/discovery.rs`).
- The grouped schemas carry no combinator, and a call with a missing or foreign parameter is refused with an example (`mcp/tests/stdio_server/flat_schema.rs`).
- Parity tests run an operation through the MCP tool and through the CLI on two copies of one fixture bundle and compare the files and the data (`cli/tests/mcp_parity.rs`; `cli/tests/view_splice.rs` for `view`).
- `write` with `operation: new` followed by `check` returns `ok: true` through MCP (the ADR 0001 fitness function over this front). A bundle with an unfilled slot returns the violation in the `check` result, not as a tool error.
- A 2025-11-25 `initialize` request and a 2026-07-28 `server/discover` request both succeed, and the discover result carries `instructions`.
- The instructions and the `tools/list` result stay within a byte budget (`mcp/tests/stdio_server/budget.rs`).
- `cargo tree -p living-docs-mcp` shows no dependency on the `cli` crate; `check-version.sh` fails when the crate's version is out of sync.

# References

[1] [MCP specification 2026-07-28, key changes](https://modelcontextprotocol.io/specification/2026-07-28/changelog)

[2] [MCP 2026-07-28, versioning and compatibility](https://modelcontextprotocol.io/specification/2026-07-28/basic/lifecycle) and [server/discover](https://modelcontextprotocol.io/specification/2026-07-28/server/discover)

[3] [modelcontextprotocol/rust-sdk README](https://github.com/modelcontextprotocol/rust-sdk)
