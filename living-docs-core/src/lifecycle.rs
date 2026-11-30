//! The record lifecycle as one transition table. `write set status` asks it
//! before any file is written. A record that already carries `Superseded`
//! or a successor keeps its status.
//!
//! The table is pure: it reads the facts of the record a transition touches
//! and answers with the refusal its rule gives, or nothing. The successor
//! links of existing records are read here too, for the `check` cycle pass.

use crate::doc_type::DocTypeSpec;
use crate::record::ExtractedRecord;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// What the table needs to know of one record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Facts {
    pub number: i32,
    pub status: Option<String>,
    /// The raw `superseded_by` value, empty or absent when there is none.
    pub successor: Option<String>,
}

impl Facts {
    fn successor(&self) -> Option<&str> {
        let successor = self.successor.as_deref()?.trim();
        (!successor.is_empty()).then_some(successor)
    }

    fn is_superseded(&self) -> bool {
        let by_status = self
            .status
            .as_deref()
            .is_some_and(|status| status.eq_ignore_ascii_case("superseded"));
        by_status || self.successor().is_some()
    }
}

/// The rule a refused transition broke, with the records involved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// `set status` on a superseded record.
    StatusOnSuperseded {
        label: String,
        successor: Option<String>,
    },
}

const REGENERATE: &str = "then run `living-docs manage fmt` and `living-docs manage index`";

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StatusOnSuperseded {
                label,
                successor: Some(by),
            } => write!(
                f,
                "{label} is superseded: superseded_by is {by}, so its status is not changed; to undo the supersede, by hand remove superseded_by from this record and set its status, remove this record's number from supersedes on {by}, {REGENERATE}"
            ),
            Self::StatusOnSuperseded {
                label,
                successor: None,
            } => write!(
                f,
                "{label} has status Superseded, so its status is not changed; to undo the supersede, by hand set its status and remove this record's number from supersedes on its successor, {REGENERATE}"
            ),
        }
    }
}

fn label(spec: &DocTypeSpec, number: i32) -> String {
    format!("{} {number:04}", spec.frontmatter)
}

/// Whether `set status` may change the status of `record`: it may not when
/// the record is superseded, by its status or by a named successor.
pub(crate) fn refuse_set_status(spec: &DocTypeSpec, record: &Facts) -> Result<(), Refusal> {
    if !record.is_superseded() {
        return Ok(());
    }
    Err(Refusal::StatusOnSuperseded {
        label: label(spec, record.number),
        successor: record.successor().map(str::to_owned),
    })
}

/// The record number a record's `superseded_by` names, when it is one.
pub(crate) fn successor_number(record: &ExtractedRecord) -> Option<i32> {
    record.superseded_by.as_deref()?.trim().parse().ok()
}

/// The cycles of a successor map (record number to successor number): each
/// is the sorted numbers of the records that name one another in a loop,
/// reported once however many records it holds. A chain that ends at a record
/// with no successor, or at a number with no record, is not a cycle.
pub(crate) fn supersede_cycles(successor_of: &BTreeMap<i32, i32>) -> Vec<Vec<i32>> {
    let mut seen = BTreeSet::new();
    let mut cycles = Vec::new();
    for &start in successor_of.keys() {
        let mut walked = Vec::new();
        let mut at = start;
        while !seen.contains(&at) {
            if let Some(from) = walked.iter().position(|&n| n == at) {
                let mut members: Vec<i32> = walked[from..].to_vec();
                members.sort_unstable();
                cycles.push(members);
                break;
            }
            walked.push(at);
            let Some(&next) = successor_of.get(&at) else {
                break;
            };
            at = next;
        }
        seen.extend(walked);
    }
    cycles
}

#[cfg(test)]
mod tests;
