use super::*;
use crate::test_support::MapStore;

fn store_with(paths: &[&str]) -> MapStore {
    let seed: Vec<(&str, &str)> = paths.iter().map(|path| (*path, "")).collect();
    MapStore::seeded(&seed).0
}

#[test]
fn a_record_path_resolves_by_directory_and_number_prefix() {
    let parsed = resolve_reference(Path::new("/b/docs"), "issues/0049-any-slug.md");
    assert_eq!(parsed, Ok((Some("issues"), 49)));
}

#[test]
fn a_record_path_under_the_bundle_prefix_resolves() {
    let parsed = resolve_reference(Path::new("bundle"), "bundle/adr/0001-x.md");
    assert_eq!(parsed, Ok((Some("adr"), 1)));
}

#[test]
fn a_record_path_outside_the_bundle_is_refused() {
    let err = resolve_reference(Path::new("/b/docs"), "/other/issues/0049-x.md").unwrap_err();
    assert!(err.contains("outside the bundle"), "got: {err}");
}

#[test]
fn a_record_path_without_a_number_is_refused() {
    let err = resolve_reference(Path::new("/b/docs"), "issues/readme.md").unwrap_err();
    assert!(err.contains("no record number"), "got: {err}");
}

#[test]
fn a_singleton_or_unknown_directory_is_not_a_type_directory() {
    let err = resolve_reference(Path::new("/b/docs"), "architecture/0001-x.md").unwrap_err();
    assert!(err.contains("not a type directory"), "got: {err}");
}

#[test]
fn the_constitution_file_path_names_the_constitution_singleton() {
    let store = store_with(&["/b/bundle/constitution.md", "/b/bundle/adr/0001-x.md"]);
    let docs = Path::new("/b/bundle");
    for reference in [
        "constitution",
        "constitution.md",
        "./constitution.md",
        "/b/bundle/constitution.md",
    ] {
        let found = find_settable_record(&store, docs, reference).unwrap();
        assert_eq!(
            found.0,
            Path::new("/b/bundle/constitution.md"),
            "{reference}"
        );
        assert!(found.1.is_some(), "{reference}");
    }
}

#[test]
fn a_missing_constitution_is_not_found_by_token_or_path() {
    let store = store_with(&["/b/bundle/adr/0001-x.md"]);
    for reference in ["constitution", "constitution.md"] {
        let err = find_settable_record(&store, Path::new("/b/bundle"), reference).unwrap_err();
        assert!(err.contains("no record found"), "{reference}: {err}");
    }
}

#[test]
fn a_singleton_path_outside_the_bundle_is_refused() {
    let store = store_with(&["/b/bundle/constitution.md"]);
    let err =
        find_settable_record(&store, Path::new("/b/bundle"), "/other/constitution.md").unwrap_err();
    assert!(err.contains("outside the bundle"), "got: {err}");
}

#[test]
fn a_singleton_path_with_a_parent_component_is_refused() {
    let store = store_with(&["/b/bundle/constitution.md"]);
    let references = [
        "../constitution.md",
        "../../constitution.md",
        "/b/bundle/../constitution.md",
        "/b/bundle/adr/../constitution.md",
    ];
    for reference in references {
        let err = find_settable_record(&store, Path::new("/b/bundle"), reference).unwrap_err();
        assert!(
            err.contains("contains '..'") || err.contains("outside the bundle"),
            "{reference}: {err}"
        );
    }
}

#[test]
fn a_numbered_path_still_resolves_through_the_settable_lookup() {
    let store = store_with(&["/b/bundle/adr/0001-x.md"]);
    let found = find_settable_record(&store, Path::new("/b/bundle"), "adr/0001-x.md").unwrap();
    assert_eq!(found.0, Path::new("/b/bundle/adr/0001-x.md"));
}
