//! The `cited-path-changed` advisory through the binary and the distributed
//! pre-commit hook: a commit that changes only code names the live view, rule,
//! constitution or PRD that cites the changed file, with the line to read
//! again, and never fails.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

mod common;
use common::{living_docs, write};

const RULE: &str = "context/adapters.md";

/// A repository whose committed bundle passes the gate and whose one domain
/// rule cites `src/adapters/x.ts` from the package root, on line 10.
fn repository(label: &str) -> common::Scratch {
    let docs = common::temp_bundle("cited-path-changed", label);
    let root = docs.root().to_path_buf();
    write(&docs, "index.md", "# Docs\n");
    write(
        &docs,
        RULE,
        "---\ntype: Context\ntitle: Adapters\ndescription: The adapters.\ntimestamp: 2026-01-01T00:00:00Z\n---\n\n# Adapters\n\nThe retry lives in `src/adapters/x.ts`.\n",
    );
    common::index_bundle(&docs);
    write(&root, "pkg/src/adapters/x.ts", "1\n");
    write(&root, "pkg/src/adapters/y.ts", "1\n");
    git(&root, &["init", "-q"], &[]);
    git(&root, &["add", "-A"], &[]);
    let commit = git(&root, &["commit", "-q", "-m", "base"], &[]);
    assert!(commit.status.success(), "{commit:?}");
    arm(&root);
    docs
}

fn arm(root: &Path) {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills/living-docs/hooks/pre-commit");
    let hook = root.join(".git/hooks/pre-commit");
    fs::copy(source, &hook).expect("the repo ships a pre-commit hook");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).expect("hook is executable");
    }
}

fn git(repo: &Path, args: &[&str], vars: &[(&str, &str)]) -> Output {
    let binary = PathBuf::from(env!("CARGO_BIN_EXE_living-docs"));
    let bin_dir = binary.parent().expect("the test binary has a directory");
    Command::new("git")
        .current_dir(repo)
        .env_clear()
        .env("HOME", repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("PATH", format!("{}:/usr/bin:/bin", bin_dir.display()))
        .env("GIT_AUTHOR_NAME", "T")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "T")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .envs(vars.iter().copied())
        .args(args)
        .output()
        .expect("failed to run git")
}

fn printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn commit_change(docs: &common::Scratch, path: &str, vars: &[(&str, &str)]) -> Output {
    write(docs.root(), path, "2\n");
    git(docs.root(), &["add", path], &[]);
    git(docs.root(), &["commit", "-q", "-m", "x"], vars)
}

fn check(docs: &common::Scratch, args: &[&str], stdin: &[u8]) -> Output {
    let mut child = living_docs()
        .current_dir(docs.root())
        .arg("check")
        .args(args)
        .args(["--", "docs"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to run living-docs check");
    child.stdin.take().unwrap().write_all(stdin).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn a_code_only_commit_names_the_rule_and_the_line_and_passes_in_both_modes() {
    let modes: [&[(&str, &str)]; 2] = [&[], &[("LIVING_DOCS_CHECK_CHANGED_ONLY", "1")]];
    for (number, vars) in modes.iter().enumerate() {
        let docs = repository(&format!("both-{number}"));

        let output = commit_change(&docs, "pkg/src/adapters/x.ts", vars);

        let text = printed(&output);
        assert_eq!(output.status.code(), Some(0), "{text}");
        assert!(text.contains("CITED-PATH-CHANGED"), "{text}");
        assert!(text.contains(RULE), "{text}");
        assert!(text.contains("line 10 `src/adapters/x.ts`"), "{text}");
    }
}

#[test]
fn a_commit_of_code_no_rule_cites_prints_nothing() {
    let docs = repository("uncited");

    let output = commit_change(&docs, "pkg/src/adapters/y.ts", &[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(printed(&output), "");
}

#[test]
fn the_text_report_points_at_the_advisories_flag_only_for_what_a_rerun_lists() {
    let docs = repository("hint");
    let args = ["--plain", "--changed-inputs-from", "-"];

    let output = check(&docs, &args, b"pkg/src/adapters/x.ts\0");

    let text = printed(&output);
    assert_eq!(output.status.code(), Some(0), "{text}");
    assert_eq!(text.matches("line 10").count(), 1, "{text}");
    assert!(!text.contains("--advisories"), "{text}");
}

#[test]
fn a_check_told_of_no_changed_path_never_advises_it() {
    let docs = repository("untold");

    let output = check(&docs, &["--json", "--advisories"], b"");

    assert!(
        !printed(&output).contains("cited-path-changed"),
        "{output:?}"
    );
}
