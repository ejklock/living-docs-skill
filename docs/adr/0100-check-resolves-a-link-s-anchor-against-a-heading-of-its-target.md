---
type: ADR
title: check resolves a link's anchor against a heading of its target
description: "check verifies that the #fragment of a local markdown link matches a heading of the target record, and fails on a link whose fragment matches none (anchor-missing)."
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-23T02:23:42Z
---

# 0100. check resolves a link's anchor against a heading of its target

## Context

A business rule in a domain record is a heading (ADR 0099), and an issue or another record links it as `context/<path>.md#<heading-slug>`. `check` resolves a local link's file but strips its anchor before testing existence (`living-docs-core/src/check/links.rs:7`), so a renamed or removed rule heading leaves every link to it pointing nowhere with `check` green. The same holds today for links into any record's section.

## Decision

We will have `check` resolve the fragment of a local markdown link whose target is a markdown file inside the bundle: the fragment must equal the slug of a heading in the target, computed as GitHub computes heading anchors (lowercase, punctuation dropped, spaces as hyphens, a `-1`, `-2` suffix for a repeated heading). A link whose fragment matches no heading is reported as `anchor-missing`, naming the link and the target. It is a violation: it started as an advisory under ADR 0095, and [ADR 0120](0120-anchor-missing-becomes-a-check-violation-and-path-missing-judges-a-cited-path-by-its-history-before-it-gates.md) promoted it after counting it over real bundles.

## Consequences

- Renaming or deleting a rule heading shows every link it breaks, in domain records and in any other record.
- External links, links to non-markdown files and links with no fragment are not judged; an inline HTML anchor (`<a id>`) is not read, so a link to one is reported until its author links a heading instead.
- The slug must match the renderer the owner reads on; a mismatch would report true links as missing, so the implementation is tested against GitHub's algorithm, including repeated headings and non-ASCII text.
- The reading site gives each heading the same anchor, prefixed with its record's id, so a link to a rule opens the record at that rule.
- No rule identifier syntax is added: the anchor is the heading, so the BR-ID grammar issue 0144 rejected stays rejected.
