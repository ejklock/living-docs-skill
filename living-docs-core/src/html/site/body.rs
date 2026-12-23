//! A record's body as HTML for the site: Markdown with its diagrams drawn
//! inline as SVG that loads nothing and whose palette colours follow the
//! active theme.

use super::svg::scrub;
use crate::html::diagram::{diagram_id, mermaid_config, render, Diagram};
use crate::html::markdown::{escape, to_site_html};
use crate::html::Rec;
use crate::settings::{Palette, Theme};

/// The HTML of `rec`'s body. `resolve` maps a link destination to the href
/// of the record it names, if any.
pub(super) fn record_body(
    rec: &Rec,
    theme: &Theme,
    resolve: &dyn Fn(&str) -> Option<String>,
) -> String {
    let config = mermaid_config(theme);
    let mut index = 0;
    let mut draw = |source: &str| {
        let id = diagram_id(&rec.rel, index);
        index += 1;
        figure(render(source, &id, &config), &theme.light)
    };
    let ids = rec.anchors.iter().map(|anchor| rec.heading_id(anchor));
    to_site_html(
        &rec.record.body,
        &rec.record.title,
        ids.collect(),
        resolve,
        &mut draw,
    )
}

fn figure(diagram: Diagram, light: &Palette) -> String {
    match diagram {
        Diagram::Svg(svg) => format!(
            "<figure class=\"diagram\">{}</figure>\n",
            scrub(&svg, light)
        ),
        Diagram::Failed { source, error } => format!(
            "<pre class=\"diagram-error\">{source}\n\n{}</pre>\n",
            escape(&error)
        ),
    }
}
