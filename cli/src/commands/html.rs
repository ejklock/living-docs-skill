//! `manage html` verb wrapper: renders the bundle as a reading site with
//! `living_docs_core::html::site::render_site` and writes it into one
//! directory, touching only files whose bytes changed. The bundle is only
//! read.

mod write;

use crate::output::{self, OutputMode};
use crate::store::build_store;
use living_docs_core::html::site::{render_site, Site};
use living_docs_core::settings;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use write::{publish, refuse_symlinked_dir, Counts};

const DEFAULT_OUT: &str = "html";

#[derive(Serialize)]
struct PublishedJson<'a> {
    out: &'a Path,
    written: usize,
    unchanged: usize,
    removed: usize,
}

/// Writes the site into `out`, else into the bundle's configured `html.out`
/// below the bundle root; a configured or default directory with a symlink
/// among its components below the bundle root is refused, since the bundle
/// controls it. With `only_if_configured` and no `html` key it writes and
/// prints nothing and exits 0. A refused `living-docs.json` exits 1 before
/// any write; a refused directory or a write failure exits 2.
pub(crate) fn run_html(
    docs_dir: &Path,
    out: Option<PathBuf>,
    only_if_configured: bool,
    mode: OutputMode,
) -> ExitCode {
    let store = build_store(docs_dir);
    let settings = match settings::load(store.as_ref(), docs_dir) {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("living-docs manage html: {error}");
            return ExitCode::from(1);
        }
    };
    if only_if_configured && settings.html.is_none() {
        return ExitCode::SUCCESS;
    }
    let out_given = out.is_some();
    let dir = out.unwrap_or_else(|| {
        let configured = settings.html.as_ref().map(|html| html.out.as_path());
        docs_dir.join(configured.unwrap_or(Path::new(DEFAULT_OUT)))
    });
    let site = render_site(store.as_ref(), docs_dir, &settings);
    let allowed = if out_given {
        Ok(())
    } else {
        refuse_symlinked_dir(docs_dir, &dir)
    };
    publish_site(&dir, &site, allowed, mode)
}

/// Publishes `site` into `dir` unless `allowed` refused the directory, and
/// reports the result as the exit code.
fn publish_site(
    dir: &Path,
    site: &Site,
    allowed: Result<(), String>,
    mode: OutputMode,
) -> ExitCode {
    match allowed.and_then(|()| publish(dir, site)) {
        Ok(counts) => {
            render_published(dir, &counts, mode);
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("living-docs manage html: {message}");
            ExitCode::from(2)
        }
    }
}

fn render_published(dir: &Path, counts: &Counts, mode: OutputMode) {
    if mode.is_json() {
        let json = PublishedJson {
            out: dir,
            written: counts.written,
            unchanged: counts.unchanged,
            removed: counts.removed,
        };
        output::outln!("{}", output::to_json(&json));
    } else {
        output::outln!("{}", dir.display());
    }
}
