//! The page shell, the overview and the type pages. Every record-derived text
//! is escaped where it is written; the only scripts are the head snippet and
//! the two asset files.

use super::model::{anchor_slug, ident, StatusGroup, TypeGroup};
use super::record::section;
use super::Ctx;
use crate::html::markdown::escape;
use sha2::{Digest, Sha256};

const LOGO: &str = include_str!("../../../assets/site/logo.svg");

/// Applies the saved theme and menu state before the first paint so the page
/// never flashes the other theme.
const RESTORE: &str = "try{var s=localStorage,r=document.documentElement;if(s.getItem('ld-theme')==='dark')r.setAttribute('data-theme','dark');if(s.getItem('ld-collapsed')==='1')r.classList.add('collapsed');}catch(e){}";

/// The content security policy of every page: nothing loads except the
/// site's own files, and the only inline script allowed is the head snippet,
/// named by the hash of its text. `file:` is allowed beside `'self'` because
/// some browsers give a page opened from disk a unique origin, which makes
/// `'self'` match none of its sibling files; no network scheme is allowed.
fn policy() -> String {
    let hash = base64(&Sha256::digest(RESTORE.as_bytes()));
    format!(
        "default-src 'none'; img-src 'self' file: data:; style-src 'self' file: 'unsafe-inline'; font-src 'self' file:; script-src 'self' file: 'sha256-{hash}'"
    )
}

/// `bytes` in standard base64 with padding.
pub(super) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk.iter().enumerate().fold(0u32, |acc, (at, byte)| {
            acc | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..4 {
            match at <= chunk.len() {
                true => out.push(char::from(ALPHABET[(group >> (18 - 6 * at)) as usize & 63])),
                false => out.push('='),
            }
        }
    }
    out
}

/// A status as a coloured dot and its word; nothing for no status.
pub(super) fn status_tag(status: &str) -> String {
    if status.trim().is_empty() {
        return String::new();
    }
    format!(
        "<span class=\"st st-{}\"><i></i>{}</span>",
        anchor_slug(status),
        escape(status)
    )
}

fn icon(ctx: &Ctx, kind: &str) -> String {
    let paths = ctx.icons.get(kind).or_else(|| ctx.icons.get("_default"));
    format!(
        "<svg class=\"ico\" viewBox=\"0 0 24 24\" aria-hidden=\"true\">{}</svg>",
        paths.map_or("", String::as_str)
    )
}

fn head(ctx: &Ctx, kind: &str, title: &str, count: String) -> String {
    format!(
        "<header class=\"page-head\"><span class=\"head-ico\">{}</span><div><h1>{}</h1><p class=\"count\">{count}</p></div></header>",
        icon(ctx, kind),
        escape(title)
    )
}

/// The whole document around `body` for the page named `here`.
fn shell(ctx: &Ctx, title: &str, here: &str, body: &str) -> String {
    let s = &ctx.strings;
    let logo = LOGO.trim_end();
    let topbar_logo = logo.replacen("<svg ", "<svg class=\"logo\" ", 1);
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"{policy}\">\n<title>{title} · Living Docs</title>\n<link rel=\"stylesheet\" href=\"assets/theme.css\">\n<link rel=\"stylesheet\" href=\"assets/style.css\">\n<script>{RESTORE}</script>\n</head>\n<body data-page=\"{here}\">\n<header class=\"topbar\">\n  <button id=\"menu\" class=\"icon-btn\" aria-label=\"{open}\"><svg class=\"ico\" viewBox=\"0 0 24 24\"><path d=\"M4 7h16M4 12h16M4 17h16\"/></svg></button>\n  <a href=\"index.html\" class=\"logo-link\" aria-label=\"Living Docs\">{topbar_logo}</a>\n</header>\n<div id=\"scrim\" class=\"scrim\"></div>\n<aside class=\"sidebar\">\n  <div class=\"side-top\">\n    <a class=\"brand\" href=\"index.html\" aria-label=\"Living Docs\">{logo}</a>\n    <button id=\"collapse\" class=\"icon-btn\" aria-label=\"{collapse}\"><svg class=\"ico\" viewBox=\"0 0 24 24\"><rect x=\"3.5\" y=\"4.5\" width=\"17\" height=\"15\" rx=\"2.5\"/><path d=\"M9 4.5v15\"/></svg></button>\n  </div>\n  <div class=\"search\" role=\"combobox\" aria-expanded=\"false\" aria-owns=\"suggest\">\n    <svg class=\"ico\" viewBox=\"0 0 24 24\"><circle cx=\"11\" cy=\"11\" r=\"6.5\"/><path d=\"M20 20l-4.2-4.2\"/></svg>\n    <input id=\"search\" type=\"search\" placeholder=\"{search}\" autocomplete=\"off\" aria-label=\"{search}\" aria-autocomplete=\"list\">\n    <span class=\"kbd\">/</span>\n    <ul id=\"suggest\" role=\"listbox\" hidden></ul>\n  </div>\n  <nav id=\"nav\" aria-label=\"{types_nav}\"></nav>\n  <div class=\"side-foot\"><button id=\"theme\" class=\"theme-btn\" aria-label=\"{theme}\" title=\"{theme}\"><svg class=\"ico\" viewBox=\"0 0 24 24\"><circle cx=\"12\" cy=\"12\" r=\"8\"/><path d=\"M12 4a8 8 0 0 1 0 16z\" fill=\"currentColor\"/></svg><span class=\"label\">{theme}</span></button></div>\n</aside>\n<main class=\"content\">\n{body}\n</main>\n<div id=\"zoom\" class=\"zoom\" hidden><div class=\"zoom-stage\"></div><button class=\"zoom-close\" aria-label=\"{close}\">×</button></div>\n<script src=\"assets/data.js\"></script>\n<script src=\"assets/app.js\"></script>\n</body>\n</html>\n",
        lang = s.lang,
        policy = policy(),
        title = escape(title),
        open = s.open_menu,
        collapse = s.collapse,
        search = s.search,
        types_nav = s.types_nav,
        theme = s.theme,
        close = s.close,
    )
}

/// The overview: every type with its icon, name, count and a count per
/// status.
pub(super) fn index_page(ctx: &Ctx) -> String {
    let s = &ctx.strings;
    let statuses = statuses_in_use(ctx);
    let heads: String = statuses
        .iter()
        .map(|status| format!("<th>{}</th>", status_tag(status)))
        .collect();
    let rows: String = ctx
        .model
        .types
        .iter()
        .map(|kind| overview_row(ctx, kind, &statuses))
        .collect();
    let count = format!(
        "{} {}",
        ctx.graph.recs.len(),
        s.in_types
            .replace("{n}", &ctx.model.types.len().to_string())
    );
    let table = format!(
        "<div class=\"table-wrap\"><table class=\"overview\"><thead><tr><th>{}</th><th>{}</th>{heads}</tr></thead><tbody>{rows}</tbody></table></div>",
        s.kind, s.total
    );
    shell(
        ctx,
        s.overview,
        "index.html",
        &(head(ctx, "_home", s.overview, count) + &table),
    )
}

/// Every status of the bundle's records, case-insensitively distinct, in the
/// order the records come; a record without one adds none.
fn statuses_in_use(ctx: &Ctx) -> Vec<String> {
    let mut statuses: Vec<String> = Vec::new();
    for status in ctx
        .graph
        .recs
        .iter()
        .filter_map(|rec| rec.record.status.as_ref())
    {
        let seen = statuses
            .iter()
            .any(|seen| seen.eq_ignore_ascii_case(status));
        if !seen && !status.trim().is_empty() {
            statuses.push(status.clone());
        }
    }
    statuses
}

fn overview_row(ctx: &Ctx, kind: &TypeGroup, statuses: &[String]) -> String {
    let recs = &ctx.graph.recs;
    let cells: String = statuses
        .iter()
        .map(|status| {
            let n = kind
                .recs
                .iter()
                .filter(|&&at| {
                    let own = recs[at].record.status.as_deref().unwrap_or("");
                    own.eq_ignore_ascii_case(status)
                })
                .count();
            match n {
                0 => "<td class=\"num\"><span class=\"dim\">·</span></td>".to_string(),
                n => format!("<td class=\"num\">{n}</td>"),
            }
        })
        .collect();
    format!(
        "<tr><td><a class=\"tlink\" href=\"{}\">{}{}</a></td><td class=\"num strong\">{}</td>{cells}</tr>",
        escape(&kind.page),
        icon(ctx, &kind.name),
        escape(ctx.strings.type_name(&kind.name)),
        kind.recs.len()
    )
}

/// The page of one type: its index grouped by status, then one section per
/// record; an empty type says how to create its first record.
pub(super) fn type_page(ctx: &Ctx, kind: &TypeGroup) -> String {
    let s = &ctx.strings;
    let name = ctx.strings.type_name(&kind.name);
    let count = format!("{} {}", kind.recs.len(), s.records);
    let top = if kind.recs.is_empty() {
        let empty = s.empty.replace("{name}", &escape(name));
        format!(
            "<div class=\"empty-state\"><p>{empty}</p><p>{} <code>living-docs write new {} \"…\"</code></p></div>",
            s.create,
            escape(&kind.token)
        )
    } else {
        index_table(ctx, kind)
    };
    let mut body = format!(
        "<div class=\"idx-block\" id=\"top\">{}{top}</div>\n",
        head(ctx, &kind.name, name, count)
    );
    body.extend(kind.recs.iter().map(|&at| section(ctx, at)));
    shell(ctx, name, &kind.page, &body)
}

/// The index of a type, grouped by status; the status column is left out when
/// no record of the type has a status.
fn index_table(ctx: &Ctx, kind: &TypeGroup) -> String {
    let groups = kind.statuses(&ctx.graph.recs);
    let has_status = groups.iter().any(|group| !group.name.trim().is_empty());
    let status_head = if has_status {
        format!("<th>{}</th>", ctx.strings.status)
    } else {
        String::new()
    };
    let rows: String = groups
        .iter()
        .map(|group| index_group(ctx, kind, group, has_status))
        .collect();
    format!(
        "<table class=\"idx\"><thead><tr><th>ID</th><th>{}</th>{status_head}</tr></thead><tbody>{rows}</tbody></table>",
        ctx.strings.index
    )
}

/// The heading row of one status and a row per record, with a status cell only
/// when `has_status`.
fn index_group(ctx: &Ctx, kind: &TypeGroup, group: &StatusGroup, has_status: bool) -> String {
    let recs = &ctx.graph.recs;
    let tag = status_tag(&group.name);
    let label = if tag.is_empty() {
        ctx.strings.no_status
    } else {
        &tag
    };
    let (span, status_cell) = if has_status {
        (3, format!("<td>{tag}</td>"))
    } else {
        (2, String::new())
    };
    let mut rows = format!(
        "<tr class=\"grp\" id=\"{}-{}\"><th colspan=\"{span}\">{label}</th></tr>",
        anchor_slug(&kind.name),
        anchor_slug(&group.name)
    );
    for &at in &group.recs {
        rows.push_str(&format!(
            "<tr><td class=\"mono\">{}</td><td><a href=\"#{}\">{}</a></td>{status_cell}</tr>",
            escape(&ident(&recs[at], &kind.token)),
            escape(&recs[at].id),
            escape(&recs[at].record.title)
        ));
    }
    rows
}
