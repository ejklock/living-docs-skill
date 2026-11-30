mod common;

use common::mcp_session::Session;
use common::{index_bundle, living_docs, run_check, temp_bundle, write, Scratch};
use serde_json::json;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};

fn record(title: &str) -> String {
    format!(
        "---\ntype: Context\ntitle: {title}\ndescription: A record.\ntimestamp: 2026-01-01T00:00:00Z\n---\n\n# {title}\n\n## Terms\n\nOld text.\n"
    )
}

fn bundle(label: &str) -> Scratch {
    let docs = temp_bundle("reference-nested-paths", label);
    write(&docs, "context/glossary.md", &record("Glossary"));
    write(&docs, "context/registry/registry.md", &record("Registry"));
    index_bundle(&docs);
    docs
}

fn set_section(root: &Path, reference: &str, text: &str) -> Output {
    set_section_in(root, "docs", reference, text)
}

fn set_section_in(cwd: &Path, docs_dir: &str, reference: &str, text: &str) -> Output {
    let mut child = living_docs()
        .current_dir(cwd)
        .args(["--docs-dir", docs_dir, "write", "set", reference])
        .args(["section", "Terms", "--from", "-", "--plain"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn forms(docs: &Path, rel: &str) -> Vec<String> {
    vec![
        format!("docs/context/{rel}"),
        format!("./context/{rel}"),
        format!("context/{rel}"),
        format!("./docs/context/{rel}"),
        docs.canonicalize()
            .unwrap()
            .join("context")
            .join(rel)
            .to_str()
            .unwrap()
            .to_owned(),
    ]
}

fn text(docs: &Path, rel: &str) -> String {
    fs::read_to_string(docs.join("context").join(rel)).unwrap()
}

#[test]
fn nested_path_forms() {
    let scratch = bundle("forms");
    let root = scratch.root();
    for rel in ["glossary.md", "registry/registry.md"] {
        for (n, form) in forms(&scratch, rel).iter().enumerate() {
            let new = format!("Cli text {n}.");
            let out = set_section(root, form, &format!("{new}\n"));
            assert!(out.status.success(), "{form}: {out:?}");
            assert!(text(&scratch, rel).contains(&new), "{form}");
        }
    }
    let checked = run_check(&scratch);
    assert_eq!(checked.status.code(), Some(0), "{checked:?}");
}

struct RestoreDir(std::path::PathBuf);

impl Drop for RestoreDir {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.0);
    }
}

#[test]
fn nested_path_forms_through_the_mcp_write_tool() {
    let scratch = bundle("mcp");
    let _restore = RestoreDir(std::env::current_dir().unwrap());
    std::env::set_current_dir(scratch.root()).unwrap();
    let mut session = Session::start(Path::new("docs"));
    session.initialize();
    let mut id = 2;
    for rel in ["glossary.md", "registry/registry.md"] {
        for (n, form) in forms(&scratch, rel).iter().enumerate() {
            let new = format!("Mcp text {n}.");
            let args =
                json!({"operation": "set", "reference": form, "heading": "Terms", "text": new});
            let result = session.call(id, "write", &args);
            id += 1;
            assert_ne!(result["isError"], json!(true), "{form}: {result}");
            assert!(text(&scratch, rel).contains(&new), "{form}");
        }
    }
    let checked = run_check(&scratch);
    assert_eq!(checked.status.code(), Some(0), "{checked:?}");
}

#[cfg(unix)]
#[test]
fn nested_path_refusals() {
    let scratch = bundle("refusals");
    let root = scratch.root();
    let outside = root.join("outside.md");
    fs::write(&outside, record("Outside")).unwrap();
    std::os::unix::fs::symlink(&outside, scratch.join("context/link.md")).unwrap();
    let outside_form = format!("{}/context/glossary.md", root.join("elsewhere").display());
    let cases = [
        outside_form.as_str(),
        "docs/context/../../outside.md",
        "docs/context/link.md",
        "docs/context/nope.md",
    ];
    for form in cases {
        let before = text(&scratch, "glossary.md");
        let out = set_section(root, form, "Changed.\n");
        assert_eq!(out.status.code(), Some(2), "{form}: {out:?}");
        assert_eq!(text(&scratch, "glossary.md"), before);
        assert_eq!(fs::read_to_string(&outside).unwrap(), record("Outside"));
    }
    let missing = set_section(root, "docs/context/nope.md", "x\n");
    let stderr = String::from_utf8_lossy(&missing.stderr);
    assert!(stderr.contains("ending in .md"), "{stderr}");
    assert!(!stderr.contains("NNNN-slug"), "{stderr}");
}

#[cfg(unix)]
#[test]
fn nested_path_docs_dir_dot_from_inside_the_bundle() {
    let scratch = bundle("docs-dir-dot");
    let before = text(&scratch, "glossary.md");
    let outside = set_section_in(&scratch, ".", "/context/glossary.md", "Rooted.\n");
    assert_eq!(outside.status.code(), Some(2), "{outside:?}");
    assert_eq!(text(&scratch, "glossary.md"), before);
    let absolute = forms(&scratch, "glossary.md").pop().unwrap();
    for (n, form) in [
        absolute.as_str(),
        "./context/glossary.md",
        "context/glossary.md",
    ]
    .iter()
    .enumerate()
    {
        let new = format!("Dot text {n}.");
        let out = set_section_in(&scratch, ".", form, &format!("{new}\n"));
        assert!(out.status.success(), "{form}: {out:?}");
        assert!(text(&scratch, "glossary.md").contains(&new), "{form}");
    }
    let checked = run_check(&scratch);
    assert_eq!(checked.status.code(), Some(0), "{checked:?}");
}
