---
type: Issue
title: path-missing reads a file left out by a sparse checkout as gone
description: A tracked file that a sparse checkout leaves off the disk exists, so citing it gives no path-missing finding.
status: closed
timestamp: 2026-12-26T00:27:43Z
---

## 0191. path-missing reads a file left out by a sparse checkout as gone

In a sparse checkout, `check` read a tracked file that is not on disk as gone. Its `path-missing` advisory said that the path "no longer exists in the repository", which was false. When the checkout left out a whole top-level directory, the opposite happened: its name was not recognised as an entry of the repository, so a citation of a file really removed from it got no finding.

### Scope

In: `path-missing` reads a tracked file that a sparse checkout leaves out, and each directory above it, as existing.

Kept: a full checkout, a shallow clone and a record not committed yet give the findings they gave before.

### Decision

- The probe asks git which tracked files the checkout leaves out, once per run and only after a path is not found on disk. Not taken: rewording the message, since the advisory itself was wrong.

### Acceptance

- A1: a record that cites a file or directory left out by a sparse checkout gets no finding, in a gated record type and in any other. Proof: `sparse_a_file_or_directory_left_out_of_the_checkout_is_not_advised` and `a_tracked_file_a_sparse_checkout_leaves_out_gives_no_finding`.
- A2: a file removed from a directory that the checkout leaves out is reported. Proof: `sparse_a_deleted_file_beside_ones_left_out_is_still_advised`.
