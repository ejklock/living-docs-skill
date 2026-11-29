//! The shared frontmatter write path of the record verbs (`set`, its retitle
//! and renumber, `new`, `fmt`): a targeted line edit of the leading block, a
//! canonical re-serialization, and a read-back guard on the result.

use crate::frontmatter::{frontmatter_block, parse_frontmatter};
use crate::record::{extract_record, to_canonical_markdown, TailValue};
use crate::store::DocStore;
use std::path::Path;

#[cfg(test)]
use crate::commands::reference::{find_record, parse_record_number, parse_record_reference};

/// Writes every `(key, value)` pair into the record at `path`: see
/// [`draft_frontmatter_fields`] for the draft and its read-back guard.
pub(crate) fn set_frontmatter_fields(
    store: &dyn DocStore,
    path: &Path,
    fields: &[(&str, String)],
) -> Result<(), String> {
    set_frontmatter_fields_expecting(store, path, fields, &[])
}

/// Like [`set_frontmatter_fields`], and the guard also requires each
/// `expected` key to read back as exactly the value given, not merely as
/// whatever the rendered line parses to.
pub(crate) fn set_frontmatter_fields_expecting(
    store: &dyn DocStore,
    path: &Path,
    fields: &[(&str, String)],
    expected: &[(&str, TailValue)],
) -> Result<(), String> {
    let draft = draft_frontmatter_fields(store, path, fields, expected)?;
    store.write(path, &draft).map_err(|e| e.to_string())
}

/// Reads the record at `path` once, applies every `(key, value)` pair to its
/// leading frontmatter block in order via [`apply_frontmatter_field`] — a
/// targeted line edit, so comments and the body survive untouched — then
/// routes the block through [`canonicalize_frontmatter`]. Nothing is
/// written: a verb touching several records drafts all of them before
/// writing any. A key absent from the record is inserted at the block's close
/// and the canonical pass moves it into position, so `check` reports no
/// non-canonical-frontmatter finding. Shared by the record verbs so the mutation logic exists once.
///
/// Before returning, the draft is parsed the way the canonical pass parses
/// it ([`extract_record`]) and refused unless every key it did not write
/// reads as before, the body is unchanged (bar a trailing newline the
/// canonical pass appends), each written key reads as its rendered line does
/// on its own, and each `expected` key reads as given.
pub(crate) fn draft_frontmatter_fields(
    store: &dyn DocStore,
    path: &Path,
    fields: &[(&str, String)],
    expected: &[(&str, TailValue)],
) -> Result<String, String> {
    let contents = store.read(path).map_err(|e| e.to_string())?;
    let missing = || format!("{}: missing frontmatter block", path.display());
    let updated = fields
        .iter()
        .try_fold(contents.clone(), |acc, (key, value)| {
            apply_frontmatter_field(&acc, key, value)
        })
        .ok_or_else(missing)?;
    if let Some(key) = unread_key(path, &contents, &updated, fields, expected) {
        return Err(unread_message(path, &updated, fields, &key));
    }
    let canonical = canonicalize_frontmatter(path, &updated).ok_or_else(missing)?;
    match unwritable_key(&updated, &canonical) {
        Some(key) => Err(refusal_message(path, &key)),
        None => Ok(canonical),
    }
}

/// The refusal for a draft that does not read back as intended: it names the
/// written keys and, when the draft's frontmatter still parses, the key whose
/// reading changed. A draft that no longer parses has no single key to blame,
/// so only the written keys are named.
fn unread_message(path: &Path, draft: &str, fields: &[(&str, String)], key: &str) -> String {
    let written: Vec<&str> = fields.iter().map(|(k, _)| *k).collect();
    let written = written.join("', '");
    let parses = frontmatter_block(draft)
        .and_then(parse_frontmatter)
        .is_some();
    if parses {
        format!(
            "{}: '{written}' cannot be written without changing how '{key}' reads in the record's frontmatter; edit the file by hand",
            path.display()
        )
    } else {
        format!(
            "{}: '{written}' cannot be written: the frontmatter would no longer parse as a YAML mapping; edit the file by hand",
            path.display()
        )
    }
}

/// Re-serializes only `contents`' frontmatter block to canonical order via
/// [`extract_record`]/[`to_canonical_markdown`], leaving everything from
/// the closing `---` fence onward byte-identical. `path` only drives
/// typed-identity classification. `None` without a leading frontmatter block.
fn canonicalize_frontmatter(path: &Path, contents: &str) -> Option<String> {
    let block = frontmatter_block(contents)?;
    let tail = &contents["---\n".len() + block.len()..];
    let canonical = to_canonical_markdown(&extract_record(path, contents));
    let canonical_block = frontmatter_block(&canonical)?;
    Some(format!("---\n{canonical_block}{tail}"))
}

/// The shared single-key insert-or-replace frontmatter primitive: replaces
/// `key`'s value via [`set_targeted_value`] when present in the leading
/// block, inserts `key: value` at its close when absent, and returns `None`
/// without a leading `---` fence. Used by [`set_frontmatter_fields`] and by
/// [`crate::commands::new::fill_frontmatter_description`].
pub(crate) fn apply_frontmatter_field(contents: &str, key: &str, value: &str) -> Option<String> {
    let lines: Vec<&str> = contents.lines().collect();
    let close = frontmatter_close_index(&lines)?;
    let prefix = format!("{key}:");

    let mut updated: Vec<String> = lines.iter().map(|&line| line.to_string()).collect();
    match lines[1..close]
        .iter()
        .position(|&line| line.starts_with(&prefix))
    {
        Some(relative_index) => {
            let index = relative_index + 1;
            updated[index] = set_targeted_value(lines[index], &prefix, value);
        }
        None => updated.insert(close, format!("{prefix} {value}")),
    }

    Some(updated.join("\n") + "\n")
}

fn frontmatter_close_index(lines: &[&str]) -> Option<usize> {
    if lines.first() != Some(&"---") {
        return None;
    }
    lines
        .iter()
        .skip(1)
        .position(|&line| line == "---")
        .map(|i| i + 1)
}

/// Replaces the value of a `key: value` frontmatter line, preserving any
/// trailing `# guidance comment` verbatim — mirrors `new.rs::replace_targeted_value`.
fn set_targeted_value(line: &str, prefix: &str, new_value: &str) -> String {
    let rest = line.strip_prefix(prefix).unwrap_or_default();
    match rest.find('#') {
        Some(hash_idx) => format!("{prefix} {new_value} {}", &rest[hash_idx..]),
        None => format!("{prefix} {new_value}"),
    }
}

pub(crate) mod guard;
#[cfg(test)]
use guard::body_changed;
use guard::{refusal_message, unread_key, unwritable_key};
#[cfg(test)]
mod store_tests;
#[cfg(test)]
mod tests;
