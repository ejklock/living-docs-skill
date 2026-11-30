//! The `duplicate-heading` advisory: one record holding the same heading text
//! twice at one level under one parent section leaves two sections for one
//! concept, and an edit reaches only the first. Headings match exactly; the
//! same text under different parents, or an extended text, is not a repeat.

use super::{kinds, Reporter};
use crate::sections::heading_lines;
use crate::store::DocStore;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(crate) fn check_duplicate_headings(
    store: &dyn DocStore,
    all_md: &[PathBuf],
    reporter: &mut Reporter,
) {
    for f in all_md {
        let Ok(content) = store.read(f) else {
            continue;
        };
        for ((_, level, text), lines) in repeated(&content) {
            let marks = "#".repeat(level);
            let lines: Vec<String> = lines.iter().map(usize::to_string).collect();
            reporter.advise(
                f,
                kinds::DUPLICATE_HEADING,
                format!(
                    "heading `{marks} {text}` is repeated at one level under one parent, on lines {}",
                    lines.join(", ")
                ),
            );
        }
    }
}

type Key = (usize, usize, String);

/// Each (parent line, level, text) held by more than one heading, with the
/// lines of its headings, ordered by first line.
fn repeated(contents: &str) -> Vec<(Key, Vec<usize>)> {
    let mut groups: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    let mut open: Vec<(usize, usize)> = Vec::new();
    for (line, level, text) in heading_lines(contents) {
        while open.last().is_some_and(|(_, above)| *above >= level) {
            open.pop();
        }
        let parent = open.last().map_or(0, |(parent, _)| *parent);
        groups.entry((parent, level, text)).or_default().push(line);
        open.push((line, level));
    }
    let mut found: Vec<_> = groups
        .into_iter()
        .filter(|(_, lines)| lines.len() > 1)
        .collect();
    found.sort_by_key(|(_, lines)| lines[0]);
    found
}
