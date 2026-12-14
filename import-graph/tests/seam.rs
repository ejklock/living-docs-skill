//! The seam between the core and the `ael-ast` crate holds in the manifests
//! and the lock file of the workspace.

use std::fs;
use std::path::PathBuf;

fn workspace_file(relative: &str) -> String {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .expect("the adapter sits in the workspace");
    fs::read_to_string(root.join(relative)).expect("read a workspace file")
}

#[test]
fn seam_core_manifest_names_no_dependency_on_ael_ast() {
    let manifest = workspace_file("living-docs-core/Cargo.toml");
    assert!(
        !manifest.contains("ael-ast"),
        "living-docs-core names ael-ast"
    );
}

#[test]
fn seam_adapter_manifest_pins_ael_ast_exactly() {
    let manifest = workspace_file("import-graph/Cargo.toml");
    let requirements: Vec<&str> = manifest
        .lines()
        .filter_map(|line| line.trim().strip_prefix("ael-ast"))
        .collect();
    assert_eq!(requirements, vec![" = \"=0.3.0-alpha.0\""]);
}

#[test]
fn seam_lock_file_holds_one_version_of_ael_ast() {
    let lock = workspace_file("Cargo.lock");
    let lines: Vec<&str> = lock.lines().collect();
    let versions: Vec<&str> = lines
        .windows(2)
        .filter(|pair| pair[0] == "name = \"ael-ast\"")
        .map(|pair| pair[1])
        .collect();
    assert_eq!(versions, vec!["version = \"0.3.0-alpha.0\""]);
}
