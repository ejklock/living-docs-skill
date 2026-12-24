---
type: Issue
title: install.sh fails when it is piped from curl, the fallback the npm package prints
description: The installer script stops when bash reads it from a pipe, so the fallback command that the npm package prints installs nothing.
status: closed
timestamp: 2026-12-24T14:03:22Z
---

## 0190. install.sh fails when it is piped from curl, the fallback the npm package prints

`npm/README.md` and the failure message in `npm/lib/asset.js` tell a user whose npm download failed to run `curl -fsSL https://raw.githubusercontent.com/ejklock/living-docs-skill/main/install.sh | bash`. That command stopped at once with `BASH_SOURCE[0]: unbound variable`, so the fallback installed nothing. [ADR 0028](../adr/0028-the-release-binary-is-the-unit-of-distribution-install-sh-only-bootstraps-it-and-cli-verbs-place-skills-and-hooks.md) and [ADR 0041](../adr/0041-make-cli-install-fetches-the-released-binary-and-install-sh-resolves-the-latest-release-by-default.md) both decide that the script can be piped.

`bash -s -- --dry-run < install.sh` reproduced it. The script read its own path under `set -u`, and a piped script has none. The fixtures in `scripts/tests/install/run.sh` always ran the script from a file, so they did not see it.

### Scope

In: `install.sh` runs when piped into `bash`; its fixtures cover that case; the sentence of ADR 0028 that names this defect goes away.

Kept: the download, the checksum, the options, and the source build from a checkout.

Out: detecting another `living-docs` on `PATH`, which ADR 0041 leaves unbuilt.

### Acceptance

- A1 — Piped into `bash` with a stubbed `curl`, the script installs the verified release binary. Proof: case 6 of `scripts/tests/install/run.sh`.
- A2 — Piped, with a release asset it cannot download or verify, the script exits non-zero, says that a source build needs a checkout, and runs no `cargo`. Proof: cases 7 and 8 of `scripts/tests/install/run.sh`.
- A3 — Piped, `--help` prints the usage or a pointer to it, and exits zero. Proof: case 10 of `scripts/tests/install/run.sh`.
- A4 — Run from a checkout, every present fixture still passes. Proof: cases 1 to 5 of `scripts/tests/install/run.sh`, unchanged.
