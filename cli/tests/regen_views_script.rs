//! The regeneration runner: it reruns each stamped region's command and
//! splices the output, and with `--check` reports a region that would change
//! without touching the bundle.
mod common;
use common::regen_views::{
    repository, run_script, stale_repository, text, view_text, Start, GRAPH_COMMAND, VIEW, ZEROS,
};
use common::{living_docs, Scratch};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{collections::BTreeMap, fs};

fn runner(bundle: &Path, args: &[&str]) -> Output {
    let start = Start {
        cwd: bundle.parent().unwrap(),
        docs: bundle.as_os_str(),
        binary: Some(env!("CARGO_BIN_EXE_living-docs").as_ref()),
        path_first: None,
    };
    run_script(&start, args)
}

fn tree(bundle: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![bundle.parent().unwrap().to_path_buf()];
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

fn stale_view_count(bundle: &Path) -> usize {
    let output = living_docs()
        .args(["check", "--json", "--"])
        .arg(bundle)
        .output()
        .unwrap();
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    let advisories = json["advisories"].as_array().into_iter().flatten();
    advisories.filter(|a| a["kind"] == "stale-view").count()
}

#[test]
fn the_runner_regenerates_a_stale_region_and_check_finds_it_fresh() {
    let bundle = stale_repository("regenerates", GRAPH_COMMAND);
    let before = fs::read(bundle.join(VIEW)).unwrap();
    assert_eq!(stale_view_count(&bundle), 1);
    let output = runner(&bundle, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let after = fs::read_to_string(bundle.join(VIEW)).unwrap();
    assert_ne!(after.as_bytes(), before.as_slice());
    assert!(after.contains("graph TD\n a---b\n"), "{after}");
    assert!(!after.contains("older"), "{after}");
    assert_eq!(stale_view_count(&bundle), 0);
}

#[test]
fn check_fails_naming_a_view_that_would_change_and_leaves_the_bundle_untouched() {
    let bundle = stale_repository("check-stale", GRAPH_COMMAND);
    let before = tree(&bundle);
    let output = runner(&bundle, &["--check"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(text(&output).contains(VIEW), "{}", text(&output));
    assert_eq!(tree(&bundle), before);
}

#[test]
fn check_passes_when_no_region_would_change() {
    let bundle = stale_repository("check-fresh", GRAPH_COMMAND);
    assert_eq!(runner(&bundle, &[]).status.code(), Some(0));
    let output = runner(&bundle, &["--check"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
}

#[test]
fn a_failing_command_fails_the_runner_naming_the_view() {
    let bundle = stale_repository("failing", "echo partial; exit 3");
    let before = fs::read(bundle.join(VIEW)).unwrap();
    let output = runner(&bundle, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(text(&output).contains(VIEW), "{}", text(&output));
    assert_eq!(fs::read(bundle.join(VIEW)).unwrap(), before);
}

#[test]
fn an_unstamped_region_is_reported_as_skipped() {
    let bundle = repository("unstamped", &view_text("make graph", ""));
    let output = runner(&bundle, &["--check"]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let said = text(&output);
    assert!(said.contains("skipped") && said.contains(VIEW), "{said}");
}

/// Runs the script from `cwd` under a five second bound, with `docs` as the bundle.
fn bounded_runner(cwd: &Path, docs: &str, args: &[&str]) -> Output {
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills/living-docs/scripts/regen-views.sh");
    let tmp = Scratch::new("living-docs-regen-views-tmp");
    Command::new("timeout")
        .args(["5", "bash"])
        .arg(script)
        .args(args)
        .args(["--docs-dir", docs])
        .env("LIVING_DOCS_BIN", env!("CARGO_BIN_EXE_living-docs"))
        .env("TMPDIR", tmp.root())
        .current_dir(cwd)
        .output()
        .unwrap()
}

#[test]
fn a_run_from_a_subdirectory_with_a_relative_bundle_ends_with_a_usage_error() {
    let bundle = stale_repository("subdirectory", GRAPH_COMMAND);
    let sub = bundle.parent().unwrap().join("sub");
    fs::create_dir_all(&sub).unwrap();
    let output = bounded_runner(&sub, "docs", &["--check"]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
}

#[test]
fn a_missing_bundle_ends_with_a_usage_error() {
    let bundle = stale_repository("missing-bundle", GRAPH_COMMAND);
    let output = bounded_runner(bundle.parent().unwrap(), "nope", &[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
}

#[test]
fn check_runs_the_command_in_the_scratch_copy_so_its_side_effect_never_lands_in_the_repository() {
    let command = format!("touch SIDE_EFFECT; {GRAPH_COMMAND}");
    let bundle = stale_repository("side-effect", &command);
    let before = tree(&bundle);
    let output = runner(&bundle, &["--check"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(!bundle.parent().unwrap().join("SIDE_EFFECT").exists());
    assert_eq!(tree(&bundle), before);
}

#[test]
fn a_failing_first_pipeline_stage_fails_the_runner_naming_the_view() {
    let command = format!("false | {GRAPH_COMMAND}");
    let bundle = stale_repository("pipefail", &command);
    let before = fs::read(bundle.join(VIEW)).unwrap();
    let output = runner(&bundle, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(text(&output).contains(VIEW), "{}", text(&output));
    assert_eq!(fs::read(bundle.join(VIEW)).unwrap(), before);
}

#[test]
fn a_marker_inside_a_fenced_prose_example_is_not_a_second_region() {
    let example = "Prose.\n\n```\n<!-- generated by: example -->\n```\n";
    let stamp = format!(" | inputs: Cargo.toml | sha256: {ZEROS}");
    let view = view_text(GRAPH_COMMAND, &stamp).replacen("Prose.\n", example, 1);
    let bundle = repository("fenced", &view);
    let output = runner(&bundle, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let after = fs::read_to_string(bundle.join(VIEW)).unwrap();
    assert!(after.contains("graph TD\n a---b\n"), "{after}");
    assert!(after.contains("<!-- generated by: example -->"), "{after}");
}

#[test]
fn a_view_file_named_outside_the_slug_form_fails_the_runner_naming_the_file() {
    let stamp = format!(" | inputs: Cargo.toml | sha256: {ZEROS}");
    let bundle = repository("hand-named", &view_text(GRAPH_COMMAND, &stamp));
    fs::rename(bundle.join(VIEW), bundle.join("architecture/My Crates.md")).unwrap();
    let before = tree(&bundle);
    let output = runner(&bundle, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(text(&output).contains("My Crates.md"), "{}", text(&output));
    assert_eq!(tree(&bundle), before);
}
