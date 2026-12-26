//! The one list of advisory kinds `check` reports. The check modules tag
//! each advisory with a constant from here and the CLI help renders [`ALL`],
//! so the report and the documentation share the names.

/// One advisory kind and what a finding of that kind means.
pub struct Kind {
    pub name: &'static str,
    pub meaning: &'static str,
}

pub const SIZE: &str = "size";
pub const OWNER: &str = "owner";
pub const HEADING: &str = "heading";
pub const LIVENESS: &str = "liveness";
pub const MOVED_SOURCE: &str = "moved-source";
pub const BLOCKED_BY: &str = "blocked-by";
pub const LINK_STYLE: &str = "link-style";
pub const STATUS_VOCABULARY: &str = "status-vocabulary";
pub const RECORD_TYPE: &str = "record-type";
pub const TIMESTAMP: &str = "timestamp";
pub const PATH_MISSING: &str = "path-missing";
pub const STALE_VIEW: &str = "stale-view";
pub const CITED_PATH_CHANGED: &str = "cited-path-changed";
pub const STATE_MACHINE: &str = "state-machine";
pub const DECISION_TABLE: &str = "decision-table";
pub const SUPERSEDE_CYCLE: &str = "supersede-cycle";
pub const COVERAGE_CONSTITUTION: &str = "coverage-constitution";
pub const COVERAGE_VIEW: &str = "coverage-view";
pub const COVERAGE_DOMAIN: &str = "coverage-domain";
pub const DUPLICATE_HEADING: &str = "duplicate-heading";
pub const DATED_NOTE: &str = "dated-note";
pub const INDEX_CONTENT: &str = "index-content";

/// Every kind an advisory can carry, in a stable order.
pub const ALL: &[Kind] = &[
    Kind {
        name: SIZE,
        meaning: "a record body is longer than the advisory length target",
    },
    Kind {
        name: OWNER,
        meaning: "a record of a type that requires an owner has none",
    },
    Kind {
        name: HEADING,
        meaning: "a record heading disagrees with its frontmatter title",
    },
    Kind {
        name: LIVENESS,
        meaning: "a proposed record is stale because its linked issue is already terminal",
    },
    Kind {
        name: MOVED_SOURCE,
        meaning: "a record depends on a record whose status moved since it was written",
    },
    Kind {
        name: BLOCKED_BY,
        meaning: "a blocked_by item is not an issue number, names no issue, lists its own issue, or closes a cycle",
    },
    Kind {
        name: LINK_STYLE,
        meaning:
            "a link is written bundle-rooted (`/…`) where a relative link is the canonical form",
    },
    Kind {
        name: STATUS_VOCABULARY,
        meaning: "a record's status is neither in its type's vocabulary nor Superseded",
    },
    Kind {
        name: RECORD_TYPE,
        meaning: "a record in a typed directory declares a different type than the directory's",
    },
    Kind {
        name: TIMESTAMP,
        meaning: "a record of a registry type has no timestamp; `living-docs manage fmt` seeds it",
    },
    Kind {
        name: PATH_MISSING,
        meaning: "a live record names, in inline code, a repository path that does not exist and, when git history is available, existed at the commit where the record first named it; a violation instead in a view or domain record when history shows the path was there and no file of the repository ends with it today",
    },
    Kind {
        name: STALE_VIEW,
        meaning: "an architecture view's stamped generated region records a hash that differs from the current hash of its inputs, or its stamp cannot be checked",
    },
    Kind {
        name: CITED_PATH_CHANGED,
        meaning: "a live architecture view, domain record, constitution or PRD cites, in inline code, a file named by `--changed-inputs-from`",
    },
    Kind {
        name: STATE_MACHINE,
        meaning: "a state view's diagram has an unreachable state, a dead end, a scope with several initial transitions, or is not proved",
    },
    Kind {
        name: DECISION_TABLE,
        meaning: "a marked decision table in a domain record has a combination no row covers, a contradiction, a shadowed row under `first`, a value outside its domain, or is too large to prove",
    },
    Kind {
        name: SUPERSEDE_CYCLE,
        meaning: "records name one another in a cycle through superseded_by, so none of them is in force",
    },
    Kind {
        name: COVERAGE_CONSTITUTION,
        meaning: "the bundle has ADRs in force and no constitution",
    },
    Kind {
        name: COVERAGE_VIEW,
        meaning: "the bundle has enough Accepted ADRs and no architecture view",
    },
    Kind {
        name: COVERAGE_DOMAIN,
        meaning: "the bundle has enough ADRs and issues in force and no domain record",
    },
    Kind {
        name: DUPLICATE_HEADING,
        meaning: "a record holds the same heading text twice at one level under one parent section",
    },
    Kind {
        name: DATED_NOTE,
        meaning: "an Accepted decision holds a paragraph, quote or heading opening with a dated note (`Note (YYYY-MM-DD)`), or a quote opening with `Amended by`, instead of an edit in place",
    },
    Kind {
        name: INDEX_CONTENT,
        meaning: "a hand-written index.md below the bundle root holds content other than headings, one opening paragraph and entries or table rows that link a document",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn no_two_kinds_share_a_name() {
        let names: BTreeSet<&str> = ALL.iter().map(|kind| kind.name).collect();
        assert_eq!(names.len(), ALL.len());
    }

    #[test]
    fn every_kind_has_a_meaning() {
        assert!(ALL.iter().all(|kind| !kind.meaning.is_empty()));
    }
}
