//! The import graph of one directory: files and file-to-file edges grouped by
//! a path prefix into nodes, rendered as a sorted Mermaid `graph TD` or kept
//! as data. Pure: files and edges in, text or data out; the adapter that reads
//! the code sits behind [`crate::imports::ImportGraph`].

use crate::imports::ImportEdge;
use merman_core::{MermaidEngine, ParseOptions};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;
use std::path::Path;

/// Why a directory or a depth is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportsError {
    /// The depth is 0: a node needs at least one path segment.
    ZeroDepth,
    /// The directory is an absolute path.
    AbsoluteDirectory,
    /// The directory holds a `..` segment.
    ParentSegment,
    /// The directory holds an empty segment, as `a//b` or an empty string.
    EmptySegment,
    /// The directory holds a backslash.
    Backslash,
}

impl fmt::Display for ImportsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::ZeroDepth => "--depth must be at least 1",
            Self::AbsoluteDirectory => "DIR must be a path from the repository root, not absolute",
            Self::ParentSegment => "DIR must not hold a `..` segment",
            Self::EmptySegment => "DIR must not hold an empty segment",
            Self::Backslash => "DIR must use `/` as its separator, not a backslash",
        };
        formatter.write_str(message)
    }
}

impl Error for ImportsError {}

/// The directory to read and how deep its nodes go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportsQuery {
    directory: String,
    depth: usize,
}

/// One drawn edge: a file of node `from` imports a file of node `to`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct NodeEdge {
    /// The importing node.
    pub from: String,
    /// The imported node.
    pub to: String,
}

/// The grouped graph: the directory read, the depth, and the sorted nodes and
/// edges. Serialized, it also carries the Mermaid text [`ImportView::mermaid`]
/// renders, in a `mermaid` field after the edges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportView {
    root: String,
    depth: usize,
    nodes: Vec<String>,
    edges: Vec<NodeEdge>,
}

impl Serialize for ImportView {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut view = serializer.serialize_struct("ImportView", 5)?;
        view.serialize_field("root", &self.root)?;
        view.serialize_field("depth", &self.depth)?;
        view.serialize_field("nodes", &self.nodes)?;
        view.serialize_field("edges", &self.edges)?;
        view.serialize_field("mermaid", &self.mermaid())?;
        view.end()
    }
}

impl ImportsQuery {
    /// Validates the directory argument and the depth.
    ///
    /// # Arguments
    /// * `directory` - A path from the repository root; `./` prefixes and one
    ///   trailing `/` are dropped, and `.` stands for the whole repository.
    /// * `depth` - How many path segments below the directory a node keeps.
    ///
    /// # Errors
    /// [`ImportsError`] for a depth of 0, an absolute path, a `..` segment,
    /// an empty segment or a backslash.
    pub fn new(directory: &str, depth: usize) -> Result<Self, ImportsError> {
        if depth == 0 {
            return Err(ImportsError::ZeroDepth);
        }
        Ok(Self {
            directory: normalize(directory)?,
            depth,
        })
    }

    /// The directory as a repository-relative `/` path, `.` for the root.
    pub fn directory(&self) -> &str {
        &self.directory
    }

    /// Groups `files` and `edges` into nodes: a file below the directory is
    /// the node of its first `depth` segments, or its own shorter name
    /// without extension when it lies shallower. An edge between two nodes
    /// is drawn once; one inside a node, or touching a file outside the
    /// directory, is not drawn.
    ///
    /// # Arguments
    /// * `files` - The repository-relative paths of the production files.
    /// * `edges` - The file-to-file imports among them.
    ///
    /// # Returns
    /// The view with its nodes and edges sorted.
    pub fn group(&self, files: &[String], edges: &[ImportEdge]) -> ImportView {
        let mut nodes: BTreeSet<String> = files.iter().filter_map(|f| self.node_of(f)).collect();
        let mut drawn = BTreeSet::new();
        for edge in edges {
            let ends = (self.node_of(&edge.from), self.node_of(&edge.to));
            if let (Some(from), Some(to)) = ends {
                if from != to {
                    nodes.extend([from.clone(), to.clone()]);
                    drawn.insert(NodeEdge { from, to });
                }
            }
        }
        ImportView {
            root: self.directory.clone(),
            depth: self.depth,
            nodes: nodes.into_iter().collect(),
            edges: drawn.into_iter().collect(),
        }
    }

    /// The node a repository-relative `path` belongs to, or `None` when it
    /// lies outside the directory.
    fn node_of(&self, path: &str) -> Option<String> {
        let below = match self.directory.as_str() {
            "." => path,
            directory => path.strip_prefix(directory)?.strip_prefix('/')?,
        };
        let segments: Vec<&str> = below.split('/').collect();
        if segments.iter().any(|segment| segment.is_empty()) {
            return None;
        }
        if segments.len() > self.depth {
            return Some(segments[..self.depth].join("/"));
        }
        let (file, parents) = segments.split_last()?;
        let stem = Path::new(file).file_stem()?.to_str()?;
        Some(
            parents
                .iter()
                .copied()
                .chain([stem])
                .collect::<Vec<_>>()
                .join("/"),
        )
    }
}

impl ImportView {
    /// Whether the graph holds no node: no production file lies below the
    /// directory.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The graph as Mermaid text: `graph TD`, the nodes sorted, then the
    /// edges sorted, one line each and a trailing newline. A node name the
    /// Mermaid parser does not accept bare is declared once with a safe
    /// identifier and its own label, and the edges use the identifier.
    pub fn mermaid(&self) -> String {
        let engine = MermaidEngine::new();
        let mut text = String::from("graph TD\n");
        for node in &self.nodes {
            text.push_str(&format!("  {}\n", declaration(&engine, node)));
        }
        for edge in &self.edges {
            let (from, to) = (reference(&engine, &edge.from), reference(&engine, &edge.to));
            text.push_str(&format!("  {from} --> {to}\n"));
        }
        text
    }
}

/// The directory argument as a repository-relative `/` path.
fn normalize(directory: &str) -> Result<String, ImportsError> {
    if directory.starts_with('/') {
        return Err(ImportsError::AbsoluteDirectory);
    }
    if directory.contains('\\') {
        return Err(ImportsError::Backslash);
    }
    let trimmed = directory.strip_suffix('/').unwrap_or(directory);
    let mut kept = Vec::new();
    for segment in trimmed.split('/') {
        match segment {
            "" => return Err(ImportsError::EmptySegment),
            ".." => return Err(ImportsError::ParentSegment),
            "." => {}
            name => kept.push(name),
        }
    }
    Ok(if kept.is_empty() {
        ".".to_owned()
    } else {
        kept.join("/")
    })
}

/// Whether `name` has the shape of a bare Mermaid identifier: ASCII letters,
/// digits, `_`, `.`, `/` and `-`, starting with a letter, digit or `_`, with
/// no `--` or `-.` that Mermaid reads as an arrow.
fn has_bare_shape(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    name.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
        && name.chars().all(allowed)
        && !name.contains("--")
        && !name.contains("-.")
}

/// Whether `name` can stand bare: it has the shape of a bare identifier and
/// the parser `check` runs on a view's diagrams accepts it as a node alone and
/// at both ends of an edge, so a word Mermaid reads as syntax is never printed
/// bare.
fn is_bare(engine: &MermaidEngine, name: &str) -> bool {
    let probe = format!("graph TD\n  {name}\n  {name} --> {name}\n");
    has_bare_shape(name)
        && matches!(
            engine.parse_diagram_sync(&probe, ParseOptions::strict()),
            Ok(Some(_))
        )
}

/// The identifier of a node that cannot be bare: `$` and the hexadecimal
/// bytes of its name, which no bare name can equal.
fn identifier(name: &str) -> String {
    let hex: String = name.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("${hex}")
}

/// What an edge line writes for `name`.
fn reference(engine: &MermaidEngine, name: &str) -> String {
    if is_bare(engine, name) {
        name.to_owned()
    } else {
        identifier(name)
    }
}

/// What a node line writes for `name`.
fn declaration(engine: &MermaidEngine, name: &str) -> String {
    if is_bare(engine, name) {
        name.to_owned()
    } else {
        format!("{}[\"{}\"]", identifier(name), name.replace('"', "#quot;"))
    }
}

#[cfg(test)]
mod tests;
