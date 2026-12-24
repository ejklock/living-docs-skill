---
type: ADR
title: "The release binary is the unit of distribution: install.sh only bootstraps it, and CLI verbs place skills and hooks"
description: "The released binary is the unit of distribution: install.sh only bootstraps it, and skill and hook placement are CLI verbs served from the binary's embedded corpus, with the Claude Code plugin as the one exception (ADR 0108)."
owner: Evaldo Klock
status: Accepted
timestamp: 2026-07-30T22:33:04Z
---

# 0028. The release binary is the unit of distribution: install.sh only bootstraps it, and CLI verbs place skills and hooks

## Context

This record replaced an installer that mixed two models in one script. `install.sh` had nine
modes. Most of them copied the skill directories, or a generated pointer file, out of the
checked-out working tree. Only its `cli` mode downloaded a release asset. So installing a skill
required a clone, and placed whatever that clone contained rather than what was released.

The `Makefile` wrapped the same script in a second set of targets, with their own names and help
text. The two paths that installed the binary disagreed: `install.sh cli` wrote
`~/.local/bin/living-docs`, while `make cli-install` ran `cargo install` into `~/.cargo/bin`.
Two binaries could differ in version with no gate between them, and the first one on `PATH` won
silently. That is the drift class that
[ADR 0027](0027-every-rule-keyed-by-doc-type-becomes-a-registry-field-and-glossary-is-not-a-doc-type.md)
and `scripts/check-version.sh` exist to prevent.

The way out was already in the repository.
[ADR 0014](0014-the-cli-serves-skill-content-from-an-embedded-corpus-harness-skill-md-files-are-slim-stubs.md)
(superseded by [ADR 0017](0017-skill-md-stubs-are-pure-routers-the-spine-and-all-detail-move-to-cli-topics.md))
embedded the skills corpus in the binary.
ADR 0023 (Deprecated) used it to write the hook scripts into a target project from the embedded copy, with
no working tree involved. The binary already carried what the project distributes, but only the
hooks were placed from it.

## Decision

We will make the released binary the unit of distribution. No installer places skills or hooks by
copying them out of a checked-out tree. The one exception is the Claude Code plugin, which
installs from a copy of the repository
([ADR 0108](0108-a-claude-code-plugin-and-marketplace-at-the-repository-root-ship-the-skills-the-mcp-server-and-the-session-hook.md)).

**One bootstrap.** `install.sh` has one target, `cli`, which is also the default. It detects the
platform triple, downloads `living-docs-<triple>` from a GitHub release, verifies its published
`.sha256` and places it in `~/.local/bin` (`--dir` overrides). It has no harness modes and places
no skill. It resolves the latest release by default, and `LIVING_DOCS_VERSION` pins an exact tag
([ADR 0041](0041-make-cli-install-fetches-the-released-binary-and-install-sh-resolves-the-latest-release-by-default.md)),
because a CI job that cannot pin is not reproducible.
When the platform has no prebuilt binary, the tag cannot be resolved, or the asset cannot be
downloaded and verified, it builds from source with `cargo`. `--from-source` asks for that build,
and `--uninstall` removes the binary. The download path needs no clone; the source build needs a checkout.
The script is meant to be piped from `curl` into `bash`. That does not work today, and
[issue 0190](../issues/0190-install-sh-fails-when-it-is-piped-from-curl-the-fallback-the-npm-package-prints.md) holds the defect.

**The npm package is a second way to get the same binary.** `@ejklock/living-docs` downloads the
release asset on first run and verifies it
([ADR 0107](0107-the-npm-package-installs-with-no-install-script-and-the-shim-downloads-the-verified-binary-on-first-run.md)).

**Placement is a CLI verb, served from the embedded corpus.**
`living-docs manage install skills [--harness claude|opencode|codex|pi] [--project] [--dir <path>]`
places the skills. `living-docs manage install hooks` places the session hook, the opt-in
decision prompt and the `pre-commit` doc-gate. Cursor and GitHub Copilot get no verb and no
generated file: a placement verb for two one-file harnesses is not worth its maintenance. Matt
Pocock's companion skills are a third-party repository, so they cannot come from the binary. The
README points to their source and no verb installs them
([issue 0046](../issues/0046-packaging-is-the-cli-install-sh-bootstraps-the-binary-only-and-the-harness-install-matrix-the-claude-code-plugin-channel-and-the-generated-copilot-copy-leave-the-repo.md)).

**`make` is for people inside this repository.** It builds, tests and checks. `make build`
compiles the local binary and installs nothing. `make cli-install` runs `./install.sh cli`, so it
installs the released binary, and compiles the checkout only through the script's source
fallback ([ADR 0041](0041-make-cli-install-fetches-the-released-binary-and-install-sh-resolves-the-latest-release-by-default.md)).
No `make` target places skills or hooks in a harness directory.

The release keeps publishing the skills zip. It is redundant for installing, but it lets a person
read the corpus from a release without running a binary, and it costs little: one
packaging step in `.github/workflows/release.yml` and two names in the release asset gate
([ADR 0025](0025-releases-are-born-draft-and-earn-publication-by-passing-the-asset-gate.md)).

## Consequences

**Easier / gained:**
- Installing needs no clone: get the binary, then ask it to place things.
- The harness destinations live in one Rust module, `cli/src/skill_install.rs`, so a new harness
  is a change in one language, covered by the CLI's tests.
- `install.sh` and `make cli-install` write one binary path.

**Harder / accepted trade-offs:**
- Bootstrapping takes two steps: the binary must exist before it can place any skill. Installing
  the binary does not leave a configured harness behind. The Claude Code plugin is the one-step
  path for that harness.
- Placement logic lives in Rust instead of shell. It is harder to eyeball, but testable.
- Contributors cannot run a harness install script against their checkout. They run `make build`
  and then `target/release/living-docs manage install skills`.
- `make cli-install` cannot choose a local build. It installs a published release, and compiles
  the checkout only when the script cannot get one.
- Another `living-docs` on `PATH`, such as one left in `~/.cargo/bin` by an earlier install, can
  shadow the released binary. `install.sh` does not detect or report it.

## Verification

**Implementation impact:** `install.sh`, `Makefile`, `cli/src/`, `README.md`,
`CONTRIBUTING.md`, `scripts/tests/install/`.

**Verification criteria:**
- `install.sh` contains no `cp` and no reference to `skills/`, which `grep` checks. It has no
  harness mode, and any target other than `cli` exits non-zero.
- `LIVING_DOCS_VERSION=vX.Y.Z` downloads exactly that tag; unset downloads the latest.
- `make cli-install` invokes `./install.sh cli`, and no `make` target writes into a harness
  directory.
- A released binary places the skills with `living-docs manage install skills --harness claude`
  from its embedded corpus, with no working tree. `cli/tests/skill_install.rs` compares the
  placed files with `skills/`; it runs a debug build, which reads the corpus from disk, so it
  does not prove the part about the working tree.
- Fitness function: the fixture suite `scripts/tests/install/run.sh`, run by `make check` with a
  stubbed `curl` and no network. It covers the latest tag, a pinned version, a checksum mismatch,
  an unknown platform and a target other than `cli`. It does not cover an absent release or a
  shadowing binary. The suite has negative cases because an installer without them is a gate
  nobody has seen fail.
