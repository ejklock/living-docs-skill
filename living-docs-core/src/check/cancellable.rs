//! `check`'s pass sequence and the entry point that stops between passes.
//!
//! The passes run in one fixed order, each over the records the earlier
//! passes left in force. A cancel is looked at before every pass, never
//! inside one, because every pass reads through a cache that keeps serving
//! what it already read.

use super::Report;
use super::{
    callout, canonical, coverage, dated_note, decision_table, dependencies, duplicate_headings,
    duplicate_numbers, frontmatter_advice, graph, index_content, index_drift, line_endings,
    link_style, links, liveness, mermaid, moved_source, path_missing, placeholder,
    read_once::ReadOnceStore, records, sections, size, stale_view, state_machine, supersede_cycle,
    supersede_links, Reporter,
};
use crate::line_ending::LineEndingStore;
use crate::store::DocStore;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// What a cancellable `check` run ends with: the finished report, or a stop
/// at a pass boundary that leaves no partial report.
pub enum Checked {
    Report(Report),
    Cancelled,
}

struct Stopped;

/// What the passes share: the two views of the store, the records still in
/// force, and the run's options.
struct Run<'a> {
    raw: &'a dyn DocStore,
    store: &'a dyn DocStore,
    bundle: &'a Path,
    root_index: PathBuf,
    all_md: Vec<PathBuf>,
    require_owner: bool,
    check_placeholders: bool,
}

type Pass = fn(&mut Run, &mut Reporter);

/// Every invariant `check` validates, in the order it validates them. The
/// first three read the whole listing; `judge_records` then drops the records
/// the store refused, which every later pass leaves out.
const PASSES: &[Pass] = &[
    |r, rep| line_endings::check_line_endings(r.raw, &r.all_md, rep),
    |r, rep| {
        if !r.root_index.is_file() {
            rep.report(&r.root_index, "missing bundle-root index.md (invariant 3)");
        }
    },
    judge_records,
    |r, rep| graph::check_directory_membership(r.raw, r.bundle, &r.all_md, rep),
    |r, rep| graph::check_reachability(r.raw, r.bundle, &r.root_index, &r.all_md, rep),
    |r, rep| index_drift::check_index_drift(r.raw, r.bundle, rep),
    |r, rep| index_content::check_index_content(r.store, r.bundle, &r.all_md, rep),
    |r, rep| links::check_links(r.store, r.bundle, &r.all_md, rep),
    |r, rep| link_style::check_link_style(r.store, r.bundle, &r.all_md, rep),
    |r, rep| duplicate_numbers::check_duplicate_numbers(r.bundle, &r.all_md, rep),
    |r, rep| dependencies::check_dependencies(r.store, r.bundle, &r.all_md, rep),
    |r, rep| path_missing::check_path_missing(r.store, &r.all_md, rep),
    |r, rep| stale_view::check_stale_view(r.store, &r.all_md, rep),
    |r, rep| state_machine::check_state_machine(r.store, &r.all_md, rep),
    |r, rep| decision_table::check_decision_table(r.store, r.bundle, &r.all_md, rep),
    |r, rep| supersede_cycle::check_supersede_cycle(r.store, r.bundle, &r.all_md, rep),
    |r, rep| records::check_supersede_chain(r.store, &r.all_md, rep),
    |r, rep| supersede_links::check_supersede_links(r.store, r.bundle, &r.all_md, rep),
    |r, rep| callout::check_callouts(r.store, &r.all_md, rep),
    |r, rep| moved_source::check_moved_source(r.store, r.bundle, &r.all_md, rep),
    |r, rep| records::check_owner_requirement(r.store, &r.all_md, r.require_owner, rep),
    |r, rep| records::check_heading_matches_title(r.store, &r.all_md, rep),
    |r, rep| frontmatter_advice::check_frontmatter_advice(r.store, r.bundle, &r.all_md, rep),
    |r, rep| canonical::check_canonical_frontmatter(r.store, r.bundle, &r.all_md, rep),
    |r, rep| mermaid::check_bundle(&r.all_md, rep),
    |r, rep| size::check_body_size(r.store, &r.all_md, rep),
    |r, rep| duplicate_headings::check_duplicate_headings(r.store, &r.all_md, rep),
    |r, rep| dated_note::check_dated_notes(r.store, &r.all_md, rep),
    |r, rep| sections::check_required_sections(r.store, &r.all_md, rep),
    |r, rep| {
        if r.check_placeholders {
            placeholder::check_placeholders(r.store, r.bundle, &r.all_md, rep);
        }
    },
    |r, rep| liveness::check_liveness(r.store, r.bundle, &r.all_md, rep),
    |r, rep| coverage::check_coverage(r.store, r.bundle, rep),
];

fn judge_records(run: &mut Run, reporter: &mut Reporter) {
    let refused =
        records::check_frontmatter_and_format(run.store, &run.all_md, &run.root_index, reporter);
    run.all_md.retain(|f| !refused.contains(f));
}

/// Runs every pass, stopping before the next one once `cancel` is raised.
/// Records are judged in LF form, mixed endings flagged from the raw view.
/// The count is the listing's, before any record is refused.
fn run_passes(
    backing: &dyn DocStore,
    bundle: &Path,
    reporter: &mut Reporter,
    options: (bool, bool),
    cancel: &AtomicBool,
    passes: &[Pass],
) -> Result<usize, Stopped> {
    if cancel.load(Ordering::SeqCst) {
        return Err(Stopped);
    }
    let raw: &dyn DocStore = &ReadOnceStore::new(backing);
    let store: &dyn DocStore = &LineEndingStore::new(raw, true);
    let all_md = store.list(bundle).unwrap_or_default();
    let doc_count = all_md.len();
    let (require_owner, check_placeholders) = options;
    let mut run = Run {
        raw,
        store,
        bundle,
        root_index: bundle.join("index.md"),
        all_md,
        require_owner,
        check_placeholders,
    };
    for pass in passes {
        if cancel.load(Ordering::SeqCst) {
            return Err(Stopped);
        }
        pass(&mut run, reporter);
    }
    Ok(doc_count)
}

/// Every invariant `check` validates, without the `bundle.is_dir()` guard,
/// header, or verdict rendering — shared by `compile` (the full report) and
/// `check_violations` (the raw list, for a caller that gates a write on the
/// same invariants). Nothing cancels it.
pub(super) fn run_all_checks(
    backing: &dyn DocStore,
    bundle: &Path,
    reporter: &mut Reporter,
    require_owner: bool,
    check_placeholders: bool,
) -> usize {
    let never = AtomicBool::new(false);
    let options = (require_owner, check_placeholders);
    run_passes(backing, bundle, reporter, options, &never, PASSES).unwrap_or_default()
}

/// [`super::compile`], stopping between passes once `cancel` is raised.
/// `None` when `bundle` is not a directory.
pub fn compile_cancellable(
    store: &dyn DocStore,
    bundle: &Path,
    require_owner: bool,
    cancel: &AtomicBool,
) -> Option<Checked> {
    if !bundle.is_dir() {
        return None;
    }
    let mut reporter = Reporter::new();
    let options = (require_owner, true);
    Some(
        match run_passes(store, bundle, &mut reporter, options, cancel, PASSES) {
            Ok(doc_count) => Checked::Report(reporter.into_report(bundle, doc_count)),
            Err(Stopped) => Checked::Cancelled,
        },
    )
}

#[cfg(test)]
mod tests;
