# Attribution

This repository **instrumentalizes established practices — it does not invent
them.** Living Docs is a *composition* of well-known documentation disciplines
plus a thin governance layer. Everything below is credited to its originator.
A full, sourced prior-art analysis lives in
[`references/prior-art-landscape.md`](references/prior-art-landscape.md).

## Vendored third-party content

| File | Source | Upstream license |
|---|---|---|
| `skills/okf-knowledge-format/reference/SPEC.md` | [GoogleCloudPlatform/knowledge-catalog](https://github.com/GoogleCloudPlatform/knowledge-catalog) — Open Knowledge Format (OKF) spec v0.1 | Governed by the upstream repository's license (Apache-2.0). Provenance and the pinned `sha256` are recorded in `skills/okf-knowledge-format/reference/SPEC.source.md`; refresh with `scripts/update-spec.sh`. |
| `skills/living-docs/tests/fixtures/09-okf-canonical/docs/` | [GoogleCloudPlatform/knowledge-catalog](https://github.com/GoogleCloudPlatform/knowledge-catalog) — the `okf/bundles/crypto_bitcoin` example bundle | Apache-2.0. Vendored verbatim as a positive parity fixture (our checker must accept the format author's canonical bundle). Provenance in the fixture's `PROVENANCE.md`. |
| `living-docs-core/assets/vendor/inter/` | [rsms/inter](https://github.com/rsms/inter) — Inter 4.1 (release zip `Inter-4.1.zip`, sha256 `9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e`): the Regular and SemiBold TTF and WOFF2 files | SIL Open Font License 1.1; the licence text is `OFL.txt` beside the fonts. Vendored verbatim: the TTFs are embedded in the binary to measure diagram labels, and the WOFF2 files ship in the generated site. |

The OKF spec is vendored **verbatim** so the format rules are usable offline and
diffable in version control. It is not authored here and is not covered by this
repository's MIT license.

## Linked third-party code

| Crate | Source | Upstream license | Used for |
|---|---|---|---|
| `ael-ast` 0.3.0-alpha.0 | The syntax crate of the AEL project, [0xff-ai/ael](https://github.com/0xff-ai/ael), published on crates.io | Apache-2.0 | Extracting a repository's import graph: it parses the code and resolves each import to a file of the repository. Linked into the binary as a Cargo dependency, version pinned exactly; no source of it is vendored here. |

## Methods this work composes (credit, not ownership)

- **"Living Documentation"** — Cyrille Martraire, *Living Documentation: continuous knowledge sharing by design* (Addison-Wesley, 2019). The name and methodology.
- **ADR (Architecture Decision Record)** — Michael Nygard, *Documenting Architecture Decisions* (2011). The structured-markdown form is **MADR**; the *supersede-don't-delete* status convention is the **adr-tools** convention (Nat Pryce).
- **BDR (Behavior Decision Record)** — an ADR-style wrapper (third-party coinage, Owen Zanzal, 2026) over **Specification by Example / BDD** (Gojko Adzic, 2011; Dan North, 2006).
- **OKF (Open Knowledge Format)** — Google Cloud Platform, *Open Knowledge Format — Specification v0.1* (2026).
- **Mermaid** — the in-repo, text-based diagramming syntax Living Docs uses for
  all living architecture, data-flow, and sequence diagrams. Created by Knut
  Sveidqvist and the [mermaid-js](https://github.com/mermaid-js/mermaid)
  community ([mermaid.js.org](https://mermaid.js.org/)), MIT-licensed. Living
  Docs only *uses* the syntax; it ships no Mermaid code.
- **Neighbors we converge on** — Diátaxis (Daniele Procida), arc42 (Gernot Starke; Peter Hruschka), C4 model (Simon Brown), and the docs-as-code movement (Write the Docs).

## Referenced, not bundled (credit where Living Docs composes with others)

Living Docs names a few neighbouring skills in its "Composition with other
skills" section. They are **not** shipped in this repo, but the people who
created them are credited here so no one is left uncredited:

- **Matt Pocock's skills** — `grill-me`, and the **PRD / issues approach**
  ([AI Hero](https://www.aihero.dev/) ·
  [github.com/mattpocock/skills](https://github.com/mattpocock/skills), MIT).
  Living Docs *references* his `grill-me` design-interview skill, and its
  problem-first PRD shape (explicit non-goals / out-of-scope, testable
  requirements, glossary vocabulary, respect-the-ADRs, PRD → issues) and its
  vertical-slice issue workflow (tracer-bullet slices, *Blocked by* +
  *Acceptance criteria*, prefactor-first) are a **kindred influence** from his
  `to-prd` and `to-issues` skills. Both his skills and ours instrumentalize the
  same older, named practice — product PRDs, user stories (Cohn; Beck),
  tracer-bullet vertical slices (Hunt & Thomas, *The Pragmatic Programmer*;
  Cockburn's *Elephant Carpaccio*), and "make the change easy, then make the easy
  change" (Kent Beck). Living Docs adds the OKF format, the docs-first
  byte-identical tracker mirror, append-only / supersede governance, sequential
  `NNNN` indexing, and the ADR + BDR split. **None of his skills are bundled
  here** — this is acknowledgement, not vendoring.

## What is genuinely original here

Modest and concrete: the **composition** and the **governance invariants** —
*supersede-never-delete* + *one-home-per-fact* + *indexed-or-it-doesn't-exist*, carried in
frontmatter as a fact contract **and wired to a deterministic checker**
(the native `living-docs` binary, `cli/`). The prior-art research found no prior assembly of that exact
governance layer — but the claim worth making is **agent-enforceable packaging of
established practice**, not invention. The individual document types and the doc trail are
well-trodden, and that is the right choice for a documentation discipline.

See [`references/prior-art-landscape.md`](references/prior-art-landscape.md) for
the per-source links, access dates, and the full honest novelty assessment.
