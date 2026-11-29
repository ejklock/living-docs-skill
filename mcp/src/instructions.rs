use std::path::Path;

/// The guidance a client receives at discovery: the category of the server, one
/// clause per tool saying when to pick it, and where the authoring rules live.
pub fn instructions(docs_dir: &Path) -> String {
    format!(
        "Living-docs decision log: ADRs, issues, research, constitution and architecture views of a project. Bundle: {bundle}\n\
\n\
- `read`: what is decided before you decide (records, filtered by `topic`, `links_to`, `impact`), or the authoring `guide`.\n\
- `write`: create or change a record (`new`, `set`, `supersede`); `new` creates a missing bundle.\n\
- `manage`: regenerate indexes, canonicalize frontmatter, splice or export a view.\n\
- `check`: the gate; run it after writing.\n\
\n\
Read the `guide` for the authoring rules. Never write a record file directly.\n",
        bundle = docs_dir.display()
    )
}
