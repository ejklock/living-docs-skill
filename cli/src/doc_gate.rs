use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A `git` invocation rooted at `dir`.
pub(crate) fn git_in(dir: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir);
    command
}

/// Whether the git repository holding `dir` runs the doc-gate at commit:
/// its pre-commit file (under `core.hooksPath` when set, else `.git/hooks`)
/// mentions `living-docs` and `check`. `None` outside a git repository.
pub(crate) fn doc_gate_armed(dir: &Path) -> Option<bool> {
    let out = git_in(dir)
        .args(["rev-parse", "--git-path", "hooks"])
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    let hooks = String::from_utf8_lossy(&out.stdout);
    // git prints the path relative to `dir` unless it is already absolute.
    let hook = fs::read_to_string(dir.join(hooks.trim()).join("pre-commit")).unwrap_or_default();
    Some(hook.contains("living-docs") && hook.contains("check"))
}

/// The installed hook files under the repository holding `dir` whose bytes
/// differ from the copy this binary embeds, as paths relative to the
/// repository root: each `.living-docs/hooks/*.sh` with an embedded
/// counterpart, and `.githooks/pre-commit`. Empty outside a git repository
/// and when no hook is installed.
pub(crate) fn stale_hooks(dir: &Path) -> Vec<String> {
    let Some(root) = repo_root(dir) else {
        return Vec::new();
    };
    let mut candidates: Vec<String> = fs::read_dir(root.join(".living-docs/hooks"))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".sh"))
        .map(|name| format!(".living-docs/hooks/{name}"))
        .collect();
    candidates.push(".githooks/pre-commit".to_string());
    candidates.retain(|relative| differs_from_embedded(&root, relative));
    candidates.sort();
    candidates
}

fn repo_root(dir: &Path) -> Option<PathBuf> {
    let out = git_in(dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    Some(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
}

/// Whether the installed file at `relative` exists and its bytes differ from
/// the embedded hook asset of the same basename; a file with no embedded
/// counterpart does not differ.
fn differs_from_embedded(root: &Path, relative: &str) -> bool {
    let basename = relative.rsplit('/').next().unwrap_or(relative);
    let Some(embedded) = living_docs_core::guide::asset(&format!("living-docs/hooks/{basename}"))
    else {
        return false;
    };
    fs::read(root.join(relative)).is_ok_and(|installed| {
        installed != embedded.as_ref() && is_living_docs_copy(relative, &installed)
    })
}

/// Whether the file is a living-docs copy: everything under
/// `.living-docs/hooks` is; the shared `.githooks/pre-commit` counts only
/// when it announces the doc-gate, so a hand-written hook is never reported.
fn is_living_docs_copy(relative: &str, bytes: &[u8]) -> bool {
    if relative.starts_with(".living-docs/") {
        return true;
    }
    let text = String::from_utf8_lossy(bytes);
    text.contains("living-docs") && text.contains("doc-gate")
}
