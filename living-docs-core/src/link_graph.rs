//! The links between the records of a bundle, built per run from records
//! already read and never persisted. Every view that says who links a record
//! reads it here, so none can disagree.

use crate::check::links::{link_destinations, resolve_destination};
use std::collections::HashMap;
use std::path::Path;

/// Which record links which, by the records' positions in the list the graph
/// was built from.
pub(crate) struct LinkGraph {
    files: Vec<String>,
    by_key: HashMap<String, usize>,
    inbound: Vec<Vec<usize>>,
    bundle: String,
}

impl LinkGraph {
    /// Links `records`, each the path of its file with its body. A link counts
    /// when `check` resolves it to another record of the list.
    pub(crate) fn new<'a>(
        records: impl Iterator<Item = (&'a Path, &'a str)>,
        bundle: &Path,
    ) -> Self {
        let (files, bodies): (Vec<String>, Vec<&str>) = records
            .map(|(path, body)| (path.to_string_lossy().into_owned(), body))
            .unzip();
        let by_key = files
            .iter()
            .enumerate()
            .map(|(index, file)| (key_of(file), index))
            .collect();
        let mut graph = Self {
            inbound: vec![Vec::new(); files.len()],
            files,
            by_key,
            bundle: bundle.to_string_lossy().into_owned(),
        };
        for (source, body) in bodies.into_iter().enumerate() {
            graph.add_links(source, body);
        }
        graph
    }

    fn add_links(&mut self, source: usize, body: &str) {
        for destination in link_destinations(body) {
            let target = self.target(source, &destination);
            let Some(target) = target.filter(|target| *target != source) else {
                continue;
            };
            if self.inbound[target].last() != Some(&source) {
                self.inbound[target].push(source);
            }
        }
    }

    /// The record that the link `destination`, written in `source`, names.
    pub(crate) fn target(&self, source: usize, destination: &str) -> Option<usize> {
        let resolved = resolve_destination(&self.files[source], destination, &self.bundle)?;
        self.by_key.get(&resolved).copied()
    }

    /// The records whose body links `index`, each once, in list order.
    pub(crate) fn inbound(&self, index: usize) -> &[usize] {
        &self.inbound[index]
    }

    /// The position of the record whose file is `path`.
    pub(crate) fn index_of(&self, path: &Path) -> Option<usize> {
        self.by_key.get(&key_of(&path.to_string_lossy())).copied()
    }
}

/// A record path in the normalized form `resolve_destination` returns, so a
/// record and a link resolved to it compare equal.
fn key_of(file: &str) -> String {
    let name = Path::new(file)
        .file_name()
        .map(|name| name.to_string_lossy());
    resolve_destination(file, name.as_deref().unwrap_or(""), "").unwrap_or_default()
}

#[cfg(test)]
mod tests;
