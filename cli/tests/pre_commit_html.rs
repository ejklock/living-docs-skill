//! The distributed pre-commit hook regenerates and stages the reading site
//! when the bundle's settings configure `html`, and does nothing otherwise.
//! Drives the real `skills/living-docs/hooks/pre-commit` script through `git commit`.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod common;
use common::write;

fn hook_source() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .join("skills/living-docs/hooks/pre-commit")
}

/// Runs `git` seeing only the scratch repo: no inherited environment and no
/// system or user configuration, plus `vars`.
fn git_with(repo: &Path, vars: &[(&str, &str)], args: &[&str]) -> Output {
    let bin = PathBuf::from(env!("CARGO_BIN_EXE_living-docs"));
    let path = format!("{}:/usr/bin:/bin", bin.parent().unwrap().display());
    Command::new("git")
        .current_dir(repo)
        .env_clear()
        .env("HOME", repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("PATH", path)
        .env("GIT_AUTHOR_NAME", "T")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "T")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .envs(vars.iter().copied())
        .args(args)
        .output()
        .expect("failed to run git")
}

fn git(repo: &Path, args: &[&str]) -> Output {
    git_with(repo, &[], args)
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A scratch repository with the real hook installed and one committed
/// `README.md`; the guard derefs to the `docs` directory inside it.
fn repo(label: &str) -> common::Scratch {
    let docs = common::temp_bundle("pre-commit-html", label);
    let root = docs.root();
    git(root, &["init", "-q"]);
    let hook = root.join(".git/hooks/pre-commit");
    fs::copy(hook_source(), &hook).expect("the repo ships a pre-commit hook");
    #[cfg(unix)]
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("hook is executable");
    fs::write(root.join("README.md"), "readme\n").unwrap();
    write(&docs, "index.md", "# Docs\n");
    git(root, &["add", "README.md", "docs/index.md"]);
    let first = git(root, &["commit", "-q", "-m", "init"]);
    assert!(first.status.success(), "{}", text(&first));
    docs
}

/// Writes a record that `check` accepts and regenerates the type index.
fn new_adr(docs: &Path, number: &str, slug: &str) {
    let record = format!(
        "---\ntype: ADR\ntitle: {slug}\ndescription: A record with no debt.\nowner: a@b.c\nstatus: Accepted\ntimestamp: 2026-01-01T00:00:00Z\n---\n\n# {number}. {slug}\n\n## Context\n\nc.\n\n## Decision\n\nd.\n\n## Consequences\n\nq.\n"
    );
    let rel = format!("adr/{number}-{}.md", slug.to_lowercase());
    write(docs, &rel, &record);
    common::index_bundle(docs);
}

fn configured_repo(label: &str) -> common::Scratch {
    let docs = repo(label);
    write(&docs, "living-docs.json", "{\"html\":{}}\n");
    new_adr(&docs, "0001", "Cache");
    docs
}

fn append_cache_adr(docs: &Path, suffix: &str) {
    let adr = docs.join("adr/0001-cache.md");
    let body = fs::read_to_string(&adr).unwrap();
    fs::write(&adr, format!("{body}{suffix}")).unwrap();
}

fn commit_with(root: &Path, vars: &[(&str, &str)]) -> Output {
    git(root, &["add", "-A", "docs"]);
    git_with(root, vars, &["commit", "-q", "-m", "docs: records"])
}

fn commit_all(root: &Path) -> Output {
    commit_with(root, &[])
}

fn head_files(root: &Path) -> Vec<String> {
    let shown = git(root, &["show", "--name-only", "--format=", "HEAD"]);
    String::from_utf8_lossy(&shown.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

fn head_has(root: &Path, path: &str) -> bool {
    head_files(root).iter().any(|f| f == path)
}

fn adr_html(docs: &Path) -> String {
    fs::read_to_string(docs.join("html/adr.html")).unwrap()
}

fn assert_no_site_staged(root: &Path) {
    let staged = git(root, &["diff", "--cached", "--name-only"]);
    assert!(!String::from_utf8_lossy(&staged.stdout).contains("docs/html"));
}

fn commit_second_changed_only(docs: &common::Scratch) -> Output {
    let output = commit_with(docs.root(), &[("LIVING_DOCS_CHECK_CHANGED_ONLY", "1")]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(head_has(docs.root(), "docs/html/adr.html"));
    assert!(adr_html(docs).contains("Second"));
    output
}

#[test]
fn a_configured_bundle_commits_the_site_with_the_staged_record() {
    let docs = configured_repo("configured");

    let output = commit_all(docs.root());

    assert!(output.status.success(), "{}", text(&output));
    let files = head_files(docs.root());
    assert!(files.iter().any(|f| f == "docs/html/index.html"));
    assert!(files.iter().any(|f| f == "docs/html/adr.html"));
    assert!(files.iter().any(|f| f == "docs/html/.living-docs-site"));
}

#[test]
fn a_bundle_without_html_settings_commits_no_site() {
    let docs = repo("unconfigured");
    new_adr(&docs, "0001", "Cache");

    let output = commit_all(docs.root());

    assert!(output.status.success(), "{}", text(&output));
    assert!(head_files(docs.root())
        .iter()
        .all(|f| !f.starts_with("docs/html/")));
    assert!(!docs.join("html").exists(), "no site directory expected");
}

#[test]
fn an_unstaged_file_outside_the_bundle_stays_unstaged() {
    let docs = configured_repo("outside");
    fs::write(docs.root().join("README.md"), "edited\n").unwrap();

    let output = commit_all(docs.root());

    assert!(output.status.success(), "{}", text(&output));
    let status = git(docs.root(), &["status", "--porcelain"]);
    assert_eq!(String::from_utf8_lossy(&status.stdout), " M README.md\n");
}

#[test]
fn an_unstaged_record_edit_is_reported_and_the_commit_succeeds() {
    let docs = configured_repo("working-copy");
    assert!(commit_all(docs.root()).status.success());
    new_adr(&docs, "0002", "Second");
    assert!(git(docs.root(), &["add", "docs/adr"]).status.success());
    append_cache_adr(&docs, "\nExtra line.\n");

    let output = git(docs.root(), &["commit", "-q", "-m", "docs: second"]);

    assert!(output.status.success(), "{}", text(&output));
    assert!(stderr_of(&output).contains("follows the working copy"));
}

#[test]
fn a_commit_outside_the_bundle_never_renders_the_site() {
    let docs = configured_repo("skipped");
    fs::write(docs.root().join("README.md"), "edited\n").unwrap();
    git(docs.root(), &["add", "README.md"]);

    let output = git(docs.root(), &["commit", "-q", "-m", "docs: readme"]);

    assert!(output.status.success(), "{}", text(&output));
    assert!(!docs.join("html").exists());
}

#[test]
fn a_commit_that_leaves_every_page_equal_stages_no_site_path() {
    let docs = configured_repo("equal-pages");
    assert!(commit_all(docs.root()).status.success());
    write(&docs, "notes.txt", "not a record\n");

    let output = commit_all(docs.root());

    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(head_files(docs.root()), vec!["docs/notes.txt".to_owned()]);
}

#[test]
fn an_invalid_setting_fails_the_commit_naming_the_key_and_stages_nothing() {
    let docs = repo("invalid");
    write(&docs, "living-docs.json", "{\"html\":{\"out\":\"../x\"}}\n");
    new_adr(&docs, "0001", "Cache");
    let before = git(docs.root(), &["rev-parse", "HEAD"]).stdout;

    let output = commit_all(docs.root());

    assert!(!output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("html.out"), "{}", text(&output));
    assert_no_site_staged(docs.root());
    assert_eq!(git(docs.root(), &["rev-parse", "HEAD"]).stdout, before);
}

#[test]
fn a_failing_check_leaves_no_site_staged() {
    let docs = configured_repo("diagram");
    append_cache_adr(&docs, "\n```mermaid\nnot a diagram ((\n```\n");

    let output = commit_all(docs.root());

    assert!(!output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("invalid mermaid"));
    assert_no_site_staged(docs.root());
    assert!(!docs.join("html").exists());
}

#[test]
fn an_unrenderable_tilde_mermaid_commits_the_page_with_its_source() {
    let docs = configured_repo("tilde-diagram");
    append_cache_adr(&docs, "\n~~~mermaid\nnot a diagram ((\n~~~\n");

    let output = commit_all(docs.root());

    assert!(output.status.success(), "{}", text(&output));
    assert!(head_has(docs.root(), "docs/html/adr.html"));
    let page = adr_html(&docs);
    assert!(page.contains("<pre class=\"diagram-error\">"));
    assert!(page.contains("not a diagram (("));
}

#[test]
fn an_out_of_repo_bundle_commits_without_git_fatal_stderr() {
    let docs = repo("external-bundle");
    let outside = common::Scratch::new("pre-commit-html-outside");
    write(&outside, "index.md", "# External Docs\n");
    fs::write(docs.root().join("README.md"), "edited\n").unwrap();
    git(docs.root(), &["add", "README.md"]);
    let env = [("LIVING_DOCS_BUNDLE", outside.to_str().unwrap())];

    let output = git_with(docs.root(), &env, &["commit", "-q", "-m", "readme"]);

    assert!(output.status.success(), "{}", text(&output));
    let err = stderr_of(&output);
    assert!(!err.contains("outside repository"), "{err}");
    assert!(!err.contains("fatal:"), "{err}");
}

#[test]
fn a_changed_only_commit_without_advisories_refreshes_and_stages_the_site() {
    let docs = configured_repo("changed-clean");
    assert!(commit_all(docs.root()).status.success());
    new_adr(&docs, "0002", "Second");

    let output = commit_second_changed_only(&docs);

    assert!(!text(&output).contains("Living Docs lint"));
}

#[test]
fn a_changed_only_commit_with_an_advisory_prints_and_stages_the_site() {
    let docs = configured_repo("changed-advisory");
    assert!(commit_all(docs.root()).status.success());
    new_adr(&docs, "0002", "Second");
    let adr = docs.join("adr/0002-second.md");
    let body = fs::read_to_string(&adr).unwrap();
    fs::write(&adr, body.replace("owner: a@b.c\n", "")).unwrap();

    let output = commit_second_changed_only(&docs);

    assert!(text(&output).contains("OWNER advisory"));
}
