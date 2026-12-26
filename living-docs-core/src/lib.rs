//! Deterministic domain layer of Living Docs authoring (ADR 0001): doc-type
//! mapping, embedded templates, frontmatter reading, the `new`/`index`/`next`
//! commands, and the `check` invariant suite. Depends on no
//! adapter or front — `cli` is a thin arg-parsing shell over this crate.

pub mod callout;
pub mod check;
pub mod commands;
pub mod doc_type;
mod fence;
pub mod frontmatter;
pub mod generated_region;
pub mod guide;
pub mod html;
pub mod imports;
pub mod inputs_hash;
mod lifecycle;
mod line_ending;
mod link_graph;
pub mod paths;
pub mod record;
mod sections;
pub mod settings;
pub mod store;
pub mod templates;
pub mod tla_export;

#[cfg(test)]
mod exhaustive;
#[cfg(test)]
mod test_support;
