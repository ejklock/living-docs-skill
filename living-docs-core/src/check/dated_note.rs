//! `dated-note` advisory: an Accepted decision holds an amendment beside its
//! text instead of in it. Three forms count: a paragraph or a quote that opens
//! as a dated note, such as "Note (2026-11-28): …"; a heading that opens the
//! same way; and a quote that opens with "Amended" or "Amended by", dated or
//! not. An Accepted decision is edited in place and git keeps the earlier
//! text, so an amendment beside the old text leaves the reader to work out
//! which one holds, and the next author copies the form. The text of a bullet
//! and a sentence that only holds a date are not notes. It never fails the
//! gate.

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
    "annotation",
];

/// A paragraph or a heading of a body.
struct Block {
    text: String,
    /// Where it starts in the body, in bytes.
    offset: usize,
    /// Whether it is a paragraph inside a quote.
    quoted: bool,
}

pub(crate) fn check_dated_notes(store: &dyn DocStore, all_md: &[PathBuf], reporter: &mut Reporter) {
    for_each_readable_record(store, all_md, |f, contents| {
        if !is_accepted_decision(&contents) {
            return;
        }
        let body = strip_frontmatter(&contents);
        let body_start = contents.len() - body.len();
        for block in blocks(body) {
            if !opens_an_amendment(&block) {
                continue;
            }
            let line = contents[..body_start + block.offset].matches('\n').count() + 1;
            reporter.advise(
                f,
                kinds::DATED_NOTE,
                format!(
                    "line {line} opens an amendment beside the text; an Accepted ADR is edited in place, so write what holds now into its text and drop the amendment (git history keeps the earlier text)"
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

/// What a block can sit in, as far as this rule cares.
#[derive(PartialEq)]
enum Container {
    Item,
    Quote,
}

/// The paragraphs and headings of `body`, without the text of a list item. A
/// quote inside an item is a quote, and an item inside a quote is an item.
fn blocks(body: &str) -> Vec<Block> {
    let mut found = Vec::new();
    let mut open: Option<Block> = None;
    let mut containers: Vec<Container> = Vec::new();
    for (event, span) in Parser::new(body).into_offset_iter() {
        match event {
            Event::Start(Tag::Item) => containers.push(Container::Item),
            Event::Start(Tag::BlockQuote(_)) => containers.push(Container::Quote),
            Event::End(TagEnd::Item | TagEnd::BlockQuote(_)) => {
                containers.pop();
            }
            Event::Start(Tag::Paragraph | Tag::Heading { .. }) => {
                open = block_at(span.start, containers.last());
            }
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_)) => found.extend(open.take()),
            inline => {
                if let Some(block) = &mut open {
                    block.text.push_str(plain_text(&inline));
                }
            }
        }
    }
    found
}

/// An empty block starting at `offset`, or `None` for the text of a list item.
fn block_at(offset: usize, container: Option<&Container>) -> Option<Block> {
    (container != Some(&Container::Item)).then(|| Block {
        text: String::new(),
        offset,
        quoted: container == Some(&Container::Quote),
    })
}

/// The characters an inline event shows, a line break being one space.
fn plain_text<'a>(event: &'a Event) -> &'a str {
    match event {
        Event::Text(text) | Event::Code(text) => text,
        Event::SoftBreak | Event::HardBreak => " ",
        _ => "",
    }
}

/// Whether `block` opens with one of [`OPENINGS`] and then, past punctuation
/// and an "on", a `YYYY-MM-DD` date, or is a quote that says it was amended.
fn opens_an_amendment(block: &Block) -> bool {
    let (word, rest) = opening_word(&block.text);
    let word = word.to_lowercase();
    (block.quoted && word == "amended" && names_no_subject(rest))
        || (OPENINGS.contains(&word.as_str()) && opens_with_date(rest))
}

/// The first word of `text`, past a leading `[!KIND]` alert mark, and what
/// follows the word.
fn opening_word(text: &str) -> (&str, &str) {
    let text = text
        .strip_prefix("[!")
        .and_then(|alert| alert.split_once(']'))
        .map_or(text, |(_, rest)| rest)
        .trim_start();
    let word_end = text
        .find(|c: char| !c.is_alphabetic())
        .unwrap_or(text.len());
    text.split_at(word_end)
}

/// Whether what follows "Amended" is "by", punctuation or nothing, so that
/// "Amended contracts need a notary" is not read as an amendment.
fn names_no_subject(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.starts_with("by ") || !rest.starts_with(char::is_alphanumeric)
}

fn opens_with_date(rest: &str) -> bool {
    let rest = rest.trim_start_matches([' ', ':', ',', '(', '-', '–', '—']);
    starts_with_date(rest.strip_prefix("on ").unwrap_or(rest))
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
