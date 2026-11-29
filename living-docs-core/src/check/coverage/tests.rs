use super::*;
use crate::check::kinds;
use crate::check::Reporter;
use crate::store::DocStore;
use crate::test_support::MapStore;
use std::io;
use std::path::PathBuf;

/// A store whose listing fails, as an unreadable bundle directory does.
struct UnlistableStore;

impl DocStore for UnlistableStore {
    fn list(&self, _root: &Path) -> io::Result<Vec<PathBuf>> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "no listing",
        ))
    }

    fn read(&self, _path: &Path) -> io::Result<String> {
        Err(io::Error::new(io::ErrorKind::NotFound, "not found"))
    }

    fn write(&self, _path: &Path, _contents: &str) -> io::Result<()> {
        Ok(())
    }

    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        Ok(())
    }
}

type Files = Vec<(String, String)>;

fn record(doc_type: &str, status: &str) -> String {
    format!("---\ntype: {doc_type}\ntitle: t\nstatus: {status}\n---\n\nBody.\n")
}

fn adrs(count: usize, status: &str) -> Files {
    (1..=count)
        .map(|n| (format!("kb/adr/{n:04}-x.md"), record("ADR", status)))
        .collect()
}

fn with_status(mut files: Files, path: &str, doc_type: &str, status: &str) -> Files {
    files.push((path.to_owned(), record(doc_type, status)));
    files
}

fn with(files: Files, path: &str, doc_type: &str) -> Files {
    with_status(files, path, doc_type, "Accepted")
}

fn store_of(files: &Files) -> (MapStore, Vec<PathBuf>) {
    let seed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, contents)| (path.as_str(), contents.as_str()))
        .collect();
    MapStore::seeded(&seed)
}

fn kinds_for(files: &Files) -> Vec<String> {
    let (store, _) = store_of(files);
    let mut reporter = Reporter::new();
    check_coverage(&store, Path::new("kb"), &mut reporter);
    reporter.advisories.into_iter().map(|a| a.kind).collect()
}

fn has_constitution(files: Files) -> Files {
    with(files, "kb/constitution.md", "Constitution")
}

fn has_view(files: Files) -> Files {
    with(files, "kb/architecture/map.md", "Architecture View")
}

/// Every advisory the pass reports, as `(file, kind, message)`.
fn advisories_for(files: &Files) -> Vec<(String, String, String)> {
    let (store, _) = store_of(files);
    let mut reporter = Reporter::new();
    check_coverage(&store, Path::new("kb"), &mut reporter);
    reporter
        .advisories
        .into_iter()
        .map(|a| (a.file, a.kind, a.message))
        .collect()
}

fn advises(files: &Files, kind: &str) -> bool {
    kinds_for(files).iter().any(|found| found == kind)
}

#[test]
fn constitution_is_advised_for_one_adr_without_a_constitution() {
    assert_eq!(
        kinds_for(&adrs(1, "Proposed")),
        [kinds::COVERAGE_CONSTITUTION]
    );
}

#[test]
fn constitution_is_silent_without_adrs() {
    assert!(kinds_for(&Vec::new()).is_empty());
}

#[test]
fn constitution_is_silent_when_the_bundle_has_one() {
    assert!(kinds_for(&has_constitution(adrs(1, "Proposed"))).is_empty());
}

#[test]
fn constitution_does_not_count_a_superseded_adr() {
    assert!(kinds_for(&adrs(1, "Superseded")).is_empty());
}

#[test]
fn view_is_advised_for_three_accepted_adrs_without_a_view() {
    assert!(advises(
        &has_constitution(adrs(3, "Accepted")),
        kinds::COVERAGE_VIEW
    ));
}

#[test]
fn view_message_names_the_missing_type_and_the_count() {
    let found = advisories_for(&has_constitution(adrs(3, "Accepted")));
    let message = &found[0].2;
    assert_eq!(
        message,
        "no architecture view while 3 ADRs are Accepted; an architecture change earns a view"
    );
}

#[test]
fn view_is_silent_for_two_accepted_adrs() {
    assert!(!advises(
        &has_constitution(adrs(2, "Accepted")),
        kinds::COVERAGE_VIEW
    ));
}

#[test]
fn view_is_silent_for_three_proposed_adrs() {
    assert!(!advises(
        &has_constitution(adrs(3, "Proposed")),
        kinds::COVERAGE_VIEW
    ));
}

#[test]
fn view_is_silent_when_the_bundle_has_a_view() {
    let files = has_view(has_constitution(adrs(3, "Accepted")));
    assert!(!advises(&files, kinds::COVERAGE_VIEW));
}

#[test]
fn domain_is_advised_for_two_adrs_and_an_issue_without_a_domain_record() {
    let files = with_status(adrs(2, "Proposed"), "kb/issues/0001-y.md", "Issue", "open");
    assert_eq!(
        kinds_for(&has_view(has_constitution(files))),
        [kinds::COVERAGE_DOMAIN]
    );
}

#[test]
fn domain_is_silent_for_two_records() {
    let files = has_view(has_constitution(adrs(2, "Proposed")));
    assert!(kinds_for(&files).is_empty());
}

#[test]
fn domain_is_silent_when_the_bundle_has_a_domain_record() {
    let files = with(adrs(3, "Proposed"), "kb/context/terms.md", "Context");
    assert!(kinds_for(&has_view(has_constitution(files))).is_empty());
}

#[test]
fn domain_yields_nothing_for_a_bundle_that_cannot_be_listed() {
    assert!(missing_coverage(&UnlistableStore, Path::new("kb")).is_empty());
    let mut reporter = Reporter::new();
    check_coverage(&UnlistableStore, Path::new("kb"), &mut reporter);
    assert!(reporter.advisories.is_empty());
}

#[test]
fn constitution_message_uses_the_singular_for_one_adr() {
    let found = advisories_for(&adrs(1, "Proposed"));
    assert_eq!(
        found[0].2,
        "no constitution while 1 ADR is in force; scope and non-negotiables earn a constitution"
    );
}

#[test]
fn constitution_message_uses_the_plural_for_two_adrs() {
    let found = advisories_for(&adrs(2, "Proposed"));
    assert_eq!(
        found[0].2,
        "no constitution while 2 ADRs are in force; scope and non-negotiables earn a constitution"
    );
}

#[test]
fn domain_message_names_the_missing_type_and_the_count() {
    let files = with_status(adrs(2, "Proposed"), "kb/issues/0001-y.md", "Issue", "open");
    let found = advisories_for(&has_view(has_constitution(files)));
    assert_eq!(
        found[0].2,
        "no domain record while 3 ADRs and issues are in force; a domain term or business rule earns a domain record"
    );
}

#[test]
fn every_advisory_is_anchored_on_the_bundle_root_index() {
    let found = advisories_for(&adrs(3, "Accepted"));
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(
        found.iter().all(|(file, _, _)| file == "kb/index.md"),
        "{found:?}"
    );
}
