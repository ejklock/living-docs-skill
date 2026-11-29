# Issue Workflow (docs-first)

Issues are authored **in the repo first**, then published to the tracker. The repo file is the source of truth; the tracker entry is a mirror that must stay byte-identical in body. Each issue is an **OKF concept** (`type: Issue`) — see the `okf-knowledge-format` skill.

## The workflow

1. **Create** — write `docs/issues/NNNN-slug.md`: OKF frontmatter (`type`, `title`, `status`, `labels`, `blocked_by`, `tracker`) followed by the issue **body**. Write `labels`, `blocked_by` and `tracker` with `living-docs write set <issue> labels|blocked_by|tracker <value>` (the two lists take comma-separated items; `tracker` takes one value), which keeps the frontmatter canonical. Add a row to `docs/issues/index.md`. *Then* publish to the tracker, stripping the frontmatter so only the body is sent (e.g. pipe the content below the closing `---` to `gh issue create --body-file -`).
2. **Edit** — update the body file first, then push to the tracker (`gh issue edit <n> --body-file …`, frontmatter stripped).
3. **Identical bodies** — the repo file's body (everything below the closing `---`) and the tracker issue body must match exactly. If they diverge, the repo wins; re-sync. Frontmatter is repo-only.
4. **Metadata lives in frontmatter** — number, title, labels, blocked-by, status, and tracker number live in the issue file's **frontmatter** (and are mirrored into the `docs/issues/index.md` listing), *not* in the body. The body is portable prose; the frontmatter carries the metadata fields. `blocked_by` takes plain items; an item the record quotes when writing it (such as `#21`) is accepted as text and advised. Only a plain item YAML would read as another type is refused (a `+` sign, decimal fractions, booleans, null, hex, exponent forms such as `+4`, `1.5`, `true`, `0x10`, `1e3`): `write set` names that item and writes nothing, so put it in the issue body or as plain text. Every other item is accepted. Only decimal numbers (ASCII digits, e.g. `0012`) are validated: `check` resolves them to a local issue and advises, as a `blocked-by` advisory, on a number naming no issue (one beyond the integer range included), a self-reference or a cycle (once, naming every member). A non-decimal item (a tracker identifier, `ADR 0077`, `-3`) is never validated and is advised once. Every `blocked_by` finding is advice and never fails `check`. A scalar `blocked_by: 0045, 0047` reads as the list `[0045, 0047]`.
5. **Prefer editing the body over adding comments** — so each issue keeps a single, coherent source of truth rather than a scattered comment thread.

See `templates/issue.md` for the body skeleton.

## Body structure

A good issue body states, in order:

- **What / Why** — the change and its motivation. If it implements a PRD or ADR, link it ("Implements ADR NNNN").
- **Scope** (required) — what's included; for removals/refactors, what's explicitly kept.
- **Decision** (optional) — a cheap-to-reverse choice made here, with the option not taken.
- **Acceptance** (required) — the user-observable contract of the whole issue: bullets `A1..An`, seven at most, each an observable, testable condition that names its proof when the issue closes (a test or command through the real caller, or the slice criteria that prove it). A bullet changes only in the same edit as the Decision bullet that changes it, and that edit re-reads the frontmatter `description` and Scope.
- **Plan** (optional) — opens with the approach: how the issue is done, unsliced, citing the `A` bullets it serves and the contracts its slices share (an approach expensive to reverse is an ADR). When slicing is known, the slice ledger follows: one `S<n>: <behavior> | files: … | after: …` line per slice and, under it, before the slice's first dispatch, its criteria as `S<n>.C<m> (A<k>): behavior with its deciding and hostile cases`; after the delivery passes review each criterion gains `proof: <command> @ <commit>`. The brief of task `<issue>-S<n>` copies `S<n>.C<m>` as its `C<m>`; a repair criterion that names nothing a caller or user can observe takes `R<m>` and stays in the brief; tests never cite the ids. An issue with an obvious approach and one slice has no Plan, and its Acceptance bullets carry the proofs. An older issue adopts this when it gets its first brief; a closed issue is never rewritten.
- **Outcome** (optional) — what shipped and what was learned.

A change made during the work (an owner decision, a brief fix, a review finding that changes behaviour) enters at the highest layer it alters and is carried down in the same commit, before the next brief: the Decision bullet it reverses is rewritten in place, so no two bullets in force contradict, and ends with `Changes: <A ids, S ids, description, Scope>` or `Changes: none`; the same edit fixes those layers, and a delivered criterion whose behaviour changed loses its `proof:` line. A change that contradicts an Accepted ADR edits the ADR in place, or retires it with `write set <ref> status Deprecated`, first.

`check` enforces Scope and Acceptance on live issues. Scope, Decision and Acceptance are the contract tier; Plan and Outcome are the detail tier. Orient with `living-docs read records --contract`, which omits the detail tier, and open the issue file for the detail.

## Closing an issue

`living-docs write set <ref> status closed`, then `living-docs write set <ref> section Outcome --from PATH|-` for the Outcome text. Open an issue with its prose in one step: `living-docs write new issue "<title>" --body PATH|-`, the file carrying `### Scope` and `### Acceptance`.

A rule decided in the issue's Decision moves to its domain record when the issue closes, and the issue links it (`read guide domain`).

Two issues that share a number (two branches each ran `write new`) are repaired with `living-docs write set <path> number next` on the one to move, named by its path: it renames the file, rewrites the heading number and every in-bundle link, and regenerates the index.

## Rules

1. **Number consistently** with the project's scheme; every issue is indexed (`write new` and `write set` keep the index current; `living-docs manage index` repairs a hand-edited or merged bundle).
2. **Link bidirectionally** — body links to its PRD/ADR; the PRD/ADR's decision log or the issue index links back.
3. **Closing keywords** belong in the PR that resolves the issue (`Closes #NN`), not scattered in the body.
4. **Historical issue bodies are not rewritten** when retired — set the frontmatter `status` with `write set` and annotate the `index.md` row, leaving the body as closed history.

## Why docs-first

A tracker is an external system that can change auth, API, or vendor. The repo is durable, diffable, and reviewable in the same PR as the code. Authoring in the repo means the issue is versioned alongside the work it describes, and the body survives any tracker migration.
