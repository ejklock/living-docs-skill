//! `assets/data.js`: the records, icons, strings and types the sidebar and the
//! search read from `window`. Values are JSON with `<`, `>` and `&` written as
//! unicode escapes, so no record text can end the script or open a tag.

use super::Ctx;
use serde_json::{json, Value};

/// The script text.
pub(super) fn data_js(ctx: &Ctx) -> String {
    let recs = &ctx.graph.recs;
    let records: Vec<Value> = (0..recs.len())
        .map(|at| {
            json!({
                "id": recs[at].id,
                "type": recs[at].record.doc_type,
                "status": recs[at].record.status.as_deref().unwrap_or_default().trim(),
                "title": recs[at].record.title,
                "page": ctx.model.type_of(at).page,
            })
        })
        .collect();
    let types: Vec<Value> = ctx
        .model
        .types
        .iter()
        .map(|kind| json!({ "type": kind.name, "page": kind.page }))
        .collect();
    [
        ("LIVING_DOCS", json!(records)),
        ("LIVING_DOCS_ICONS", json!(ctx.icons)),
        ("LIVING_DOCS_STRINGS", json!(ctx.strings)),
        ("LIVING_DOCS_TYPES", json!(types)),
    ]
    .iter()
    .map(|(name, value)| format!("window.{name} = {};\n", escaped(value)))
    .collect()
}

fn escaped(value: &Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}
