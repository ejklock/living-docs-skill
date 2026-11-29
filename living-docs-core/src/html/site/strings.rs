//! The interface text of the pages in each language. Record content is never
//! translated: only these strings and the type names change.

use crate::doc_type::spec_for;
use crate::settings::Locale;
use serde::Serialize;
use std::collections::BTreeMap;

/// Every string the pages and their script show. The whole table is also
/// published to the script as `window.LIVING_DOCS_STRINGS`.
#[derive(Serialize)]
pub(super) struct Strings {
    pub lang: &'static str,
    pub overview: &'static str,
    pub search: &'static str,
    pub records: &'static str,
    pub in_types: &'static str,
    pub none: &'static str,
    pub open_menu: &'static str,
    pub collapse: &'static str,
    pub close: &'static str,
    pub types_nav: &'static str,
    pub theme: &'static str,
    pub status: &'static str,
    pub no_status: &'static str,
    pub back: &'static str,
    pub file: &'static str,
    pub linked: &'static str,
    pub superseded_by: &'static str,
    pub index: &'static str,
    pub kind: &'static str,
    pub total: &'static str,
    pub empty: &'static str,
    pub create: &'static str,
    pub names: BTreeMap<&'static str, &'static str>,
}

/// Display names of the registry types, by their `write new` token.
type Names = [(&'static str, &'static str); 7];

const NAMES_EN: Names = [
    ("adr", "Architecture Decision Records"),
    ("prd", "Product Requirements"),
    ("issue", "Issues"),
    ("research", "Research"),
    ("view", "Architecture Views"),
    ("constitution", "Constitution"),
    ("domain", "Domain glossary"),
];

const NAMES_PT_BR: Names = [
    ("adr", "Registros de decisão (ADR)"),
    ("prd", "Requisitos de produto"),
    ("issue", "Issues"),
    ("research", "Pesquisa"),
    ("view", "Visões de arquitetura"),
    ("constitution", "Constituição"),
    ("domain", "Glossário do domínio"),
];

impl Strings {
    pub fn for_locale(locale: Locale) -> Self {
        match locale {
            Locale::En => english(),
            Locale::PtBr => portuguese(),
        }
    }

    /// The display name of a record type; an unlisted type keeps its own.
    pub fn type_name<'a>(&'a self, name: &'a str) -> &'a str {
        self.names.get(name).copied().unwrap_or(name)
    }
}

fn english() -> Strings {
    Strings {
        lang: "en",
        overview: "Overview",
        search: "Search records",
        records: "records",
        in_types: "records in {n} types",
        none: "No record found",
        open_menu: "Open menu",
        collapse: "Collapse menu",
        close: "Close",
        types_nav: "Record types",
        theme: "Toggle light or dark theme",
        status: "Status",
        no_status: "Records",
        back: "Index",
        file: "File",
        linked: "Linked from",
        superseded_by: "Superseded by",
        index: "Index",
        kind: "Type",
        total: "Total",
        empty: "No {name} yet.",
        create: "Create the first one with",
        names: names(NAMES_EN),
    }
}

/// The display names keyed by the `type` frontmatter value the registry
/// gives each token, which is how records name their type.
fn names(table: Names) -> BTreeMap<&'static str, &'static str> {
    table
        .into_iter()
        .filter_map(|(token, name)| Some((spec_for(token)?.frontmatter, name)))
        .collect()
}

fn portuguese() -> Strings {
    Strings {
        lang: "pt-BR",
        overview: "Visão geral",
        search: "Buscar registros",
        records: "registros",
        in_types: "registros em {n} tipos",
        none: "Nenhum registro encontrado",
        open_menu: "Abrir menu",
        collapse: "Recolher menu",
        close: "Fechar",
        types_nav: "Tipos de registro",
        theme: "Alternar tema claro ou escuro",
        status: "Status",
        no_status: "Registros",
        back: "Índice",
        file: "Arquivo",
        linked: "Citado por",
        superseded_by: "Substituído por",
        index: "Índice",
        kind: "Tipo",
        total: "Total",
        empty: "Nenhum registro em {name} ainda.",
        create: "Crie o primeiro com",
        names: names(NAMES_PT_BR),
    }
}
