//! The write operations a sequence is built from, each calling the same
//! public function the command line front calls.

use fs_store::FsStore;
use living_docs_core::commands::fmt::{self, Seeds};
use living_docs_core::commands::new::{self, NewOptions};
use living_docs_core::commands::{index, set};
use std::fs;
use std::path::{Path, PathBuf};

const FIRST_ADR: &str = "adr/0001";
const FIRST_ISSUE: &str = "issue/0001";
const ADR_BODY: &str = "## Context\n\nThe cache grows without a bound.\n\n## Decision\n\nWe evict the oldest entry first.\n\n## Consequences\n\nMemory stays flat under load.\n";
const ISSUE_BODY: &str =
    "## Scope\n\nBound the cache.\n\n## Acceptance\n\nMemory stays flat under load.\n";

/// One write operation over a bundle. `LegacySupersede` only builds a
/// starting bundle that already holds a record `Superseded` by another, as a
/// bundle written before the verb was removed does; no sequence picks it.
#[derive(Debug, Clone, Copy)]
pub enum Op {
    NewAdr,
    NewIssue,
    AdrStatus {
        number: u8,
        value: &'static str,
    },
    IssueStatus(&'static str),
    LegacySupersede {
        old: &'static str,
        new: &'static str,
    },
    TitleFirstAdr,
    NumberNextFirstAdr,
    ReplaceContext,
    Fmt,
    Index,
}

impl Op {
    /// The record type and number of the record whose status the operation
    /// sets, when it sets one.
    pub fn status_target(&self) -> Option<(&'static str, u32)> {
        match self {
            Op::AdrStatus { number, .. } => Some(("ADR", u32::from(*number))),
            Op::IssueStatus(_) => Some(("Issue", 1)),
            _ => None,
        }
    }
}

/// Every operation a sequence step may pick.
pub fn alphabet() -> Vec<Op> {
    let mut ops = vec![Op::NewAdr, Op::NewIssue];
    for number in [1, 2] {
        for value in ["Proposed", "Accepted", "Deprecated"] {
            ops.push(Op::AdrStatus { number, value });
        }
    }
    ops.push(Op::IssueStatus("closed"));
    ops.extend([
        Op::TitleFirstAdr,
        Op::NumberNextFirstAdr,
        Op::ReplaceContext,
        Op::Fmt,
        Op::Index,
    ]);
    ops
}

/// Runs `op` over the bundle at `bundle` as the `step`-th of its sequence;
/// `Err` is a refused step.
pub fn apply(op: Op, bundle: &Path, step: usize) -> Result<(), String> {
    let store = FsStore::rooted(bundle);
    match op {
        Op::NewAdr => create("adr", ADR_BODY, step, &store, bundle),
        Op::NewIssue => create("issue", ISSUE_BODY, step, &store, bundle),
        Op::AdrStatus { number, value } => {
            let reference = format!("adr/{number:04}");
            set_key(&store, bundle, &reference, "status", value)
        }
        Op::IssueStatus(value) => set_key(&store, bundle, FIRST_ISSUE, "status", value),
        Op::LegacySupersede { old, new } => link_legacy_supersede(&store, bundle, old, new),
        Op::TitleFirstAdr | Op::NumberNextFirstAdr | Op::ReplaceContext => {
            edit_first_adr(op, &store, bundle)
        }
        Op::Fmt => format_bundle(&store, bundle),
        Op::Index => index::write(&store, bundle, None).map(drop),
    }
}

fn adr_file(bundle: &Path, reference: &str) -> Result<PathBuf, String> {
    let number = reference.trim_start_matches("adr/");
    let listing = fs::read_dir(bundle.join("adr")).map_err(|e| e.to_string())?;
    listing
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
            name.is_some_and(|name| name.starts_with(number))
        })
        .ok_or_else(|| format!("no record {reference}"))
}

fn add_after_status(path: &Path, status: Option<&str>, line: &str) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with("status:"))
        .ok_or("no status line")?;
    if let Some(status) = status {
        lines[at] = format!("status: {status}");
    }
    lines.insert(at + 1, line.to_owned());
    fs::write(path, lines.join("\n") + "\n").map_err(|e| e.to_string())
}

/// Writes the links of a record `Superseded` by another by hand, then lets
/// `fmt` write the callout and `index` list the pair.
fn link_legacy_supersede(
    store: &FsStore,
    bundle: &Path,
    old: &str,
    new: &str,
) -> Result<(), String> {
    let (old_path, new_path) = (adr_file(bundle, old)?, adr_file(bundle, new)?);
    let number = |reference: &str| reference.trim_start_matches("adr/").to_owned();
    let old_links = format!("superseded_by: {}", number(new));
    add_after_status(&old_path, Some("Superseded"), &old_links)?;
    add_after_status(&new_path, None, &format!("supersedes: {}", number(old)))?;
    format_bundle(store, bundle)?;
    index::write(store, bundle, None).map(drop)
}

fn edit_first_adr(op: Op, store: &FsStore, bundle: &Path) -> Result<(), String> {
    match op {
        Op::TitleFirstAdr => set_key(store, bundle, FIRST_ADR, "title", "Renamed decision"),
        Op::NumberNextFirstAdr => set_key(store, bundle, FIRST_ADR, "number", "next"),
        _ => {
            let text = "The context was rewritten.\n";
            set::apply_section(store, bundle, FIRST_ADR, "Context", text).map(drop)
        }
    }
}

fn create(
    doc_type: &str,
    body: &str,
    step: usize,
    store: &FsStore,
    bundle: &Path,
) -> Result<(), String> {
    let title = format!("Decision made at step {step}");
    let opts = NewOptions {
        description: Some("Bounds the cache with oldest-first eviction."),
        owner: Some("tester"),
        body: Some(body),
        ..NewOptions::default()
    };
    new::write(store, bundle, doc_type, &title, &opts).map(drop)
}

fn set_key(
    store: &FsStore,
    bundle: &Path,
    reference: &str,
    key: &str,
    value: &str,
) -> Result<(), String> {
    set::apply(store, bundle, reference, key, value).map(drop)
}

/// Runs `fmt` over the whole bundle the way the front does, with an owner
/// seed and no git-derived timestamp.
pub fn format_bundle(store: &FsStore, bundle: &Path) -> Result<(), String> {
    let seeds = Seeds {
        owner: Some("tester".to_string()),
        added_at: None,
    };
    fmt::outcome(store, bundle, false, &seeds).map(drop)
}
