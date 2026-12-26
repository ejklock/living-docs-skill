---
type: ADR
title: check advises on an inline-code repository path that no longer exists
description: A path-missing finding for a live record naming, in inline code, a repository-relative path that is gone, judged by existence in the working tree and, when available, by git history; an advisory, except where ADR 0127 makes it a violation.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-11-20T16:30:40Z
---

# 0096. check advises on an inline-code repository path that no longer exists

## Context

A record often names the code it governs by path, in inline code. When that file is renamed or deleted, nothing tells the author, and the record keeps describing a place that no longer exists.

[ADR 0075](0075-doc-to-code-drift-is-an-advisory-skill-whose-llm-judge-runs-outside-the-binary-through-a-configurable-command.md) puts the judgment of whether code still does what a record says in a skill, outside the binary, with a language model as judge. Whether a cited path exists needs no model, so `check` can answer it.

The filesystem store is rooted at the bundle ([ADR 0073](0073-the-filesystem-store-is-rooted-at-the-bundle-and-refuses-any-read-write-or-rename-that-resolves-outside-it.md)). A code path lives outside it.

## Decision

We will have `check` report a `path-missing` advisory for a live record that names, in inline code outside a fenced block, a repository-relative path that does not exist. The advisory does not fail the gate; [ADR 0127](0127-path-missing-is-a-violation-in-the-records-that-state-how-the-code-is-now.md) names the one case that is a violation instead.

- A token is a path when it holds only `A-Z a-z 0-9 _ . / @ + ~ -`, contains a `/`, does not start with `/`, has no `..` segment, and its first segment is an entry of the repository root. A leading `./` and a trailing `:<line>` or `:<line>:<column>` are dropped. The first-segment rule drops record references such as `adr/0001` and word pairs such as `write/read`.
- The repository root is the nearest ancestor of the bundle that holds a `.git` entry. With none, the rule is skipped.
- The probe of the working tree answers existence only, never contents. A file that git tracks and a sparse checkout leaves off the disk exists. A path whose resolution leaves the repository root is not reported.
- When git history is available, a missing path is reported only if it existed at the commit where the record first named it. A path written relative to a package root resolves when exactly one tracked path at that commit ends with it, and it is reported when that resolved path is gone too. A citation that no commit of a committed record holds yet is not reported. [ADR 0120](0120-anchor-missing-becomes-a-check-violation-and-path-missing-judges-a-cited-path-by-its-history-before-it-gates.md) decides this judgment.
- Without history (a shallow clone, a record with no commit, git that cannot be read), existence today decides, and the message says so.
- Retired records and index files are not examined.

Rejected alternatives:

- **Keep it in the skill only.** The skill runs only when someone asks for it, so the drift goes unreported until then.
- **A `covers:` frontmatter key with globs, as a violation.** It is the declared lineage of the Deprecated [ADR 0032](0032-doc-code-lineage-is-declared-not-inferred.md): a new key on every record of every bundle, and a gate that fails on a rename.
- **Symbol presence (`path › symbol`).** A word search in a file reads contents and cannot tell a renamed symbol from a removed one. It stays in the skill.

## Consequences

**Easier / gained:**
- A rename or a delete that orphans a record's reference shows up in the next `check`.
- When git history is available, a template, a planned path or a generated path that did not exist when the record first named it is not reported.
- The rule is reproducible from the working tree and its git history.

**Harder / accepted trade-offs:**
- A record that keeps naming a deleted file as history is advised until it is retired or reworded, when the file existed at the commit where the record first named it.
- `check` reads outside the bundle for this rule: the existence of an entry, and the repository's git history.
- A path written without inline code is not seen.
- A path whose first segment is not an entry of the repository root today is not seen. This covers a path below a removed top-level directory, and a package-root-relative path whose first directory is not also at the root.
- Renaming or renumbering a record starts its history afresh. A path already gone at the rename commit is then not reported.

## Verification

**Fitness function:** tests in `cli/tests/check_path_missing.rs` assert the advisory for a missing path under an existing top-level directory, and no advisory for an existing path, a record reference, a path in a fenced block, a retired record, an absolute path and a `..` path. Tests in `cli/tests/check_path_missing_history.rs` and `cli/tests/check_path_missing_entry_commit.rs` assert the judgment by history and the fallback without it.
