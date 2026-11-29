//! The multi-page reading site of a bundle: an overview, one page per record
//! type and the shared assets, rendered to bytes without touching the file
//! system. The same bundle and settings always give the same bytes, and no
//! file names the bundle's location or loads anything from the network.

use super::{load, Graph};
use crate::settings::Settings;
use crate::store::DocStore;
use model::Model;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use strings::Strings;

mod body;
mod data;
mod model;
mod pages;
mod record;
mod strings;
mod svg;
mod theme;

const STYLE: &str = include_str!("../../assets/site/style.css");
const SCRIPT: &str = include_str!("../../assets/site/app.js");
const ICONS: &str = include_str!("../../assets/site/icons.json");
const INTER_REGULAR: &[u8] = include_bytes!("../../assets/vendor/inter/Inter-Regular.woff2");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/vendor/inter/Inter-SemiBold.woff2");

/// The files of the site by path relative to the output directory.
pub struct Site {
    pub files: BTreeMap<PathBuf, Vec<u8>>,
}

/// What every page of one render is built from.
struct Ctx<'a> {
    graph: Graph,
    model: Model,
    strings: Strings,
    settings: &'a Settings,
    icons: BTreeMap<String, String>,
}

/// Renders the site of the bundle at `bundle` in the language and theme of
/// `settings`: `index.html`, one page per record type (named by its `write
/// new` token) and the files under `assets/`. Nothing is written; the caller
/// writes `Site::files`.
pub fn render_site(store: &dyn DocStore, bundle: &Path, settings: &Settings) -> Site {
    let graph = Graph::new(load(store, bundle), &bundle.to_string_lossy());
    let ctx = Ctx {
        model: Model::new(&graph.recs),
        graph,
        strings: Strings::for_locale(settings.locale),
        settings,
        icons: serde_json::from_str(ICONS).unwrap_or_default(),
    };
    let mut files = BTreeMap::new();
    let mut add = |path: &str, bytes: Vec<u8>| files.insert(PathBuf::from(path), bytes);
    add("index.html", pages::index_page(&ctx).into_bytes());
    for kind in &ctx.model.types {
        add(&kind.page, pages::type_page(&ctx, kind).into_bytes());
    }
    add("assets/style.css", STYLE.as_bytes().to_vec());
    add("assets/app.js", SCRIPT.as_bytes().to_vec());
    add(
        "assets/theme.css",
        theme::theme_css(&settings.theme).into_bytes(),
    );
    add("assets/data.js", data::data_js(&ctx).into_bytes());
    add("assets/Inter-Regular.woff2", INTER_REGULAR.to_vec());
    add("assets/Inter-SemiBold.woff2", INTER_SEMIBOLD.to_vec());
    Site { files }
}

#[cfg(test)]
mod tests;
