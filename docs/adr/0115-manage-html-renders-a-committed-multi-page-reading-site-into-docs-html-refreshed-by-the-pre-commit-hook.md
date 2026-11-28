---
type: ADR
title: manage html renders a committed multi-page reading site into docs/html, refreshed by the pre-commit hook
description: manage html writes index.html, one page per registry type and an assets folder with plain JavaScript and data.js into docs/html, committed and regenerated and staged by the pre-commit hook; supersedes ADR 0090.
owner: Evaldo Klock
status: Accepted
supersedes: 0090
timestamp: 2026-11-28T00:32:25Z
---

# 0115. manage html renders a committed multi-page reading site into docs/html, refreshed by the pre-commit hook

## Context

ADR 0090 renders the bundle into one self-contained HTML file at `.living-docs/html/index.html`, ignored by git, with every record stacked in one page. On 2026-11-27 the owner asked for a reading site instead (issue 0164): a sidebar of record types, an index per type showing one record at a time, search with suggestions, image and diagram zoom, the domain records shown as a glossary, a configurable theme and an English interface with a locale setting. The owner also moved the output into the bundle (issue 0163) and, on 2026-11-28, chose to commit it and refresh it from the pre-commit hook. A throwaway prototype, accepted by the owner, is at `/Volumes/transfer/living-docs-html-prototipo/`.

## Decision

We will render the bundle into a multi-page reading site in `docs/html/`, committed with the records and refreshed by the pre-commit hook.

- **Shape.** `index.html` (an overview of every registry type), one page per registry type (`adr.html`, `issue.html`, `domain.html` …), and `assets/` holding the stylesheet, the script, the theme, the font and `data.js`. Every registry type gets a page; an empty one shows the command that creates its first record.
- **Pages.** A type page opens on an index table grouped by status; following a record's link shows that record alone through the URL fragment and CSS `:target`, with its status, file and backlinks beside the text and a link back to the index. Records keep their full width.
- **Data.** The metadata the pages share (type, status, title, links, backlinks) is written once as `assets/data.js` (`window.LIVING_DOCS = …`), the JSON `read records --json` produces, because a page opened from `file://` cannot fetch a local JSON in Chromium.
- **Script.** Plain JavaScript in `assets/app.js` builds the sidebar, the search suggestions, the collapsible and mobile menu and the zoom overlay; no framework and no build step.
- **Configuration.** The output directory, the locale and the theme come from `living-docs.json` (ADR on bundle settings); `--out` overrides the directory. The interface strings exist in English and Brazilian Portuguese; record content is never translated.
- **Hook.** The pre-commit hook written by `manage install hooks` runs `manage html` when the bundle's configuration names `html`, then stages `docs/html/`. The output is byte-identical for an unchanged bundle, so a commit that changes no record stages nothing.
- **Determinism and scope.** Stable ordering, no timestamp, no absolute path; no server, no upload, no publication; offline from `file://`. The constitution's scope line changes from a single-file render to a local, read-only, multi-page render.

This supersedes ADR 0090 as a whole: the single file, its default path and its browser-side Mermaid all change.

Rejected alternatives:
- **One HTML file** (ADR 0090), with plain JavaScript or an inlined framework such as Preact with htm or petite-vue. One file to send, but the owner asked twice and kept pages per type; a framework adds nothing the plain script does not already do.
- **React.** Version 19 ships no UMD build and its ES modules do not load from `file://` in Chromium, so it needs a Node build step.
- **One page per record.** Many more files and diffs for no reading gain over fragments.
- **Outside git, regenerated on demand or by the hook.** Nothing added to the repository, but the reading copy can lag the records; the owner chose the committed copy.
- **A server with live reload.** Reopens the long-running process ADR 0059 removed.

## Consequences

- The reading copy in git always matches the records it was committed with.
- Each record change also changes its type page, so a diff shows the rendered page beside the Markdown, and the repository grows with the pages.
- The pre-commit hook pays the render time on every commit that touches the bundle; issue 0163 measures it before the hook ships.
- `check` must keep ignoring `docs/html/`, which holds no records.

## Verification

- The fitness function of ADR 0090 stays: two runs over the same bundle produce byte-identical trees.
- A test renders a fixture bundle and asserts one page per registry type, that every sidebar count equals the records on its page, and that every internal link and fragment resolves.
- A hook test commits a record change and finds `docs/html/` staged; a second commit with no record change stages nothing.
