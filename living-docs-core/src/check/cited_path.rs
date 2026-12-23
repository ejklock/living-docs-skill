//! `cited-path-changed` advisory: a live record that describes the code of
//! today cites, in inline code, a file the caller says changed. The file may
//! change and leave the record true, so this only asks for a second reading
//! and never fails the gate. It answers a change, not a bundle, so `compile`
//! never runs it: the front that knows the changed paths adds it.

use super::path_missing::cited_paths;
use super::{kinds, Advisory};
use crate::commands::effective::Cites;
use crate::commands::in_force::in_force_records;
use crate::line_ending::LineEndingStore;
use crate::record::strip_frontmatter;
use crate::store::DocStore;
use std::path::{Path, PathBuf};

/// The frontmatter types whose records state how the code is now. A decision,
/// an issue and a research note record a moment, and naming them would put an
/// advisory on most commits.
const DESCRIBES_TODAY: &[&str] = &["Architecture View", "Constitution", "Context", "PRD"];

/// A changed path, as the caller spelled it and as citations are matched to it.
struct Changed<'a> {
    spelled: &'a str,
    query: Cites,
}

impl<'a> Changed<'a> {
    fn of(spelled: &'a str) -> Option<Self> {
        let query = Cites::parse(spelled).ok()?;
        Some(Self { spelled, query })
    }

    /// Whether `citation` names this path and the path is not a record of the
    /// bundle, whose changes its links already follow.
    fn is_code_cited_as(&self, citation: &str, bundle_files: &[PathBuf]) -> bool {
        self.query.matches(citation)
            && !bundle_files.iter().any(|file| file.ends_with(self.spelled))
    }
}

/// One advisory for each live architecture view, domain rule, constitution or
/// PRD of `bundle` that cites a changed file, naming every such citation and
/// its line. A citation from a package root matches by its tail. A cited
/// directory, a pattern and a changed record of the bundle match nothing.
///
/// # Arguments
/// * `store` - The store holding the bundle.
/// * `bundle` - The bundle root.
/// * `changed` - The changed paths, relative to the repository root with `/`
///   separators; a path no record can cite is skipped.
///
/// # Returns
/// The advisories in the store's listing order; empty when nothing matches.
#[must_use]
pub fn changed_citations(store: &dyn DocStore, bundle: &Path, changed: &[String]) -> Vec<Advisory> {
    let changed: Vec<Changed> = changed
        .iter()
        .filter_map(|path| Changed::of(path))
        .collect();
    if changed.is_empty() {
        return Vec::new();
    }
    let store: &dyn DocStore = &LineEndingStore::new(store, true);
    let bundle_files = store.list(bundle).unwrap_or_default();
    in_force_records(store, bundle)
        .iter()
        .filter(|(_, record)| DESCRIBES_TODAY.contains(&record.doc_type.as_str()))
        .filter_map(|(path, _)| {
            let contents = store.read(path).ok()?;
            advisory_for(path, changed_in(&contents, &changed, &bundle_files))
        })
        .collect()
}

fn advisory_for(path: &Path, citations: Vec<String>) -> Option<Advisory> {
    (!citations.is_empty()).then(|| Advisory {
        file: path.display().to_string(),
        kind: kinds::CITED_PATH_CHANGED.to_owned(),
        message: format!(
            "cites code that changed; read it again: {}",
            citations.join(", ")
        ),
        anchors: Vec::new(),
    })
}

/// Each citation of `contents` that names a changed path, with its line in the
/// file and, when the record spells it another way, the changed path itself.
fn changed_in(contents: &str, changed: &[Changed], bundle_files: &[PathBuf]) -> Vec<String> {
    let body = strip_frontmatter(contents);
    let body_start = contents.len() - body.len();
    cited_paths(body)
        .into_iter()
        .filter(|(citation, _)| !citation.ends_with('/'))
        .filter_map(|(citation, offset)| {
            let hits: Vec<&str> = changed
                .iter()
                .filter(|path| path.is_code_cited_as(&citation, bundle_files))
                .map(|path| path.spelled)
                .collect();
            let line = contents[..body_start + offset].matches('\n').count() + 1;
            match hits.as_slice() {
                [] => None,
                [same] if *same == citation => Some(format!("line {line} `{citation}`")),
                _ => Some(format!("line {line} `{citation}` ({})", hits.join(", "))),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
