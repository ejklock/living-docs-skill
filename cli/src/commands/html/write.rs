//! Writing a rendered site into a directory: per-file writes only when the
//! bytes differ, and a manifest that lets the next run remove exactly the
//! files this verb wrote and the site no longer holds.

use living_docs_core::html::site::Site;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path};

const MANIFEST: &str = ".living-docs-site";

/// What one run did to the directory.
pub(super) struct Counts {
    pub(super) written: usize,
    pub(super) unchanged: usize,
    pub(super) removed: usize,
}

/// Writes every file of `site` under `dir` whose bytes differ from the disk,
/// removes the files the previous manifest listed that `site` no longer
/// holds, then rewrites the manifest.
pub(super) fn publish(dir: &Path, site: &Site) -> Result<Counts, String> {
    refuse_symlinked_subdirs(dir, site)?;
    fs::create_dir_all(dir).map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    let previous = fs::read_to_string(dir.join(MANIFEST)).unwrap_or_default();
    let mut counts = Counts {
        written: 0,
        unchanged: 0,
        removed: 0,
    };
    let mut names = BTreeSet::new();
    for (path, bytes) in &site.files {
        if write_if_changed(&dir.join(path), bytes)? {
            counts.written += 1;
        } else {
            counts.unchanged += 1;
        }
        names.insert(slash_path(path));
    }
    counts.removed = previous
        .lines()
        .filter(|entry| *entry != MANIFEST && !names.contains(*entry))
        .filter(|entry| remove_listed(dir, entry))
        .count();
    let manifest: String = names.iter().map(|name| format!("{name}\n")).collect();
    write_if_changed(&dir.join(MANIFEST), manifest.as_bytes())?;
    Ok(counts)
}

fn is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Refuses `dir` when it, or any directory between `root` (exclusive, which
/// may be a link the person chose) and it, is a symlink, so a bundle cannot
/// send the site elsewhere by committing a component of the configured or
/// default directory as a link.
pub(super) fn refuse_symlinked_dir(root: &Path, dir: &Path) -> Result<(), String> {
    let below = dir.strip_prefix(root).unwrap_or(dir);
    let mut current = root.to_path_buf();
    for part in below.components() {
        current.push(part);
        if is_symlink(&current) {
            return Err(format!(
                "{} is a symlink; refusing to write",
                current.display()
            ));
        }
    }
    Ok(())
}

/// Refuses to write when any existing directory between `dir` and a site
/// file is a symlink, before anything is written.
fn refuse_symlinked_subdirs(dir: &Path, site: &Site) -> Result<(), String> {
    let parents: BTreeSet<_> = site
        .files
        .keys()
        .flat_map(|path| path.ancestors().skip(1))
        .filter(|ancestor| !ancestor.as_os_str().is_empty())
        .collect();
    match parents
        .into_iter()
        .find(|parent| is_symlink(&dir.join(parent)))
    {
        Some(parent) => Err(format!(
            "{} is a symlink; refusing to write",
            dir.join(parent).display()
        )),
        None => Ok(()),
    }
}

fn slash_path(path: &Path) -> String {
    let parts: Vec<_> = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    parts.join("/")
}

/// Removes the regular file a manifest `entry` names below `dir`. An entry
/// that is not a plain relative path, or whose file, or any directory above
/// it, is a symlink or not what it should be, is skipped and never followed.
fn remove_listed(dir: &Path, entry: &str) -> bool {
    let relative = Path::new(entry);
    let plain = relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !plain || entry.is_empty() {
        return false;
    }
    let mut current = dir.to_path_buf();
    let mut parts = relative.components().peekable();
    while let Some(part) = parts.next() {
        current.push(part);
        let Ok(meta) = fs::symlink_metadata(&current) else {
            return false;
        };
        let expected = if parts.peek().is_some() {
            meta.file_type().is_dir()
        } else {
            meta.file_type().is_file()
        };
        if !expected {
            return false;
        }
    }
    fs::remove_file(&current).is_ok()
}

/// Writes `bytes` to `dest` unless the file already holds them; true when it
/// wrote.
fn write_if_changed(dest: &Path, bytes: &[u8]) -> Result<bool, String> {
    if fs::read(dest).is_ok_and(|existing| existing == bytes) {
        return Ok(false);
    }
    replace_atomically(dest, bytes)?;
    Ok(true)
}

/// Writes `bytes` to a temporary file beside `dest` and renames it over
/// `dest`; the temporary file is removed on any failure.
fn replace_atomically(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = match dest.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    fs::create_dir_all(dir).map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    let name = dest
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let partial = dir.join(format!(".{name}.{}.part", std::process::id()));
    let result = fs::write(&partial, bytes).and_then(|()| fs::rename(&partial, dest));
    if let Err(error) = result {
        let _ = fs::remove_file(&partial);
        return Err(format!("cannot write {}: {error}", dest.display()));
    }
    Ok(())
}
