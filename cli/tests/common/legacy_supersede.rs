//! A record that is `Superseded` by another, written by hand the way a bundle
//! written before `write supersede` was removed holds it: the status and both
//! links in the frontmatter, the callout and the index rows from `fmt` and
//! `index`.

use crate::common::living_docs;
use std::fs;
use std::path::{Path, PathBuf};

/// The file of the record a reference such as `adr/0001`, `0001` or
/// `issues/0007` names.
fn record_file(docs: &Path, reference: &str) -> PathBuf {
    let (dir, number) = reference.rsplit_once('/').unwrap_or(("adr", reference));
    let dir = match dir {
        "issue" => "issues",
        other => other,
    };
    let prefix = &number[..4];
    let listing = fs::read_dir(docs.join(dir)).expect("list the type directory");
    listing
        .map(|entry| entry.expect("read entry").path())
        .find(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            name.starts_with(prefix) && name != "index.md"
        })
        .unwrap_or_else(|| panic!("no record {reference}"))
}

/// Sets `key` in the leading frontmatter block: replaces its line or adds one
/// before the closing fence.
fn set_key(text: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let line = format!("{key}: {value}");
    match lines
        .iter()
        .skip(1)
        .position(|l| l.starts_with(&format!("{key}:")))
    {
        Some(at) => lines[at + 1] = line,
        None => {
            let close = lines.iter().skip(1).position(|l| l == "---").unwrap() + 1;
            lines.insert(close, line);
        }
    }
    lines.join("\n") + "\n"
}

/// The `supersedes` value after listing `number`: the number alone, or a
/// flow list when the record already replaces another.
fn supersedes_with(text: &str, number: &str) -> String {
    let current = text
        .lines()
        .find_map(|line| line.strip_prefix("supersedes:"))
        .unwrap_or("")
        .trim()
        .trim_matches(['[', ']']);
    let mut listed: Vec<&str> = current.split(',').map(str::trim).collect();
    listed.retain(|entry| !entry.is_empty());
    if !listed.contains(&number) {
        listed.push(number);
    }
    match listed.as_slice() {
        [only] => (*only).to_owned(),
        many => format!("[{}]", many.join(", ")),
    }
}

fn number_of(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy()[..4].to_owned()
}

fn settle(docs: &Path) {
    for args in [["manage", "fmt", "--plain"], ["manage", "index", "--plain"]] {
        let output = living_docs()
            .args(["--docs-dir", docs.to_str().unwrap()])
            .args(args)
            .output()
            .expect("failed to run living-docs");
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// Marks `old` `Superseded` by `new` and lists `old` in the `supersedes` of
/// `new`, as the removed verb did, then writes the callout and the indexes.
pub fn link_superseded(docs: &Path, old: &str, new: &str) {
    let (old_path, new_path) = (record_file(docs, old), record_file(docs, new));
    let retired = fs::read_to_string(&old_path).unwrap();
    let retired = set_key(&retired, "status", "Superseded");
    let retired = set_key(&retired, "superseded_by", &number_of(&new_path));
    fs::write(&old_path, retired).unwrap();
    let successor = fs::read_to_string(&new_path).unwrap();
    let value = supersedes_with(&successor, &number_of(&old_path));
    let listed = set_key(&successor, "supersedes", &value);
    fs::write(&new_path, listed).unwrap();
    settle(docs);
}
