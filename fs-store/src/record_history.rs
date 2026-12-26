//! The committed versions of one record, read from git in a single pass, and
//! the search for the commit where the record first named a string.

use std::path::Path;
use std::process::Command;

/// Where a record first named a cited string, as
/// [`RecordHistory::first_naming`] finds it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EntryCommit {
    /// The earliest commit of the record whose text holds the string.
    At(String),
    /// The record has commits and none of them holds the string, so the string
    /// entered the record after the last commit.
    NotYet,
}

/// The commits that changed one record, newest first. Reading them once
/// answers every string the record cites, where a search per string walks the
/// repository's history again each time.
#[derive(Debug)]
pub(crate) struct RecordHistory {
    changes: Vec<Change>,
}

/// The lines one commit added to the record and removed from it.
#[derive(Debug, Default)]
struct Change {
    commit: String,
    added: String,
    removed: String,
}

impl RecordHistory {
    /// Reads every commit that changed `relative`, never following a rename.
    /// The flags keep the user's git settings and attributes out of the patch.
    ///
    /// # Arguments
    /// * `root` - The repository root.
    /// * `relative` - The record, as a path from `root`.
    ///
    /// # Returns
    /// The history, empty when the record was never committed, or `None` when
    /// git fails.
    pub(crate) fn read(root: &Path, relative: &Path) -> Option<Self> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["log", "--no-follow", "--no-show-signature"])
            .args(["--format=%x00%H", "--patch", "--unified=0", "--text"])
            .args(["--no-color", "--no-ext-diff", "--no-textconv", "--"])
            .arg(relative)
            .output()
            .ok()?;
        output.status.success().then(|| Self {
            changes: parse(&String::from_utf8_lossy(&output.stdout)),
        })
    }

    /// The earliest commit whose text holds `cited` as a literal substring:
    /// the commit where the record first named it. A longer string that
    /// contains `cited` counts.
    ///
    /// # Arguments
    /// * `cited` - The string to find, which holds no line break.
    ///
    /// # Returns
    /// The entry commit, [`EntryCommit::NotYet`] when the record has a commit
    /// and none holds the string, or `None` when it was never committed.
    pub(crate) fn first_naming(&self, cited: &str) -> Option<EntryCommit> {
        if self.changes.is_empty() {
            return None;
        }
        let entry = self.changes.iter().rfind(|change| change.moves(cited));
        Some(entry.map_or(EntryCommit::NotYet, |change| {
            EntryCommit::At(change.commit.clone())
        }))
    }
}

impl Change {
    /// Whether the commit changed how many times the record holds `cited`,
    /// the test of git's own content search. Lines the commit left alone hold
    /// it equally often on both sides.
    fn moves(&self, cited: &str) -> bool {
        self.added.matches(cited).count() != self.removed.matches(cited).count()
    }
}

/// The changes in the output of `git log` as [`RecordHistory::read`] asks for
/// it. A commit line opens with a NUL, which no patch line does, and a `+` or
/// `-` line is content only below a hunk header, since a file header opens
/// with the same signs.
fn parse(log: &str) -> Vec<Change> {
    let mut changes: Vec<Change> = Vec::new();
    let mut in_hunk = false;
    for line in log.split('\n') {
        if let Some(commit) = line.strip_prefix('\0') {
            in_hunk = false;
            changes.push(Change {
                commit: commit.to_owned(),
                ..Change::default()
            });
            continue;
        }
        let Some(change) = changes.last_mut() else {
            continue;
        };
        match line.as_bytes().first() {
            Some(b'@') => in_hunk = true,
            Some(b'd') => in_hunk = false,
            Some(b'+') if in_hunk => push_line(&mut change.added, line),
            Some(b'-') if in_hunk => push_line(&mut change.removed, line),
            _ => {}
        }
    }
    changes
}

/// Appends the patch line `line` to `side` without its sign.
fn push_line(side: &mut String, line: &str) {
    side.push_str(&line[1..]);
    side.push('\n');
}

#[cfg(test)]
mod tests;
