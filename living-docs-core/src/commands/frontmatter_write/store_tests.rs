use super::*;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

/// A minimal in-memory [`DocStore`] test double, so the tests
/// need no filesystem at all — the port read-modify-write is exercised
/// directly against the store rather than through a temp directory.
struct MapStore {
    files: RefCell<BTreeMap<PathBuf, String>>,
}

impl MapStore {
    fn seeded(seed: &[(&str, &str)]) -> Self {
        let files = seed
            .iter()
            .map(|(path, contents)| (PathBuf::from(path), (*contents).to_string()))
            .collect();
        Self {
            files: RefCell::new(files),
        }
    }
}

impl DocStore for MapStore {
    fn list(&self, root: &Path) -> io::Result<Vec<PathBuf>> {
        Ok(self
            .files
            .borrow()
            .keys()
            .filter(|path| path.starts_with(root))
            .cloned()
            .collect())
    }

    fn read(&self, path: &Path) -> io::Result<String> {
        self.files
            .borrow()
            .get(path)
            .cloned()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "not found"))
    }

    fn write(&self, path: &Path, contents: &str) -> io::Result<()> {
        self.files
            .borrow_mut()
            .insert(path.to_path_buf(), contents.to_string());
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut files = self.files.borrow_mut();
        let contents = files
            .remove(from)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "not found"))?;
        files.insert(to.to_path_buf(), contents);
        Ok(())
    }
}

const OLD_RECORD: &str =
    "---\ntype: ADR\nstatus: Proposed\nsupersedes:\nsuperseded_by:\n---\n\n# Old\n";
const NEW_RECORD: &str =
    "---\ntype: ADR\nstatus: Proposed\nsupersedes:\nsuperseded_by:\n---\n\n# New\n";

#[test]
fn find_record_matches_a_zero_padded_prefix_regardless_of_type_directory() {
    let store = MapStore::seeded(&[("/bundle/bdr/0007-behavior.md", NEW_RECORD)]);

    let found = find_record(&store, Path::new("/bundle"), "7").expect("find_record should succeed");

    assert_eq!(found, PathBuf::from("/bundle/bdr/0007-behavior.md"));
}

#[test]
fn find_record_resolves_a_type_qualified_reference_to_only_that_type() {
    let store = MapStore::seeded(&[
        ("/bundle/adr/0028-collision.md", OLD_RECORD),
        ("/bundle/issues/0028-collision.md", NEW_RECORD),
    ]);

    let found = find_record(&store, Path::new("/bundle"), "issue/0028")
        .expect("qualified reference must resolve");

    assert_eq!(found, PathBuf::from("/bundle/issues/0028-collision.md"));
}

#[test]
fn find_record_fails_loud_on_an_unqualified_cross_type_collision_naming_every_candidate() {
    let store = MapStore::seeded(&[
        ("/bundle/adr/0028-collision.md", OLD_RECORD),
        ("/bundle/issues/0028-collision.md", NEW_RECORD),
    ]);

    let err = find_record(&store, Path::new("/bundle"), "0028")
        .expect_err("an unqualified cross-type collision must be rejected");

    assert!(err.contains("/bundle/adr/0028-collision.md"), "got: {err}");
    assert!(
        err.contains("/bundle/issues/0028-collision.md"),
        "got: {err}"
    );
    assert!(err.contains("0028"), "got: {err}");
}

#[test]
fn find_record_fails_when_the_named_type_has_no_matching_record() {
    let store = MapStore::seeded(&[("/bundle/adr/0028-decision.md", OLD_RECORD)]);

    let err = find_record(&store, Path::new("/bundle"), "issue/0028")
        .expect_err("a qualifier naming a type with no match must fail");

    assert!(err.contains("issue/0028"), "got: {err}");
}

#[test]
fn set_frontmatter_fields_inserts_an_absent_key_in_canonical_order() {
    let contents = "---\ntype: BDR\ntitle: A Behavior\ndescription: A summary.\n---\n\n## Context\n\nSome body text.\n";
    let store = MapStore::seeded(&[("/bundle/bdr/0001-a-behavior.md", contents)]);
    let path = Path::new("/bundle/bdr/0001-a-behavior.md");

    set_frontmatter_fields(&store, path, &[("supersedes", "0001".to_string())])
        .expect("set_frontmatter_fields should succeed");

    let updated = store.read(path).unwrap();
    assert_eq!(
        updated,
        "---\ntype: BDR\ntitle: A Behavior\ndescription: A summary.\nsupersedes: 0001\n---\n\n## Context\n\nSome body text.\n",
        "got: {updated}"
    );
}

/// AC2: changing an already-canonical, already-present key round-trips
/// byte-identically.
#[test]
fn set_frontmatter_fields_changing_an_existing_key_stays_canonical() {
    let contents =
        "---\ntype: ADR\ntitle: A Decision\ndescription: A summary.\nstatus: Proposed\n---\n\n# Body\n";
    let store = MapStore::seeded(&[("/bundle/adr/0001-a-decision.md", contents)]);
    let path = Path::new("/bundle/adr/0001-a-decision.md");

    set_frontmatter_fields(&store, path, &[("status", "Accepted".to_string())])
        .expect("set_frontmatter_fields should succeed");

    let updated = store.read(path).unwrap();
    assert_eq!(
        updated,
        "---\ntype: ADR\ntitle: A Decision\ndescription: A summary.\nstatus: Accepted\n---\n\n# Body\n",
        "got: {updated}"
    );
}
