---
type: Context
title: MCP server text
description: What the server tells a client at start and how large it may grow.
timestamp: 2026-12-23T18:21:11Z
---

# MCP server text

## Rules

### Server instructions pick a tool and teach nothing else

They name the server in words a search finds, give one clause per tool and point to the `guide`, which holds the authoring rules.

- **Not taken:** name there when each record type fits, which every session would pay for (issue 0165).
- **Source:** issue 0170, confirmed by the owner on 2026-12-23.

### The tool-list budget is the measured size

A feature that needs room first trims dead bytes and repeated prose, then resets the ceiling to the new measure in the same commit.

- **Not taken:** keep the ceiling and shorten other descriptions.
- **Source:** owner, issue 0184; the same-commit reset, issue 0170.
