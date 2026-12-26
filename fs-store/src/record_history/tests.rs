use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const RECORD: &str = "docs/record.md";

struct Repository(PathBuf);

impl Repository {
    fn new(label: &str) -> Self {
        let clock = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let name = format!("record-history-{label}-{}", clock.as_nanos());
        let root = std::env::temp_dir().join(name);
        fs::create_dir_all(root.join("docs")).unwrap();
        let repository = Self(root);
        repository.git(&["init", "-q", "-b", "main"]);
        repository
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.0)
            .args(["-c", "user.name=t", "-c", "user.email=t@t.t"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn commit(&self, text: impl AsRef<[u8]>) -> String {
        fs::write(self.0.join(RECORD), text).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", "edit"]);
        self.git(&["rev-parse", "HEAD"]).trim().to_owned()
    }

    fn first_naming(&self, cited: &str) -> Option<EntryCommit> {
        RecordHistory::read(&self.0, Path::new(RECORD))?.first_naming(cited)
    }

    /// What git's own content search answers for `cited`: the oldest commit
    /// it lists.
    fn searched_by_git(&self, cited: &str) -> Option<EntryCommit> {
        let search = format!("-S{cited}");
        let listing = self.git(&["log", "--no-follow", "--format=%H", &search, "--", RECORD]);
        let oldest = listing.lines().last().map(str::to_owned);
        Some(oldest.map_or(EntryCommit::NotYet, EntryCommit::At))
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn at(commit: String) -> Option<EntryCommit> {
    Some(EntryCommit::At(commit))
}

#[test]
fn a_string_is_dated_by_the_first_commit_that_holds_it() {
    let repository = Repository::new("first");
    let first = repository.commit("See src/a.rs.\n");
    let second = repository.commit("See src/a.rs.\nAnd src/b.rs.\n");
    repository.commit("Now src/b.rs and src/a.rs on one line.\n");
    assert_eq!(repository.first_naming("src/a.rs"), at(first));
    assert_eq!(repository.first_naming("src/b.rs"), at(second));
}

#[test]
fn a_string_removed_and_written_again_is_dated_by_its_first_entry() {
    let repository = Repository::new("again");
    let first = repository.commit("See src/a.rs.\n");
    repository.commit("Nothing.\n");
    repository.commit("See src/a.rs again.\n");
    assert_eq!(repository.first_naming("src/a.rs"), at(first));
}

#[test]
fn a_string_no_commit_holds_is_not_yet_named() {
    let repository = Repository::new("not-yet");
    repository.commit("Nothing.\n");
    assert_eq!(
        repository.first_naming("src/a.rs"),
        Some(EntryCommit::NotYet)
    );
}

#[test]
fn a_record_never_committed_has_no_answer() {
    let repository = Repository::new("uncommitted");
    repository.git(&["commit", "-q", "--allow-empty", "-m", "start"]);
    assert_eq!(repository.first_naming("src/a.rs"), None);
}

#[test]
fn a_directory_that_is_no_repository_has_no_history() {
    let repository = Repository::new("no-repository");
    fs::remove_dir_all(repository.0.join(".git")).unwrap();
    fs::create_dir_all(repository.0.join(".git")).unwrap();
    assert!(RecordHistory::read(&repository.0, Path::new(RECORD)).is_none());
}

#[test]
fn a_line_that_looks_like_a_patch_header_still_counts() {
    let repository = Repository::new("headers");
    repository.commit("start\n");
    let added = repository.commit("start\n++ src/a.rs\n-- src/b.rs\n@@ src/c.rs\ndiff src/d.rs\n");
    for cited in ["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"] {
        assert_eq!(repository.first_naming(cited), at(added.clone()), "{cited}");
    }
}

#[test]
fn the_patch_header_never_counts_as_the_record_naming_its_own_path() {
    let repository = Repository::new("own-path");
    repository.commit("Nothing.\n");
    assert_eq!(repository.first_naming(RECORD), Some(EntryCommit::NotYet));
}

/// Commits versions that add, move, repeat, drop and merge three strings.
fn varied(repository: &Repository) {
    repository.commit("start\n");
    repository.commit("a src/a.rs\r\nstart\n");
    repository.commit("start\na src/a.rs\r\nno newline src/abc.rs/x");
    repository.commit("start\nsrc/a.rs src/a.rs\nsrc/b.rs\n");
    repository.git(&["switch", "-q", "-c", "side"]);
    repository.commit("side src/c.rs\nstart\nsrc/a.rs src/a.rs\nsrc/b.rs\n");
    repository.git(&["switch", "-q", "main"]);
    repository.commit("start\nsrc/a.rs src/a.rs\nsrc/b.rs\nmain src/d.rs\n");
    repository.git(&["merge", "-q", "--no-edit", "side"]);
    repository.commit(b"\0 nul \xff src/e.rs\nstart\n");
    repository.commit("start\n");
}

fn assert_answers_as_git(repository: &Repository) {
    let cited = [
        "src/a.rs",
        "src/a",
        "src/b.rs",
        "src/c.rs",
        "src/d.rs",
        "src/e.rs",
        "src/abc.rs/x",
        "src/",
        "src/none.rs",
        RECORD,
    ];
    for cited in cited {
        let expected = repository.searched_by_git(cited);
        assert_eq!(repository.first_naming(cited), expected, "{cited}");
    }
}

#[test]
fn every_answer_equals_the_one_of_gits_own_content_search() {
    let repository = Repository::new("oracle");
    varied(&repository);
    assert_answers_as_git(&repository);
}

#[test]
fn the_users_diff_settings_change_no_answer() {
    let repository = Repository::new("settings");
    varied(&repository);
    for (key, value) in [
        ("color.ui", "always"),
        ("diff.external", "false"),
        ("diff.noprefix", "true"),
        ("diff.interHunkContext", "50"),
        ("log.showSignature", "true"),
        ("log.follow", "true"),
    ] {
        repository.git(&["config", key, value]);
    }
    fs::write(repository.0.join(".git/info/attributes"), "*.md -diff\n").unwrap();
    assert_answers_as_git(&repository);
}
