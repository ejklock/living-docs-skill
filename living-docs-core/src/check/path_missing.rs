//! `path-missing` advisory: a live record names, in inline code, a
//! repository-relative path that no longer exists. Existence and history are
//! read through the store port: a path is reported only when it existed at the
//! commit where the record first named it, and a path written relative to a
//! package root resolves by a unique suffix match at that commit. Without
//! history the existence check alone stands and the message says so; a store
//! that knows no repository root keeps the rule silent. It never fails the
//! gate.

use super::records::{for_each_readable_record, frontmatter_scalar, is_retired_record};
use super::{kinds, Reporter};
use crate::doc_type;
use crate::record::strip_frontmatter;
use crate::store::{CitedPathHistory, DocStore};
use pulldown_cmark::{Event, Parser};
use std::path::{Path, PathBuf};

pub(crate) fn check_path_missing(
    store: &dyn DocStore,
    all_md: &[PathBuf],
    reporter: &mut Reporter,
) {
    for_each_readable_record(store, all_md, |f, contents| {
        if !is_examined(&contents) {
            return;
        }
        for path in candidate_paths(strip_frontmatter(&contents)) {
            if !names_a_repository_path(store, &path)
                || store.repository_entry_exists(Path::new(&path)) != Some(false)
            {
                continue;
            }
            if let Some(message) = finding(store, f, &path) {
                reporter.advise(f, kinds::PATH_MISSING, message);
            }
        }
    });
}

/// The advisory text for `path`, a cited path missing from the working tree,
/// or `None` when the record's history shows it never named a path of the
/// repository. Without history the existence check alone stands, and the text
/// says so.
fn finding(store: &dyn DocStore, record: &Path, path: &str) -> Option<String> {
    match store.cited_path_at_record_commit(record, path) {
        None => Some(format!(
            "names `{path}`, which does not exist in the repository (history unavailable, so judged by existence today)"
        )),
        Some(CitedPathHistory::Absent) => None,
        Some(CitedPathHistory::Existed(then)) if then == path.trim_end_matches('/') => Some(
            format!("names `{path}`, which existed when the record first named it and no longer exists in the repository"),
        ),
        Some(CitedPathHistory::Existed(then)) => {
            let gone = store.repository_entry_exists(Path::new(&then)) == Some(false);
            gone.then(|| {
                format!("names `{path}`, which resolved to `{then}` when the record first named it; `{then}` no longer exists in the repository")
            })
        }
    }
}

/// A record of a registry type that its type does not treat as retired.
fn is_examined(contents: &str) -> bool {
    let registered = frontmatter_scalar(contents, "type")
        .is_some_and(|declared| doc_type::spec_for_frontmatter(&declared).is_some());
    registered && !is_retired_record(contents)
}

/// Whether the first segment of `path` is an entry of the repository root,
/// which tells a path from a record reference or a word pair.
fn names_a_repository_path(store: &dyn DocStore, path: &str) -> bool {
    path.split('/')
        .next()
        .is_some_and(|first| store.repository_entry_exists(Path::new(first)) == Some(true))
}

/// Every distinct path-shaped inline-code token of `body`, in document order.
/// Fenced blocks are code blocks to the parser, so they never surface. The
/// gate and `read records --cites` share this one definition of a citation.
pub(crate) fn candidate_paths(body: &str) -> Vec<String> {
    cited_paths(body)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

/// [`candidate_paths`], each with the byte offset in `body` of the first
/// token that spells it.
pub(super) fn cited_paths(body: &str) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    for (event, span) in Parser::new(body).into_offset_iter() {
        let Event::Code(token) = event else {
            continue;
        };
        if let Some(path) = path_of(&token) {
            if !found.iter().any(|(known, _)| *known == path) {
                found.push((path, span.start));
            }
        }
    }
    found
}

/// The path a token spells, or `None`: a leading `./` and a trailing
/// `:LINE[:COL]` dropped, only `A-Z a-z 0-9 _ . / @ + ~ -`, a `/` inside,
/// and neither a leading `/` nor a `..` segment, since those never name an
/// entry below the repository root.
fn path_of(token: &str) -> Option<String> {
    let token = token.strip_prefix("./").unwrap_or(token);
    let path = without_position(token);
    let in_charset = path
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "_./@+~-".contains(c));
    let relative = !path.starts_with('/') && path.split('/').all(|part| part != "..");
    (in_charset && relative && path.contains('/')).then(|| path.to_owned())
}

/// `token` without a trailing `:LINE` or `:LINE:COL`.
fn without_position(token: &str) -> &str {
    let mut rest = token;
    for _ in 0..2 {
        match rest.rsplit_once(':') {
            Some((head, digits))
                if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) =>
            {
                rest = head;
            }
            _ => break,
        }
    }
    rest
}

#[cfg(test)]
mod tests;
