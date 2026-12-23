//! Fixture repositories, runs and splices shared by the `read imports` tests.

use crate::common::{index_bundle, living_docs, write, Scratch};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

pub type Source = (&'static str, &'static str);

pub const MANIFEST: Source = (
    "Cargo.toml",
    "[package]\nname = \"fx\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
);

pub const FILES: [Source; 14] = [
    MANIFEST,
    ("package.json", "{\"name\": \"fx\"}\n"),
    ("src/lib.rs", "pub mod check;\npub mod facade;\npub mod store;\n"),
    ("src/check.rs", "pub mod path;\nuse crate::store::open;\npub fn run() { open(); }\n#[cfg(test)]\nmod tests;\n"),
    ("src/check/path.rs", "use crate::store::open;\npub fn p() { open(); }\n"),
    ("src/facade.rs", "use crate::store::open;\npub fn f() { open(); }\n"),
    ("src/store.rs", "pub mod engine;\npub use crate::store::engine::open;\n#[cfg(test)]\nmod engine_tests;\n"),
    ("src/store/engine.rs", "pub fn open() {}\n"),
    ("src/check/tests.rs", "use crate::facade::f;\n#[test]\nfn t() { f(); }\n"),
    ("src/store/engine_tests.rs", "use crate::facade::f;\n#[test]\nfn t() { f(); }\n"),
    ("src/tests/it.rs", "use crate::facade::f;\n#[test]\nfn t() { f(); }\n"),
    ("web/a.ts", "import { x } from \"./b\";\nexport const y = x;\n"),
    ("web/b.ts", "export const x = 1;\n"),
    ("assets/logo.txt", "not code\n"),
];

pub const WEB: [Source; 3] = [
    ("package.json", "{\"name\": \"fx\"}\n"),
    FILES[11],
    FILES[12],
];

pub const KEYWORD_MODULE: [Source; 4] = [
    MANIFEST,
    ("src/lib.rs", "pub mod curve;\npub mod interpolate;\n"),
    (
        "src/curve.rs",
        "use crate::interpolate::lerp;\npub fn c() { lerp(); }\n",
    ),
    ("src/interpolate.rs", "pub fn lerp() {}\n"),
];

pub const DEPTH_ONE: &str =
    "graph TD\n  check\n  facade\n  lib\n  store\n  check --> store\n  facade --> store\n";
pub const DEPTH_TWO: &str = "graph TD\n  check\n  check/path\n  facade\n  lib\n  store\n  store/engine\n  check --> store\n  check --> store/engine\n  check/path --> store\n  check/path --> store/engine\n  facade --> store\n  facade --> store/engine\n  store --> store/engine\n";

const VIEW: &str = "---\ntype: Architecture View\ntitle: Modules\ndescription: The modules.\nkind: component\ntimestamp: 2026-11-20T10:00:00Z\n---\n\n# Modules\n\nProse before.\n\n## Drift instrument\n\nDrift caught by: the stamp.\n";
const COMMAND: &str = "living-docs read imports src --plain";

fn git(root: &Path, args: &[&str]) {
    let identity = ["-c", "user.name=t", "-c", "user.email=t@t.t"];
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(identity)
        .args(["-c", "commit.gpgsign=false"])
        .args(["-c", "maintenance.auto=false"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs");
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

/// A committed repository holding `files` and a `docs` bundle.
pub fn repository_of(label: &str, files: &[Source]) -> Scratch {
    let scratch = Scratch::with_subdir(&format!("read-imports-{label}"), "repo");
    let root = scratch.to_path_buf();
    for (path, contents) in files {
        write(&root, path, contents);
    }
    write(&root, "docs/index.md", "# Index\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    scratch
}

/// A committed repository holding [`FILES`].
pub fn repository(label: &str) -> Scratch {
    repository_of(label, &FILES)
}

/// Runs `read imports` with `args` from the directory `cwd`; standard output
/// is a pipe, as in every test.
pub fn imports(cwd: &Path, args: &[&str]) -> Output {
    living_docs()
        .current_dir(cwd)
        .args(["--docs-dir", "docs", "read", "imports"])
        .args(args)
        .output()
        .expect("run living-docs read imports")
}

pub fn text_of(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Every file below `root` with its bytes.
pub fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    found
}

/// Splices `mermaid` into the view `view/modules` of `bundle`.
pub fn splice(bundle: &Path, mermaid: &[u8]) -> Output {
    let mut child = living_docs()
        .args(["--docs-dir", bundle.to_str().unwrap(), "manage", "view"])
        .args(["view/modules", "--splice", "--plain"])
        .args(["--inputs", "src/**/*.rs", "--command", COMMAND])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(mermaid).unwrap();
    child.wait_with_output().unwrap()
}

/// `check --json` over `bundle`.
pub fn check_report(bundle: &Path) -> Value {
    let output = living_docs()
        .args(["check", "--json", "--"])
        .arg(bundle)
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}

/// Adds the empty view `view/modules` to the bundle of `repo`.
pub fn with_view(repo: &Path) -> PathBuf {
    let bundle = repo.join("docs");
    let root_index = "# Index\n\n- [architecture](architecture/index.md)\n";
    write(&bundle, "index.md", root_index);
    write(&bundle, "architecture/modules.md", VIEW);
    index_bundle(&bundle);
    bundle
}
