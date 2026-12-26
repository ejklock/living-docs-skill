//! One record as the section of its type's page: a full-width column with the
//! title, description and body, and a side rail with its facts.

use super::body::record_body;
use super::model::ident;
use super::pages::status_tag;
use super::Ctx;
use crate::html::markdown::escape;
use crate::html::successor;

/// The section of record `index`; the page shows it alone through `:target`.
pub(super) fn section(ctx: &Ctx, index: usize) -> String {
    let rec = &ctx.graph.recs[index];
    format!(
        "<section class=\"rec\" id=\"{}\">{}{}</section>\n",
        escape(&rec.id),
        main_column(ctx, index),
        side_rail(ctx, index)
    )
}

/// A link to the record at `at`, titled with its title.
fn link(ctx: &Ctx, at: usize) -> String {
    let recs = &ctx.graph.recs;
    format!(
        "<a href=\"{}\">{}</a>",
        escape(&ctx.model.href(recs, at)),
        escape(&recs[at].record.title)
    )
}

fn main_column(ctx: &Ctx, index: usize) -> String {
    let recs = &ctx.graph.recs;
    let rec = &recs[index];
    let kind = ctx.model.type_of(index);
    let resolve = |dest: &str| {
        let at = ctx.graph.target(index, dest)?;
        Some(ctx.model.href_of(recs, at, dest))
    };
    let description = Some(&rec.record.description)
        .filter(|text| !text.is_empty())
        .map(|text| format!("<p class=\"rec-desc\">{}</p>", escape(text)))
        .unwrap_or_default();
    let next = successor(recs, index)
        .map(|at| {
            let label = ctx.strings.superseded_by;
            format!("<p class=\"rec-succ\">{label} {}</p>", link(ctx, at))
        })
        .unwrap_or_default();
    format!(
        "<div class=\"rec-main\"><a class=\"back\" href=\"{}#top\">← {}</a><p class=\"rec-id mono\">{}</p><h2 class=\"rec-title\">{}</h2>{description}{next}<div class=\"body\">{}</div></div>",
        escape(&kind.page),
        ctx.strings.back,
        escape(&ident(rec, &kind.token)),
        escape(&rec.record.title),
        record_body(rec, &ctx.settings.theme, &resolve)
    )
}

fn side_rail(ctx: &Ctx, index: usize) -> String {
    let rec = &ctx.graph.recs[index];
    let s = &ctx.strings;
    let linked: String = ctx
        .graph
        .links
        .inbound(index)
        .iter()
        .map(|&at| format!("<li>{}</li>", link(ctx, at)))
        .collect();
    let links = if linked.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"links\"><h3>{}</h3><ul>{linked}</ul></div>",
            s.linked
        )
    };
    let status = Some(status_tag(rec.record.status.as_deref().unwrap_or("")))
        .filter(|tag| !tag.is_empty())
        .map(|tag| format!("<dt>{}</dt><dd>{tag}</dd>", s.status))
        .unwrap_or_default();
    format!(
        "<aside class=\"rec-side\"><dl>{status}<dt>{}</dt><dd class=\"mono path\">{}</dd></dl>{links}</aside>",
        s.file,
        escape(&rec.rel)
    )
}
