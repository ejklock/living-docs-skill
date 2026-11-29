//! Prepares a drawn diagram for inlining: nothing in it may load from the
//! network or run, and its palette colours follow the theme variables.
//! Diagram labels are HTML, so images, remote links, scripts, animations and
//! event handlers can arrive inside the SVG. Only what is known safe stays:
//! reference attributes keep a `#fragment`, any CSS or attribute value that
//! names a resource outside the document is removed after its escapes are
//! decoded, and elements that can fetch or rewrite references are dropped.
//! All of it happens in one walk over the markup.

use crate::settings::Palette;
use std::iter::Peekable;
use std::ops::Range;
use std::str::Chars;

type Entries<'a> = [(&'static str, &'a str); 13];

/// Elements that fetch, run or rewrite references, dropped whole.
const DROPPED_TAGS: &str = "img image script iframe object embed link meta base video audio source set animate animatemotion animatetransform discard";
/// Attributes that name a resource; each keeps only a `#fragment` value.
const LINK_ATTRS: &str = "href xlink:href src srcset background action formaction poster data";
const COLOUR_ATTRS: &str = "fill stroke color stop-color flood-color style";
/// Text colours the renderer derives as near-black; they follow `--text` so
/// they stay readable in the dark theme.
const NEAR_BLACK: [&str; 3] = ["#000000", "#000", "#08080a"];

/// `svg` without elements or attributes that reference anything outside the
/// document or that could set one later, with every `light` palette colour in
/// its style rules and colour attributes written as `var(--<key>, <value>)`. Text between tags is never
/// touched, so a label that mentions a colour keeps its words.
pub(super) fn scrub(svg: &str, light: &Palette) -> String {
    let entries = light.entries();
    let mut out = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        let tag = &tail[..tag_len(tail)];
        rest = &tail[tag.len()..];
        out.push_str(&clean_tag(tag, &entries));
        if opens_style(tag) {
            let css = rest.to_ascii_lowercase().find("</style");
            let (css, after) = rest.split_at(css.unwrap_or(rest.len()));
            out.push_str(&style_text(css, &entries));
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// The byte length of the tag, comment or declaration at the start of `tail`;
/// a `>` inside a quoted attribute value does not end it.
fn tag_len(tail: &str) -> usize {
    if tail.starts_with("<!--") {
        return tail.find("-->").map_or(tail.len(), |at| at + 3);
    }
    let mut quote = None;
    for (at, ch) in tail.char_indices().skip(1) {
        match (quote, ch) {
            (Some(open), _) if ch == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(ch),
            (None, '>') => return at + 1,
            (None, _) => {}
        }
    }
    tail.len()
}

fn tag_name(tag: &str) -> String {
    let body = tag.trim_start_matches('<').trim_start_matches('/');
    let name = body
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ':' | '-'));
    name.collect::<String>().to_ascii_lowercase()
}

fn opens_style(tag: &str) -> bool {
    !tag.starts_with("</") && !tag.ends_with("/>") && tag_name(tag) == "style"
}

fn clean_tag(tag: &str, entries: &Entries) -> String {
    if tag.starts_with("<!") || tag.starts_with("<?") {
        return tag.to_string();
    }
    let name = tag_name(tag);
    if listed(DROPPED_TAGS, &name) {
        return String::new();
    }
    if tag.starts_with("</") {
        return tag.to_string();
    }
    let mut out = String::with_capacity(tag.len());
    let mut done = 0;
    for attr in attributes(tag, 1 + name.len()) {
        out.push_str(&tag[done..attr.start]);
        out.push_str(&clean_attr(tag, &attr, entries));
        done = attr.end;
    }
    out.push_str(&tag[done..]);
    out
}

/// One attribute of a tag: its byte range, lowercase name and value range.
struct Attr {
    start: usize,
    end: usize,
    name: String,
    value: Option<Range<usize>>,
}

fn attributes(tag: &str, from: usize) -> Vec<Attr> {
    let bytes = tag.as_bytes();
    let blank = |b: u8| b.is_ascii_whitespace() || b == b'/';
    let mut attrs = Vec::new();
    let mut at = from;
    while let Some(start) = (at..bytes.len()).find(|&i| !blank(bytes[i])) {
        if bytes[start] == b'>' {
            break;
        }
        let stop = |b: u8| b.is_ascii_whitespace() || matches!(b, b'=' | b'>' | b'/');
        let name_end = (start..bytes.len())
            .find(|&i| stop(bytes[i]))
            .unwrap_or(bytes.len());
        let name_end = name_end.max(start + 1);
        let (value, end) = attribute_value(bytes, name_end);
        let name = tag[start..name_end].to_ascii_lowercase();
        attrs.push(Attr {
            start,
            end,
            name,
            value,
        });
        at = end;
    }
    attrs
}

/// The value range after the name that ends at `at` and the index where the
/// attribute ends; no value when there is no `=`.
fn attribute_value(bytes: &[u8], at: usize) -> (Option<Range<usize>>, usize) {
    let first = |from: usize| (from..bytes.len()).find(|&i| !bytes[i].is_ascii_whitespace());
    let Some(eq) = first(at).filter(|&i| bytes[i] == b'=') else {
        return (None, at);
    };
    let begin = first(eq + 1).unwrap_or(bytes.len());
    match bytes.get(begin) {
        Some(&quote) if quote == b'"' || quote == b'\'' => {
            let close = (begin + 1..bytes.len()).find(|&i| bytes[i] == quote);
            let close = close.unwrap_or(bytes.len());
            (Some(begin + 1..close), (close + 1).min(bytes.len()))
        }
        _ => {
            let end =
                (begin..bytes.len()).find(|&i| bytes[i].is_ascii_whitespace() || bytes[i] == b'>');
            let end = end.unwrap_or(bytes.len());
            (Some(begin..end), end)
        }
    }
}

fn listed(list: &str, name: &str) -> bool {
    list.split(' ').any(|item| item == name)
}

fn clean_attr(tag: &str, attr: &Attr, entries: &Entries) -> String {
    let whole = &tag[attr.start..attr.end];
    let Some(range) = attr.value.clone() else {
        return whole.to_string();
    };
    let value = &tag[range.clone()];
    let local = value.trim_start().starts_with('#');
    let link = listed(LINK_ATTRS, &attr.name);
    if attr.name.starts_with("on") || reaches_outside(value) || (link && !local) {
        return String::new();
    }
    if !listed(COLOUR_ATTRS, &attr.name) {
        return whole.to_string();
    }
    let (head, tail) = (&tag[attr.start..range.start], &tag[range.end..attr.end]);
    format!("{head}{}{tail}", style_text(value, entries))
}

/// CSS or a colour value with palette colours turned into variables; a value
/// that reaches outside the document is emptied.
fn style_text(css: &str, entries: &Entries) -> String {
    match reaches_outside(css) {
        true => String::new(),
        false => recolour(css, entries),
    }
}

/// Whether `value`, with its CSS escapes decoded, holds an `@import`, an
/// `image-set(`, or a `url(` or `src(` whose target is not a `#fragment`.
fn reaches_outside(value: &str) -> bool {
    let plain = decode_css(value).to_ascii_lowercase();
    let remote = |open: &str| {
        plain.match_indices(open).any(|(at, _)| {
            let target = plain[at + open.len()..].split(')').next().unwrap_or("");
            !target
                .trim()
                .trim_matches(['"', '\''])
                .trim_start()
                .starts_with('#')
        })
    };
    plain.contains("@import") || plain.contains("image-set(") || remote("url(") || remote("src(")
}

/// `text` with CSS escapes replaced by the characters they stand for, so an
/// escaped spelling of `url(` is read as `url(`.
fn decode_css(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => out.extend(escaped(&mut chars)),
            _ => out.push(ch),
        }
    }
    out
}

/// The character after a backslash: one to six hex digits and an optional
/// space give a code point; any other character stands for itself.
fn escaped(chars: &mut Peekable<Chars>) -> Option<char> {
    let mut digits = String::new();
    while digits.len() < 6 {
        let Some(digit) = chars.next_if(|c| c.is_ascii_hexdigit()) else {
            break;
        };
        digits.push(digit);
    }
    if digits.is_empty() {
        return chars.next().filter(|c| *c != '\n');
    }
    chars.next_if(|c| c.is_ascii_whitespace());
    let code = u32::from_str_radix(&digits, 16)
        .ok()
        .and_then(char::from_u32);
    Some(code.unwrap_or('\u{FFFD}'))
}

fn recolour(text: &str, entries: &Entries) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('#') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let run = hex_run(tail);
        match replacement(&tail[..run], entries) {
            Some(variable) => out.push_str(&variable),
            None => out.push_str(&tail[..run]),
        }
        rest = &tail[run..];
    }
    out.push_str(rest);
    out
}

/// The length of the `#` and the hex digits after it, or 1 when what follows
/// is a longer name such as `#abc-def`.
fn hex_run(tail: &str) -> usize {
    let digits = tail[1..]
        .find(|ch: char| !ch.is_ascii_hexdigit())
        .unwrap_or(tail.len() - 1);
    let after = tail[1 + digits..].chars().next();
    if after.is_some_and(|ch| ch.is_alphanumeric() || ch == '-' || ch == '_') {
        1
    } else {
        1 + digits
    }
}

/// The `var(--key, fallback)` for `colour`: `--text` for the near-black
/// values, else the palette key holding the colour, content keys before the
/// sidebar's so that a value two keys share reads as the content one.
fn replacement(colour: &str, entries: &Entries) -> Option<String> {
    if NEAR_BLACK
        .iter()
        .any(|black| black.eq_ignore_ascii_case(colour))
    {
        return Some(format!("var(--text, {colour})"));
    }
    let held =
        |(_, value): &&(&str, &str)| value.starts_with('#') && value.eq_ignore_ascii_case(colour);
    let (sidebar, content): (Vec<_>, Vec<_>) =
        entries.iter().partition(|(key, _)| key.starts_with("side"));
    let (key, value) = content.into_iter().chain(sidebar).find(held)?;
    Some(format!("var(--{key}, {value})"))
}
