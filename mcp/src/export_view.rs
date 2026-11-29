use crate::args::{ExportFormat, ExportViewArgs};
use fs_store::FsStore;
use living_docs_core::tla_export;
use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::json;
use std::path::Path;

/// The view reference an example `export_view` call shows in a refusal.
const EXAMPLE_VIEW: &str = "architecture/<state-view>";

/// The module of a state view as the tool's text, as `manage view --export tla`
/// prints it; a refusal is an error result carrying the same message and an
/// example call that the tool accepts once its view is a flat state view.
pub(crate) fn run(docs_dir: &Path, args: &ExportViewArgs) -> CallToolResult {
    let ExportFormat::Tla = args.format;
    let store = FsStore::rooted(docs_dir);
    match tla_export::export_view(&store, docs_dir, &args.view) {
        Ok(module) => CallToolResult::success(vec![ContentBlock::text(module)]),
        Err(message) => {
            let example =
                json!({"operation": "export_view", "view": EXAMPLE_VIEW, "format": "tla"});
            let text = format!("{message}\nExample call: {example}");
            CallToolResult::error(vec![ContentBlock::text(text)])
        }
    }
}
