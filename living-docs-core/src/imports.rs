//! The port that answers a repository's file-to-file import graph.
//!
//! An adapter reads the production code under a repository root and reports
//! which file imports which. The core only declares the question and the shape
//! of the answer; it parses no code itself.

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

/// Answers the import edges of the production code of a repository.
pub trait ImportGraph {
    /// Every import between two distinct files of the production code under
    /// `repo_root`.
    ///
    /// The list is sorted, holds no duplicate and no edge from a file to
    /// itself, and leaves out test code and any import of a package outside
    /// the repository. Two calls over an unchanged tree give the same list.
    ///
    /// # Arguments
    /// * `repo_root` - The root directory of the repository to read.
    ///
    /// # Returns
    /// The sorted import edges; empty when the root holds no file the adapter
    /// understands.
    fn edges(&self, repo_root: &Path) -> Vec<ImportEdge>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(Vec<ImportEdge>);

    impl ImportGraph for Fixed {
        fn edges(&self, _repo_root: &Path) -> Vec<ImportEdge> {
            self.0.clone()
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
        let port: Box<dyn ImportGraph> = Box::new(Fixed(vec![edge("a.rs", "b.rs")]));
        assert_eq!(port.edges(Path::new(".")), vec![edge("a.rs", "b.rs")]);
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
