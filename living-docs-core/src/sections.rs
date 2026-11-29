//! Heading lookup over a record's body, shared by every consumer that asks
//! which declared sections a record carries (`check`'s required-section pass,
//! `read`'s tiered disclosure).

use std::collections::HashMap;

use crate::doc_type::{SectionSpec, Tier};
use crate::fence::{toggle_fence, Fence};
use crate::frontmatter::{frontmatter_block, read_scalar_strict};

/// The heading names a record's body carries, in order, trimmed and in their
/// written case. The record's own title heading — the first heading, when its
/// text equals the `title` frontmatter — and any line inside a fenced code
/// block are not sections and never appear.
pub(crate) fn heading_names(contents: &str) -> Vec<String> {
    let mut names: Vec<String> = classified(body_of(contents))
        .into_iter()
        .filter_map(|(_, heading)| heading.map(|(_, text)| text))
        .collect();
    let title = frontmatter_block(contents).and_then(|block| read_scalar_strict(block, "title"));
    if let (Some(first), Some(title)) = (names.first(), title) {
        if heading_text(first) == title {
            names.remove(0);
        }
    }
    names
}

/// Every heading outside a fenced code block as (file line, level, text),
/// the title heading included, in order. Lines count from 1 in the whole
/// file, frontmatter included.
pub(crate) fn heading_lines(contents: &str) -> Vec<(usize, usize, String)> {
    let body = body_of(contents);
    let offset = contents.len() - body.len();
    let first = contents[..offset].matches('\n').count() + 1;
    classified(body)
        .into_iter()
        .enumerate()
        .filter_map(|(index, (_, heading))| {
            heading.map(|(level, text)| (index + first, level, text))
        })
        .collect()
}

/// A heading's text with its leading heading marks and the `NNNN. ` number
/// prefix the templates write stripped, so it compares against a bare title.
pub(crate) fn heading_text(heading: &str) -> &str {
    let text = heading.trim_start_matches('#').trim();
    text.split_once(". ")
        .filter(|(number, _)| number.len() == 4 && number.chars().all(|c| c.is_ascii_digit()))
        .map_or(text, |(_, rest)| rest)
}

/// Whether `names` carries `wanted`, compared exactly but case-insensitively.
pub(crate) fn has_section(names: &[String], wanted: &str) -> bool {
    names.iter().any(|name| name.eq_ignore_ascii_case(wanted))
}

/// `body` with every section the schema marks `Detail` removed, content and
/// deeper subheadings included. The title, the preamble and any heading the
/// schema does not name stay. A section ends at the next heading of its own
/// level or higher; fenced lines are content, never boundaries.
pub(crate) fn contract_body(body: &str, schema: &[SectionSpec]) -> String {
    let mut kept = String::new();
    let mut dropping: Option<usize> = None;
    for (line, heading) in classified(body) {
        if let Some((level, text)) = heading {
            if dropping.is_some_and(|open| level <= open) {
                dropping = None;
            }
            if dropping.is_none() && is_detail(schema, &text) {
                dropping = Some(level);
            }
        }
        if dropping.is_none() {
            kept.push_str(line);
        }
    }
    kept
}

/// `contents` with the section headed `heading` given `text` as its content.
/// The match is the one [`has_section`] uses, so a heading `check` recognizes
/// is a heading found here. An existing section keeps its heading line and
/// loses everything up to the next heading of its own level or higher,
/// deeper subsections included; an absent one is appended at the end, at the
/// level most of the record's sections use (`##` when it has none).
pub(crate) fn replace_or_append_section(contents: &str, heading: &str, text: &str) -> String {
    let (front, body) = contents.split_at(contents.len() - body_of(contents).len());
    let lines = classified(body);
    let sections = section_headings(contents, &lines);
    let text = format!("{}\n", text.trim_end());
    let Some((start, end)) = section_span(&sections, lines.len(), heading) else {
        let marks = "#".repeat(dominant_level(&sections));
        return format!("{}\n\n{marks} {heading}\n\n{text}", contents.trim_end());
    };
    let joined = |range: &[(&str, Option<(usize, String)>)]| -> String {
        range.iter().map(|(line, _)| *line).collect()
    };
    let kept = joined(&lines[..=start]);
    let rest = joined(&lines[end..]);
    let gap = if rest.is_empty() { "" } else { "\n" };
    format!("{front}{}\n\n{text}{gap}{rest}", kept.trim_end())
}

/// The reason `heading` cannot name a section of `contents`, or `None` when
/// it can. It is refused when the record holds it twice at one level, the
/// message naming each line, and when it is absent but a heading of the level
/// an appended section would use only extends it with ` (`: either would
/// leave two sections for one concept. Matching is [`has_section`]'s.
pub(crate) fn section_refusal(contents: &str, heading: &str) -> Option<String> {
    let (front, body) = contents.split_at(contents.len() - body_of(contents).len());
    let lines = classified(body);
    let sections = section_headings(contents, &lines);
    let offset = front.matches('\n').count() + 1;
    let found: Vec<_> = sections
        .iter()
        .filter(|(_, _, name)| name.eq_ignore_ascii_case(heading))
        .collect();
    if found.is_empty() {
        return extended_heading(&sections, heading).map(|name| {
            format!("section '{heading}' is absent but the record has '{name}'; name that heading in full to replace it, or choose a different name to append a new section")
        });
    }
    let same_level = |level: usize| found.iter().filter(|(_, other, _)| *other == level).count();
    let repeated: Vec<String> = found
        .iter()
        .filter(|(_, level, _)| same_level(*level) > 1)
        .map(|(index, _, _)| (index + offset).to_string())
        .collect();
    (!repeated.is_empty()).then(|| {
        format!(
            "section '{heading}' occurs more than once at one level, on lines {}; remove the duplicates by editing the body",
            repeated.join(", ")
        )
    })
}

fn extended_heading<'a>(sections: &[(usize, usize, &'a str)], heading: &str) -> Option<&'a str> {
    let level = dominant_level(sections);
    sections
        .iter()
        .filter(|(_, found, _)| *found == level)
        .map(|(_, _, name)| *name)
        .find(|name| {
            name.get(..heading.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(heading))
                && name[heading.len()..].starts_with(" (")
        })
}

/// `text` without its first non-blank line when that line is `heading` at the
/// level the section uses in `contents` (the level an appended one would use
/// when absent): the author meant that section, whose heading line is kept.
pub(crate) fn without_leading_heading<'t>(contents: &str, heading: &str, text: &'t str) -> &'t str {
    let lines = classified(body_of(contents));
    let sections = section_headings(contents, &lines);
    let level = sections
        .iter()
        .find(|(_, _, name)| name.eq_ignore_ascii_case(heading))
        .map_or_else(|| dominant_level(&sections), |(_, level, _)| *level);
    let mut consumed = 0;
    for line in text.split_inclusive('\n') {
        consumed += line.len();
        if line.trim().is_empty() {
            continue;
        }
        return match heading_of(line) {
            Some((found, name)) if found == level && name.eq_ignore_ascii_case(heading) => {
                text[consumed..].trim_start_matches('\n')
            }
            _ => text,
        };
    }
    text
}

/// The line range of the section headed `heading`, from its heading line to
/// the next heading of its own level or higher (or `total` lines), matched as
/// [`has_section`] matches.
fn section_span(
    sections: &[(usize, usize, &str)],
    total: usize,
    heading: &str,
) -> Option<(usize, usize)> {
    let &(start, level, _) = sections
        .iter()
        .find(|(_, _, name)| name.eq_ignore_ascii_case(heading))?;
    let end = sections
        .iter()
        .find(|(index, other, _)| *index > start && *other <= level)
        .map_or(total, |(index, _, _)| *index);
    Some((start, end))
}

/// The headings, written as `#### Text`, that the section headed `heading`
/// holds below its own heading line and `text` does not carry. Children and
/// the headings of `text` match as a multiset of level and case-insensitive
/// text: each heading of `text` carries at most one child, so a section holding
/// two same-named children needs two copies. A heading inside a code block is
/// neither a child nor a carrier. An absent section holds no children.
pub(crate) fn missing_children(contents: &str, heading: &str, text: &str) -> Vec<String> {
    let (_, body) = contents.split_at(contents.len() - body_of(contents).len());
    let lines = classified(body);
    let sections = section_headings(contents, &lines);
    let Some((start, end)) = section_span(&sections, lines.len(), heading) else {
        return Vec::new();
    };
    let mut carried: HashMap<(usize, String), usize> = HashMap::new();
    for (level, found) in classified(text).into_iter().filter_map(|(_, found)| found) {
        *carried.entry((level, found.to_lowercase())).or_default() += 1;
    }
    sections
        .iter()
        .filter(|(index, _, _)| *index > start && *index < end)
        .filter(
            |(_, level, name)| match carried.get_mut(&(*level, name.to_lowercase())) {
                Some(copies) if *copies > 0 => {
                    *copies -= 1;
                    false
                }
                _ => true,
            },
        )
        .map(|(_, level, name)| format!("{} {name}", "#".repeat(*level)))
        .collect()
}

/// Every non-title heading as (line index, level, text), the record's own
/// title heading — the first heading, when its text equals the `title`
/// frontmatter — left out as [`heading_names`] leaves it out.
fn section_headings<'a>(
    contents: &str,
    lines: &'a [(&str, Option<(usize, String)>)],
) -> Vec<(usize, usize, &'a str)> {
    let title = frontmatter_block(contents).and_then(|block| read_scalar_strict(block, "title"));
    let mut headings = lines
        .iter()
        .enumerate()
        .filter_map(|(index, (_, heading))| {
            heading
                .as_ref()
                .map(|(level, text)| (index, *level, text.as_str()))
        })
        .collect::<Vec<_>>();
    if let (Some(first), Some(title)) = (headings.first(), title) {
        if heading_text(first.2) == title {
            headings.remove(0);
        }
    }
    headings
}

fn dominant_level(sections: &[(usize, usize, &str)]) -> usize {
    (1..=6)
        .rev()
        .max_by_key(|level| sections.iter().filter(|(_, l, _)| l == level).count())
        .filter(|level| sections.iter().any(|(_, l, _)| l == level))
        .unwrap_or(2)
}

fn is_detail(schema: &[SectionSpec], name: &str) -> bool {
    schema
        .iter()
        .any(|spec| spec.tier == Tier::Detail && spec.name.eq_ignore_ascii_case(name))
}

/// Each line, terminator kept, paired with its heading level and text when it
/// is a heading outside any fenced code block.
fn classified(body: &str) -> Vec<(&str, Option<(usize, String)>)> {
    let mut fence: Fence = None;
    body.split_inclusive('\n')
        .map(|line| {
            if toggle_fence(line, &mut fence) || fence.is_some() {
                return (line, None);
            }
            (line, heading_of(line))
        })
        .collect()
}

fn body_of(contents: &str) -> &str {
    match frontmatter_block(contents) {
        Some(block) => &contents[("---\n".len() + block.len() + "\n---".len())..],
        None => contents,
    }
}

fn heading_of(line: &str) -> Option<(usize, String)> {
    if line.starts_with('\t') || line.starts_with("    ") {
        return None;
    }
    let trimmed = line.trim();
    let text = trimmed.trim_start_matches('#');
    let marks = trimmed.len() - text.len();
    ((1..=6).contains(&marks) && text.starts_with(' ')).then(|| (marks, text.trim().to_owned()))
}

#[cfg(test)]
mod tests;
