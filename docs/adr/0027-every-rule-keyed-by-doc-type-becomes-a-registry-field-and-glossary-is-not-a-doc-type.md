---
type: ADR
title: Every rule keyed by doc type becomes a registry field, and glossary is not a doc type
description: A row is a doc type the tool creates, numbers or places; a field is any rule it applies once the type is known, so the body-size rule lives in DocTypeSpec and a glossary is a domain record, not a row.
owner: Evaldo Klock
status: Accepted
timestamp: 2026-07-30T20:19:45Z
---

# 0027. Every rule keyed by doc type becomes a registry field, and glossary is not a doc type

## Context

[ADR 0026](0026-a-single-doctype-registry-replaces-nine-hand-synced-enumerations-and-research-and-constitution-enter-as-rows.md)
replaced nine hand-synced doc-type enumerations with one compile-time `DocTypeSpec`
registry. It left two questions open. Both ask what belongs in the registry. They answer in
opposite directions, so they are settled together.

The first was the body-size rule: is a record's body measured against the 100/120-line
target? The check module answered it with its own list of type names, a tenth enumeration.
It failed open. Some of the other lists panicked or refused when a type was missing. A type
missing here was silently exempt, and no reader was told that a decision had been made for
them.
Its guard test iterated the same literal list, so it could not fail when a type was added.

ADR 0026 deferred the question because a size target encodes an epistemic category, not
identity. That reason does not hold for the registry as built. `DocTypeSpec` already carries
`frontmatter`, `template` and the index metadata, and none of them is identity either.
`Identity` carries identity. The rest of the row is this kind of rule.

The second question was the glossary. A `glossary` template shipped with no way to create
its record. The obvious move was to give it a row. But it declared `type: Context`, and
`Context` is a category with many members: each context file owns one slice of the
vocabulary. A glossary is one such slice, not a type of its own. It has no number and no
fixed path. `Identity` then had only a numbered directory and a single fixed file, and
neither could place an author-named record in a directory.

## Decision

A rule keyed by doc type belongs in `DocTypeSpec`, beginning with the body-size rule.
`glossary` is not a registry row.

The body-size rule is the row's `body_size` field. It is an enum (`Targeted` or `Exempt`),
not a `bool`, so that a call site reads as a rule and a third rule stays representable.
`check::size` reads the field through the registry instead of matching on type names. Its
guard test iterates `DOC_TYPES`, not a literal list, which is the fitness-function shape of
ADR 0026. The field is required, so a new row does not compile until it states its
body-size rule. A silent default becomes a decision.

The registry's boundary applies to each new candidate without deriving it again: **a row is
a doc type the tool creates, numbers or places; a field is a rule the tool applies once it
knows the type.** `Identity` decides the first. Everything else on the row is the second.

Not every rule keyed by type is a field. Some checks compare type names or tokens in their
own modules, among them the liveness, dated-note, dependency, cited-path and coverage
checks.

A glossary is a record of the `domain` row, whose records are the files under
`docs/context/` with `type: Context`
([ADR 0099](0099-domain-records-are-a-registry-type-in-docs-context-nested-in-folders-by-bounded-context.md)).
`Identity` can place author-named records, for that row and for architecture views
([ADR 0036](0036-architecture-views-are-a-registry-doc-type-on-a-named-identity-with-a-kind-sequenced-generated-index.md)).

## Consequences

**Easier / gained:**
- A new row cannot leave its body-size rule unstated, so this rule no longer fails open.
- "Is a Research doc exempt?" is answered by reading the Research row, not by searching the
  check module.
- The next candidate type is decided by a stated admission rule, not by argument.

**Harder / accepted trade-offs:**
- A registry row carries a check-layer concern. The coupling is deliberate: rules keyed by
  type are cheaper to keep honest in one table than in many modules. `check::size` still
  owns the thresholds.
- A shape the registry cannot hold is not forced into it. A wrong row costs more than a
  missing one, because every consumer reads it as true.
- The 100/120-line thresholds are global constants in `check::size`. The field could express
  per-type thresholds, but no type wants them, and inventing the need would bring back the
  configurability the registry exists to avoid.

## Verification

**Implementation impact:** `living-docs-core/src/{doc_type.rs, doc_type/domain.rs, check/size.rs}`.

**Verification criteria:**
- `living-docs-core/src/check/size.rs` holds no literal doc-type list and no `matches!` over
  type names.
- Fitness function: a test iterates `DOC_TYPES` and asserts, for every row, that a body one
  line over the warn threshold is flagged exactly when the row's `body_size` is `Targeted`.
  A row with no `body_size` does not compile. The test proves that the check reads the
  registry, not that each row's verdict is right. Separate tests pin some verdicts, such as
  ADR targeted, and Research and `domain` exempt.
- `DOC_TYPES` contains no `glossary` row.
