//! Git lookups that seed a record's owner or timestamp, shared by every front
//! that writes records. Every lookup treats a missing `git`, a non-zero exit
//! or an empty answer as absence, so a machine without git still works.

use living_docs_core::doc_type::spec_for;
use living_docs_core::store::CitedPathHistory;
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

/// The hash of the commit that last changed `relative`, a path from the
/// repository `root`. `None` when the path was never committed or the lookup
/// fails.
pub(crate) fn last_commit(root: &Path, relative: &Path) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["log", "-1", "--format=%H", "--"])
        .arg(relative)
        .output()
        .ok()?;
    non_empty(&output)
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
