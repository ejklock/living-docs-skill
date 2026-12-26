//! Splits markup into text and tags where an HTML tokenizer does. Comments,
//! declarations, processing instructions and CDATA openings show nothing and
//! end at different places in SVG and in HTML, so they come out as skipped,
//! as does a tag that never ends.

use std::ops::Range;

/// One piece of the markup, in order.
pub(super) enum Piece<'a> {
    Text(&'a str),
    Tag(Tag<'a>),
    Skipped,
}

/// A start or end tag as written, from its `<` to its `>`.
pub(super) struct Tag<'a> {
    pub source: &'a str,
    /// The lowercase name.
    pub name: String,
    pub closes: bool,
    pub attrs: Vec<Attr>,
}

/// One attribute of a tag: its byte range, lowercase name and value range.
pub(super) struct Attr {
    pub range: Range<usize>,
    pub name: String,
    pub value: Option<Range<usize>>,
}

/// The first piece of `markup`, which is not empty, and what follows it.
pub(super) fn next_piece(markup: &str) -> (Piece<'_>, &str) {
    match markup.find('<') {
        None => (Piece::Text(markup), ""),
        Some(0) => after_open(markup),
        Some(at) => (Piece::Text(&markup[..at]), &markup[at..]),
    }
}

/// The piece that starts with the `<` opening `markup`; one that opens nothing
/// is text.
fn after_open(markup: &str) -> (Piece<'_>, &str) {
    let closes = markup[1..].starts_with('/');
    let name_at = 1 + usize::from(closes);
    let next = markup[name_at..].chars().next();
    if next.is_some_and(|ch| ch.is_ascii_alphabetic()) {
        return match read_tag(markup, name_at) {
            Some(tag) => {
                let rest = &markup[tag.source.len()..];
                (Piece::Tag(tag), rest)
            }
            None => (Piece::Skipped, ""),
        };
    }
    if closes || matches!(next, Some('!' | '?')) {
        return (Piece::Skipped, &markup[skipped_len(markup)..]);
    }
    (Piece::Text(&markup[..1]), &markup[1..])
}

/// The length of the comment or declaration at the start of `markup`: a
/// comment ends at `-->` or `--!>`, or at once when it opens with `>` or `->`,
/// and anything else ends at the first `>`, quoted or not.
fn skipped_len(markup: &str) -> usize {
    let past = |mark: &str| markup.find(mark).map(|at| at + mark.len());
    let Some(comment) = markup.strip_prefix("<!--") else {
        return past(">").unwrap_or(markup.len());
    };
    if comment.starts_with('>') || comment.starts_with("->") {
        return past(">").unwrap_or(markup.len());
    }
    let ends = ["-->", "--!>"].map(|mark| comment.find(mark).map(|at| 4 + at + mark.len()));
    let first = ends.into_iter().flatten().min();
    first.unwrap_or(markup.len())
}

/// The tag that opens `markup`, its name starting at `name_at`; `None` when
/// the markup ends before the tag does.
fn read_tag(markup: &str, name_at: usize) -> Option<Tag<'_>> {
    let bytes = markup.as_bytes();
    let name_end = find(bytes, name_at, |b| blank(b) || b == b'>')?;
    let mut attrs = Vec::new();
    let mut at = name_end;
    loop {
        let start = find(bytes, at, |b| !blank(b))?;
        if bytes[start] == b'>' {
            return Some(Tag {
                source: &markup[..=start],
                name: markup[name_at..name_end].to_ascii_lowercase(),
                closes: name_at == 2,
                attrs,
            });
        }
        let attr = read_attr(markup, start)?;
        at = attr.range.end;
        attrs.push(attr);
    }
}

/// The attribute that starts at `start`. A quote is part of a name, and so is
/// a `=` that opens one.
fn read_attr(markup: &str, start: usize) -> Option<Attr> {
    let bytes = markup.as_bytes();
    let ends_name = |b: u8| blank(b) || matches!(b, b'=' | b'>');
    let name_end = find(bytes, start + 1, ends_name)?;
    let equals = find(bytes, name_end, |b| !b.is_ascii_whitespace())?;
    let (value, end) = match bytes[equals] {
        b'=' => {
            let (value, end) = read_value(bytes, equals + 1)?;
            (Some(value), end)
        }
        _ => (None, name_end),
    };
    Some(Attr {
        range: start..end,
        name: markup[start..name_end].to_ascii_lowercase(),
        value,
    })
}

/// The range of the value after a `=` that ends at `at`, and where the
/// attribute ends.
fn read_value(bytes: &[u8], at: usize) -> Option<(Range<usize>, usize)> {
    let begin = find(bytes, at, |b| !b.is_ascii_whitespace())?;
    let quote = bytes[begin];
    if matches!(quote, b'"' | b'\'') {
        let close = find(bytes, begin + 1, |b| b == quote)?;
        return Some((begin + 1..close, close + 1));
    }
    let end = find(bytes, begin, |b| b.is_ascii_whitespace() || b == b'>')?;
    Some((begin..end, end))
}

fn blank(byte: u8) -> bool {
    byte.is_ascii_whitespace() || byte == b'/'
}

fn find(bytes: &[u8], from: usize, wanted: impl Fn(u8) -> bool) -> Option<usize> {
    (from..bytes.len()).find(|&at| wanted(bytes[at]))
}
