use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

mod common;
use common::Scratch;

const HINT: &str = "living-docs manage install hooks";
const RUNS_CHECK: &str = "#!/bin/sh\nliving-docs check docs\n";

fn isolated<'a>(command: &'a mut Command, home: &Path) -> &'a mut Command {
    command
        .env("HOME", home)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
}

fn temp_dir(label: &str) -> Scratch {
    let dir = Scratch::new(&format!("living-docs-check-hint-{label}"));
    fs::create_dir_all(dir.join("docs")).unwrap();
    fs::write(dir.join("docs/index.md"), "# Documents\n").unwrap();
    dir
}

fn living_docs(cwd: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_living-docs"));
    isolated(&mut command, cwd)
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

fn repo(label: &str) -> Scratch {
    let dir = temp_dir(label);
    let mut command = Command::new("git");
    let status = isolated(&mut command, &dir)
        .current_dir(&dir)
        .args(["init", "-q"])
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

fn write_pre_commit(repo: &Path, body: &str) {
    let path = repo.join(".git/hooks/pre-commit");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, body).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn hint_names_install_hooks_once_when_the_repository_has_no_pre_commit() {
    let dir = repo("none");
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert_eq!(err.matches(HINT).count(), 1, "stderr: {err}");
}

#[test]
fn hint_is_absent_after_install_hooks_arms_the_gate() {
    let dir = repo("installed");
    let install = living_docs(&dir, &["manage", "install", "hooks"]);
    assert!(install.status.success(), "{}", stderr(&install));
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert!(!err.contains(HINT), "stderr: {err}");
}

#[test]
fn hint_is_absent_when_the_default_hooks_directory_runs_check() {
    let dir = repo("default-hook");
    write_pre_commit(&dir, RUNS_CHECK);
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert!(!err.contains(HINT), "stderr: {err}");
}

#[test]
fn hint_appears_when_the_pre_commit_does_not_run_living_docs() {
    let dir = repo("foreign-hook");
    write_pre_commit(&dir, "#!/bin/sh\nexit 0\n");
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert!(err.contains(HINT), "stderr: {err}");
}

#[test]
fn hint_follows_the_repository_holding_the_bundle_not_the_working_directory() {
    let ungated = repo("cwd-ungated");
    let gated = repo("bundle-gated");
    write_pre_commit(&gated, RUNS_CHECK);
    let gated_docs = gated.join("docs");
    let err = stderr(&living_docs(
        &ungated,
        &["check", "--advisories", gated_docs.to_str().unwrap()],
    ));
    assert!(!err.contains(HINT), "stderr: {err}");

    let ungated_docs = ungated.join("docs");
    let err = stderr(&living_docs(
        &gated,
        &["check", "--advisories", ungated_docs.to_str().unwrap()],
    ));
    assert!(err.contains(HINT), "stderr: {err}");
}

#[test]
fn hint_is_absent_when_the_bundle_is_nested_below_the_repository_root() {
    let dir = repo("nested");
    write_pre_commit(&dir, RUNS_CHECK);
    let nested = dir.join("sub/docs");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("index.md"), "# Documents\n").unwrap();
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "sub/docs"]));
    assert!(!err.contains(HINT), "stderr: {err}");
    let err = stderr(&living_docs(
        &dir.join("sub"),
        &["check", "--advisories", "docs"],
    ));
    assert!(!err.contains(HINT), "stderr: {err}");
}

#[test]
fn hint_is_absent_when_a_relative_hooks_path_holds_the_gate() {
    let dir = repo("relative-hooks-path");
    fs::create_dir_all(dir.join(".githooks")).unwrap();
    fs::write(dir.join(".githooks/pre-commit"), RUNS_CHECK).unwrap();
    let mut git = Command::new("git");
    let status = isolated(&mut git, &dir)
        .current_dir(&dir)
        .args(["config", "core.hooksPath", ".githooks"])
        .status()
        .unwrap();
    assert!(status.success());
    let err = stderr(&living_docs(
        &dir.join("docs"),
        &["check", "--advisories", "."],
    ));
    assert!(!err.contains(HINT), "stderr: {err}");
}

#[test]
fn hint_is_absent_outside_a_git_repository() {
    let dir = temp_dir("no-git");
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert!(!err.contains(HINT), "stderr: {err}");
    assert!(!err.to_lowercase().contains("fatal"), "stderr: {err}");
}

#[test]
fn hooks_hint_only_with_advisories() {
    let bare = repo("only-with-advisories");
    let plain = stderr(&living_docs(&bare, &["check", "docs"]));
    assert!(!plain.contains(HINT), "stderr: {plain}");
    let listed = stderr(&living_docs(&bare, &["check", "--advisories", "docs"]));
    assert_eq!(listed.matches(HINT).count(), 1, "stderr: {listed}");

    let armed = repo("only-with-advisories-armed");
    write_pre_commit(&armed, RUNS_CHECK);
    for args in [
        &["check", "docs"][..],
        &["check", "--advisories", "docs"][..],
    ] {
        let err = stderr(&living_docs(&armed, args));
        assert!(!err.contains(HINT), "stderr: {err}");
    }
}

#[test]
fn hooks_hint_only_with_advisories_is_stated_in_the_help() {
    let dir = temp_dir("help");
    let help =
        String::from_utf8_lossy(&living_docs(&dir, &["check", "--help"]).stdout).into_owned();
    assert!(help.contains("arm-the-hooks hint"), "help: {help}");
}

#[test]
fn contract_quiet_silences_the_hint() {
    let dir = repo("quiet");
    let err = stderr(&living_docs(
        &dir,
        &["--quiet", "check", "--advisories", "docs"],
    ));
    assert!(!err.contains(HINT), "stderr: {err}");
}

#[test]
fn contract_passing_bundle_keeps_stdout_and_exit_zero_with_and_without_a_gate() {
    let dir = repo("json-pass");
    let bare = living_docs(&dir, &["check", "--json", "--advisories", "docs"]);
    assert!(stderr(&bare).contains(HINT));
    write_pre_commit(&dir, RUNS_CHECK);
    let armed = living_docs(&dir, &["check", "--json", "--advisories", "docs"]);
    assert!(!stderr(&armed).contains(HINT));
    assert_eq!(bare.stdout, armed.stdout);
    assert_eq!(bare.status.code(), Some(0));
    assert_eq!(armed.status.code(), Some(0));
}

#[test]
fn contract_failing_bundle_keeps_stdout_and_exit_one_with_and_without_a_gate() {
    let dir = repo("json-fail");
    fs::write(dir.join("docs/broken.md"), "no frontmatter here\n").unwrap();
    let bare = living_docs(&dir, &["check", "--json", "--advisories", "docs"]);
    write_pre_commit(&dir, RUNS_CHECK);
    let armed = living_docs(&dir, &["check", "--json", "--advisories", "docs"]);
    assert_eq!(bare.status.code(), Some(1));
    assert_eq!(armed.status.code(), Some(1));
    assert_eq!(bare.stdout, armed.stdout);
}

const STALE_HOOK: &str = ".living-docs/hooks/session-context.sh";
fn installed_repo(label: &str) -> Scratch {
    let dir = repo(label);
    let out = living_docs(&dir, &["manage", "install", "hooks"]);
    assert!(out.status.success());
    dir
}

fn assert_silent(dir: &Path, args: &[&str]) {
    let err = stderr(&living_docs(dir, args));
    assert!(!err.contains(HINT), "stderr: {err}");
}

fn make_stale(repo: &Path, relative: &str) {
    let path = repo.join(relative);
    let body = fs::read_to_string(&path).unwrap();
    fs::write(&path, body + "# edited by an older release\n").unwrap();
}

#[test]
fn installed_hook_matching_the_embedded_copy_prints_no_note() {
    let dir = installed_repo("hook-identical");
    assert_silent(&dir, &["check", "--advisories", "docs"]);
}

#[test]
fn installed_hook_that_differs_prints_one_note_naming_the_file() {
    let dir = installed_repo("hook-stale");
    make_stale(&dir, STALE_HOOK);
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert_eq!(err.matches(HINT).count(), 1, "stderr: {err}");
    assert!(err.contains("session-context.sh"), "stderr: {err}");
}

#[test]
fn installed_hook_that_differs_prints_nothing_without_advisories() {
    let dir = installed_repo("hook-stale-plain");
    make_stale(&dir, STALE_HOOK);
    assert_silent(&dir, &["check", "docs"]);
}

#[test]
fn installed_hook_note_keeps_the_json_report_and_exit_code() {
    let dir = installed_repo("hook-json");
    let args = ["check", "--json", "--advisories", "docs"];
    let fresh = living_docs(&dir, &args);
    make_stale(&dir, STALE_HOOK);
    let stale = living_docs(&dir, &args);
    assert!(stderr(&stale).contains(HINT));
    assert_eq!(fresh.stdout, stale.stdout);
    assert_eq!(fresh.status.code(), stale.status.code());
}

#[test]
fn installed_hook_note_is_silenced_by_quiet() {
    let dir = installed_repo("hook-quiet");
    make_stale(&dir, STALE_HOOK);
    assert_silent(&dir, &["--quiet", "check", "--advisories", "docs"]);
}

#[test]
fn installed_hook_note_covers_the_pre_commit_copy() {
    let dir = installed_repo("hook-pre-commit");
    make_stale(&dir, ".githooks/pre-commit");
    let err = stderr(&living_docs(&dir, &["check", "--advisories", "docs"]));
    assert_eq!(err.matches(HINT).count(), 1, "stderr: {err}");
    assert!(err.contains(".githooks/pre-commit"), "stderr: {err}");
}

#[test]
fn installed_hook_note_skips_a_hand_written_pre_commit() {
    let dir = installed_repo("hook-foreign-pre-commit");
    fs::write(dir.join(".githooks/pre-commit"), RUNS_CHECK).unwrap();
    assert_silent(&dir, &["check", "--advisories", "docs"]);
}

#[test]
fn installed_hook_absent_when_no_hooks_are_installed_or_outside_git() {
    let dir = repo("hook-none");
    write_pre_commit(&dir, RUNS_CHECK);
    assert_silent(&dir, &["check", "--advisories", "docs"]);
    let outside = temp_dir("hook-no-git");
    fs::create_dir_all(outside.join(".living-docs/hooks")).unwrap();
    fs::write(outside.join(STALE_HOOK), "#!/bin/sh\n").unwrap();
    assert_silent(&outside, &["check", "--advisories", "docs"]);
}
