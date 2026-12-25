//! Git lookups that seed a record's owner or timestamp, shared by every front
//! that writes records. Every lookup treats a missing `git`, a non-zero exit
//! or an empty answer as absence, so a machine without git still works.

use living_docs_core::doc_type::spec_for;
use living_docs_core::store::CitedPathHistory;
use std::collections::HashSet;
use std::path::Path;
use std::process::{Command, Output};

/// Reads one git config value as seen from `dir`, or from the nearest
/// existing directory above it.
fn config(dir: &Path, key: &str) -> Option<String> {
    let dir = dir
        .ancestors()
        .find(|ancestor| ancestor.is_dir())
        .unwrap_or_else(|| Path::new("."));
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["config", "--get", key])
        .output()
        .ok()?;
    non_empty(&output)
}

/// The git identity a record's owner is seeded with, as configured for the
/// repository holding `dir`: `user.name`, else `user.email`.
pub fn identity(dir: &Path) -> Option<String> {
    config(dir, "user.name").or_else(|| config(dir, "user.email"))
}

/// The owner for a new record of `doc_type` in the bundle at `dir`: the git
/// identity when the type's registry row requires an owner and the caller
/// gave none, else `None`.
pub fn seeded_owner(dir: &Path, doc_type: &str, given: Option<&str>) -> Option<String> {
    if given.is_some() || !spec_for(doc_type).is_some_and(|spec| spec.requires_owner) {
        return None;
    }
    identity(dir)
}

/// The UTC author date of the commit that added `path`, in the format a new
/// record is stamped with. `None` when `path` was never committed or lies
/// outside a git repository.
pub fn added_at(path: &Path) -> Option<String> {
    let dir = path.parent().filter(|dir| !dir.as_os_str().is_empty());
    let name = path.file_name()?;
    let output = Command::new("git")
        .arg("-C")
        .arg(dir.unwrap_or_else(|| Path::new(".")))
        .args([
            "log",
            "--diff-filter=A",
            "--follow",
            "--date=format-local:%Y-%m-%dT%H:%M:%SZ",
            "--format=%ad",
            "--",
        ])
        .arg(name)
        .env("TZ", "UTC")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map(str::to_owned)
}

/// Whether the repository at `root` is a shallow clone, whose oldest commit
/// stands in for history it lacks. A failed lookup counts as shallow, since
/// no history can be trusted then.
pub(crate) fn is_shallow(root: &Path) -> bool {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--is-shallow-repository"])
        .output();
    let answer = output.ok().and_then(|output| non_empty(&output));
    answer.as_deref() != Some("false")
}

/// Where a record first named a cited string, as [`first_commit_naming`]
/// finds it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EntryCommit {
    /// The earliest commit of the record whose text holds the string.
    At(String),
    /// The record has commits and none of them holds the string, so the string
    /// entered the record after the last commit.
    NotYet,
}

/// The earliest commit of `relative`, a path from the repository `root`, whose
/// text holds `cited` as a literal substring: the commit where the record
/// first named it. A longer string that contains `cited` counts. The search
/// lists commits newest first and takes the last, and never follows a rename,
/// whatever the user's `log.follow` setting says.
///
/// # Arguments
/// * `root` - The repository root.
/// * `relative` - The record, as a path from `root`.
/// * `cited` - The string to find, passed to git as one literal argument.
///
/// # Returns
/// The entry commit, [`EntryCommit::NotYet`] when the record has a commit and
/// none holds the string, or `None` when the record was never committed or the
/// lookup fails.
pub(crate) fn first_commit_naming(
    root: &Path,
    relative: &Path,
    cited: &str,
) -> Option<EntryCommit> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["log", "--no-follow", "--format=%H"])
        .arg(format!("-S{cited}"))
        .arg("--")
        .arg(relative)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let listing = String::from_utf8_lossy(&output.stdout);
    let oldest = listing
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty());
    match oldest {
        Some(commit) => Some(EntryCommit::At(commit.to_owned())),
        None => has_commit(root, relative).then_some(EntryCommit::NotYet),
    }
}

/// Whether any commit changed `relative`, a path from the repository `root`.
/// A failed lookup counts as no commit.
fn has_commit(root: &Path, relative: &Path) -> bool {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["log", "-1", "--format=%H", "--"])
        .arg(relative)
        .output();
    output.ok().and_then(|output| non_empty(&output)).is_some()
}

/// Every file and directory path of the tree at `commit`, from the repository
/// `root`. `None` when the listing fails.
pub(crate) fn tree_paths(root: &Path, commit: &str) -> Option<Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-tree", "-r", "-t", "-z", "--name-only", commit])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let listing = String::from_utf8_lossy(&output.stdout);
    let paths = listing.split('\0').filter(|path| !path.is_empty());
    Some(paths.map(str::to_owned).collect())
}

/// Every file the repository at `root` holds today: the tracked files not
/// deleted from disk, plus the new ones `.gitignore` does not exclude. A
/// tracked file that a sparse checkout leaves out is held. A submodule is one
/// entry, its own path. `None` when a listing fails.
pub(crate) fn working_files(root: &Path) -> Option<Vec<String>> {
    let deleted: HashSet<String> = list_files(root, &["--deleted"])?.into_iter().collect();
    let mut files = list_files(root, &["--cached", "--others", "--exclude-standard"])?;
    files.retain(|file| !deleted.contains(file));
    Some(files)
}

/// The paths `git ls-files` prints for `selection`, from the repository
/// `root`. `None` when the listing fails.
fn list_files(root: &Path, selection: &[&str]) -> Option<Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .args(selection)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let listing = String::from_utf8_lossy(&output.stdout);
    let files = listing.split('\0').filter(|file| !file.is_empty());
    Some(files.map(str::to_owned).collect())
}

/// Whether `file` is `cited`, ends with it on a path component boundary, or
/// lies below a directory that does. A trailing `/` on `cited` is ignored.
pub(crate) fn is_or_lies_below(file: &str, cited: &str) -> bool {
    let wanted = format!("/{}/", cited.trim_end_matches('/'));
    format!("/{file}/").contains(&wanted)
}

/// Which path of `tree` `cited` names: itself when present, else the one path
/// that ends with it on a path component boundary, else none. A trailing `/`
/// on `cited` is ignored.
pub(crate) fn resolve_in_tree(tree: &[String], cited: &str) -> CitedPathHistory {
    let wanted = cited.trim_end_matches('/');
    if tree.iter().any(|path| path == wanted) {
        return CitedPathHistory::Existed(wanted.to_owned());
    }
    let suffix = format!("/{wanted}");
    let mut matches = tree.iter().filter(|path| path.ends_with(&suffix));
    match (matches.next(), matches.next()) {
        (Some(only), None) => CitedPathHistory::Existed(only.clone()),
        _ => CitedPathHistory::Absent,
    }
}

fn non_empty(output: &Output) -> Option<String> {
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!value.is_empty()).then_some(value)
}
