use std::path::Path;

/// The guidance a client receives at discovery: what the server serves, how to
/// read before deciding, where a choice made mid-work is recorded, and who owns
/// the record files.
pub fn instructions(docs_dir: &Path) -> String {
    format!(
        "This server serves one living-docs bundle: {bundle}\n\
\n\
Four tools, each grouping operations by an `operation` argument:\n\
- `read` (records, guide): `records` is the in-force view of the bundle; filter with `topic`, or ask `links_to` / `impact` for the records that depend on one. `guide` is the authoring guide: `list` shows the skills and topics, `skill` and `topic` read one.\n\
- `write` (new, set, supersede): the only way to create or change a record. The bundle may not exist yet: `write` with operation `new` creates it.\n\
- `manage` (index, fmt, view, export_view): regenerate indexes, canonicalize frontmatter, splice a Mermaid diagram into an architecture view's stamped generated region, or export a flat state view as a TLA+ module.\n\
- `check`: the gate. It reports violations as data; run it after writing.\n\
\n\
Before deciding anything, read what is already decided: call `read` with `topic` for the subject, and with `links_to` or `impact` on a record before you change or supersede it.\n\
\n\
A material choice made mid-work goes into the active issue's Decision section the moment you make it, recorded through `write` with operation `set`, the issue's reference, heading `Decision` and the whole new section text, since it replaces the section, so pass its current bullets plus the new one. The materiality test for an ADR: write an ADR only when a future reader would pay to rediscover the choice, that is, when it is expensive to reverse.\n\
\n\
Optional record types have triggers: an architecture change earns a `view`, a domain term or business rule a `domain` record, external evidence behind a choice a `research` note, and scope and non-negotiables the `constitution`; `check` advises when one is missing.\n\
\n\
Never write a record file directly. `write` owns numbering, frontmatter and indexes; give `new` and `set` only the prose.\n",
        bundle = docs_dir.display()
    )
}
