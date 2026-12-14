//! Fixture repositories for the adapter's tests: each is built in its own
//! scratch directory with its own `git init` and removed on drop.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use import_graph::AelImportGraph;
use living_docs_core::imports::{ImportEdge, ImportGraph};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A scratch directory holding a `repo` fixture, removed on drop.
pub struct Fixture {
    pub base: PathBuf,
    pub root: PathBuf,
}

impl Fixture {
    pub fn empty() -> Self {
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let base = std::env::temp_dir().join(format!("import-graph-{}-{n}", std::process::id()));
        let root = base.join("repo");
        fs::create_dir_all(&root).expect("create the scratch repository");
        Fixture { base, root }
    }

    pub fn plain(files: &[(&str, &str)]) -> Self {
        let fixture = Self::empty();
        for (path, contents) in files {
            fixture.write(path, contents);
        }
        fixture
    }

    pub fn repo(files: &[(&str, &str)]) -> Self {
        let fixture = Self::plain(files);
        fixture.git(&["init", "--quiet"]);
        fixture.git(&["config", "user.name", "Fixture"]);
        fixture.git(&["config", "user.email", "fixture@example.invalid"]);
        fixture.git(&["config", "commit.gpgsign", "false"]);
        fixture.git(&["add", "-A"]);
        fixture.git(&["commit", "--quiet", "-m", "fixture"]);
        fixture
    }

    pub fn write(&self, path: &str, contents: &str) {
        let target = self.root.join(path);
        fs::create_dir_all(target.parent().expect("a file has a parent")).expect("create parent");
        fs::write(target, contents).expect("write the fixture file");
    }

    pub fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }

    pub fn edges(&self) -> Vec<ImportEdge> {
        AelImportGraph.edges(&self.root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

pub fn pairs(list: &[(&str, &str)]) -> Vec<ImportEdge> {
    list.iter()
        .map(|(from, to)| ImportEdge {
            from: (*from).to_owned(),
            to: (*to).to_owned(),
        })
        .collect()
}

pub fn assert_edges(repo: &Fixture, expected: &[(&str, &str)]) {
    assert_eq!(repo.edges(), pairs(expected));
}
