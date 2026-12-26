//! Prepares a drawn diagram for inlining: nothing in it may load from the
//! network or run, and its palette colours follow the theme variables.
//! Diagram labels are HTML, so images, remote links, scripts, animations and
//! event handlers can arrive inside the SVG. Only what is known safe stays:
//! reference attributes keep a `#fragment`, any CSS or attribute value that
//! names a resource outside the document is removed after its character
//! references and CSS escapes are decoded, and elements that can fetch or
//! rewrite references are dropped. A browser reads some markup one way in SVG
//! and another in HTML, so no `<` survives inside a tag or a style rule, and
//! comments and declarations go. All of it happens in one walk over the markup.

mod css;
mod markup;

use crate::settings::Palette;
use css::reaches_outside;
use htmlize::{unescape, unescape_attribute};
use markup::{next_piece, Attr, Piece, Tag};

type Entries<'a> = [(&'static str, &'a str); 13];

/// Elements that fetch, run or rewrite references, dropped whole.
const DROPPED_TAGS: &str = "img image script iframe object embed link meta base video audio source set animate animatemotion animatetransform discard";
/// Attributes that name a resource; each keeps only a `#fragment` value.
const LINK_ATTRS: &str = "href xlink:href src srcset background action formaction poster data ping";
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
    while !rest.is_empty() {
        let (piece, after) = next_piece(rest);
        rest = after;
        match piece {
            Piece::Skipped => {}
            Piece::Text(text) => out.push_str(text),
            Piece::Tag(tag) if tag.name == "style" && !tag.closes => {
                let (css, after) = rest.split_at(style_len(rest));
                if !tag.source.ends_with("/>") {
                    out.push_str(&clean_tag(&tag, &entries));
                    out.push_str(&style_rules(css, &entries));
                    rest = after;
                }
            }
            Piece::Tag(tag) => out.push_str(&clean_tag(&tag, &entries)),
        }
    }
    out
}

/// The length of the style text that `rest` opens with, up to its end tag.
fn style_len(rest: &str) -> usize {
    const END: &str = "</style";
    let lower = rest.to_ascii_lowercase();
    let ends = |at: &usize| {
        let next = lower.as_bytes().get(at + END.len());
        next.is_none_or(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>'))
    };
    let mut found = lower.match_indices(END).map(|(at, _)| at);
    found.find(ends).unwrap_or(rest.len())
}

/// The text of a style element. SVG decodes character references in it and
/// HTML does not, so it is judged both ways.
fn style_rules(css: &str, entries: &Entries) -> String {
    if css.contains('<') || reaches_outside(&unescape(css)) {
        return String::new();
    }
    style_text(css, entries)
}

fn clean_tag(tag: &Tag, entries: &Entries) -> String {
    if listed(DROPPED_TAGS, &tag.name) || tag.name.contains('<') {
        return String::new();
    }
    let mut out = String::with_capacity(tag.source.len());
    let mut done = 0;
    for attr in &tag.attrs {
        out.push_str(&tag.source[done..attr.range.start]);
        out.push_str(&clean_attr(tag.source, attr, entries));
        done = attr.range.end;
    }
    out.push_str(&tag.source[done..]);
    out
}

fn listed(list: &str, name: &str) -> bool {
    list.split(' ').any(|item| item == name)
}

fn clean_attr(tag: &str, attr: &Attr, entries: &Entries) -> String {
    let whole = &tag[attr.range.clone()];
    if whole.contains('<') || attr.name.starts_with("on") {
        return String::new();
    }
    let Some(range) = attr.value.clone() else {
        return whole.to_string();
    };
    let value = &tag[range.clone()];
    let decoded = unescape_attribute(value);
    let local = decoded.trim_start().starts_with('#');
    if reaches_outside(&decoded) || (listed(LINK_ATTRS, &attr.name) && !local) {
        return String::new();
    }
    if !listed(COLOUR_ATTRS, &attr.name) {
        return whole.to_string();
    }
    let (head, tail) = (
        &tag[attr.range.start..range.start],
        &tag[range.end..attr.range.end],
    );
    format!("{head}{}{tail}", recolour(value, entries))
}

/// CSS or a colour value with palette colours turned into variables; a value
/// that reaches outside the document is emptied.
fn style_text(css: &str, entries: &Entries) -> String {
    match reaches_outside(css) {
        true => String::new(),
        false => recolour(css, entries),
    }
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
