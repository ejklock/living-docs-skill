//! `assets/theme.css`: the font and both palettes as CSS custom properties.
//! The light palette is on `:root` and the dark one under
//! `[data-theme="dark"]`; the stylesheet never follows the system colour
//! scheme.

use crate::settings::{Palette, Theme};

const FONT_FACES: &str = "@font-face { font-family: \"Inter\"; font-weight: 400; font-style: normal; font-display: swap; src: url(Inter-Regular.woff2) format(\"woff2\"); }\n\
@font-face { font-family: \"Inter\"; font-weight: 600; font-style: normal; font-display: swap; src: url(Inter-SemiBold.woff2) format(\"woff2\"); }\n";

/// The stylesheet of `theme`.
pub(super) fn theme_css(theme: &Theme) -> String {
    format!(
        "{FONT_FACES}:root {{\n  color-scheme: light;\n  --font: {};\n{}}}\n[data-theme=\"dark\"] {{\n  color-scheme: dark;\n{}}}\n",
        font_stack(&theme.font),
        declarations(&theme.light),
        declarations(&theme.dark)
    )
}

fn declarations(palette: &Palette) -> String {
    palette
        .entries()
        .iter()
        .map(|(key, value)| format!("  --{key}: {value};\n"))
        .collect()
}

/// `font` as a family list in which every family that is not a bare
/// identifier is a CSS string with its quotes, backslashes and comment
/// openers escaped, so no font value can end its declaration or open a
/// comment.
fn font_stack(font: &str) -> String {
    families(font)
        .iter()
        .map(|family| {
            let bare = !family.is_empty()
                && family
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
            if bare {
                family.clone()
            } else {
                css_string(family)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn css_string(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace("/*", "/\\*");
    format!("\"{escaped}\"")
}

/// The families of a list split at the commas outside quotes, each without
/// its surrounding whitespace and matching quotes. An opening quote that never
/// closes keeps the rest of the text as one family.
fn families(font: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = font;
    while !rest.trim().is_empty() {
        let end = family_end(rest);
        out.push(unquote(rest[..end].trim()));
        rest = rest[end..].strip_prefix(',').unwrap_or("");
    }
    out
}

/// The byte index of the comma that ends the first family of `text`, or its
/// length.
fn family_end(text: &str) -> usize {
    let mut quote: Option<char> = None;
    for (at, ch) in text.char_indices() {
        match quote {
            Some(open) if ch == open => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == ',' => return at,
            None => {}
        }
    }
    text.len()
}

fn unquote(family: &str) -> String {
    for quote in ['"', '\''] {
        if let Some(inner) = family
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.to_string();
        }
    }
    family.to_string()
}
