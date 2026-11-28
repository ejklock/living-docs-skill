---
type: Issue
title: Give the generated HTML a sidebar navigation and a reading style
description: manage html renders a sticky sidebar of types and statuses beside the running page of records, with light and dark themes, status badges and a print style, still one deterministic offline file.
status: open
timestamp: 2026-11-27T19:32:22Z
---

## 0164. Give the generated HTML a sidebar navigation and a reading style

## Context

`living-docs manage html` (ADR 0090) writes one self-contained page: a heading, a filter box and every record stacked in groups by type and status (`living-docs-core/src/html/page.rs`). The owner asked on 2026-11-27 for a side menu and a better style.

## Decision











- Layout: a sticky sidebar holding the filter and a tree of types, each with its statuses and record counts, linking to anchors in a running page of records on the right; the sidebar marks the group in view (owner, 2026-11-27). Not taken: one record at a time behind hash navigation; three panes (types, list, record).
- Style: light and dark themes from `prefers-color-scheme`, a readable line length, coloured status badges, metadata as chips, backlinks and the supersede chain in a record footer, and a print stylesheet that hides the sidebar.
- Zoom: clicking a diagram or an image opens a full-screen overlay with wheel zoom, drag to pan and Escape to close, in a small inline script (owner, 2026-11-27). Not taken: React, which needs its runtime inlined in every page or a Node build and would supersede ADR 0090's no-template-engine, small-script limit.
- Output: one HTML file per record type plus an `index.html` and a shared `assets/` folder (style, script, data), each page carrying the same sidebar (owner, 2026-11-27); this supersedes ADR 0090's single self-contained file, so an ADR comes first. Not taken: one page per record; one single file, with plain JavaScript or with an inlined framework such as Preact with htm or petite-vue (the owner asked again on 2026-11-27 and kept the pages per type, since a single file must inline Mermaid to work offline, over 7 MB rewritten in git at every generation, and a framework adds nothing the plain script does not already do). The interface language does not split the output: one generation writes one folder in the configured locale.
- Data: the record metadata the pages share (type, status, title, links, backlinks) is written once as `assets/data.js` (`window.LIVING_DOCS = {...}`) rather than `data.json`, because a page opened from `file://` cannot `fetch` a local JSON in Chromium (owner asked for JSON data, 2026-11-27); its content is the JSON `read records --json` already produces.
- Script: plain JavaScript in `assets/app.js` reads `assets/data.js` for the sidebar, the filter, the counts and the zoom (owner, 2026-11-27, asked again after React). Not taken: React 18's UMD build with `data.js` (React 19 ships no UMD build, and its ES modules do not load from `file://` in Chromium), about 140 KB pinned for a menu and a filter the Rust renderer does not need it for.
- Width: the record pages fill the screen beside the sidebar, with no fixed content width and no reading-width cap on record text (the owner rejected a 78ch cap on 2026-11-27) (owner, 2026-11-27, after viewing the prototype in `/Volumes/transfer/living-docs-html-prototipo/`).
- Theme: every colour and the font come from one generated `assets/theme.css` (light and dark sets of variables: sidebar, sidebar text, paper, card, text, muted, accent, accent soft, and the three status colours), which the bundle configures (owner, 2026-11-27). The theme lives in `docs/living-docs.json` beside the HTML output setting (issue 0163; owner, 2026-11-27). Default values: the Klock Tecnologia palette (`#0a0a0a` sidebar, `#f7f7f5` paper, `#1e56d6` accent, Inter), from `klock-tecnologia-langing/css/style.css`.
- Logo: a product SVG mark for Living Docs (a page with a pulse line), inlined in each page so it takes the theme's accent and sidebar text colours (owner, 2026-11-27).
- Visual direction, after the owner judged the first prototype generic (2026-11-27): editorial, not card-based. Records are document sections with a monospace identifier (`ADR 0108`), the title, a readable text column and a right rail with status, file and backlinks; status is a coloured dot and its word; hairlines instead of shadows; a quiet sidebar whose current item carries one accent bar; a product mark of an accent square with three page lines.
- Each type page opens on an index table (ID, title, status, grouped by status); following a link shows that one record, through the URL fragment and CSS `:target`, with a link back to the index (owner, 2026-11-27).
- Every registry type is listed, an empty one with the command that creates its first record; the domain type is shown as the domain glossary (owner, 2026-11-27).
- Interface language: English by default, with `locale` in `docs/living-docs.json` selecting another (pt-BR first); record content is never translated (owner, 2026-11-27).
- Search: suggestions under the box as you type (icon, title, type and status), arrow keys and Enter, `/` to focus; the sidebar collapses to an icon rail on wide screens and becomes an off-canvas menu with a top bar on narrow ones; diagrams use the theme's colours and the full width (owner, 2026-11-27).
- Defect found in the prototype: the renderer breaks every `<!--` so a comment cannot end the inline Mermaid script, which turns the generated-view stamps (`<!-- generated by … -->`) into visible text; diagrams rendered at generation (below) remove the inline Mermaid script, so record bodies keep their comments out of the page by dropping them.
- Prototype for reference: `/Volumes/transfer/living-docs-html-prototipo/` (`en/`, `pt-BR/`, `living-docs.json`), built by a throwaway script from the current single-file output.
- ADR 0090's limits stay, apart from the single file: one file, byte-identical output for the same bundle, no server, only the small inline filter script plus Mermaid.
- Diagrams rendered in Rust: `manage html` renders each Mermaid block to SVG at generation with `merman` 0.11, which replaces the `merman-core` =0.7.0 dependency so `check` validates and the render draws with one parser; mermaid.js leaves the output and `manage install mermaid` (ADR 0091) is superseded, so an ADR comes first; a diagram `merman` cannot render shows its source with the error (owner, 2026-11-27). Evidence: a throwaway test over 401 Mermaid blocks from five Klock bundles rendered 397 with `merman-cli` 0.11.0, close to mermaid.js, and 401 with `mermaid-rs-renderer` 0.3.1, whose flowchart edges detour and sequence labels clip; the 4 `merman` failures are unquoted `@` or structural characters in labels (side-by-side page at `/Volumes/transfer/living-docs-html-prototipo/diagramas-rust/`). To measure before the bump: whether `check` with 0.11 starts refusing diagrams that pass today in other bundles. Not taken: keeping mermaid.js in `assets/`; `merman` with a mermaid.js fallback, which keeps two renderers.
- Diagram colour and text fit: `merman` renders with the Mermaid configuration built from the theme in `docs/living-docs.json` (`theme: base` and its `themeVariables`), and measures every label with the same font file the pages ship in `assets/` (Inter by default, OFL), so a label never overflows its shape; each diagram gets its own SVG id so inline diagrams do not share styles (owner, 2026-11-27, after a label overflowed its box in the comparison page). Evidence: the themed page at `/Volumes/transfer/living-docs-html-prototipo/diagramas-rust/tema-klock/` renders seven samples with `--font-file` Inter and `-c` the Klock palette; the owner viewed it in a browser and accepted it on 2026-11-27.

- Measured impact of `merman-core` 0.7.0 to 0.11.0 on `check --mermaid-only` (first slice, 2026-11-28): relent (262 diagrams) gains one rejection, `docs/issues/0040-extract-design-system-package.md:22` (unquoted `@` in a flowchart label); muxy (37) gains three rejections, `docs/developer/architecture/ai-usage.md:7`, `docs/features/source-control.md:5`, `docs/features/tabs-and-splits.md:5` (unquoted `@` or structural characters), and one acceptance; active-collab-cli (26) gains three acceptances; agent-memory (74) and this repository (2) are unchanged. 0.11 also rejects the bare-word arrow target the corpus pinned as a 0.7 leniency, which mermaid.js rejects too. The release notes of the version carrying it name the four new rejections and the fix (quote the label).

- `merman-core` 0.11 is built with `all-diagrams`, so `check` also accepts the beta families 0.7 rejected (`wardley-beta`, `agentflow-beta`, `swimlane-beta`, `cynefin-beta`, `usecase-beta`, `railroad-beta`) and the render draws them, though GitHub's mermaid.js may not (owner, 2026-11-28). Not taken: listing only the families 0.7 accepted, which kept the accepted set and a smaller binary. The release binary grows from 18.1 MB to 22.5 MB; serde, serde_json, indexmap and thiserror move by a patch version, forced by the 0.11 minimums.

- `pulldown-cmark` moves from `=0.13.4` to `=0.13.6`, a patch release that `merman` 0.11 requires through `merman-ascii`; the render slice proves `manage html` output byte-identical before and after (session, 2026-11-28). Not taken: depending on `merman-render` and `merman-export` instead of the `merman` facade, which pins two crates where one does.

- The Inter font files and their licence live in `living-docs-core/assets/vendor/inter/` (owner, 2026-11-28), a third-party folder the quality gate excludes by default, because its banner rule reads the dashed separator lines of the verbatim OFL licence as comment banners. Not taken: a `quality.ignore` entry for the licence file in a new `se-gates.config.json`; editing the licence text.

- Dark mode for diagrams (session, 2026-11-28): `merman` rejects CSS custom properties as theme colours (`Unsupported color format`), so diagrams render with the light palette and the site rewrites every exact palette colour in each SVG to `var(--<key>, <light hex>)`; the dark set in `theme.css` then recolours them, while colours merman derives (darkened borders) keep their light value. Not taken: rendering each diagram twice, which doubles the SVG weight; a CSS colour inversion, which breaks the theme colours.
- Site build order: the site renderer lands beside the single-page renderer, then the `manage html` slice switches the CLI to it and removes the single page, `--mermaid` and `manage install mermaid`, so each slice stays reviewable (session, 2026-11-28).

- Theme choice (owner, 2026-11-28): the site always opens in the light theme, with a light sidebar, and a toggle in the menu switches to the dark theme; the choice is kept in the browser (`localStorage`). The pages never follow `prefers-color-scheme`, which replaces the earlier light and dark themes from `prefers-color-scheme` in the Style bullet. The light palette default sidebar becomes light (`#f1f1ef` with `#1a1a1a` text and a dark hairline) instead of the Klock black; the dark palette keeps the black sidebar. Not taken: following the system with a light sidebar; a three-state light, dark and automatic switch.

## Acceptance

- `manage html` writes `index.html`, one page per registry type and `assets/` into the configured directory; every sidebar count equals the records on its page and every internal link and fragment resolves.
- Two runs over the same bundle produce byte-identical trees; the pages work offline from `file://` with no network request.
- Diagrams are inline SVG in the theme's colours with no label overflowing its shape; a block that cannot render shows its source and the error.
- Search suggestions, the collapsible and mobile menu and the zoom overlay work offline.
- The interface strings follow `locale` (English by default, Brazilian Portuguese available); record content is unchanged.

## Scope

In: `living-docs-core/src/html/`, the Mermaid render, the `manage html` front, the removal of `manage install mermaid` (ADRs 0115 and 0116). Out: a server, a search index, publication.

## Plan

- S1: `check` parses Mermaid with `merman` 0.11 in place of `merman-core` =0.7.0; the conformance corpus, the state-machine proofs and the TLA+ export stay green; `check` over the Klock bundles reports each diagram that newly fails | files: `Cargo.lock`, `living-docs-core/Cargo.toml`, `living-docs-core/src/check/mermaid.rs`, `living-docs-core/src/check/state_machine.rs`, `living-docs-core/src/tla_export.rs` | after: none
- S2: a Mermaid block renders to an SVG themed by a given Mermaid configuration, labels measured with the embedded Inter font, with a record-derived id; a block that cannot render yields its source and the error | files: `living-docs-core/src/html/diagram.rs` (create), the font asset, `living-docs-core/Cargo.toml` | after: S1
- S3: the site: `index.html`, one page per registry type with its index and records, `assets/` (style, `app.js`, `theme.css`, font, `data.js`), English and Brazilian Portuguese strings, replacing the single page | files: `living-docs-core/src/html/` | after: S2, 0163-S1
- S4: `manage html` writes the site to the directory from `living-docs.json` or `--out`; `--mermaid` and `manage install mermaid` are removed; the constitution's scope line and ADR 0013's dependency note are updated | files: `cli/src/commands/html.rs`, `cli/src/commands/install.rs`, `cli/src/args/`, `docs/constitution.md` | after: S3
