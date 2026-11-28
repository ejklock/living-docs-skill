//! One Mermaid block drawn to an inline SVG in the bundle theme's colours.
//! Labels are measured with the Inter font embedded in the binary, never a
//! system font, so a label never overflows its shape in the browser; the same
//! source, id and configuration always give the same bytes.

use crate::settings::{Palette, Theme};
use merman::svg::export::{NativeFontContext, NativeFontLimits};
use merman::svg::SvgRenderOptions;
use merman::{
    MermaidEngine, OperationControl, RenderOutput, RenderRequest, Renderer,
    SourcePresentationConfig, SvgEnvironment, SvgRequest,
};
use pulldown_cmark_escape::escape_html;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const INTER_REGULAR: &[u8] = include_bytes!("../../assets/vendor/inter/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/vendor/inter/Inter-SemiBold.ttf");

/// The note colours are fixed: no palette key is a soft warm tone.
const NOTE_FILL: &str = "#fff7e0";
const NOTE_BORDER: &str = "#e0c070";

/// The outcome of drawing one block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diagram {
    /// The SVG element, ready to inline.
    Svg(String),
    /// The block could not be drawn. `source` is HTML-escaped and safe to
    /// inline; `error` is plain text the caller must escape before inlining.
    Failed { source: String, error: String },
}

/// The Mermaid configuration for `theme`'s light palette: the `base` theme
/// with the palette mapped onto nodes, borders, text, lines, clusters, notes
/// and actors, and the theme's font stack.
pub fn mermaid_config(theme: &Theme) -> Value {
    json!({
        "theme": "base",
        "fontFamily": theme.font,
        "flowchart": { "curve": "basis", "htmlLabels": true, "padding": 14 },
        "themeVariables": theme_variables(&theme.font, &theme.light),
    })
}

fn theme_variables(font: &str, p: &Palette) -> Value {
    json!({
        "fontFamily": font,
        "fontSize": "15px",
        "background": p.card,
        "primaryColor": p.accent_soft,
        "primaryBorderColor": p.accent,
        "primaryTextColor": p.text,
        "secondaryColor": p.card,
        "tertiaryColor": p.paper,
        "lineColor": p.muted,
        "textColor": p.text,
        "mainBkg": p.accent_soft,
        "nodeBorder": p.accent,
        "clusterBkg": p.paper,
        "clusterBorder": p.line,
        "edgeLabelBackground": p.card,
        "actorBkg": p.accent_soft,
        "actorBorder": p.accent,
        "actorTextColor": p.text,
        "signalColor": p.muted,
        "signalTextColor": p.text,
        "labelBoxBkgColor": p.accent_soft,
        "labelBoxBorderColor": p.accent,
        "noteBkgColor": NOTE_FILL,
        "noteBorderColor": NOTE_BORDER,
        "noteTextColor": p.text,
    })
}

/// Draws `source` with `config` into an SVG whose root id is `id` and whose
/// every internal id and style selector starts with it, so two diagrams on
/// one page share nothing. A block merman cannot draw comes back as
/// [`Diagram::Failed`]; nothing panics.
pub fn render(source: &str, id: &str, config: &Value) -> Diagram {
    match draw(source, id, config) {
        Ok(svg) => Diagram::Svg(svg),
        Err(error) => {
            let mut escaped = String::new();
            let source = escape_html(&mut escaped, source)
                .map(|()| escaped)
                .unwrap_or_default();
            Diagram::Failed { source, error }
        }
    }
}

/// An id for the `index`-th Mermaid block of the record at `record_rel_path`,
/// valid in HTML and CSS. A digest of the whole path keeps paths that differ
/// only in punctuation apart.
pub fn diagram_id(record_rel_path: &str, index: usize) -> String {
    let digest = Sha256::digest(record_rel_path.as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("diagram-{hex}-{index}")
}

fn draw(source: &str, id: &str, config: &Value) -> Result<String, String> {
    let fonts = NativeFontContext::from_font_bytes(
        [INTER_REGULAR.to_vec(), INTER_SEMIBOLD.to_vec()],
        NativeFontLimits::default(),
        &OperationControl::new(),
    )
    .map_err(|e| e.to_string())?;
    let environment = SvgEnvironment::deterministic()
        .with_native_font_context(fonts)
        .map_err(|e| e.to_string())?;
    let request = SvgRequest {
        environment,
        options: SvgRenderOptions {
            diagram_id: Some(id.to_string()),
            ..Default::default()
        },
        ..Default::default()
    };
    let engine =
        MermaidEngine::new().with_site_config(SourcePresentationConfig::from_value(config.clone()));
    let renderer = Renderer::new().with_presentation_engine(engine);
    let output = renderer
        .render(RenderRequest::svg(source, OperationControl::new(), request))
        .map_err(|e| e.to_string())?;
    match output {
        RenderOutput::Svg(Some(svg)) => Ok(scope_ids(svg.svg(), id)),
        _ => Err("no Mermaid diagram detected".to_string()),
    }
}

/// Prefixes the ids merman leaves bare (a sequence diagram's `actor0`, for
/// one) and every reference to them (`url(#…)`, `href="#…"` and the id lists
/// of `aria-labelledby` and `aria-describedby`), so no id of the diagram can
/// meet another diagram's on the same page.
fn scope_ids(svg: &str, id: &str) -> String {
    let scoped = format!("{id}-");
    let mut bare: Vec<&str> = svg
        .split(" id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|found| *found != id && !found.starts_with(&scoped))
        .collect();
    bare.sort_unstable();
    bare.dedup();
    let mut out = svg.to_string();
    for found in &bare {
        for (from, to) in [
            (
                format!(r#"id="{found}""#),
                format!(r#"id="{scoped}{found}""#),
            ),
            (format!("url(#{found})"), format!("url(#{scoped}{found})")),
            (
                format!(r##"href="#{found}""##),
                format!(r##"href="#{scoped}{found}""##),
            ),
        ] {
            out = out.replace(&from, &to);
        }
    }
    scope_id_lists(&out, &bare, &scoped)
}

/// Rewrites the space-separated id lists of the aria reference attributes,
/// prefixing each token that names one of the renamed `bare` ids.
fn scope_id_lists(svg: &str, bare: &[&str], scoped: &str) -> String {
    let mut out = svg.to_string();
    for attr in [r#"aria-labelledby=""#, r#"aria-describedby=""#] {
        let mut rewritten = String::with_capacity(out.len());
        let mut rest = out.as_str();
        while let Some(at) = rest.find(attr) {
            let (head, tail) = rest.split_at(at + attr.len());
            let end = tail.find('"').unwrap_or(tail.len());
            rewritten.push_str(head);
            let tokens: Vec<String> = tail[..end]
                .split_whitespace()
                .map(|t| {
                    if bare.contains(&t) {
                        format!("{scoped}{t}")
                    } else {
                        t.to_string()
                    }
                })
                .collect();
            rewritten.push_str(&tokens.join(" "));
            rest = &tail[end..];
        }
        rewritten.push_str(rest);
        out = rewritten;
    }
    out
}

#[cfg(test)]
mod tests;
