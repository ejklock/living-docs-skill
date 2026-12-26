//! The `index-content` advisory: an `index.md` written by hand lists the
//! documents of its directory, so what it says belongs in a document it links.
//! It may open with one paragraph, and it lists with entries that open with a
//! link or with a table whose rows hold one. The bundle root keeps whatever
//! framing its author gives it, and a type's generated index belongs to
//! `manage index`; neither is judged.

use super::{file_name_str, kinds, Reporter};
use crate::doc_type::{self, Identity};
use crate::record::strip_frontmatter;
use crate::store::DocStore;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::ops::Range;
use std::path::{Path, PathBuf};

pub(crate) fn check_index_content(
    store: &dyn DocStore,
    bundle: &Path,
    all_md: &[PathBuf],
    reporter: &mut Reporter,
) {
    for f in all_md {
        if file_name_str(f) != "index.md" || is_kept_by_the_tool(bundle, f) {
            continue;
        }
        let Ok(contents) = store.read(f) else {
            continue;
        };
        if let Some(message) = finding(&contents) {
            reporter.advise(f, kinds::INDEX_CONTENT, message);
        }
    }
}

/// Whether `index` is the bundle root or the generated index of a type.
fn is_kept_by_the_tool(bundle: &Path, index: &Path) -> bool {
    index == bundle.join("index.md")
        || doc_type::DOC_TYPES.iter().any(|spec| match spec.identity {
            Identity::Numbered { dir } | Identity::Named { dir } | Identity::Nested { dir } => {
                index == bundle.join(dir).join("index.md")
            }
            Identity::Singleton { .. } => false,
        })
}

/// The one message for an index holding other content, naming its first line.
fn finding(contents: &str) -> Option<String> {
    let body = strip_frontmatter(contents);
    let others = other_content(body);
    let at = contents.len() - body.len() + others.first()?;
    let line = contents[..at].matches('\n').count() + 1;
    let rest = match others.len() - 1 {
        0 => String::new(),
        1 => " and in 1 more place".to_owned(),
        more => format!(" and in {more} more places"),
    };
    Some(format!(
        "holds content that lists no document, on line {line}{rest}; move it to a document and link that here"
    ))
}

/// What the entry being read still owes before it counts as one.
enum Owes {
    Nothing,
    /// A list item, from its offset, that must open with a link.
    OpeningLink(usize),
    /// A table row, from its offset, that must hold a link.
    Link(usize),
}

/// The walk over an index's blocks, collecting the offset of each one that is
/// neither a heading, an entry nor the opening paragraph.
struct Walk {
    owes: Owes,
    /// Where the block being skipped ends.
    past: usize,
    may_open: bool,
    others: Vec<usize>,
}

fn other_content(body: &str) -> Vec<usize> {
    let mut walk = Walk {
        owes: Owes::Nothing,
        past: 0,
        may_open: true,
        others: Vec::new(),
    };
    for (event, range) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
        match event {
            Event::End(TagEnd::Item | TagEnd::TableRow) => walk.close_entry(),
            Event::End(_) => {}
            _ if range.start < walk.past => {}
            Event::Start(tag) => walk.open(&tag, range),
            Event::Rule => walk.others.push(range.start),
            _ => walk.inline(),
        }
    }
    walk.others
}

impl Walk {
    fn open(&mut self, tag: &Tag, range: Range<usize>) {
        match tag {
            Tag::Heading { .. } => self.past = range.end,
            Tag::List(_) | Tag::Table(_) => self.may_open = false,
            Tag::Item => self.owes = Owes::OpeningLink(range.start),
            Tag::TableRow => self.owes = Owes::Link(range.start),
            Tag::Link { .. } => self.owes = Owes::Nothing,
            Tag::Paragraph => self.paragraph(range),
            Tag::BlockQuote(_) | Tag::CodeBlock(_) | Tag::HtmlBlock => self.reject(range),
            _ => {}
        }
    }

    /// A paragraph is the inside of an item still owing its link, the one the
    /// index may open with, or other content.
    fn paragraph(&mut self, range: Range<usize>) {
        if matches!(self.owes, Owes::OpeningLink(_)) {
            return;
        }
        if self.may_open {
            self.may_open = false;
            self.past = range.end;
            return;
        }
        self.reject(range);
    }

    fn reject(&mut self, range: Range<usize>) {
        self.others.push(range.start);
        self.past = range.end;
    }

    /// Text reached before the link an item must open with.
    fn inline(&mut self) {
        if let Owes::OpeningLink(start) = self.owes {
            self.others.push(start);
            self.owes = Owes::Nothing;
        }
    }

    fn close_entry(&mut self) {
        if let Owes::Link(start) = self.owes {
            self.others.push(start);
        }
        self.owes = Owes::Nothing;
    }
}
