//! `manage html` records the files it wrote in a manifest and removes only
//! those, and only the stale ones, on a later run; it never writes or removes
//! through a symlink out of its output directory.

mod common;

use common::{living_docs, run_new, Scratch};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::Output;

const MANIFEST: &str = ".living-docs-site";

struct Project {
    root: Scratch,
}

impl Project {
    fn new() -> Self {
        let root = Scratch::with_subdir("manage-html-manifest", "project");
        let docs = root.join("docs");
        fs::create_dir_all(&docs).unwrap();
        assert!(run_new(&docs, "adr", "Cache Strategy Decision")
            .status
            .success());
        Self { root }
    }

    fn dir(&self) -> PathBuf {
        self.root.to_path_buf()
    }

    fn html(&self, args: &[&str]) -> Output {
        living_docs()
            .current_dir(self.dir())
            .args(["--docs-dir", "docs", "manage", "html"])
            .args(args)
            .output()
            .expect("failed to run living-docs manage html")
    }
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn counts(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn the_manifest_lists_the_written_files_sorted_and_slash_separated() {
    let project = Project::new();
    project.html(&["--out", "site"]);

    let manifest = fs::read_to_string(project.dir().join("site").join(MANIFEST)).unwrap();

    let lines: Vec<&str> = manifest.lines().collect();
    assert!(lines.contains(&"index.html") && lines.contains(&"assets/app.js"));
    let mut sorted = lines.clone();
    sorted.sort_unstable();
    assert_eq!(lines, sorted);
}

#[test]
fn a_stale_listed_file_is_removed_and_a_file_a_person_added_survives() {
    let project = Project::new();
    project.html(&["--out", "site"]);
    let site = project.dir().join("site");
    fs::write(site.join("old.html"), "stale").unwrap();
    fs::write(site.join("notes.txt"), "mine").unwrap();
    let manifest = fs::read_to_string(site.join(MANIFEST)).unwrap();
    fs::write(site.join(MANIFEST), format!("{manifest}old.html\n")).unwrap();

    let output = project.html(&["--json", "--out", "site"]);

    assert_eq!(counts(&output)["removed"], 1);
    assert!(!site.join("old.html").exists());
    assert!(site.join("notes.txt").is_file());
}

#[test]
fn unsafe_manifest_entries_are_skipped_and_what_they_point_at_survives() {
    let project = Project::new();
    project.html(&["--out", "site"]);
    let site = project.dir().join("site");
    let outside = project.dir().join("outside.txt");
    fs::write(&outside, "outside").unwrap();
    fs::create_dir_all(site.join("keepdir")).unwrap();
    fs::write(site.join("target.txt"), "target").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(site.join("target.txt"), site.join("link.txt")).unwrap();
    let elsewhere = project.dir().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(elsewhere.join("victim.txt"), "victim").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&elsewhere, site.join("linkdir")).unwrap();
    let entries = format!(
        "../outside.txt\n{}\nkeepdir\nlink.txt\nlinkdir/victim.txt\n",
        outside.display()
    );
    fs::write(site.join(MANIFEST), entries).unwrap();

    let output = project.html(&["--json", "--out", "site"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert_eq!(counts(&output)["removed"], 0);
    assert!(outside.is_file() && site.join("keepdir").is_dir());
    assert!(site.join("target.txt").is_file());
    assert!(elsewhere.join("victim.txt").is_file());
    #[cfg(unix)]
    assert!(site.join("link.txt").is_symlink());
}

#[test]
fn a_directory_without_a_manifest_loses_nothing() {
    let project = Project::new();
    let site = project.dir().join("site");
    fs::create_dir_all(&site).unwrap();
    fs::write(site.join("adr-old.html"), "mine").unwrap();

    let output = project.html(&["--out", "site"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(site.join("adr-old.html").is_file());
}

#[test]
fn a_manifest_listing_itself_is_not_counted_as_removed() {
    let project = Project::new();
    project.html(&["--out", "site"]);
    let site = project.dir().join("site");
    let manifest = fs::read_to_string(site.join(MANIFEST)).unwrap();
    fs::write(site.join(MANIFEST), format!("{manifest}{MANIFEST}\n")).unwrap();

    let output = project.html(&["--json", "--out", "site"]);

    assert_eq!(counts(&output)["removed"], 0);
    assert!(site.join(MANIFEST).is_file());
}

fn empty_dir_in(project: &Project, name: &str) -> PathBuf {
    let dir = project.dir().join(name);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn assert_refused_and_untouched(output: &Output, target: &PathBuf) {
    assert_eq!(output.status.code(), Some(2), "{}", stderr_of(output));
    assert_eq!(fs::read_dir(target).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn a_symlink_anywhere_in_the_default_or_configured_directory_is_refused() {
    let cases = [
        (None, "html"),
        (Some(r#"{"html":{"out":"site"}}"#), "site"),
        (Some(r#"{"html":{"out":"a/b"}}"#), "a"),
        (Some(r#"{"html":{"out":"a/b/c"}}"#), "a/b"),
    ];
    for (config, link) in cases {
        let project = Project::new();
        let target = empty_dir_in(&project, "victim");
        let docs = project.dir().join("docs");
        if let Some(config) = config {
            fs::write(docs.join("living-docs.json"), config).unwrap();
        }
        fs::create_dir_all(docs.join(link).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target, docs.join(link)).unwrap();

        let output = project.html(&[]);

        assert_refused_and_untouched(&output, &target);
        let (stderr, named) = (stderr_of(&output), format!("docs/{link} is a symlink"));
        assert!(stderr.contains(&named), "{stderr}");
    }
}

#[test]
fn a_configured_directory_of_real_nested_directories_is_written() {
    let project = Project::new();
    fs::write(
        project.dir().join("docs/living-docs.json"),
        r#"{"html":{"out":"a/b"}}"#,
    )
    .unwrap();

    let output = project.html(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(project.dir().join("docs/a/b/index.html").is_file());
}

#[cfg(unix)]
#[test]
fn a_symlinked_subdirectory_is_refused_before_anything_is_written() {
    for out in [None, Some("site")] {
        let project = Project::new();
        let target = empty_dir_in(&project, "victim");
        let base = project.dir().join(out.unwrap_or("docs/html"));
        fs::create_dir_all(&base).unwrap();
        std::os::unix::fs::symlink(&target, base.join("assets")).unwrap();
        let args: Vec<&str> = out.map_or(vec![], |dir| vec!["--out", dir]);

        let output = project.html(&args);

        assert_refused_and_untouched(&output, &target);
        assert!(
            stderr_of(&output).contains("assets"),
            "{}",
            stderr_of(&output)
        );
        assert!(!base.join(MANIFEST).exists());
        assert!(!base.join("index.html").exists());
    }
}

#[cfg(unix)]
#[test]
fn an_explicit_out_that_is_a_symlink_to_a_directory_is_allowed() {
    let project = Project::new();
    let target = empty_dir_in(&project, "victim");
    std::os::unix::fs::symlink(&target, project.dir().join("link")).unwrap();

    let output = project.html(&["--out", "link"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(target.join("index.html").is_file());
}
