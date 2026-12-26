//! Who depends on a record: the live records whose body links it, directly
//! or through a chain of links, a retired record passing the chain on without
//! being listed.

use super::Entry;
use crate::link_graph::LinkGraph;
use crate::store::DocStore;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Which dependents of a record the view is narrowed to.
pub enum Dependents {
    /// The live records whose body links the record directly.
    LinksTo(PathBuf),
    /// Every live record that reaches the record through a chain of links.
    Impact(PathBuf),
}

/// The dependents query a `links_to` or an `impact` reference (`TYPE/NNNN`)
/// names, resolved to a record path the way `set` resolves one. Neither gives
/// no query; both at once, or a reference naming no record or several, is the
/// error.
pub fn resolve_dependents(
    store: &dyn DocStore,
    bundle: &Path,
    links_to: Option<&str>,
    impact: Option<&str>,
) -> Result<Option<Dependents>, String> {
    let resolve = |reference| crate::commands::reference::find_record(store, bundle, reference);
    match (links_to, impact) {
        (Some(_), Some(_)) => Err("links_to and impact exclude one another".to_string()),
        (Some(reference), None) => resolve(reference).map(|path| Some(Dependents::LinksTo(path))),
        (None, Some(reference)) => resolve(reference).map(|path| Some(Dependents::Impact(path))),
        (None, None) => Ok(None),
    }
}

/// Narrows `ranked` (record indexes in reading order) to the dependents the
/// query names. Under `Impact` each carries its distance and the list is
/// ordered by it, then by the incoming reading order.
pub(super) fn narrow(
    records: &[Entry],
    bundle: &Path,
    query: &Dependents,
    ranked: Vec<usize>,
) -> Vec<(usize, Option<usize>)> {
    let (target, depth, with_distance) = match query {
        Dependents::LinksTo(path) => (path, Some(1), false),
        Dependents::Impact(path) => (path, None, true),
    };
    let bodies = records
        .iter()
        .map(|(path, record)| (path.as_path(), record.body.as_str()));
    let links = LinkGraph::new(bodies, bundle);
    let Some(start) = links.index_of(target) else {
        return Vec::new();
    };
    let distances = distances_from(&links, start, depth);
    let mut found: Vec<(usize, usize)> = ranked
        .into_iter()
        .filter_map(|index| Some((index, *distances.get(&index)?)))
        .collect();
    if with_distance {
        found.sort_by_key(|(_, distance)| *distance);
    }
    found
        .into_iter()
        .map(|(index, distance)| (index, with_distance.then_some(distance)))
        .collect()
}

/// Breadth-first walk over inbound links from `start`: each reached record
/// once, at its shortest distance, the start itself excluded.
fn distances_from(
    links: &LinkGraph,
    start: usize,
    max_depth: Option<usize>,
) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut frontier = vec![start];
    let mut depth = 0;
    while !frontier.is_empty() && max_depth.is_none_or(|max| depth < max) {
        depth += 1;
        let mut next = Vec::new();
        for node in frontier {
            for &source in links.inbound(node) {
                if source != start && !distances.contains_key(&source) {
                    distances.insert(source, depth);
                    next.push(source);
                }
            }
        }
        frontier = next;
    }
    distances
}
