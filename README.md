# Living Docs

**Run a project's engineering decisions as a living log — not a write-once artifact that rots.**

> **This is an experiment and it changes constantly.** Verbs and record formats may
> change between releases without a deprecation window — see ADR 0059 for the latest
> cut. Pin a release tag rather than tracking `main` if you need stability.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Format: OKF](https://img.shields.io/badge/Format-OKF%20v0.1-blue.svg)](skills/okf-knowledge-format/reference/SPEC.md)
[![Skill: agent-ready](https://img.shields.io/badge/Skill-agent--ready-success.svg)](#whats-in-the-box)
[![Works with: Claude Code · Cursor · Copilot · OpenCode · Codex · Pi](https://img.shields.io/badge/Works%20with-Claude%20Code%20·%20Cursor%20·%20Copilot%20·%20OpenCode%20·%20Codex%20·%20Pi-8A2BE2.svg)](#installation)

Living Docs is an **AI agent skill** for **documentation-as-code** that keeps a
codebase's decision log in sync with its code. It works with **Claude Code**, **Cursor**,
**GitHub Copilot**, **OpenCode**, **Codex**, and **Pi** — any agent that loads
markdown "skills" / instruction files. It is stack-agnostic: it governs *how* decisions
are recorded and maintained (Architecture Decision Records, issues, research notes, an
optional PRD, a constitution, living [Mermaid](https://mermaid.js.org/) architecture
views), never *what* technology a project uses.

The mechanical half of that discipline is owned end-to-end by the bundled
**`living-docs` CLI** — one self-contained Rust binary with four verbs (`write`, `read`, `manage`, `check`) that
**scaffolds records** (`write new`), **drives their lifecycle** (`write set`),
**rebuilds indexes** (`manage index`, `manage fmt`), **stamps generated diagrams** (`manage view --splice`), **validates the invariants** (`check`),
**compiles the in-force view an agent reads** (`read records`), and **serves the skill
corpus and the enforcement hooks** (`read guide`, `manage install`, `manage uninstall`); a fifth command, `mcp`, serves the same
four to an MCP client over stdio, with the skills over the MCP skills extension. There is no LLM
inside the tool: the agent writes only the judgment prose; everything mechanical is
deterministic and reproducible.

The whole discipline collapses to one spine:

> **Every piece of knowledge has exactly one home, that home is indexed, and a
> material decision ships with its record.**

Everything else — the constitution, ADRs, PRDs, issues, research notes and
architecture views — hangs off that spine.

---

## Why this exists

Most documentation rots because there is no contract keeping it honest. Living
Docs adds five governance invariants that an agent (or a human) can re-derive
every action from:

1. **Docs-first.** Author the body in the repo (`docs/…`) *before* publishing
   to any tracker or wiki. The repo file is the source of truth; the external
   copy is a mirror.
2. **One home per fact.** Each concept, decision, or requirement lives in
   exactly one file. Cross-reference instead of copying — duplicated prose is
   drift waiting to happen.
3. **Indexed or it doesn't exist.** Every doc is reachable from an `index.md`.
   No orphan files.
4. **Edit in place, retire with Deprecated, never delete.** An Accepted ADR is a
   living record: when the code moves, edit it so it states what is true now
   (version control keeps the history), and retire a dead decision with
   `write set <ref> status Deprecated` (ADR 0119). Records written as
   `Superseded` earlier stay readable.
5. **No structural change without its doc.** New module, moved files, schema
   change, new data flow → update the relevant doc *and its diagram* in the
   same change. No "I'll document it later."

These invariants are carried **in YAML frontmatter as a fact contract** and wired
to a deterministic CLI (`living-docs`) that both authors the mechanical parts and
checks them. The pitch is **not** novelty —
arc42 + ADR + C4 + docs-as-code is a well-trodden stack — it is the **explicit,
agent-enforceable packaging** of it. See [Provenance](#provenance--honest-attribution).

![The five no-drift invariants of Living Docs](assets/invariants.svg)

---

## The doc trail

Only what a change earns appears. A routine change is an issue and code; a decision
expensive to reverse earns an ADR; a product spec worth pinning earns a PRD:

![The doc trail: constitution, optional PRD, ADR, issues, code](assets/doc-trail.svg)

| Artifact | The one question it answers |
|---|---|
| **constitution** | What never changes here? Scope, non-negotiables, the root of trace. |
| **PRD** (optional) | Who asked, what is out of scope, what does success look like? |
| **ADR** | What did we choose, what did we reject, and why? A decision expensive to reverse. |
| **issue** | What is the change, and how do we know it is done? Carries any cheap-to-reverse choice inline. |
| **research** | What does external evidence say? Dated, sourced, append-only. |
| **code** | The implementation the records govern. |

**The one rule that decides whether to write a record:** write an ADR when a future
reader would pay to rediscover *why* you chose this over the alternatives. Otherwise put
the choice in the issue. When in doubt, it is an issue.

Each record type declares its sections in the registry (ADR 0064): which ones are
**required**, and which tier each belongs to. `check` fails a live record that lacks a
required section, and `read records` discloses by tier, so an agent loads only the depth the
task needs:

![Read levels: index, --contract, --full; required sections per type](assets/read-tiers.svg)

---

## What's in the box

| Path | What it is |
|---|---|
| [`skills/living-docs/`](skills/living-docs/) | The skill: the five invariants, the doc trail, per-doc-type conventions (`rules/`) and starter templates (`templates/`). |
| [`skills/okf-knowledge-format/`](skills/okf-knowledge-format/) | The **format** standard the docs use — Open Knowledge Format (OKF): markdown + YAML frontmatter, required `type`, reserved `index.md`/`log.md`, relative links. The OKF spec is **vendored verbatim** from Google Cloud Platform. |
| [`skills/research-artifacts/`](skills/research-artifacts/) | The research-note format and source discipline that feeds ADRs (the `docs/research/` half of the trail). |
| [`skills/living-docs-drift/`](skills/living-docs-drift/) | **Doc-to-code drift, advisory**: `scripts/drift.sh` resolves the code anchors live records cite, asks a configurable LLM judge (default `claude -p --tools ""`) whether the code still matches each record, and writes a dated report outside the bundle. Runs outside the binary and is never a gate (ADR 0075). |
| [`cli/`](cli/) (authoring verbs) | **Deterministic authoring**: `write new` scaffolds a record with CLI-owned numbering, frontmatter and title heading, and every body section as a `{{SLOT: hint}}` the agent replaces with prose. `write new --body PATH|-` takes the body from a file or stdin. `write set` sets the lifecycle fields (`write set <ref> <key> --from PATH|-` reads any value from a file or stdin; `write set <ref> section "<heading>" --from PATH|-` replaces or appends one body section), `write set <path> number next` renumbers a record (the repair for two records sharing a number) with its heading, in-bundle links and index, `write set <ref> status Deprecated` retires a record and writes its retired-record callout; all of these leave the index of every type they touched current, and `manage index` rebuilds every index as the repair for a hand-edited or merged bundle. `write new` also writes a missing bundle-root `index.md` (link-less when the first record is the constitution) and `manage index` writes one when a type index exists; both append one link line for each type index the root does not yet reach and add the `okf_version` frontmatter to a root that lacks it (ADR 0113), never rewriting a line already there, so a bundle built only through the CLI passes `check` from its first record; `write new constitution "<title>"` seeds `status: Draft` and the given title as its heading, `manage fmt` canonicalizes frontmatter and repairs the CLI-owned fields of a hand-written record: it seeds a missing `timestamp` from the commit that added the file, seeds a missing required `owner` from git config, and aligns the title heading with the frontmatter title, changing no other prose (`manage fmt --check` lists the records it would change and writes nothing). Architecture is a first-class doc type: `write new view "<name>" --kind <context\|container\|component\|flow\|sequence\|state\|data-model\|deployment>` scaffolds one view per concern in `docs/architecture/`, and the generated index sorts them in C4/arc42 zoom order. `manage view <view> --splice --inputs <glob>...` writes Mermaid from standard input into the view's generated region, stamped with the command and a hash of its inputs, so `check` advises `stale-view` when an input changes; `skills/living-docs/scripts/regen-views.sh [--check]` reruns each marker's command and, with `--check`, fails in CI when a region would change. `write new domain "<title>" --dir <a/b>` writes a domain record under `docs/context`, nested by bounded context at any depth (ADR 0099), and `manage view <view> --export tla` prints a flat state view as a TLA+ module for your own model checker (ADR 0103). `write set status` on a `Superseded` record is refused with exit 2 and writes nothing (ADR 0104); there is no verb that creates a new supersede link (ADR 0119). |
| [`cli/`](cli/) (`living-docs read records`) | **The agent-facing read**: active records only, supersede chains collapsed to the head with a one-line lineage, retired records withheld and counted. `--topic <term>` filters, `--contract` prints each record's contract sections (an issue's Scope and Acceptance, an ADR's Context, Decision and Consequences), `--full` prints whole bodies, `--links-to` and `--impact` list the live records that link a record directly or through a chain (the check before an edit or a retirement). `--cites <PATH>` takes a repository path, a file or a directory (a directory includes what lies below it), and lists the live records that cite it in inline code: run it before editing that code. `--all` includes retired records, also for `--links-to`, `--impact` and `--cites`, and marks each one `[retired: <status>]` (`retired` and `status` in JSON). An agent reads this, never `index.md`. |
| [`cli/`](cli/) (`living-docs check`) | The **deterministic checker** for the mechanical invariants — frontmatter/`type`, indexing + reachability, link resolution, supersede integrity and the retired-record callout, unfilled `{{SLOT}}` placeholders and a `description` still left as the template placeholder, required sections on live records (each type's schema in the registry), and Mermaid fences (in-process via the pure-Rust [`merman-core`](https://crates.io/crates/merman-core) parser — no Docker, no daemon). `anchor-missing` (a link to a heading anchor that does not exist) is a **violation** (ADR 0120). `path-missing` (a cited repository path that is gone) is a violation in a view or domain record (ADR 0127) and an advisory elsewhere. Every other rule new in v0.32.0 is an **advisory** that never changes the exit code (ADR 0095): `stale-view` (a generated diagram whose inputs changed since it was stamped), `state-machine` (a state view with an unreachable state, a dead end, several initial transitions, or what it could not prove), `decision-table` (a marked table with a missing combination, a contradiction, a shadowed row, a value outside its domain, or a table too large to prove (over 4096 combinations)) and `supersede-cycle` (`superseded_by` links that loop back, so no record is in force). `--changed-inputs-from -` reads NUL-separated paths on stdin and matches them only against view inputs and the files that architecture views, domain records, the constitution and PRDs cite (`cited-path-changed`). A single self-contained binary: native `serde_yaml` frontmatter parsing and native `pulldown-cmark` link extraction — no host tools needed. *A constraint without an instrument is a vibe*; this is the instrument. It runs at commit and in CI. |
| [`cli/`](cli/) (`living-docs read guide` / `manage install` / `manage uninstall`) | The skill corpus travels **inside the binary** and is served on demand (`read guide --list`, `read guide adr`); `manage install hooks` materializes the session-teaching hook and the pre-commit doc-gate into a project, `manage install skills` places the corpus into a harness's skills directory. |
| [`references/prior-art-landscape.md`](references/prior-art-landscape.md) | The sourced prior-art analysis — every part of Living Docs mapped to its established originator, so every "credit, not invention" claim has a checkable citation. |
| [`examples/linkly/`](examples/linkly/) | A worked, **lint-clean** end-to-end corpus (constitution → PRD → ADR → issue) for a fictional URL shortener — the discipline shown, not just described, and the fixture CI runs `living-docs check` against. |

Living Docs and OKF compose but do not overlap: **Living Docs governs *which* docs
exist and the no-drift discipline; OKF governs *how* a knowledge bundle's markdown
and frontmatter are shaped.**

---

## Examples

Every command below was checked against the v0.32.0 binary in a scratch bundle.

### A domain record

Domain records live under `docs/context`, nested by bounded context (ADR 0099):

```bash
living-docs write new domain "Late fees" --dir billing/invoicing \
  --description "When a late fee applies"
# -> docs/context/billing/invoicing/late-fees.md, indexed
```

### A decision table and its advisory

Mark a table in a domain record with `<!-- decision-table -->`. Header cells may declare a domain in parentheses, and `-` matches any value:

```markdown
### Late fee
<!-- decision-table -->
| tier (gold, basic) | late (yes, no) | fee |
|---|---|---|
| gold  | -   | 0 |
| basic | yes | 5 |
```

`living-docs check --advisories docs` then lists the advisory, and `check` still exits 0:

```text
Late fee: no row covers tier=basic, late=no
```

### A generated diagram that tracks its code

Create the view in a git repository, then splice the output of a generator into it; the region is stamped with the command, the input globs and a hash of those inputs, and `check` advises `stale-view` when an input changes afterwards. The command is recorded as written and rerun with `bash -c`, so `bash scripts/crate-graph.sh` works without the executable bit:

```bash
living-docs write new view "crates" --kind component
bash scripts/crate-graph.sh | living-docs manage view architecture/crates --splice \
  --command "bash scripts/crate-graph.sh" --inputs 'Cargo.toml' '*/Cargo.toml'
bash skills/living-docs/scripts/regen-views.sh          # rerun every stamped command
bash skills/living-docs/scripts/regen-views.sh --check  # in CI: exit 1 when a region would change
```

### A state view as TLA+

A flat `kind: state` view becomes a byte-stable TLA+ module. The file name must match the module name (the view slug with `-` as `_`). The binary never runs a model checker; generate the module in your CI and check it with TLC there, following the recipe in [`architecture-diagrams.md`](skills/living-docs/rules/architecture-diagrams.md#checking-a-lifecycle-over-time-tla):

```bash
living-docs manage view architecture/order-lifecycle --export tla > order_lifecycle.tla
```

### Superseded records stay readable

The `write` surface has no `supersede` verb (ADR 0119): an Accepted ADR is
edited in place and a decision is retired with `write set <ref> status Deprecated`.
Records already `Superseded` stay valid and read as before: their `status`,
`superseded_by` link, retired-record callout and index successor remain, and
`read records` collapses the chain to its head with a one-line lineage.

### Pre-commit on what the commit touched

```bash
LIVING_DOCS_CHECK_CHANGED_ONLY=1 git commit -m "docs: update the crate graph"
```

By default the hook judges the whole bundle; with this variable it judges only the staged records. In both modes a commit that passes prints only the advisories of the staged records, plus `stale-view` when it changes, deletes or renames a view's input and `cited-path-changed` when an architecture view, domain record, constitution or PRD cites a file it touches, and prints nothing when there are none. The hook runs on every commit with anything staged, so a missing bundle blocks the commit (the hook exits 2). The same filter is available to any script, with NUL-separated paths on stdin:

```bash
git diff --cached --name-only -z | living-docs check --changed-inputs-from - -- docs
```

---

## Installation

The `living-docs` CLI is a single self-contained Rust binary with **no host-tool
dependencies at all**, and packaging follows it: the binary is the unit of
distribution, and every skill/hook placement is a CLI verb, never a copy step
a shell script owns. Clone once:

```bash
git clone https://github.com/ejklock/living-docs-skill.git
cd living-docs-skill
```

Installing Living Docs is three independent steps:

1. **Install the binary.**

   ```bash
   ./install.sh          # downloads the latest release asset (sha256-verified);
                          #   LIVING_DOCS_VERSION pins a tag; falls back to `cargo build --release`
   # or:
   make cli-install       # thin wrapper over `./install.sh`
   ```

   Or through npm (Node 18 or later; downloads the same sha256-verified release asset):

   ```bash
   npm install -g @ejklock/living-docs     # installs the `living-docs` command
   npx @ejklock/living-docs --version      # or run it without installing
   ```

   Useful flags: `--dir <path>` (custom destination, default `~/.local/bin`),
   `--uninstall`, `--from-source`, `--dry-run`, `--help`.

2. **Place the skills** for your harness:

   ```bash
   living-docs manage install skills --harness claude     # ~/.claude/skills (or .claude/skills with --project)
   living-docs manage install skills --harness opencode    # ~/.config/opencode/skills (or .opencode/skills)
   living-docs manage install skills --harness codex       # ~/.codex/skills (or .codex/skills)
   living-docs manage install skills --harness pi          # ~/.pi/agent/skills (or .pi/skills)
   ```

   `--project` installs into the current repo instead of the global user dir;
   `--dir <path>` overrides the destination outright. Then restart the session
   so the tool picks up the skills.

3. **Arm enforcement:**

   ```bash
   living-docs manage install hooks [--dir <project>] [--docs-dir <bundle>] [--dry-run]
   ```

   Materializes the session-teaching script into `.living-docs/hooks/`, wires
   `.claude/settings.json` with the resolved bundle pinned as
   `LIVING_DOCS_BUNDLE=`, and installs the pre-commit doc-gate at
   `.githooks/pre-commit` (pointing `core.hooksPath` at it). Remove everything
   it wrote with the sibling `living-docs manage uninstall hooks`. It also adds
   `<docs-dir>/**/index.md merge=union` to `.gitattributes`, so two branches
   that each add a record merge without a conflict in the type index (git's
   built-in `union` driver keeps both sides' lines). The merged index may then
   hold rows twice or out of order, and `check` fails on it naming the index;
   one `living-docs manage index <type>` regenerates it and the gate passes. There is
   deliberately **no write-time hook** — a pre-write block teaches the agent to
   negotiate with the block, not to use the CLI; a failing `check` in the same
   session does.

### `make` targets

```bash
make check           # full gate: version sync · file-size ratchet · cargo test ·
                     #   living-docs check the example · validate mermaid ·
                     #   hostile parser fixtures · bash -n all scripts · dry-run install.sh
make build           # build the living-docs binary natively -> target/release/living-docs
make cli-install     # install the living-docs binary onto PATH (fetches the latest GitHub release; LIVING_DOCS_VERSION pins a tag)
make test-fixtures   # run the hostile/negative fixtures guarding the parsers
make help            # list every target
```

### Where each tool loads from

| Tool | Mechanism | Default location (global · `--project`) | Enforcement |
|---|---|---|---|
| **Claude Code** | native `SKILL.md` skills, or the `living-docs` plugin (see below) | `~/.claude/skills` · `.claude/skills` | `living-docs manage install hooks` — session teaching + pre-commit doc-gate; the plugin brings the session teaching only |
| **OpenCode** | native `SKILL.md` skills (also reads `.claude/skills`) | `~/.config/opencode/skills` · `.opencode/skills` | `living-docs manage install hooks` — pre-commit doc-gate |
| **Codex** | native `SKILL.md` skills | `~/.codex/skills` · `.codex/skills` | `living-docs manage install hooks` — pre-commit doc-gate |
| **Pi** | skills dir + `AGENTS.md` pointer | `~/.pi/agent/skills` · `.pi/skills` | `living-docs manage install hooks` — pre-commit doc-gate |

**Claude Code**, **OpenCode**, and **Codex** share the same model: they
auto-discover folders of `SKILL.md` files from their skills directory, so
`living-docs manage install skills` just copies the four skills there (OpenCode
additionally reads `.claude/skills`, so a Claude install already covers it).
**Pi** has no native skills directory — after the skills are copied, reference
them once from your `AGENTS.md`:

```markdown
## Living Docs
Follow the documentation discipline in skills/living-docs/SKILL.md,
skills/okf-knowledge-format/SKILL.md, skills/research-artifacts/SKILL.md,
and skills/living-docs-drift/SKILL.md.
```

### Cursor and GitHub Copilot

Both tools read a plain markdown instruction rather than a native skills
directory, and a placement verb for two one-file harnesses isn't worth its
maintenance (ADR 0028). Point them at the skill content directly instead of
generating a file: run `living-docs read guide --plain` and paste its
output into `.cursor/rules/living-docs.mdc` (with `globs: "docs/**,**/*.md"`)
or `.github/instructions/living-docs.instructions.md` (with
`applyTo: "docs/**,**/*.md"`) — or just point either tool at the installed
`SKILL.md` under your harness's skills directory. Enforcement is the same
`living-docs manage install hooks` step as every other harness.

### Skill content — served by the CLI, not copied to disk

Native harnesses (Claude Code, OpenCode, Codex, Pi) only get each skill's slim
`SKILL.md` stub (plus `okf-knowledge-format/reference/`, the vendored spec, and
`living-docs-drift`'s `prompt.md` and `scripts/drift.sh`, the drift driver) — the
full per-doc-type conventions (`rules/`) and starter templates (`templates/`)
travel **inside the `living-docs` binary** and are reached with `living-docs read guide`,
not by reading files off disk:

```bash
living-docs read guide --list                          # every embedded skill and its topics
living-docs read guide                                  # the full living-docs/SKILL.md body
living-docs read guide adr                              # just the adr topic's rules (+ template)
```

Output is **context-aware** — for `read guide` and every other data verb (`check`, `read records`,
`manage index`, `manage fmt`, `manage view --splice`, `write new`, `write set`): piped or otherwise non-TTY output defaults
to minified single-line JSON (the machine-friendly shape another agent parses); a real
terminal gets human-readable, colored plain text. `--json` and `--plain` override the
autodetection in either direction and are mutually exclusive; `--color=auto|always|never`
and the `NO_COLOR` environment variable govern color, and `--quiet` silences
informational stderr lines. Exit codes are stable and documented in `--help`: `0`
success, `1` a gate or a verb's own check failed, `2` invalid usage. `living-docs
completions bash|zsh|fish` prints a shell completion script generated straight from
the same command tree `--help` reads, so it never drifts (ADR 0060).

`--help`, `-h`, `help <verb>` and `--version` follow the same rule: on a terminal, with
`--plain` or with `--color=always` they print clap's text; piped or with `--json` they
print one minified JSON document derived from the command tree (every verb with its
arguments, options, examples and exit codes at the root, that verb plus the global
options for `<verb> --help`).

### Any other tool

Copy `skills/living-docs/`, `skills/okf-knowledge-format/`,
`skills/research-artifacts/`, and `skills/living-docs-drift/` into wherever that tool loads instructions from, or
just read the `SKILL.md` files — they are plain markdown meant to be read by
humans and agents alike.

### Install it as a Claude Code plugin

```bash
claude plugin marketplace add ejklock/living-docs-skill
claude plugin install living-docs@living-docs
```

The plugin brings the four skills, the MCP server (started through npx, so Node.js is needed) and
the session line, which appears only in a project whose `docs/index.md` frontmatter carries
`okf_version` (`write new` and `manage index` add it). It does not install the `pre-commit` doc-gate or the decision prompt: those still
come from `living-docs manage install hooks`.

### Use it from an MCP client

`living-docs mcp --docs-dir docs` serves the bundle over stdio as the write, read, manage
and check tools, and the four skills over the MCP skills extension, each file also readable
as a `skill://` resource by a client without the extension. Every record in force is a `record://` resource
(`record://adr/0108`, `record://view/crates`, `record://constitution`), and a client that sends
`subscriptions/listen` (MCP 2026-07-28) is told when the record list changes or a subscribed record changes,
whether through the tools or by an edit to the files. A client on the earlier `initialize` revision subscribes
with `resources/subscribe` and gets the same `updated` and `list_changed` notifications. A client that declares
the MCP Tasks extension gets `check` as a pollable, cancellable task on a bundle of 2670 or more records in force,
the size at which `check` takes 2 s on the measuring host (`scripts/bench/check-task-threshold.md`). Run it from the project root, so `docs` resolves. Add it to Claude Code:

```bash
claude mcp add living-docs -- living-docs mcp --docs-dir docs
```

A client configured by an `mcpServers` JSON object (Claude Desktop, Cursor) takes:

```json
{
  "mcpServers": {
    "living-docs": {
      "command": "living-docs",
      "args": ["mcp", "--docs-dir", "docs"]
    }
  }
}
```

Without a global install, run the package through npx. For Claude Code:

```bash
claude mcp add living-docs -- npx -y @ejklock/living-docs mcp --docs-dir docs
```

For an `mcpServers` JSON object, `command` holds the program alone and `args` the rest:

```json
{
  "mcpServers": {
    "living-docs": {
      "command": "npx",
      "args": ["-y", "@ejklock/living-docs", "mcp", "--docs-dir", "docs"]
    }
  }
}
```

A client that does not start the server in the project root needs an absolute `--docs-dir`,
in either form:

```text
"args": ["mcp", "--docs-dir", "/path/to/project/docs"]
"args": ["-y", "@ejklock/living-docs", "mcp", "--docs-dir", "/path/to/project/docs"]
```

### Companion skills (Matt Pocock) — referenced, not bundled

Living Docs *composes with* but does **not** bundle or install Matt Pocock's
skills. His `grill-me` (design interview before a load-bearing decision) pairs
directly with Living Docs, and his `to-prd` / `to-issues` are kindred to the
PRD/issues workflow here. Install them **straight from the source** so they
stay canonical and up to date — his repo is MIT-licensed, so cloning and using
it is permitted (keep his `LICENSE` notice if you copy files):

```bash
git clone https://github.com/mattpocock/skills.git
# his repo ships a `setup-matt-pocock-skills` skill that wires them up
```

See [`ATTRIBUTION.md`](ATTRIBUTION.md) for how Living Docs relates to his work.

---

## When to invoke

- Standing up documentation for a project (`docs/` structure, the docs index,
  ADR/issue directories).
- Reading the corpus as an agent (what governs X *now*) → `living-docs read records`.
- Writing or editing an **ADR**, **PRD**, **constitution**, or **issue** → load the
  matching topic with `living-docs read guide <topic>`.
- Recording **research** → the `research-artifacts` skill.
- Asking whether live records still match the code → the `living-docs-drift` skill (advisory report, never a gate).
- Drawing or updating an **architecture / data-flow / sequence view**
  (living Mermaid, in-repo text that must match the code).
- A doc grew too large or mixes concerns → **split into a semantic index**.
- Enforcing the **no-drift maintenance rule** after any structural change → `living-docs check`.

---

## Composition with other skills

Living Docs is deliberately small and composes with the rest of your toolchain
rather than absorbing it: design grilling before a load-bearing ADR, a
deep-research step that gathers the evidence `research-artifacts` then formats,
and an implementation-review step that checks code honors the ADRs.

> The design-grilling step composes with **`grill-me`** by
> **Matt Pocock** ([github.com/mattpocock/skills](https://github.com/mattpocock/skills))
> — referenced, not bundled here. See [`ATTRIBUTION.md`](ATTRIBUTION.md).

---

## Provenance — honest attribution

**This work instrumentalizes established practices; it does not invent them.**
"Living documentation" is Cyrille Martraire's named methodology; ADRs are
Michael Nygard's (supersede-don't-delete is the adr-tools convention); the file
format is Google Cloud Platform's OKF, vendored verbatim; the architecture diagrams
are [Mermaid](https://mermaid.js.org/) (Knut Sveidqvist & the mermaid-js community).
None of the doc types are invented here. What is original is modest and concrete: the
**composition + the governance invariants** carried in frontmatter as a fact contract
**and enforced by a checker** — the *enforcement*, not the *invention*.

Full credits and the per-source links are in
[`ATTRIBUTION.md`](ATTRIBUTION.md) and
[`references/prior-art-landscape.md`](references/prior-art-landscape.md).

---

## Contributing

Issues and PRs welcome — the project dogfoods its own rules. See
[`CONTRIBUTING.md`](CONTRIBUTING.md) for the repo layout, the invariants it holds
itself to, how to refresh the vendored OKF spec, and how to validate a change —
`make check` runs the full gate: version sync, the file-size ratchet, the test suite,
the docs linter, the hostile parser fixtures, `bash -n` on every script, and a dry-run
of `install.sh`.

---

## FAQ

**What is an "agent skill"?**
A skill is a folder of markdown instructions (a `SKILL.md` plus optional `rules/`
and `templates/`) that an AI coding agent loads and follows. Living Docs is a
skill that teaches the agent how to keep a decision log in sync with code.

**Which tools does Living Docs work with?**
Claude Code, OpenCode, and Codex (native `SKILL.md` skills, `living-docs manage install
skills`), Pi (`AGENTS.md`), and Cursor and GitHub Copilot by pointing their
rule/instruction file at `living-docs read guide --plain`. Because the
skill is plain markdown, any agent that reads instruction files can use it.
See [Installation](#installation).

**How is this different from a documentation generator or a wiki?**
Living Docs is not a generator and not a hosting tool. It is a *discipline* — five
no-drift governance invariants plus a doc trail (constitution → PRD → ADR →
issues → code). The agent **follows** the discipline as it works; a deterministic
CLI **authors** the mechanical half (`living-docs write new` / `write set` /
`manage index`) and **verifies** it (`living-docs check`) at commit and in CI. Prompt-level
guidance plus a machine check — not one pretending to be the other. Your docs live
in the repo, in Git, next to the code.

**Why is there no search, database or web UI?**
There was, and it was cut (ADR 0059): nothing in the authoring loop used it, and it
was half the code. `living-docs read records --topic <term>` and `grep` answer "where
did we decide X?" on a repo-sized corpus, and `read records --links-to <TYPE/NNNN>` and
`read records --impact <TYPE/NNNN>` answer "what depends on this record?" from a link graph
built in memory on each run (ADR 0074); `read records --cites <PATH>` answers "which decisions cite this file?". On a 5,000-record bundle, `check` runs in
about a second and `read records` in about 0.2 s, so no index has earned its keep. A search
front returns as a workspace member the day a consumer needs cross-project search.

**What is OKF (Open Knowledge Format)?**
A vendor-neutral format from Google Cloud Platform — markdown with YAML
frontmatter, a required `type`, reserved `index.md`/`log.md`, and relative
links. Living Docs stores every doc as an OKF concept so the corpus stays
portable and agent-parseable. The spec is vendored under
[`skills/okf-knowledge-format/`](skills/okf-knowledge-format/).

**What does the `living-docs check` checker catch — and not catch?**
It is a deterministic checker over a *documented input shape*, not a general markdown/YAML validator, and its three fragile parsers (link extraction, link resolution, frontmatter reading) are guarded by hostile/negative fixtures (`make test-fixtures`). One known limit: the **structural-graph** checks — directory-index membership and index reachability — read only **inline** links in `index.md`, so a file indexed *solely* via a **reference-style** link (`[x][ref]`) is not yet detected there and would be reported as a false-positive orphan. Link *validity* itself is checked natively by **pulldown-cmark**, which parses every link form (inline, titled, angle-bracket, reference-style, and images).

**Is it tied to a specific language or framework?**
No. Living Docs is stack-agnostic — it governs documentation organization and
lifecycle, not your tech stack.

**Did you invent this?**
No, and the repo says so. Living Docs *composes* established practices (Martraire's
living documentation, Nygard's ADRs, Google's OKF). Full, sourced credits in
[`ATTRIBUTION.md`](ATTRIBUTION.md) and
[`references/prior-art-landscape.md`](references/prior-art-landscape.md).

---

## License

[MIT](LICENSE) © 2026 Evaldo Klock.

Vendored third-party content under `reference/` directories remains subject to
its own upstream license — see [`ATTRIBUTION.md`](ATTRIBUTION.md).

---

<sub>**Keywords:** living documentation · documentation as code · docs-as-code ·
AI agent skill · Claude Code skill · Cursor rules · GitHub Copilot instructions ·
OpenCode · Codex · Pi · Architecture Decision Records (ADR) · PRD · project
constitution · Mermaid architecture diagrams · semantic index · Open Knowledge
Format (OKF) · deterministic docs CLI · knowledge management · technical writing ·
software architecture · markdown documentation · no-drift docs.</sub>
