//! `DocStore` adapter over `.md` files on disk, rooted at one bundle. Mirrors
//! `living_docs_core::check`'s doc-enumeration semantics: recursive walk,
//! `.md` files only, sorted, lenient on unreadable subdirectories.

pub mod git;
mod lru;
mod record_history;
mod repository;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use lru::Lru;
use record_history::{EntryCommit, RecordHistory};

use living_docs_core::store::{CitedPathHistory, DocStore, GlobReaches, RepositoryFiles};

/// The paths of one commit's tree, shared between the records that cite it.
type TreePaths = Arc<Vec<String>>;

/// The root of the repository that holds `path`: its nearest ancestor
/// (itself included) with a `.git` entry, resolved through symbolic links.
/// `None` when the path does not exist or no ancestor holds one.
///
/// # Arguments
/// * `path` - A bundle directory or the current directory.
///
/// # Returns
/// The repository root, or `None` when there is none.
pub fn repository_root_of(path: &Path) -> Option<PathBuf> {
    repository::repository_root(path)
}

/// The root a repository-relative path is read from: the repository that
/// holds `bundle`, else the repository that holds the current directory, else
/// the current directory itself.
///
/// # Arguments
/// * `bundle` - The bundle directory the call serves.
///
/// # Returns
/// The directory a path from the repository root resolves against.
pub fn repository_root_or_current(bundle: &Path) -> PathBuf {
    let current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    repository_root_of(bundle)
        .or_else(|| repository_root_of(&current))
        .unwrap_or(current)
}

/// How many commits' tree listings a store keeps; the least recently used
/// listing is dropped first.
const TREE_CACHE_LIMIT: usize = 16;

/// How many records' histories a store keeps. `check` asks about one record at
/// a time, so the current one is enough.
const HISTORY_CACHE_LIMIT: usize = 1;

/// `DocStore` implementation backed by the local filesystem, built for one
/// bundle directory.
#[derive(Debug, Clone)]
pub struct FsStore {
    root: PathBuf,
    trees: Arc<Mutex<Lru<TreePaths>>>,
    histories: Arc<Mutex<Lru<Arc<RecordHistory>>>>,
    shallow: Arc<OnceLock<bool>>,
    files: Arc<OnceLock<Option<Vec<String>>>>,
    left_out: Arc<OnceLock<Vec<String>>>,
}

impl FsStore {
    /// Builds a store for the bundle at `bundle`. The root is resolved on
    /// every call rather than here, so a bundle that does not exist yet
    /// still works.
    pub fn rooted(bundle: impl Into<PathBuf>) -> Self {
        Self {
            root: bundle.into(),
            trees: Arc::new(Mutex::new(Lru::new(TREE_CACHE_LIMIT))),
            histories: Arc::new(Mutex::new(Lru::new(HISTORY_CACHE_LIMIT))),
            shallow: Arc::default(),
            files: Arc::default(),
            left_out: Arc::default(),
        }
    }

    /// The paths of the tree at `commit`, kept for the most recently used
    /// [`TREE_CACHE_LIMIT`] commits, since many records share one.
    fn tree_at(&self, repository: &Path, commit: &str) -> Option<TreePaths> {
        let mut trees = self.trees.lock().ok()?;
        trees.get_or_insert(commit, || git::tree_paths(repository, commit).map(Arc::new))
    }

    /// The history of `record`, a path from `repository`, kept for the
    /// [`HISTORY_CACHE_LIMIT`] records asked about last.
    fn history_of(&self, repository: &Path, record: &Path) -> Option<Arc<RecordHistory>> {
        let mut histories = self.histories.lock().ok()?;
        histories.get_or_insert(&record.to_string_lossy(), || {
            RecordHistory::read(repository, record).map(Arc::new)
        })
    }

    /// Whether `relative` is, or is a directory above, a tracked file that a
    /// sparse checkout leaves off the disk.
    fn is_left_out(&self, repository: &Path, relative: &Path) -> bool {
        let files = self
            .left_out
            .get_or_init(|| git::left_out_files(repository));
        files
            .iter()
            .any(|file| Path::new(file).starts_with(relative))
    }
}

impl DocStore for FsStore {
    fn list(&self, root: &Path) -> io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        collect_md_files(root, &mut found);
        found.sort();
        Ok(found)
    }

    fn read(&self, path: &Path) -> io::Result<String> {
        self.confine(path)?;
        fs::read_to_string(path)
    }

    fn write(&self, path: &Path, contents: &str) -> io::Result<()> {
        self.confine(path)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, contents)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.confine(from)?;
        self.confine(to)?;
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(from, to)
    }

    fn repository_entry_exists(&self, relative: &Path) -> Option<bool> {
        let root = repository::repository_root(&self.root)?;
        let on_disk = repository::entry_exists(&root, relative)?;
        Some(on_disk || self.is_left_out(&root, relative))
    }

    fn cited_path_at_record_commit(&self, record: &Path, cited: &str) -> Option<CitedPathHistory> {
        let root = repository::repository_root(&self.root)?;
        if *self.shallow.get_or_init(|| git::is_shallow(&root)) {
            return None;
        }
        let relative = fs::canonicalize(record).ok()?;
        let relative = relative.strip_prefix(&root).ok()?;
        match self.history_of(&root, relative)?.first_naming(cited)? {
            EntryCommit::NotYet => Some(CitedPathHistory::Absent),
            EntryCommit::At(commit) => {
                let tree = self.tree_at(&root, &commit)?;
                Some(git::resolve_in_tree(&tree, cited))
            }
        }
    }

    fn repository_holds_path_ending(&self, cited: &str) -> Option<bool> {
        let root = repository::repository_root(&self.root)?;
        let files = self.files.get_or_init(|| git::working_files(&root));
        let mut files = files.as_ref()?.iter();
        Some(files.any(|file| git::is_or_lies_below(file, cited)))
    }

    fn repository_files(&self, globs: &[String]) -> Option<RepositoryFiles> {
        let root = repository::repository_root(&self.root)?;
        Some(repository::matching_files(&root, globs))
    }

    fn repository_glob_reach(&self, globs: &[String]) -> Option<GlobReaches> {
        let root = repository::repository_root(&self.root)?;
        Some(repository::glob_reach(&root, globs))
    }
}

impl FsStore {
    /// Refuses `path` unless its resolved location lies inside the resolved
    /// bundle root, with a `PermissionDenied` error naming it. A path through
    /// a dangling link is refused as such, since it has no location to judge.
    fn confine(&self, path: &Path) -> io::Result<()> {
        let resolved = resolve(path);
        let inside = match (&resolved, resolve(&self.root)) {
            (Ok(target), Ok(root)) => target.starts_with(root),
            _ => false,
        };
        if inside {
            return Ok(());
        }
        let message = if is_dangling(path) {
            format!(
                "{} is a dangling link; a dangling link cannot be judged",
                path.display()
            )
        } else {
            format!(
                "{} resolves outside the bundle {}; a record must lie inside the bundle",
                path.display(),
                self.root.display()
            )
        };
        Err(io::Error::new(io::ErrorKind::PermissionDenied, message))
    }
}

/// True when `path`, or a directory above it, is a symlink whose target does
/// not exist.
fn is_dangling(path: &Path) -> bool {
    path.ancestors().any(|part| {
        fs::symlink_metadata(part).is_ok_and(|meta| meta.is_symlink())
            && fs::canonicalize(part).is_err()
    })
}

/// Resolves `path` through every symlink on its existing components. A path
/// that does not exist yet is its nearest existing ancestor, resolved, plus
/// the components below it; a `..` below that ancestor and a dangling link
/// cannot be judged, so they are errors.
fn resolve(path: &Path) -> io::Result<PathBuf> {
    let mut tail = Vec::new();
    let mut head = path;
    loop {
        let probe = if head.as_os_str().is_empty() {
            Path::new(".")
        } else {
            head
        };
        match fs::canonicalize(probe) {
            Ok(base) => return Ok(tail.iter().rev().fold(base, |acc, name| acc.join(name))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if fs::symlink_metadata(probe).is_ok() {
                    return Err(error);
                }
                let (Some(name), Some(parent)) = (head.file_name(), head.parent()) else {
                    return Err(error);
                };
                tail.push(name);
                head = parent;
            }
            Err(error) => return Err(error),
        }
    }
}

fn collect_md_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_md_files(&path, out);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod resolve_tests;
#[cfg(test)]
mod tests;
