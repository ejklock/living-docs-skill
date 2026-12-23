//! What the site is made of: the record types with their pages, the records
//! of each in page order, and the names the pages use for them.

use crate::doc_type::DOC_TYPES;
use crate::html::Rec;
use std::collections::{BTreeSet, HashMap};

/// One record type: a registry type, or another type found in the bundle.
pub(super) struct TypeGroup {
    /// The `type` frontmatter value.
    pub name: String,
    /// The token `write new` takes for this type.
    pub token: String,
    /// The page of the type, such as `adr.html`.
    pub page: String,
    /// The type's records as indexes into the loaded records, in page order.
    pub recs: Vec<usize>,
}

/// The records of one status of a type; statuses that differ only in case
/// share a group named by the first spelling met.
pub(super) struct StatusGroup {
    pub name: String,
    pub recs: Vec<usize>,
}

/// Every type of the site, registry types first in registry order, then the
/// other types by name, so an empty registry type still has its page.
pub(super) struct Model {
    pub types: Vec<TypeGroup>,
    type_of_rec: Vec<usize>,
}

impl Model {
    /// Groups `recs`, which are already in page order.
    pub fn new(recs: &[Rec]) -> Self {
        let mut types = declared_types(recs);
        let index: HashMap<&str, usize> = types
            .iter()
            .enumerate()
            .map(|(at, group)| (group.name.as_str(), at))
            .collect();
        let type_of_rec: Vec<usize> = recs
            .iter()
            .map(|rec| {
                index
                    .get(rec.record.doc_type.as_str())
                    .copied()
                    .unwrap_or(0)
            })
            .collect();
        for (at, &kind) in type_of_rec.iter().enumerate() {
            types[kind].recs.push(at);
        }
        Self { types, type_of_rec }
    }

    /// The link to record `index`: its page and its fragment.
    pub fn href(&self, recs: &[Rec], index: usize) -> String {
        format!("{}#{}", self.type_of(index).page, recs[index].id)
    }

    /// Where the link `dest` to record `index` goes: its page and the heading
    /// `dest` names, else the record.
    pub fn href_of(&self, recs: &[Rec], index: usize, dest: &str) -> String {
        format!("{}#{}", self.type_of(index).page, recs[index].landing(dest))
    }

    /// The type holding record `index`.
    pub fn type_of(&self, index: usize) -> &TypeGroup {
        &self.types[self.type_of_rec[index]]
    }
}

/// The registry types, then any other type of `recs` by name.
fn declared_types(recs: &[Rec]) -> Vec<TypeGroup> {
    let mut types: Vec<TypeGroup> = DOC_TYPES
        .iter()
        .map(|spec| group(spec.frontmatter, spec.token, format!("{}.html", spec.token)))
        .collect();
    let known: BTreeSet<&str> = DOC_TYPES.iter().map(|spec| spec.frontmatter).collect();
    let others: BTreeSet<&str> = recs
        .iter()
        .map(|rec| rec.record.doc_type.as_str())
        .filter(|name| !known.contains(name))
        .collect();
    for name in others {
        let page = free_page(&types, &anchor_slug(name));
        types.push(group(name, &anchor_slug(name), page));
    }
    types
}

fn group(name: &str, token: &str, page: String) -> TypeGroup {
    TypeGroup {
        name: name.to_string(),
        token: token.to_string(),
        page,
        recs: Vec::new(),
    }
}

/// `<slug>.html`, numbered when another type already took that page or it
/// would replace the overview.
fn free_page(taken: &[TypeGroup], slug: &str) -> String {
    let mut page = format!("{slug}.html");
    let mut copy = 2;
    while page == "index.html" || taken.iter().any(|group| group.page == page) {
        page = format!("{slug}-{copy}.html");
        copy += 1;
    }
    page
}

impl TypeGroup {
    /// This type's records split by status, in the order they appear.
    pub fn statuses(&self, recs: &[Rec]) -> Vec<StatusGroup> {
        let mut groups: Vec<StatusGroup> = Vec::new();
        for &at in &self.recs {
            let status = recs[at].record.status.clone().unwrap_or_default();
            match groups
                .iter_mut()
                .find(|found| found.name.eq_ignore_ascii_case(&status))
            {
                Some(found) => found.recs.push(at),
                None => groups.push(StatusGroup {
                    name: status,
                    recs: vec![at],
                }),
            }
        }
        groups
    }
}

/// The short identifier shown in monospace: the type's token in capitals and
/// the record's number, or the file name without its extension when the
/// record has no number.
pub(super) fn ident(rec: &Rec, token: &str) -> String {
    match rec.record.number {
        Some(number) => format!("{} {number:04}", token.to_ascii_uppercase()),
        None => rec
            .rel
            .rsplit('/')
            .next()
            .map(|name| name.strip_suffix(".md").unwrap_or(name))
            .unwrap_or_default()
            .to_string(),
    }
}

/// A lowercase ASCII anchor or class name; the sidebar script builds the same
/// names for its status links.
pub(super) fn anchor_slug(text: &str) -> String {
    let mapped: String = text
        .to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect();
    let squeezed: Vec<&str> = mapped.split('-').filter(|part| !part.is_empty()).collect();
    if squeezed.is_empty() {
        "records".to_string()
    } else {
        squeezed.join("-")
    }
}
