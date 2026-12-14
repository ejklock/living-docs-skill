//! The binary the regeneration runner hands to a marker command: a path given relative to the
//! directory the runner starts in, a bare name found on `PATH`, and the build the runner chooses
//! when none is given.
mod common;
use common::regen_views::{forwarding_binary, run_script, stale_repository, text, Start, VIEW};
use common::Scratch;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;

/// A command printing, as a one-node graph, the name of the directory holding the binary it was
/// handed, found on `PATH` when the value is a bare name.
const NAMES_BINARY_DIRECTORY: &str =
    r#"printf 'graph TD\n %s\n' "$(basename "$(dirname "$(command -v "$LIVING_DOCS_BIN")")")""#;

/// A scratch git repository whose `target/` is ignored, as in a real project, holding a
/// `living-docs` build under `target/debug`.
fn project(label: &str, command: &str) -> Scratch {
    let bundle = stale_repository(label, command);
    let root = bundle.parent().unwrap();
    fs::write(root.join(".gitignore"), "target/\n").unwrap();
    let init = Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(init.success(), "git init failed");
    forwarding_binary(&root.join("target/debug"));
    bundle
}

fn region(bundle: &Path) -> String {
    fs::read_to_string(bundle.join(VIEW)).unwrap()
}

/// Asserts a normal run regenerates the region to hold `node` and `--check` then passes.
fn assert_regenerates_and_checks(bundle: &Path, start: &Start, node: &str) {
    let output = run_script(start, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", text(&output));
    let after = region(bundle);
    assert!(after.contains(&format!("graph TD\n {node}\n")), "{after}");
    let checked = run_script(start, &["--check"]);
    assert_eq!(checked.status.code(), Some(0), "{}", text(&checked));
}

#[test]
fn a_binary_path_relative_to_the_repository_root_reaches_the_command() {
    let spellings = ["tools/living-docs", "./tools/living-docs"];
    for (index, spelling) in spellings.into_iter().enumerate() {
        let bundle = project(&format!("relative-root-{index}"), NAMES_BINARY_DIRECTORY);
        let root = bundle.parent().unwrap();
        forwarding_binary(&root.join("tools"));
        let start = Start {
            cwd: root,
            docs: bundle.as_os_str(),
            binary: Some(OsStr::new(spelling)),
            path_first: None,
        };
        assert_regenerates_and_checks(&bundle, &start, "tools");
    }
}

#[test]
fn a_binary_path_relative_to_a_subdirectory_reaches_the_command() {
    let bundle = project("relative-subdirectory", NAMES_BINARY_DIRECTORY);
    let root = bundle.parent().unwrap();
    forwarding_binary(&root.join("tools"));
    let sub = root.join("sub");
    fs::create_dir_all(&sub).unwrap();
    let start = Start {
        cwd: &sub,
        docs: OsStr::new("../docs"),
        binary: Some(OsStr::new("../tools/living-docs")),
        path_first: None,
    };
    assert_regenerates_and_checks(&bundle, &start, "tools");
}

#[test]
fn a_bare_binary_name_is_found_on_path() {
    let bundle = project("bare-name", NAMES_BINARY_DIRECTORY);
    let root = bundle.parent().unwrap();
    let on_path = root.join("on-path");
    forwarding_binary(&on_path);
    let start = Start {
        cwd: root,
        docs: bundle.as_os_str(),
        binary: Some(OsStr::new("living-docs")),
        path_first: Some(&on_path),
    };
    assert_regenerates_and_checks(&bundle, &start, "on-path");
}

#[test]
fn the_command_runs_with_the_build_the_runner_chose_when_none_is_given() {
    let bundle = project("chosen-build", NAMES_BINARY_DIRECTORY);
    let start = Start {
        cwd: bundle.parent().unwrap(),
        docs: bundle.as_os_str(),
        binary: None,
        path_first: None,
    };
    assert_regenerates_and_checks(&bundle, &start, "debug");
}

#[test]
fn an_import_graph_marker_with_a_binary_fallback_regenerates_and_checks_unchanged() {
    let command = r#""${LIVING_DOCS_BIN:-living-docs}" read imports src --plain"#;
    let bundle = project("import-graph", command);
    let root = bundle.parent().unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/main.rs"), "mod a;\nfn main() {}\n").unwrap();
    fs::write(root.join("src/a.rs"), "pub fn a() {}\n").unwrap();
    let start = Start {
        cwd: root,
        docs: bundle.as_os_str(),
        binary: None,
        path_first: None,
    };
    assert_regenerates_and_checks(&bundle, &start, " a\n  main");
    let first = region(&bundle);
    let again = run_script(&start, &[]);
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    assert_eq!(region(&bundle), first);
}
