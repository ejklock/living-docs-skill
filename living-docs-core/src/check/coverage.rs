//! The `coverage-*` advisories: a bundle that has decisions but no
//! constitution, no architecture view or no domain record is told so. The
//! rule reads the records in force and the doc-type registry, never a
//! directory name, and is one function so a writer of records can ask the same
//! question `check` does. The findings are advice and never fail the check.

use super::{kinds, Reporter};
use crate::commands::in_force::{in_force_records, Located};
use crate::doc_type;
use crate::record::ExtractedRecord;
use crate::store::DocStore;
use std::path::Path;

/// ADRs in force that earn a constitution.
pub const CONSTITUTION_MIN_ADRS: usize = 1;
/// Accepted ADRs that earn an architecture view.
pub const VIEW_MIN_ACCEPTED_ADRS: usize = 3;
/// ADRs and issues in force that earn a domain record.
pub const DOMAIN_MIN_RECORDS: usize = 3;

/// The kind of record a bundle lacks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Coverage {
    Constitution,
    View,
    Domain,
}

/// One missing coverage and the count of records that made it worth having.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gap {
    pub coverage: Coverage,
    pub count: usize,
}

impl Gap {
    /// The advisory kind that reports this gap.
    pub fn advisory_kind(&self) -> &'static str {
        match self.coverage {
            Coverage::Constitution => kinds::COVERAGE_CONSTITUTION,
            Coverage::View => kinds::COVERAGE_VIEW,
            Coverage::Domain => kinds::COVERAGE_DOMAIN,
        }
    }

    /// What is missing, the count that triggered it, and what earns it.
    pub fn message(&self) -> String {
        let n = self.count;
        match self.coverage {
            Coverage::Constitution => {
                let (noun, verb) = if n == 1 { ("ADR", "is") } else { ("ADRs", "are") };
                format!(
                    "no constitution while {n} {noun} {verb} in force; scope and non-negotiables earn a constitution"
                )
            }
            Coverage::View => format!(
                "no architecture view while {n} ADRs are Accepted; an architecture change earns a view"
            ),
            Coverage::Domain => format!(
                "no domain record while {n} ADRs and issues are in force; a domain term or business rule earns a domain record"
            ),
        }
    }
}

/// What the records in force of a bundle hold, by the types the rule reads.
#[derive(Default)]
struct Tally {
    adrs: usize,
    accepted_adrs: usize,
    issues: usize,
    constitutions: usize,
    views: usize,
    domains: usize,
}

impl Tally {
    /// Counts one record under the registry type its `type:` names.
    fn add(&mut self, record: &ExtractedRecord) {
        let Some(spec) = doc_type::spec_for_frontmatter(&record.doc_type) else {
            return;
        };
        match spec.token {
            "adr" => {
                self.adrs += 1;
                self.accepted_adrs += usize::from(is_accepted(record));
            }
            "issue" => self.issues += 1,
            "constitution" => self.constitutions += 1,
            "view" => self.views += 1,
            "domain" => self.domains += 1,
            _ => {}
        }
    }
}

fn tally(records: &[Located]) -> Tally {
    let mut tally = Tally::default();
    for (_, record) in records {
        tally.add(record);
    }
    tally
}

fn is_accepted(record: &ExtractedRecord) -> bool {
    let status = record.status.as_deref();
    status.is_some_and(|status| status.eq_ignore_ascii_case("accepted"))
}

/// The coverage `bundle` lacks, counted over its records in force; empty when
/// the bundle cannot be listed.
pub fn missing_coverage(store: &dyn DocStore, bundle: &Path) -> Vec<Gap> {
    let t = tally(&in_force_records(store, bundle));
    let candidates = [
        (
            Coverage::Constitution,
            t.adrs,
            CONSTITUTION_MIN_ADRS,
            t.constitutions,
        ),
        (
            Coverage::View,
            t.accepted_adrs,
            VIEW_MIN_ACCEPTED_ADRS,
            t.views,
        ),
        (
            Coverage::Domain,
            t.adrs + t.issues,
            DOMAIN_MIN_RECORDS,
            t.domains,
        ),
    ];
    candidates
        .into_iter()
        .filter(|&(_, count, min, held)| count >= min && held == 0)
        .map(|(coverage, count, _, _)| Gap { coverage, count })
        .collect()
}

/// Advises once per missing coverage, anchored on the bundle-root `index.md`.
pub(crate) fn check_coverage(store: &dyn DocStore, bundle: &Path, reporter: &mut Reporter) {
    let anchor = bundle.join("index.md");
    for gap in missing_coverage(store, bundle) {
        reporter.advise(&anchor, gap.advisory_kind(), gap.message());
    }
}

#[cfg(test)]
mod tests;
