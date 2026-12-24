//! `dated-note` advisory: an Accepted decision holds a paragraph or a quote
//! that opens as a dated note, such as "Note (2026-11-28): …". An Accepted
//! decision is edited in place and git keeps the earlier text, so a note
//! beside the old text leaves two versions of one rule, and the next author
//! copies the form. A dated bullet and a sentence that only holds a date are
//! not notes. It never fails the gate.

use super::records::{for_each_readable_record, frontmatter_scalar};
use super::{kinds, Reporter};
use crate::doc_type;
use crate::record::strip_frontmatter;
use crate::store::DocStore;
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::path::PathBuf;

/// The words that open a dated note, in lower case.
const OPENINGS: &[&str] = &[
    "note",
    "update",
    "updated",
    "amended",
    "amendment",
    "corrected",
    "correction",
];

pub(crate) fn check_dated_notes(store: &dyn DocStore, all_md: &[PathBuf], reporter: &mut Reporter) {
    for_each_readable_record(store, all_md, |f, contents| {
        if !is_accepted_decision(&contents) {
            return;
        }
        let body = strip_frontmatter(&contents);
        let body_start = contents.len() - body.len();
        for (text, offset) in paragraphs(body) {
            if !opens_a_dated_note(&text) {
                continue;
            }
            let line = contents[..body_start + offset].matches('\n').count() + 1;
            reporter.advise(
                f,
                kinds::DATED_NOTE,
                format!(
                    "line {line} opens a dated note; an Accepted ADR is edited in place, so write what holds now into its text and drop the note (git history keeps the earlier text)"
                ),
            );
        }
    });
}

fn is_accepted_decision(contents: &str) -> bool {
    let is_decision = frontmatter_scalar(contents, "type")
        .and_then(|declared| doc_type::spec_for_frontmatter(&declared))
        .is_some_and(|spec| spec.frontmatter == "ADR");
    is_decision
        && frontmatter_scalar(contents, "status")
            .is_some_and(|status| status.eq_ignore_ascii_case("accepted"))
}

/// The plain text and the byte offset of each paragraph of `body` outside a
/// list, quoted ones included.
fn paragraphs(body: &str) -> Vec<(String, usize)> {
    let mut found = Vec::new();
    let mut open: Option<(String, usize)> = None;
    let mut items = 0usize;
    for (event, span) in Parser::new(body).into_offset_iter() {
        match event {
            Event::Start(Tag::Item) => items += 1,
            Event::End(TagEnd::Item) => items -= 1,
            Event::Start(Tag::Paragraph) if items == 0 => open = Some((String::new(), span.start)),
            Event::End(TagEnd::Paragraph) => found.extend(open.take()),
            inline => {
                if let Some((paragraph, _)) = &mut open {
                    paragraph.push_str(plain_text(&inline));
                }
            }
        }
    }
    found
}

/// The characters an inline event shows, a line break being one space.
fn plain_text<'a>(event: &'a Event) -> &'a str {
    match event {
        Event::Text(text) | Event::Code(text) => text,
        Event::SoftBreak | Event::HardBreak => " ",
        _ => "",
    }
}

/// Whether `text` opens with one of [`OPENINGS`] and then, past punctuation
/// and an "on", a `YYYY-MM-DD` date. A leading `[!KIND]` alert mark is skipped.
fn opens_a_dated_note(text: &str) -> bool {
    let text = text
        .strip_prefix("[!")
        .and_then(|alert| alert.split_once(']'))
        .map_or(text, |(_, rest)| rest)
        .trim_start();
    let word_end = text
        .find(|c: char| !c.is_alphabetic())
        .unwrap_or(text.len());
    let (word, rest) = text.split_at(word_end);
    let rest = rest.trim_start_matches([' ', ':', ',', '(', '-', '–', '—']);
    OPENINGS.contains(&word.to_lowercase().as_str())
        && starts_with_date(rest.strip_prefix("on ").unwrap_or(rest))
}

fn starts_with_date(text: &str) -> bool {
    let shape = "dddd-dd-dd";
    text.len() >= shape.len()
        && text.bytes().zip(shape.bytes()).all(|(byte, expected)| {
            if expected == b'd' {
                byte.is_ascii_digit()
            } else {
                byte == expected
            }
        })
}

#[cfg(test)]
mod tests;
