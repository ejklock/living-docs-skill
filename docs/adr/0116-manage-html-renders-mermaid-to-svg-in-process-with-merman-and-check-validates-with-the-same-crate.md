---
type: ADR
title: manage html renders Mermaid to SVG in process with merman, and check validates with the same crate
description: Mermaid blocks render to themed SVG at generation with merman 0.11, measured with the shipped font, replacing mermaid.js and its install; check parses with the same crate. Supersedes ADR 0091.
owner: Evaldo Klock
status: Accepted
supersedes: 0091
timestamp: 2026-11-28T00:32:25Z
---

# 0116. manage html renders Mermaid to SVG in process with merman, and check validates with the same crate

## Context

ADR 0090 renders Mermaid in the browser with mermaid.js, and ADR 0091 installs that 5.5 MB script on demand with `curl` or falls back to a CDN that needs the network. `check` already validates diagrams in process with `merman-core` =0.7.0, parse-only (ADR 0013). With the multi-page site committed to git (issue 0164), shipping mermaid.js would add a 5.5 MB asset to every bundle that renders, and the browser would draw a diagram differently from the parser that validated it.

On 2026-11-27 a throwaway test rendered the 401 Mermaid blocks of five Klock bundles (312 flowcharts, 71 sequence, 8 state, 5 ER, 3 `graph`, 2 class) to SVG in Rust. `merman-cli` 0.11.0 rendered 397, close to mermaid.js (actor icons, colours, clean orthogonal flowcharts); the 4 failures are labels with an unquoted `@` or structural characters. `mermaid-rs-renderer` 0.3.1 rendered all 401, but its flowchart edges detour and its sequence labels overlap and clip. With the Klock palette passed as Mermaid configuration and labels measured with the font the page ships, the owner accepted the result in a browser (`/Volumes/transfer/living-docs-html-prototipo/diagramas-rust/tema-klock/`).

## Decision


We will render every Mermaid block to SVG at generation time with the `merman` crate 0.11, in process, and `check` will validate with the same crate.

- **Dependency.** `merman` =0.11.x (MIT OR Apache-2.0) replaces `merman-core` =0.7.0, with only the features the render needs: `svg`, `native-fonts` and the diagram types the conformance corpus covers. The pin changes only by a deliberate upgrade that runs the corpus. *Amended by the owner on 2026-11-28 (issue 0164): the build enables `all-diagrams`, so every family merman parses passes `check`, not only the types the corpus covers.*
- **One parser.** `check` parses with the `merman` 0.11 core, so a diagram that passes the gate is one the render can draw. ADR 0013's corpus stays the trust anchor and grows to cover each rendered type.
- **Theme.** The Mermaid configuration passed to the renderer (`theme: base` and its `themeVariables`) is built from the theme in `living-docs.json`, so diagrams take the site's colours.
- **Text fit.** Labels are measured with the same font file the site ships in `assets/` (Inter by default, SIL Open Font License), embedded in the binary, so a label never overflows its shape in the browser.
- **Identity.** Each diagram gets an SVG id derived from its record and position, so inline diagrams do not share styles.
- **Failure.** A block the renderer cannot draw is shown as its source with the error, and `manage html` still succeeds; `check` already reports it.
- **No browser script.** The pages carry no mermaid.js; `manage install mermaid` and the `--mermaid` flag are removed.

This supersedes ADR 0091 and updates the dependency named in ADR 0013, whose parse-only decision and corpus stand.

Rejected alternatives:
- **mermaid.js in `assets/`** (ADR 0091's install, or the CDN). Exact upstream rendering, but a 5.5 MB asset in every bundle's git history, a `curl` step or a network dependency, and a renderer that can disagree with the gate.
- **`mermaid-rs-renderer` 0.3.1.** Renders every diagram in the corpus, but complex flowcharts and sequence diagrams are not readable.
- **`merman` with a mermaid.js fallback for the blocks it cannot draw.** No diagram lost, but two renderers to keep and the asset back in the repository.

## Consequences

- Pages render diagrams with no script and no network; the output stays byte-identical for one bundle and one pinned `merman`.
- The binary grows by the renderer and the embedded font; the release measures it.
- Upgrading `merman` can change how `check` judges a diagram: the 4 labels the test rejected may start failing `check` in the bundles that hold them. The upgrade runs `check` over the Klock bundles and reports each new failure before it ships.
- Rendered SVGs are larger than their source (about 45 KB each in the test, a third of it a repeated style block); the site's size grows with its diagrams.

## Verification

- The conformance corpus test of ADR 0013 runs against `merman` 0.11 and covers every diagram type the corpus renders.
- A test renders each corpus fixture and asserts an SVG with the record-derived id and no `<script>`; a fixture with an invalid block yields its source and the error.
- A determinism test renders the same bundle twice and compares the trees byte for byte.
