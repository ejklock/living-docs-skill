//! The hint for a top-level verb the grouped command surface removed
//! (`living-docs set …`). The CLI never runs the old name and keeps clap's
//! exit code; the hint shows the grouped command that replaces it, built
//! from the process argv with the caller's remaining arguments kept.

use crate::args::split_reference::{argv_words, first_positional, shell_quote};
use std::ffi::OsString;

/// The grouped words that replace a removed top-level verb, or `None` when
/// the name was never a verb.
fn grouped(verb: &str) -> Option<&'static [&'static str]> {
    match verb {
        "new" => Some(&["write", "new"]),
        "set" | "supersede" => Some(&["write", "set"]),
        "guide" => Some(&["read", "guide"]),
        "index" => Some(&["manage", "index"]),
        "fmt" => Some(&["manage", "fmt"]),
        "install" => Some(&["manage", "install"]),
        "uninstall" => Some(&["manage", "uninstall"]),
        "completions" => Some(&["manage", "completions"]),
        _ => None,
    }
}

/// The one-line hint for a removed top-level verb, or `None` when the first
/// positional word of argv is not one. Global options before the verb are
/// kept. `supersede <old> <new>` maps to retiring `<old>` with
/// `write set <old> status Deprecated`.
pub(crate) fn hint(argv: &[OsString]) -> Option<String> {
    let words = argv_words(argv)?;
    let at = first_positional(&words)?;
    let verb = words[at];
    let mut fixed: Vec<&str> = words[..at].to_vec();
    fixed.extend(grouped(verb)?);
    let rest = &words[at + 1..];
    let mut command: Vec<String> = fixed.iter().map(|word| shell_quote(word)).collect();
    if verb == "supersede" {
        let reference = rest.iter().find(|word| !word.starts_with('-'));
        command.push(reference.map_or("<ref>".to_string(), |word| shell_quote(word)));
        command.extend(["status".to_string(), "Deprecated".to_string()]);
    } else {
        command.extend(rest.iter().map(|word| shell_quote(word)));
    }
    Some(format!(
        "hint: `{verb}` was removed; use: living-docs {}",
        command.join(" ")
    ))
}
