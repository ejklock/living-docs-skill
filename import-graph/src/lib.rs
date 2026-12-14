//! `ImportGraph` adapter over the `ael-ast` crate: reads a repository's
//! production code and answers its sorted files and file-to-file import edges.

use std::collections::BTreeSet;
use std::path::Path;

use ael_ast::{classify_repo_path, RepoFileKind, SymbolIndex};
use living_docs_core::imports::{ImportEdge, ImportGraph, ImportScan};

/// Reads import edges with the `ael-ast` crate.
#[derive(Debug, Default, Clone, Copy)]
pub struct AelImportGraph;

/// Whether `path`, repository-relative with `/` separators, is test code: a
/// file the crate classifies as a test, one whose stem is `test` or `tests`,
/// or one whose stem ends in `_tests`. A stem that merely ends in the letters
/// `tests`, such as `contests`, is production code.
fn is_test_code(path: &str) -> bool {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    matches!(classify_repo_path(path), RepoFileKind::Test(_))
        || matches!(stem, "test" | "tests")
        || stem.ends_with("_tests")
}

impl ImportGraph for AelImportGraph {
    /// Builds the crate's symbol index of `repo_root` once, lists every
    /// production file it parsed, and pairs each with each other production
    /// file it imports, directly or through a re-export.
    ///
    /// # Arguments
    /// * `repo_root` - The root directory of the repository to read.
    ///
    /// # Returns
    /// The sorted production files and the sorted, duplicate-free edges
    /// between two distinct ones.
    fn scan(&self, repo_root: &Path) -> ImportScan {
        let index = SymbolIndex::build(repo_root, &[]);
        let mut files = BTreeSet::new();
        let mut edges = BTreeSet::new();
        for file in index.parsed_files().filter(|file| !is_test_code(file)) {
            files.insert(file.to_owned());
            for span in index.file_imports(file) {
                for target in index.resolve_import(span).files {
                    if target.file != file && !is_test_code(&target.file) {
                        edges.insert(ImportEdge {
                            from: file.to_owned(),
                            to: target.file,
                        });
                    }
                }
            }
        }
        ImportScan {
            files: files.into_iter().collect(),
            edges: edges.into_iter().collect(),
        }
    }
}
