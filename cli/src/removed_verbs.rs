//! The hint for a verb the grouped command surface removed (`living-docs set
//! …`, `living-docs write supersede …`). The CLI never runs the old name and
//! keeps clap's exit code; the hint shows the command that replaces it, built
//! from the process argv with the caller's remaining arguments kept.

use crate::args::split_reference::{argv_words, first_positional, shell_quote};
use std::ffi::OsString;

/// The grouped words that replace a removed top-level verb, or `None` when
/// the name was never a verb.
fn grouped(verb: &str) -> Option<&'static [&'static str]> {
    match verb {
        "new" => Some(&["write", "new"]),
        "set" => Some(&["write", "set"]),
        "guide" => Some(&["read", "guide"]),
        "index" => Some(&["manage", "index"]),
        "fmt" => Some(&["manage", "fmt"]),
        "install" => Some(&["manage", "install"]),
        "uninstall" => Some(&["manage", "uninstall"]),
        "completions" => Some(&["manage", "completions"]),
        _ => None,
    }
}

fn quoted(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| shell_quote(word)).collect()
}

fn hint_line(verb: &str, command: &[String]) -> String {
    format!(
        "hint: `{verb}` was removed; use: living-docs {}",
        command.join(" ")
    )
}

/// The hint for a retirement verb: `supersede <old> <new>`, at the top level
/// or below `write`, maps to retiring `<old>` with
/// `write set <old> status Deprecated`; `<ref>` stands in for an absent `<old>`.
fn retire_hint(verb: &str, before: &[&str], rest: &[&str]) -> String {
    let mut command = quoted(before);
    command.extend(["write".to_string(), "set".to_string()]);
    let reference = rest.iter().find(|word| !word.starts_with('-'));
    command.push(reference.map_or("<ref>".to_string(), |word| shell_quote(word)));
    command.extend(["status".to_string(), "Deprecated".to_string()]);
    hint_line(verb, &command)
}

/// The one-line hint for a removed verb, or `None` when the argv holds none.
/// Global options before the verb are kept.
pub(crate) fn hint(argv: &[OsString]) -> Option<String> {
    let words = argv_words(argv)?;
    let at = first_positional(&words)?;
    let verb = words[at];
    if verb == "supersede" {
        return Some(retire_hint(verb, &words[..at], &words[at + 1..]));
    }
    if verb == "write" && words.get(at + 1) == Some(&"supersede") {
        return Some(retire_hint(
            "write supersede",
            &words[..at],
            &words[at + 2..],
        ));
    }
    let mut command = quoted(&words[..at]);
    command.extend(quoted(grouped(verb)?));
    command.extend(quoted(&words[at + 1..]));
    Some(hint_line(verb, &command))
}
