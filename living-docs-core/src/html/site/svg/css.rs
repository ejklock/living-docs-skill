//! Judges whether a CSS value names a resource outside the document.

use std::iter::Peekable;
use std::str::Chars;

/// Whether `value`, with its CSS escapes decoded, holds an `@import`, an
/// `image-set(`, or a `url(` or `src(` whose target is not a `#fragment`.
pub(super) fn reaches_outside(value: &str) -> bool {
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
