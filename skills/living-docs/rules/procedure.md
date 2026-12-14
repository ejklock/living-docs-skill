# Procedure

## Authoring mechanics — CLI-first (hard rule)

The dividing line is **determinism**: a step with a single correct output given its inputs is
the CLI's job; the judgment prose (the "why") is yours to write directly in the file. Applied:

- **Use the CLI verb for every mechanical step — never hand-do it:** `write new` (number + frontmatter
  + skeleton), `write set <ref> <key> <value>` (set `status`/`description`/`owner`), `write set <ref> status Deprecated`
  (retire a decision; an Accepted ADR is otherwise edited in place, ADR 0119), `check` (the gate, must pass). `write new` and
  `write set` leave the index of every type they touch current; `manage index` is the repair verb for a
  hand-edited or merged bundle, never a step after them.
- **One authoring path: scaffold, then edit the body.** `write new` writes the numbered file with
  its frontmatter and title heading filled and every body section as a `{{SLOT: hint}}`
  placeholder; the hint says what belongs in the slot and vanishes with it. Replace every slot
  with prose, or delete the slot and its heading when the record has nothing to say there —
  `check` fails on any slot left behind. `write new` also seeds `description` with the template's
  placeholder unless `--description` is given; `check` fails on it like a slot, and the fix is
  `write set <TYPE/NNNN> description --from -`.
- **Prose reaches a record through a file or stdin, never through argv.** `write new <type> "<title>"
  --body PATH|-` writes the body (everything below the heading) from a file or stdin in place of
  the slots; `write set <ref> <key> --from PATH|-` reads any field value the same way; `write set <ref> section
  "<heading>" --from PATH|-` replaces that section's text, or appends the section when the record
  lacks it. A heading is matched case-insensitively, as `check` matches a required section.
  A section that holds child headings is replaced only by text that carries each child (same level and text); otherwise the command exits 2, names the missing children and writes nothing.
  `write set … section` also exits 2, naming the heading and writing nothing, when the record holds only an extended heading `X (…)` at the level an append would use, and when the heading occurs twice at one level (it names the lines); it drops a leading copy of the heading from the `--from` text.
  The CLI places the text where told and writes none of it.
- **Repair a duplicate record number with `living-docs write set <path> number next`.** Two records of one type that share a number (parallel branches each ran `write new`) make a reference by number ambiguous, so name the record to move by its path: `write set <path> number next` (or `number NNNN`) renames the file, rewrites its heading number and every in-bundle link, and regenerates the index, on any status. A record in a `supersedes`/`superseded_by` link is refused until that link is renumbered by hand.
- **Write the body prose directly.** The CLI must never author rationale, so there is no
  paragraph-editing verb — editing the body is a normal edit, not a process error. What *is* a
  process error is hand-numbering a doc, hand-writing frontmatter, hand-maintaining an index row,
  or hand-wiring `supersedes`/`superseded_by` on a record. Write
  each paragraph as ONE line — never hard-wrap prose at a fixed column; the reading surface
  soft-wraps. `living-docs manage fmt` repairs only CLI-owned fields and never reflows prose, so
  keeping paragraphs on one line is the author's job (ADR 0071).
- **Repair a hand-written or migrated record with `living-docs manage fmt`** (`manage fmt --check` lists what
  it would change and writes nothing). `manage fmt` repairs three CLI-owned fields: it seeds a missing
  `timestamp` from the author date of the commit that added the file (the clock when the file was
  never committed), seeds a missing `owner` on a type that requires one from git `user.name`,
  then `user.email`, and rewrites the title heading to the frontmatter title (a record with no
  `title` takes it from its heading). The title heading is the first `NNNN.` heading of the record's own number, else its first unnumbered `# ` heading; a section heading is never renamed. A retired record's heading is left as history. A present timestamp, owner or title is never changed, and no
  other prose changes: missing sections, unfilled slots and the description stay the author's to
  write.
- **When a deterministic frontmatter mutation has no verb yet** and you keep doing it by hand,
  add it as a `living-docs write set` key rather than normalizing the hand-edit.

## Setting up living docs in a new project

1. Create the project guide as `AGENTS.md` at the project root with a **Docs index** section, then link `CLAUDE.md` to it (`ln -s AGENTS.md CLAUDE.md`) and commit the symlink, so every agent harness reads the same guide. Use `templates/claude-hard-rules.md` as the starting point for the hard-rules section; fill in the placeholders before committing.
2. Create `docs/` with the directories the project needs (`adr/`, `issues/`, and `prd/`/`research/`/`architecture/` as they earn their place). Seed `docs/constitution.md` from `templates/constitution.md`. Add the bundle-root `docs/index.md` (carrying `okf_version: "0.1"`), and give each directory its own `index.md` listing from day one — even if near-empty.
3. Seed the architecture views (`docs/architecture/`) with the high-level Mermaid diagrams the system already has, once it is worth drawing (`rules/architecture-diagrams.md`).
4. Record any already-made decisions as ADRs so they are not re-litigated — but **confirm each with the user before recording** (see *Adopting living docs in an existing project*, steps 2–4); never back-fill an ADR by inference alone.

## Adopting living docs in an existing project (brownfield)

An existing codebase already embodies decisions that were never written down. The failure mode here is the agent **back-filling ADRs by inference and presenting them as settled** — recording decisions the user was never asked to confirm. Adoption is therefore an *elicitation* exercise, not a transcription one.

1. **Scaffold without deciding.** Create `docs/` + each directory's `index.md` and the bundle-root `docs/index.md`. Make the project guide `AGENTS.md` with `CLAUDE.md` a symlink to it: a lone `CLAUDE.md` moves with `git mv CLAUDE.md AGENTS.md` before `ln -s AGENTS.md CLAUDE.md`; when both files exist with different content, ask the user how to merge them. This is mechanical — no decisions are made here.
2. **Read the existing context first, then inventory the decisions — as candidates, not records.** Harvest what the project already carries: the code itself, plus the `README`, the agent guides (`CLAUDE.md` / `AGENTS.md`), package manifests, and any design notes. From that, produce a *list* of the load-bearing decisions the project appears to embody (stack, boundaries, data model, key trade-offs). Do **not** write ADRs yet.
3. **Present the inventory to the user and confirm each.** For every candidate, state the inferred decision and the alternatives it appears to have ruled out, and ask the user to confirm, correct, or discard it — grill the load-bearing ones (`grill-me` if installed). The user owns the decision; the agent only surfaces what the code implies.
4. **Record only the confirmed decisions as ADRs.** These are origin records — they supersede nothing. Capture the chosen option *and* the rejected alternatives the user confirmed. A candidate the user discards, or one whose rationale nobody actually knows, is **not** invented into an ADR.
5. **Seed the architecture views** with the high-level Mermaid diagrams the system already has, then resume the *Maintaining* loop below.

## Maintaining living docs (every task)

1. **Before coding:** read the relevant constitution and ADRs (`living-docs read records` gives the in-force view; `read records --contract` adds each record's contract sections; `read records --links-to` and `read records --impact` list the records that link a record directly or through a chain, the check before an edit or a retirement; `read records --cites <PATH>` takes a repository path, a file or a directory, a directory including what lies below it, and lists the live records that cite it in inline code: run it before editing that code). Decisions there are not to be re-opened casually. If a link or a search lands on a raw record whose body opens with a `SUPERSEDED` or `DEPRECATED` callout, treat it as history: follow the replacement the body links (or `superseded_by` on an older Superseded record) or discard the record, never plan on it.
2. **While working:** if you make a decision with a load-bearing rationale that is expensive to reverse, **grill it before recording it** — surface the decision, ≥2 materially-distinct alternatives, and a recommendation to the user (run the `grill-me` companion if installed, else inline), then write an ADR capturing the chosen option *and* the rejected ones. A cheap, easily-reversed choice goes in the issue's body, not a new ADR. Never record a decision the user was not asked about.
3. **In the same change:** update every doc the structural change touches — index rows, architecture diagrams, the records that governed it. Run `living-docs check`.
4. **After a merge,** run `living-docs check`. `manage install hooks` sets `<docs-dir>/**/index.md merge=union` in `.gitattributes`, so parallel branches that each added a record merge without a conflict in the type index, but the union may leave a row twice or out of order. `check` then fails naming the index and `living-docs manage index <type>`: run that command (never hand-edit the index or resolve it by hand) and commit the result. `check` itself never writes an index.
5. **Decision prompt (opt-in).** `manage install hooks` also wires a `PostToolUse` hook (matcher `Edit|Write`), `.living-docs/hooks/decision-prompt.sh`, a non-blocking nudge installed inert: it does nothing until the project sets `LIVING_DOCS_DECISION_PROMPT=1` in its environment (the install never sets it). When on, after an edit that changed code outside the bundle and no record, it nudges at most once per commit cycle to record a material choice in the active issue's Decision section, or to say "no material decision". It never blocks a commit. `manage uninstall` removes the script and its entry, and `manage install hooks` removes a `Stop` entry an earlier install wrote.
6. **Never** leave an index stale, an orphan file unlinked, a diagram contradicting the code, or a retired decision silently edited.
