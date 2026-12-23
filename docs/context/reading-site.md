---
type: Context
title: Reading site
description: How the generated site looks and where its files live.
timestamp: 2026-12-23T18:21:11Z
---

# Reading site

## How it looks

### Records are laid out as documents, not cards

A monospace identifier, the title, a readable text column and a right rail. Status is a dot and its word. Hairlines, not shadows, separate records; one accent bar marks the current menu item.

- **Not taken:** the first prototype, made of cards, judged generic.
- **Source:** owner, issue 0164.

### The site opens in the light theme

A toggle switches to dark and the browser keeps the choice. The pages never follow `prefers-color-scheme`.

- **Not taken:** follow the system; a light, dark and automatic switch.
- **Source:** owner, issue 0164.

## Its files

### Third-party font files stay in the vendor folder

Inter and its licence live under `living-docs-core/assets/vendor/`, which the quality gate skips; its banner rule rejects the dashed lines of the licence.

- **Not taken:** a `quality.ignore` entry; editing the licence text.
- **Source:** owner, issue 0164.
