//! Which records cite a repository path: the paths a record names in inline
//! code, as `check` extracts them, compared with the path the read was asked
//! about by `/`-separated segments. Pure string work: no repository, no file
//! listing, and the path need not exist.

use super::Entry;
use crate::check::candidate_paths;

/// Why `path` (already without a leading `./` or a trailing `/`) can match
/// nothing, or `None` when it can.
fn refusal(path: &str) -> Option<&'static str> {
    if path.is_empty() {
        return Some("the path is empty");
    }
    if path.contains('\\') {
        return Some("the path must use `/` as its separator, not a backslash");
    }
    match path.split('/').find(|s| matches!(*s, "" | "." | "..")) {
        Some("..") => Some("the path must not have a `..` segment"),
        Some(".") => Some("the path must not have a `.` segment"),
        Some(_) => Some("the path must not have an empty segment"),
        None => None,
    }
}

/// Whether a citation is a pattern rather than a path: a placeholder
/// (`NNNN`), a wildcard (`*`), an ellipsis (`...`) or a `<…>` slot.
fn is_pattern(citation: &str) -> bool {
    citation.contains("NNNN") || citation.contains("...") || citation.contains(['*', '<'])
}

/// The repository path a read is asked about, relative to the repository root
/// and without a leading `./` or a trailing `/`.
pub struct Cites(String);

impl Cites {
    /// Reads the path of a `--cites` argument.
    ///
    /// # Arguments
    /// * `argument` - A repository-relative path of a file or a directory; a
    ///   leading `./` and a trailing `/` are dropped.
    ///
    /// # Returns
    /// The query.
    ///
    /// # Errors
    /// The reason, when the argument is empty, absolute, has a backslash, or
    /// has an empty, `.` or `..` segment: a path that can match nothing.
    pub fn parse(argument: &str) -> Result<Cites, String> {
        let path = argument.strip_prefix("./").unwrap_or(argument);
        if path.starts_with('/') {
            return Err("the path must be relative to the repository root".to_string());
        }
        let path = path.trim_end_matches('/');
        match refusal(path) {
            Some(reason) => Err(reason.to_string()),
            None => Ok(Cites(path.to_string())),
        }
    }

    /// Whether a citation names the path. A pattern (`NNNN`, `*`, `...`, `<`)
    /// matches nothing. A cited directory (ending in `/`) matches the path
    /// when it is that directory or the path lies below it. Any other
    /// citation matches when it equals the path, is the path without its
    /// leading directories (a record often cites from a package root), or
    /// lies below the path taken as a directory.
    ///
    /// # Arguments
    /// * `citation` - A path a record cites, as `check` extracts it.
    ///
    /// # Returns
    /// `true` when the citation matches.
    pub fn matches(&self, citation: &str) -> bool {
        if is_pattern(citation) {
            return false;
        }
        match citation.strip_suffix('/') {
            Some(directory) => self.names_directory(directory.trim_end_matches('/')),
            None => self.names_path(citation),
        }
    }

    /// Whether `citation` equals the path, is its tail from a segment
    /// boundary, or lies below it as a directory.
    fn names_path(&self, citation: &str) -> bool {
        let path = self.0.as_str();
        let below = |rest: &str| rest.starts_with('/');
        citation == path
            || path
                .strip_suffix(citation)
                .is_some_and(|head| head.ends_with('/'))
            || citation.strip_prefix(path).is_some_and(below)
    }

    /// Whether the cited `directory` names the path as a directory, or the
    /// path lies below it.
    fn names_directory(&self, directory: &str) -> bool {
        let below = self.0.strip_prefix(directory);
        self.names_path(directory) || below.is_some_and(|rest| rest.starts_with('/'))
    }

    /// The citations of `body` that match the path, in document order.
    pub(super) fn cited_in(&self, body: &str) -> Vec<String> {
        let all = candidate_paths(body);
        all.into_iter().filter(|c| self.matches(c)).collect()
    }

    /// The indexes of `ranked` whose record cites the path, in the incoming order.
    pub(super) fn narrow(&self, records: &[Entry], ranked: Vec<usize>) -> Vec<usize> {
        let cited = |index: &usize| !self.cited_in(&records[*index].1.body).is_empty();
        ranked.into_iter().filter(cited).collect()
    }
}
