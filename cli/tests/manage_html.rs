//! `manage html` writes the reading site into a directory, touching only the
//! files whose bytes changed and removing only stale files it wrote before.

mod common;

use common::{living_docs, run_new, Scratch};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::SystemTime;

struct Project {
    root: Scratch,
}

impl Project {
    fn new() -> Self {
        let root = Scratch::with_subdir("manage-html", "project");
        let docs = root.join("docs");
        fs::create_dir_all(&docs).unwrap();
        assert!(run_new(&docs, "adr", "Cache Strategy Decision")
            .status
            .success());
        assert!(run_new(&docs, "issue", "Flaky Upload Fix").status.success());
        Self { root }
    }

    fn dir(&self) -> PathBuf {
        self.root.to_path_buf()
    }

    fn docs(&self) -> PathBuf {
        self.dir().join("docs")
    }

    fn config(&self, text: &str) {
        fs::write(self.docs().join("living-docs.json"), text).unwrap();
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

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn tree(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(tree(&path));
        } else {
            let modified = fs::metadata(&path).unwrap().modified().unwrap();
            found.insert(path.clone(), (fs::read(&path).unwrap(), modified));
        }
    }
    found
}

fn counts(output: &Output) -> Value {
    serde_json::from_str(stdout_of(output).trim()).unwrap()
}

#[test]
fn without_configuration_the_site_goes_to_the_html_directory_of_the_bundle() {
    let project = Project::new();

    let output = project.html(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(project.docs().join("html/index.html").is_file());
    assert!(project.docs().join("html/assets/app.js").is_file());
}

#[test]
fn the_configured_directory_replaces_the_default() {
    let project = Project::new();
    project.config(r#"{"html":{"out":"site"}}"#);

    let output = project.html(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(project.docs().join("site/index.html").is_file());
    assert!(!project.docs().join("html").exists());
}

#[test]
fn out_overrides_the_configured_directory() {
    let project = Project::new();
    project.config(r#"{"html":{"out":"site"}}"#);

    let output = project.html(&["--out", "elsewhere"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert!(project.dir().join("elsewhere/index.html").is_file());
    assert!(!project.docs().join("site").exists());
}

#[test]
fn an_invalid_setting_exits_1_naming_the_key_and_writes_nothing() {
    for (config, key) in [
        (r#"{"html":{"out":"../x"}}"#, "html.out"),
        (r#"{"locale":"xx"}"#, "locale"),
    ] {
        let project = Project::new();
        project.config(config);

        let output = project.html(&[]);

        assert_eq!(output.status.code(), Some(1), "{config}");
        assert!(stderr_of(&output).contains(key), "{}", stderr_of(&output));
        assert!(!project.docs().join("html").exists());
        assert!(!project.dir().join("x").exists());
    }
}

#[test]
fn an_out_that_is_a_regular_file_is_refused_and_left_unchanged() {
    let project = Project::new();
    fs::write(project.dir().join("taken"), "mine").unwrap();

    let output = project.html(&["--out", "taken"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(!stderr_of(&output).is_empty());
    assert_eq!(
        fs::read_to_string(project.dir().join("taken")).unwrap(),
        "mine"
    );
}

#[test]
fn a_write_failure_after_the_directory_exists_exits_2_and_leaves_no_partial_file() {
    let project = Project::new();
    fs::create_dir_all(project.dir().join("site/index.html")).unwrap();

    let output = project.html(&["--out", "site"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr_of(&output).contains("index.html"),
        "{}",
        stderr_of(&output)
    );
    let partial = |dir: PathBuf| {
        fs::read_dir(dir)
            .unwrap()
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().ends_with(".part"))
    };
    assert!(!partial(project.dir().join("site")));
    assert!(!partial(project.dir().join("site/assets")));
}

#[test]
fn json_output_reports_the_directory_and_the_four_counts() {
    let project = Project::new();

    let first = counts(&project.html(&["--json", "--out", "site"]));
    let second = counts(&project.html(&["--json", "--out", "site"]));

    assert_eq!(first["out"], "site");
    assert!(first["written"].as_u64().unwrap() > 0, "{first}");
    assert_eq!(first["unchanged"], 0);
    assert_eq!(first["removed"], 0);
    assert_eq!(second["written"], 0, "{second}");
    assert_eq!(second["unchanged"], first["written"]);
}

#[test]
fn plain_output_names_the_directory() {
    let project = Project::new();

    let output = project.html(&["--plain", "--out", "site"]);

    assert_eq!(stdout_of(&output).trim(), "site");
}

#[test]
fn a_second_run_leaves_every_file_and_its_modification_time_unchanged() {
    let project = Project::new();
    project.html(&["--out", "site"]);
    let first = tree(&project.dir().join("site"));

    let output = project.html(&["--out", "site"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr_of(&output));
    assert_eq!(tree(&project.dir().join("site")), first);
}

#[test]
fn a_changed_record_rewrites_only_the_files_whose_bytes_changed() {
    let project = Project::new();
    project.html(&["--out", "site"]);
    let before = tree(&project.dir().join("site"));
    assert!(run_new(&project.docs(), "adr", "Another Decision")
        .status
        .success());

    project.html(&["--out", "site"]);

    let after = tree(&project.dir().join("site"));
    let font = project.dir().join("site/assets/Inter-Regular.woff2");
    assert_eq!(after[&font], before[&font]);
    let page = project.dir().join("site/adr.html");
    assert_ne!(after[&page].0, before[&page].0);
}

#[test]
fn the_bundle_is_never_written_when_the_site_goes_elsewhere() {
    let project = Project::new();
    let before = tree(&project.docs());

    project.html(&["--out", "site"]);

    assert_eq!(tree(&project.docs()), before);
}

#[test]
fn the_single_page_render_and_the_mermaid_download_no_longer_exist() {
    let project = Project::new();

    assert_eq!(project.html(&["--mermaid", "x.js"]).status.code(), Some(2));
    let install = living_docs()
        .args(["manage", "install", "mermaid"])
        .output()
        .unwrap();
    assert_eq!(install.status.code(), Some(2));
    for args in [&["manage", "--help"][..], &["manage", "install", "--help"]] {
        let help = living_docs().args(args).output().unwrap();
        let text = format!("{}{}", stdout_of(&help), stderr_of(&help));
        assert!(!text.contains("mermaid"), "{text}");
    }
}

#[test]
fn manage_help_lists_html_and_the_root_verbs_are_unchanged() {
    let manage = living_docs()
        .args(["manage", "--help", "--plain"])
        .output()
        .unwrap();
    assert!(
        stdout_of(&manage).contains("html"),
        "{}",
        stdout_of(&manage)
    );

    let root = living_docs().args(["--help"]).output().unwrap();
    let doc: Value = serde_json::from_str(&stdout_of(&root)).unwrap();
    let verbs: Vec<&str> = doc["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["name"].as_str())
        .collect();
    assert_eq!(verbs, ["write", "read", "manage", "check", "mcp"]);
}

#[test]
fn only_if_configured_writes_and_prints_nothing_without_an_html_key() {
    let project = Project::new();
    for flag in ["--plain", "--json"] {
        let output = project.html(&["--only-if-configured", flag]);

        assert!(output.status.success(), "{}", stderr_of(&output));
        assert_eq!(stdout_of(&output), "");
        assert_eq!(stderr_of(&output), "");
    }
    assert!(!project.docs().join("html").exists());
}

#[test]
fn only_if_configured_renders_like_manage_html_when_html_is_configured() {
    let project = Project::new();
    project.config(r#"{"html":{"out":"site"}}"#);
    let output = project.html(&["--only-if-configured", "--plain"]);
    assert!(output.status.success(), "{}", stderr_of(&output));
    assert!(stdout_of(&output).trim_end().ends_with("site"));
    assert!(project.docs().join("site/index.html").is_file());
}

#[test]
fn only_if_configured_conflicts_with_out() {
    let output = Project::new().html(&["--only-if-configured", "--out", "x"]);
    assert_eq!(output.status.code(), Some(2));
}
