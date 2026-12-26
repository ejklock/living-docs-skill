//! The records of a bundle read for local HTML reading: the loaded records,
//! their order and the links between them, shared by the site render.

use crate::check::links::percent_decode;
use crate::commands::in_force::typed_records_with;
use crate::link_graph::LinkGraph;
use crate::record::ExtractedRecord;
use crate::store::DocStore;
use crate::{doc_type, frontmatter};
use std::path::{Path, PathBuf};

pub mod diagram;
mod markdown;
pub mod site;

/// A record read from the bundle, with where it sits on the page.
struct Rec {
    id: String,
    rel: String,
    path: PathBuf,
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
    links: LinkGraph,
}

impl Graph {
    fn new(recs: Vec<Rec>, bundle: &Path) -> Self {
        let linked = recs
            .iter()
            .map(|rec| (rec.path.as_path(), rec.record.body.as_str()));
        let links = LinkGraph::new(linked, bundle);
        Self { recs, links }
    }

    /// The record a link `dest` written in `recs[index]` names, if any; a bare
    /// `#fragment` names the record it is written in.
    fn target(&self, index: usize, dest: &str) -> Option<usize> {
        if dest.starts_with('#') {
            return Some(index);
        }
        self.links.target(index, dest)
    }
}

/// Every record of the bundle in page order: type by the registry's order,
/// then status by the type's vocabulary, then view kind, number and path.
fn load(store: &dyn DocStore, bundle: &Path) -> Vec<Rec> {
    let all_md = store.list(bundle).unwrap_or_default();
    let kind_of = |contents: &str, record| {
        let kind = frontmatter::read_scalar_from_str(contents, "kind");
        (kind.unwrap_or_default(), record)
    };
    let mut recs: Vec<Rec> = typed_records_with(store, &all_md, kind_of)
        .into_iter()
        .map(|(path, (kind, record))| rec_of(path, kind, record, bundle))
        .collect();
    recs.sort_by_cached_key(sort_key);
    recs
}

fn rec_of(path: PathBuf, kind: String, record: ExtractedRecord, bundle: &Path) -> Rec {
    let rel = relative(&path, bundle);
    Rec {
        id: format!("rec-{}", slug(&rel)),
        path,
        kind,
        rel,
        anchors: markdown::shown_anchors(&record.body, &record.title),
        record,
    }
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
