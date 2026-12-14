//! The adapter answers a repository's import edges through the port, over
//! fixture repositories each test builds in its own scratch directory.

mod common;

use std::fs;

use common::{assert_edges, Fixture};
use import_graph::AelImportGraph;
use living_docs_core::imports::ImportGraph;

type Source = (&'static str, &'static str);

const MANIFEST: Source = (
    "Cargo.toml",
    "[package]\nname = \"fx\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
);
const PACKAGE: Source = ("package.json", "{\"name\": \"fx\"}\n");
const TS_A_IMPORTS_B: Source = (
    "src/a.ts",
    "import { x } from \"./b\";\nexport const y = x;\n",
);
const TS_A_IMPORTS_B_WITH_EXTENSION: Source = (
    "src/a.ts",
    "import { x } from \"./b.ts\";\nexport const y = x;\n",
);
const TS_B: Source = ("src/b.ts", "export const x = 1;\n");
const TS_B_IMPORTS_A: Source = (
    "src/b.ts",
    "import { x } from \"./a\";\nexport const y = x;\n",
);
const TS_A: Source = ("src/a.ts", "export const x = 1;\n");
const TS_TEST_IMPORTS_A: Source = ("", "import { x } from \"../src/a\";\nexport const t = x;\n");
const RS_LIB_A_B: Source = ("src/lib.rs", "pub mod a;\npub mod b;\n");
const RS_A: Source = ("src/a.rs", "pub fn f() {}\n");
const RS_B_IMPORTS_A: Source = ("src/b.rs", "use crate::a::f;\npub fn g() { f(); }\n");
const RS_TEST_IMPORTS_A: Source = ("", "use crate::a::f;\n#[test]\nfn t() { f(); }\n");

#[test]
fn edges_rust_use_of_a_sibling_module_is_one_edge() {
    let repo = Fixture::repo(&[
        MANIFEST,
        RS_LIB_A_B,
        ("src/a.rs", "use crate::b::helper;\n"),
        ("src/b.rs", "pub fn helper() {}\n"),
    ]);
    assert_edges(&repo, &[("src/a.rs", "src/b.rs")]);
}

#[test]
fn edges_rust_import_through_a_re_export_reaches_both_files() {
    let repo = Fixture::repo(&[
        MANIFEST,
        ("src/lib.rs", "pub mod a;\npub mod b;\npub mod c;\n"),
        ("src/a.rs", "use crate::b::thing;\n"),
        ("src/b.rs", "pub use crate::c::thing;\n"),
        ("src/c.rs", "pub fn thing() {}\n"),
    ]);
    let both = [
        ("src/a.rs", "src/b.rs"),
        ("src/a.rs", "src/c.rs"),
        ("src/b.rs", "src/c.rs"),
    ];
    assert_edges(&repo, &both);
}

#[test]
fn edges_typescript_relative_import_without_extension_is_one_edge() {
    let repo = Fixture::repo(&[PACKAGE, TS_A_IMPORTS_B, TS_B]);
    assert_edges(&repo, &[("src/a.ts", "src/b.ts")]);
}

#[test]
fn edges_typescript_relative_import_with_extension_is_one_edge() {
    let repo = Fixture::repo(&[PACKAGE, TS_A_IMPORTS_B_WITH_EXTENSION, TS_B]);
    assert_edges(&repo, &[("src/a.ts", "src/b.ts")]);
}

#[test]
fn edges_self_import_and_repeated_import_give_no_self_edge_and_one_edge() {
    let twice = "import { y } from \"./a\";\nimport { x } from \"./b\";\nimport { z } from \"./b\";\nexport const w = [x, z, y];\n";
    let repo = Fixture::repo(&[
        PACKAGE,
        ("src/a.ts", twice),
        ("src/b.ts", "export const x = 1;\nexport const z = 2;\n"),
    ]);
    assert_edges(&repo, &[("src/a.ts", "src/b.ts")]);
}

#[test]
fn edges_skip_the_standard_library_and_outside_packages() {
    let rust =
        "use std::collections::HashMap;\nuse serde::Serialize;\npub fn f(_: HashMap<u8, u8>) {}\n";
    let ts = "import fs from \"node:fs\";\nimport React from \"react\";\nexport const a = [fs, React];\n";
    let repo = Fixture::repo(&[MANIFEST, PACKAGE, ("src/lib.rs", rust), ("src/a.ts", ts)]);
    assert_edges(&repo, &[]);
}

#[test]
fn edges_are_sorted_without_duplicates_and_stable_across_runs() {
    let repo = Fixture::repo(&[
        PACKAGE,
        ("src/z.ts", "import \"./c\";\nimport \"./b\";\n"),
        ("src/a.ts", "import \"./c\";\n"),
        ("src/b.ts", "export const b = 1;\n"),
        ("src/c.ts", "export const c = 1;\n"),
    ]);
    let first = repo.edges();
    let all = [
        ("src/a.ts", "src/c.ts"),
        ("src/z.ts", "src/b.ts"),
        ("src/z.ts", "src/c.ts"),
    ];
    assert_edges(&repo, &all);
    assert_eq!(repo.edges(), first);
}

/// A fixture whose production file `src/b.ts` imports `src/a.ts`, a positive
/// control that the graph is read at all, beside a test file at `test_path`
/// that imports it too.
fn left_out_ts(test_path: &'static str) -> Fixture {
    Fixture::repo(&[
        PACKAGE,
        TS_A,
        TS_B_IMPORTS_A,
        (test_path, TS_TEST_IMPORTS_A.1),
    ])
}

/// The same positive control in Rust, beside a test file at `test_path`.
fn left_out_rs(test_path: &'static str) -> Fixture {
    let test = (test_path, RS_TEST_IMPORTS_A.1);
    Fixture::repo(&[MANIFEST, RS_LIB_A_B, RS_A, RS_B_IMPORTS_A, test])
}

#[test]
fn left_out_a_file_under_a_tests_directory_has_no_edge() {
    assert_edges(&left_out_ts("tests/it.ts"), &[("src/b.ts", "src/a.ts")]);
}

#[test]
fn left_out_a_dot_test_file_has_no_edge() {
    assert_edges(&left_out_ts("src/a.test.ts"), &[("src/b.ts", "src/a.ts")]);
}

#[test]
fn left_out_a_tests_rs_beside_its_module_has_no_edge() {
    assert_edges(&left_out_rs("src/b/tests.rs"), &[("src/b.rs", "src/a.rs")]);
}

#[test]
fn left_out_a_test_rs_file_has_no_edge() {
    assert_edges(&left_out_rs("src/test.rs"), &[("src/b.rs", "src/a.rs")]);
}

#[test]
fn left_out_an_underscore_test_rs_file_has_no_edge() {
    assert_edges(&left_out_rs("src/a_test.rs"), &[("src/b.rs", "src/a.rs")]);
}

#[test]
fn left_out_a_tests_suffixed_file_has_no_edge() {
    assert_edges(&left_out_rs("src/c_tests.rs"), &[("src/b.rs", "src/a.rs")]);
}

#[test]
fn left_out_an_import_of_a_tests_suffixed_file_is_dropped() {
    let repo = Fixture::repo(&[
        MANIFEST,
        ("src/lib.rs", "pub mod a;\npub mod b;\npub mod a_tests;\n"),
        ("src/a.rs", "use crate::a_tests::helper;\n"),
        RS_B_IMPORTS_A,
        ("src/a_tests.rs", "pub fn helper() {}\n"),
    ]);
    assert_edges(&repo, &[("src/b.rs", "src/a.rs")]);
}

#[test]
fn left_out_a_stem_that_only_ends_in_tests_stays_production() {
    let repo = Fixture::repo(&[
        MANIFEST,
        (
            "src/lib.rs",
            "pub mod a;\npub mod contests;\npub mod attests_x;\n",
        ),
        RS_A,
        ("src/contests.rs", "use crate::a::f;\n"),
        ("src/attests_x.rs", "use crate::a::f;\n"),
    ]);
    assert_edges(
        &repo,
        &[
            ("src/attests_x.rs", "src/a.rs"),
            ("src/contests.rs", "src/a.rs"),
        ],
    );
}

#[test]
fn left_out_an_import_of_a_test_file_is_dropped_on_every_run() {
    let repo = Fixture::repo(&[
        MANIFEST,
        ("src/lib.rs", "pub mod a;\npub mod b;\npub mod tests;\n"),
        (
            "src/a.rs",
            "use crate::tests::helper;\npub fn f() { helper(); }\n",
        ),
        RS_B_IMPORTS_A,
        ("src/tests.rs", "pub fn helper() {}\n"),
    ]);
    let first = repo.edges();
    assert_edges(&repo, &[("src/b.rs", "src/a.rs")]);
    assert_eq!(repo.edges(), first);
}

#[test]
fn left_out_a_syntax_error_does_not_panic_and_the_other_files_are_still_answered() {
    let broken = ("src/broken.rs", "fn ((( ;;; {{{ use ]]\n");
    let lib = ("src/lib.rs", "pub mod a;\npub mod b;\npub mod broken;\n");
    let repo = Fixture::repo(&[MANIFEST, lib, RS_A, RS_B_IMPORTS_A, broken]);
    assert_edges(&repo, &[("src/b.rs", "src/a.rs")]);
}

fn scanned_files(repo: &Fixture) -> Vec<String> {
    AelImportGraph.scan(&repo.root).files
}

#[test]
fn files_list_every_production_file_sorted_and_an_isolated_file_stays() {
    let repo = Fixture::repo(&[
        PACKAGE,
        ("src/z.ts", "import \"./a\";\n"),
        TS_A,
        ("src/lonely.ts", "export const l = 1;\n"),
    ]);
    let expected = ["src/a.ts", "src/lonely.ts", "src/z.ts"];
    assert_eq!(scanned_files(&repo), expected);
    assert_edges(&repo, &[("src/z.ts", "src/a.ts")]);
}

#[test]
fn files_leave_out_test_code_and_unparsed_files() {
    let repo = Fixture::repo(&[
        MANIFEST,
        RS_LIB_A_B,
        RS_A,
        RS_B_IMPORTS_A,
        ("src/b/tests.rs", RS_TEST_IMPORTS_A.1),
        ("src/c_tests.rs", RS_TEST_IMPORTS_A.1),
        ("tests/it.rs", RS_TEST_IMPORTS_A.1),
        ("README.md", "# nothing to parse\n"),
    ]);
    assert_eq!(scanned_files(&repo), ["src/a.rs", "src/b.rs", "src/lib.rs"]);
}

#[test]
fn files_of_a_directory_without_a_parsed_file_are_empty() {
    let repo = Fixture::repo(&[("README.md", "# nothing to parse\n")]);
    assert!(scanned_files(&repo).is_empty());
}

#[test]
fn files_are_the_same_on_every_run() {
    let repo = Fixture::repo(&[PACKAGE, TS_A_IMPORTS_B, TS_B]);
    assert_eq!(scanned_files(&repo), scanned_files(&repo));
}

#[test]
fn left_out_a_directory_without_a_parsed_file_answers_an_empty_list() {
    let repo = Fixture::repo(&[("README.md", "# nothing to parse\n")]);
    assert_edges(&repo, &[]);
}

#[test]
fn left_out_a_directory_that_is_not_a_git_repository_is_read_all_the_same() {
    let plain = Fixture::plain(&[PACKAGE, TS_A_IMPORTS_B, TS_B]);
    assert_edges(&plain, &[("src/a.ts", "src/b.ts")]);
}

#[cfg(unix)]
#[test]
fn left_out_a_symbolic_link_pointing_outside_the_repository_is_not_followed() {
    use std::os::unix::fs::symlink;

    let repo = Fixture::empty();
    let outside = repo.base.join("outside");
    fs::create_dir_all(&outside).expect("create the outside directory");
    fs::write(outside.join("ext.ts"), "export const e = 1;\n").expect("write outside file");
    let importer = "import { x } from \"./a\";\nimport { e } from \"./ext\";\nimport { e as f } from \"./linked/ext\";\nexport const y = [x, e, f];\n";
    for (path, contents) in [PACKAGE, TS_A, ("src/b.ts", importer)] {
        repo.write(path, contents);
    }
    symlink(outside.join("ext.ts"), repo.root.join("src/ext.ts")).expect("link a file");
    symlink(&outside, repo.root.join("src/linked")).expect("link a directory");
    repo.git(&["init", "--quiet"]);
    repo.git(&["add", "-A"]);
    assert_edges(&repo, &[("src/b.ts", "src/a.ts")]);
}
