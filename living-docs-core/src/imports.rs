//! The port that answers a repository's file-to-file import graph.
//!
//! An adapter reads the production code under a repository root and reports
//! which files it read and which file imports which. The core only declares
//! the question and the shape of the answer; it parses no code itself.

use std::path::Path;

/// One import between two files of a repository: the file `from` imports the
/// file `to`. Both are repository-relative paths with `/` separators.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImportEdge {
    /// The importing file.
    pub from: String,
    /// The imported file, after following any re-export to the file that
    /// defines the name as well as the file that re-exports it.
    pub to: String,
}

/// What an adapter read of a repository: the production files it understood
/// and the imports between them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportScan {
    /// Every production file the adapter read, repository-relative with `/`
    /// separators, sorted and without duplicates, whether or not it imports
    /// or is imported.
    pub files: Vec<String>,
    /// Every import between two distinct files of `files`, sorted and without
    /// duplicates or self-edges.
    pub edges: Vec<ImportEdge>,
}

/// Answers the files and the import edges of the production code of a
/// repository.
pub trait ImportGraph {
    /// Reads the production code under `repo_root` once and answers its files
    /// and the imports between them.
    ///
    /// Test code is left out of both lists, and so is any import of a package
    /// outside the repository. Two calls over an unchanged tree give the same
    /// answer.
    ///
    /// # Arguments
    /// * `repo_root` - The root directory of the repository to read.
    ///
    /// # Returns
    /// The files and sorted edges; both empty when the root holds no file the
    /// adapter understands.
    fn scan(&self, repo_root: &Path) -> ImportScan;

    /// Every import between two distinct files of the production code under
    /// `repo_root`: the edges of [`ImportGraph::scan`].
    ///
    /// # Arguments
    /// * `repo_root` - The root directory of the repository to read.
    ///
    /// # Returns
    /// The sorted, duplicate-free import edges.
    fn edges(&self, repo_root: &Path) -> Vec<ImportEdge> {
        self.scan(repo_root).edges
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(ImportScan);

    impl ImportGraph for Fixed {
        fn scan(&self, _repo_root: &Path) -> ImportScan {
            self.0.clone()
        }
    }

    fn scan_of(files: &[&str], edges: Vec<ImportEdge>) -> ImportScan {
        ImportScan {
            files: files.iter().map(|file| (*file).to_owned()).collect(),
            edges,
        }
    }

    fn edge(from: &str, to: &str) -> ImportEdge {
        ImportEdge {
            from: from.to_owned(),
            to: to.to_owned(),
        }
    }

    /// Proves: a front holds the port as a trait object and reads the edges.
    #[test]
    fn imports_port_is_usable_as_a_trait_object() {
        let scan = scan_of(&["a.rs", "b.rs"], vec![edge("a.rs", "b.rs")]);
        let port: Box<dyn ImportGraph> = Box::new(Fixed(scan.clone()));
        assert_eq!(port.scan(Path::new(".")), scan);
    }

    /// Proves: the edges of a port are the edges of its scan, and a file with
    /// no edge stays in the scan only.
    #[test]
    fn imports_edges_are_the_edges_of_the_scan() {
        let scan = scan_of(&["a.rs", "b.rs", "c.rs"], vec![edge("a.rs", "b.rs")]);
        let port = Fixed(scan);
        assert_eq!(port.edges(Path::new(".")), vec![edge("a.rs", "b.rs")]);
        assert_eq!(port.scan(Path::new(".")).files.len(), 3);
    }

    /// Proves: edges order by importing file, then by imported file.
    #[test]
    fn imports_edges_order_by_from_then_to() {
        let mut edges = vec![
            edge("b.rs", "a.rs"),
            edge("a.rs", "c.rs"),
            edge("a.rs", "b.rs"),
        ];
        edges.sort();
        assert_eq!(
            edges,
            vec![
                edge("a.rs", "b.rs"),
                edge("a.rs", "c.rs"),
                edge("b.rs", "a.rs")
            ]
        );
    }
}
