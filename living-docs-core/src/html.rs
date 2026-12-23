//! The records of a bundle read for local HTML reading: the loaded records,
//! their order and the links between them, shared by the site render.

use crate::check::links::{link_destinations, percent_decode, resolve_destination};
use crate::record::{self, ExtractedRecord};
use crate::store::DocStore;
use crate::{doc_type, frontmatter};
use std::collections::HashMap;
use std::path::Path;

pub mod diagram;
mod markdown;
pub mod site;

/// A record read from the bundle, with where it sits on the page.
struct Rec {
    id: String,
    rel: String,
    full: String,
    kind: String,
    record: ExtractedRecord,
    /// The anchor of each heading its page shows, in document order.
    anchors: Vec<String>,
}

impl Rec {
    /// The id on the page of the heading `anchor`. A record's own id never
    /// holds `_`, so no heading takes the id of a record.
    fn heading_id(&self, anchor: &str) -> String {
        format!("{}_{anchor}", self.id)
    }

    /// The id a link `dest` to this record lands on: the heading its fragment
    /// names, else the record.
    fn landing(&self, dest: &str) -> String {
        let fragment = dest.split_once('#').map_or("", |(_, fragment)| fragment);
        let decoded = percent_decode(fragment);
        self.anchors
            .iter()
            .find(|anchor| *anchor == fragment || **anchor == decoded)
            .map_or_else(|| self.id.clone(), |anchor| self.heading_id(anchor))
    }
}

/// The loaded records with the links between them.
struct Graph {
    recs: Vec<Rec>,
    by_key: HashMap<String, usize>,
    inbound: Vec<Vec<usize>>,
    bundle: String,
}

impl Graph {
    fn new(recs: Vec<Rec>, bundle: &str) -> Self {
        let by_key = recs
            .iter()
            .enumerate()
            .map(|(index, rec)| (key_of(&rec.full), index))
            .collect();
        let mut graph = Self {
            recs,
            by_key,
            inbound: Vec::new(),
            bundle: bundle.to_string(),
        };
        graph.inbound = inbound_links(&graph);
        graph
    }

    /// The record a link `dest` written in `recs[index]` names, if any; a bare
    /// `#fragment` names the record it is written in.
    fn target(&self, index: usize, dest: &str) -> Option<usize> {
        if dest.starts_with('#') {
            return Some(index);
        }
        let resolved = resolve_destination(&self.recs[index].full, dest, &self.bundle)?;
        self.by_key.get(&resolved).copied()
    }
}

/// Every record of the bundle in page order: type by the registry's order,
/// then status by the type's vocabulary, then view kind, number and path.
fn load(store: &dyn DocStore, bundle: &Path) -> Vec<Rec> {
    let mut recs = Vec::new();
    for path in store.list(bundle).unwrap_or_default() {
        let Ok(contents) = store.read(&path) else {
            continue;
        };
        let record = record::extract_record(&path, &contents);
        if record.doc_type.is_empty() || is_reserved(&path) {
            continue;
        }
        let rel = relative(&path, bundle);
        recs.push(Rec {
            id: format!("rec-{}", slug(&rel)),
            full: path.to_string_lossy().into_owned(),
            kind: frontmatter::read_scalar_from_str(&contents, "kind").unwrap_or_default(),
            rel,
            anchors: markdown::shown_anchors(&record.body, &record.title),
            record,
        });
    }
    recs.sort_by_cached_key(sort_key);
    recs
}

fn is_reserved(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some("index.md" | "log.md")
    )
}

type SortKey = (usize, usize, String, usize, i32, String);

fn sort_key(rec: &Rec) -> SortKey {
    let doc_type = rec.record.doc_type.as_str();
    let types = doc_type::DOC_TYPES;
    let type_rank = types.iter().position(|spec| spec.frontmatter == doc_type);
    let status = rec.record.status.clone().unwrap_or_default();
    let folded = status.to_ascii_lowercase();
    let vocabulary = type_rank.map_or(&[][..], |at| types[at].status_vocabulary);
    let status_rank = vocabulary
        .iter()
        .position(|listed| listed.eq_ignore_ascii_case(&status));
    let kind_rank = doc_type::VIEW_KIND_ORDER
        .iter()
        .position(|listed| *listed == rec.kind);
    (
        type_rank.unwrap_or(types.len()),
        status_rank.unwrap_or(vocabulary.len()),
        folded,
        kind_rank.unwrap_or(doc_type::VIEW_KIND_ORDER.len()),
        rec.record.number.unwrap_or(i32::MAX),
        rec.rel.clone(),
    )
}

/// The path below the bundle with forward slashes; a path outside the bundle
/// keeps only its file name so no location leaks into the page.
fn relative(path: &Path, bundle: &Path) -> String {
    let below = path
        .strip_prefix(bundle)
        .unwrap_or_else(|_| path.file_name().map_or(path, |name| Path::new(name)));
    below
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn slug(rel: &str) -> String {
    rel.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

/// A record path in the normalized form `resolve_destination` returns, so a
/// record and a link resolved to it compare equal.
fn key_of(full: &str) -> String {
    let name = Path::new(full)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    resolve_destination(full, &name, "").unwrap_or_default()
}

/// For each record, the records whose body links it, each listed once in
/// page order.
fn inbound_links(graph: &Graph) -> Vec<Vec<usize>> {
    let mut inbound = vec![Vec::new(); graph.recs.len()];
    for (source, rec) in graph.recs.iter().enumerate() {
        for dest in link_destinations(&rec.record.body) {
            let target = graph.target(source, &dest);
            if let Some(target) = target.filter(|target| *target != source) {
                if inbound[target].last() != Some(&source) {
                    inbound[target].push(source);
                }
            }
        }
    }
    inbound
}

/// The record that replaces `recs[index]`: the one its `superseded_by` names,
/// else one of the same type whose `supersedes` lists its number.
fn successor(recs: &[Rec], index: usize) -> Option<usize> {
    let record = &recs[index].record;
    let same_type = |other: &Rec| other.record.doc_type == record.doc_type;
    let named = record
        .superseded_by
        .as_deref()
        .and_then(|text| text.trim().parse::<i32>().ok())
        .and_then(|number| {
            recs.iter()
                .position(|other| same_type(other) && other.record.number == Some(number))
        });
    named.or_else(|| {
        let number = record.number?;
        recs.iter().position(|other| {
            same_type(other)
                && other
                    .record
                    .supersedes
                    .iter()
                    .flatten()
                    .any(|listed| listed.trim().parse::<i32>().ok() == Some(number))
        })
    })
}
