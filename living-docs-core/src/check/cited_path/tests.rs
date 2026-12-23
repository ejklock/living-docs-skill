use super::*;
use crate::test_support::MapStore;

fn record(kind: &str, status: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: T\nstatus: {status}\n---\n\n# T\n\n{body}\n")
}

fn view(body: &str) -> String {
    record("Architecture View", "", body)
}

/// The file and message of each advisory `changed` earns over `files`.
fn advised(files: &[(&str, &str)], changed: &[&str]) -> Vec<(String, String)> {
    let (store, _) = MapStore::seeded(files);
    let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
    changed_citations(&store, Path::new("docs"), &changed)
        .into_iter()
        .inspect(|advisory| assert_eq!(advisory.kind, kinds::CITED_PATH_CHANGED))
        .map(|advisory| (advisory.file, advisory.message))
        .collect()
}

fn advised_view(body: &str, changed: &[&str]) -> Vec<String> {
    let found = advised(&[("docs/architecture/a.md", &view(body))], changed);
    found.into_iter().map(|(_, message)| message).collect()
}

#[test]
fn a_changed_file_is_named_with_the_line_that_cites_it_from_a_package_root() {
    let found = advised(
        &[(
            "docs/architecture/a.md",
            &view("Prose.\n\nSee `src/adapters/x.ts:12`."),
        )],
        &["pkg/runner/src/adapters/x.ts"],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "docs/architecture/a.md");
    assert!(
        found[0].1.contains("line 11 `src/adapters/x.ts`"),
        "{found:?}"
    );
    assert!(
        found[0].1.contains("pkg/runner/src/adapters/x.ts"),
        "{found:?}"
    );
}

#[test]
fn a_tail_that_starts_inside_a_segment_is_another_file() {
    assert_eq!(advised_view("`src/x.ts`", &["pkg/src/x.ts"]).len(), 1);
    assert!(advised_view("`src/x.ts`", &["pkg/src/xx.ts"]).is_empty());
    assert!(advised_view("`src/x.ts`", &["pkg/asrc/x.ts"]).is_empty());
}

#[test]
fn a_cited_directory_or_a_pattern_is_not_a_cited_file() {
    for cited in ["`src/`", "`src/NNNN-x.ts`", "`src/.../x.ts`"] {
        let changed = ["src/x.ts", "src/NNNN-x.ts", "src/.../x.ts"];
        assert!(advised_view(cited, &changed).is_empty(), "{cited}");
    }
}

#[test]
fn only_a_live_record_that_describes_the_code_of_today_is_advised() {
    let body = "`src/x.ts`";
    let found = advised(
        &[
            ("docs/adr/0001-a.md", &record("ADR", "Accepted", body)),
            ("docs/architecture/a.md", &view(body)),
            ("docs/constitution.md", &record("Constitution", "", body)),
            ("docs/context/r.md", &record("Context", "", body)),
            ("docs/issues/0001-i.md", &record("Issue", "open", body)),
            ("docs/prd/0001-p.md", &record("PRD", "Accepted", body)),
            ("docs/prd/0002-q.md", &record("PRD", "Deprecated", body)),
            (
                "docs/research/0001-n.md",
                &record("Research", "Accepted", body),
            ),
        ],
        &["src/x.ts"],
    );
    let mut files: Vec<&str> = found.iter().map(|(file, _)| file.as_str()).collect();
    files.sort_unstable();
    assert_eq!(
        files,
        [
            "docs/architecture/a.md",
            "docs/constitution.md",
            "docs/context/r.md",
            "docs/prd/0001-p.md",
        ]
    );
}

#[test]
fn a_changed_record_of_the_bundle_is_not_changed_code() {
    let files = [
        ("docs/adr/0001-a.md", record("ADR", "Accepted", "b")),
        (
            "docs/architecture/a.md",
            view("`docs/adr/0001-a.md` and `docs/architecture/model.tla`"),
        ),
    ];
    let files = files.each_ref().map(|(path, text)| (*path, text.as_str()));
    assert!(advised(&files, &["docs/adr/0001-a.md"]).is_empty());
    assert_eq!(advised(&files, &["docs/architecture/model.tla"]).len(), 1);
}

#[test]
fn one_record_gets_one_advisory_naming_every_changed_citation() {
    let found = advised_view(
        "`src/a.ts`\n\n`src/b.ts`\n\n`src/c.ts` and `src/a.ts` again",
        &["src/c.ts", "src/a.ts", "src/other.ts"],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].ends_with("line 9 `src/a.ts`, line 13 `src/c.ts`"),
        "{found:?}"
    );
}

#[test]
fn a_path_no_record_can_cite_and_an_empty_list_are_silent() {
    assert!(advised_view("`src/x.ts`", &[]).is_empty());
    assert!(advised_view("`src/x.ts`", &["/src/x.ts", "a/../src/x.ts", ""]).is_empty());
}
