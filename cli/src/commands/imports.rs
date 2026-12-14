//! `read imports` wrapper: finds the repository root, asks the import-graph
//! adapter for the production files and their imports, and prints the graph of
//! one directory as Mermaid text, or as JSON per the resolved output mode like
//! every data verb: text on a terminal or with `--plain`, JSON when standard
//! output is not a terminal or with `--json`. Nothing is written to disk.

use crate::output::{note, outln, to_json, write_stdout_bytes, OutputMode};
use crate::store::report_failure;
use import_graph::AelImportGraph;
use living_docs_core::commands::imports::ImportsQuery;
use living_docs_core::imports::ImportGraph;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Prints the import graph of `dir` grouped to `depth`; a refused argument is
/// a usage error (exit 2) that prints nothing to standard output.
pub(crate) fn run_imports(
    docs_dir: &Path,
    dir: &str,
    depth: usize,
    mode: OutputMode,
    quiet: bool,
) -> ExitCode {
    let query = match ImportsQuery::new(dir, depth) {
        Ok(query) => query,
        Err(error) => return report_failure(&error.to_string()),
    };
    let root = repository_root(docs_dir);
    if !root.join(query.directory()).is_dir() {
        let message = format!("DIR `{dir}` is not a directory below {}", root.display());
        return report_failure(&message);
    }
    let scan = AelImportGraph.scan(&root);
    let view = query.group(&scan.files, &scan.edges);
    if view.is_empty() {
        let message = format!("living-docs read imports: no file the reader parses under `{dir}`");
        note(quiet, &message);
    }
    if mode.is_json() {
        outln!("{}", to_json(&view));
    } else {
        write_stdout_bytes(view.mermaid().as_bytes());
    }
    ExitCode::SUCCESS
}

/// The repository root: the one the store finds from the bundle, else the one
/// found from the current directory, else the current directory itself.
fn repository_root(docs_dir: &Path) -> PathBuf {
    let current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    fs_store::repository_root_of(docs_dir)
        .or_else(|| fs_store::repository_root_of(&current))
        .unwrap_or(current)
}
