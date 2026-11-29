use super::*;
use crate::settings::{Locale, Settings};
use crate::test_support::MapStore;
use regex::Regex;
use std::collections::BTreeSet;

mod body;
mod deterministic;
mod diagrams;
mod hostile;

const BUNDLE: &str = "/private/secret-location/docs";
const TOKENS: [&str; 7] = [
    "adr",
    "prd",
    "issue",
    "research",
    "view",
    "domain",
    "constitution",
];
const ASSETS: [&str; 6] = [
    "style.css",
    "app.js",
    "theme.css",
    "data.js",
    "Inter-Regular.woff2",
    "Inter-SemiBold.woff2",
];
const OLD_BODY: &str =
    "# 0001. Old rule\n\nOld text <!-- stamp --> end\n\n<!-- generated\nspans -->\n";
const LINKS_BODY: &str = "See [t](/adr/0003-x.md) and [w](/issues/0001-x.md).";
const FONT: &str = "Inter, My \"Fancy Font, sans-serif";

type Files = Vec<(String, String)>;

fn file(name: &str, front: &str, body: &str) -> (String, String) {
    (
        format!("{BUNDLE}/{name}"),
        format!("---\n{front}\n---\n\n{body}\n"),
    )
}

fn adr(number: &str, title: &str, status: &str, extra: &str, body: &str) -> (String, String) {
    let front = format!("type: ADR\ntitle: \"{title}\"\ndescription: d\nstatus: {status}\n{extra}");
    file(&format!("adr/{number}-x.md"), &front, body)
}

fn mixed() -> Files {
    let issue = "type: Issue\ntitle: Work item\ndescription: d\nstatus: open";
    let term = "type: Context\ntitle: Term\ndescription: d";
    vec![
        adr(
            "0001",
            "Old rule",
            "Superseded",
            "superseded_by: \"0002\"",
            OLD_BODY,
        ),
        adr(
            "0002",
            "New rule",
            "Accepted",
            "supersedes: \"0001\"",
            LINKS_BODY,
        ),
        adr("0003", "Linked target", "Accepted", "", "target body"),
        file("issues/0001-x.md", issue, "work body"),
        file("domain/term.md", term, "A term"),
    ]
}

fn render_with(files: &Files, settings: &Settings) -> Site {
    let files = files.iter().map(|(p, t)| (p.into(), t.clone())).collect();
    render_site(&MapStore { files }, Path::new(BUNDLE), settings)
}

fn render(files: &Files) -> Site {
    render_with(files, &Settings::default())
}

fn text(site: &Site, path: &str) -> String {
    let bytes = site.files.get(Path::new(path));
    String::from_utf8(bytes.unwrap_or_else(|| panic!("missing {path}")).clone()).unwrap()
}

fn rec_id(number: &str) -> String {
    format!("rec-adr-{number}-x-md")
}

fn between(html: &str, from: &str, to: &str) -> String {
    let rest = &html[html.find(from).unwrap()..];
    rest[..rest.find(to).unwrap()].to_string()
}

fn rec_section(html: &str, id: &str) -> String {
    let open = format!("<section class=\"rec\" id=\"{id}\"");
    between(html, &open, "</section>")
}

fn html_pages() -> Vec<String> {
    TOKENS.iter().map(|token| format!("{token}.html")).collect()
}

#[test]
fn layout_has_an_overview_a_page_per_type_and_the_assets() {
    let site = render(&mixed());
    let mut expected: BTreeSet<String> = ["index.html".to_string()].into();
    expected.extend(html_pages());
    expected.extend(ASSETS.iter().map(|asset| format!("assets/{asset}")));
    let found: BTreeSet<String> = site
        .files
        .keys()
        .map(|p| p.to_string_lossy().into())
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn layout_links_resolve_to_site_files_and_existing_fragments() {
    let site = render(&mixed());
    let attr = Regex::new(r#"(?:href|src)="([^"]*)""#).unwrap();
    for name in html_pages().iter().chain(&["index.html".to_string()]) {
        for hit in attr.captures_iter(&text(&site, name)) {
            let (page, fragment) = hit[1].split_once('#').unwrap_or((&hit[1], ""));
            let target = text(&site, if page.is_empty() { name } else { page });
            let anchor = format!("id=\"{fragment}\"");
            assert!(
                fragment.is_empty() || target.contains(&anchor),
                "{name}: {}",
                &hit[1]
            );
        }
    }
}

#[test]
fn layout_counts_match_the_records_of_each_page() {
    let site = render(&mixed());
    let overview = text(&site, "index.html");
    let row =
        Regex::new(r#"(?s)class="tlink" href="([a-z]+\.html)".*?num strong">(\d+)<"#).unwrap();
    let counts: Vec<(String, usize)> = row
        .captures_iter(&overview)
        .map(|c| (c[1].to_string(), c[2].parse().unwrap()))
        .collect();
    assert_eq!(counts.len(), TOKENS.len(), "{overview}");
    for (page, count) in counts {
        let found = text(&site, &page).matches("<section class=\"rec\"").count();
        assert_eq!(found, count, "{page}");
    }
}

#[test]
fn layout_empty_types_say_how_to_start_and_the_domain_is_a_glossary() {
    let site = render(&mixed());
    assert!(text(&site, "prd.html").contains("living-docs write new prd \"…\""));
    assert!(text(&site, "domain.html").contains("<h1>Domain glossary</h1>"));
}

#[test]
fn records_show_their_facts_and_the_supersede_link() {
    let adrs = text(&render(&mixed()), "adr.html");
    let old = rec_section(&adrs, &rec_id("0001"));
    let next = format!("href=\"adr.html#{}\"", rec_id("0002"));
    let facts = [
        "Old rule",
        "<p class=\"rec-desc\">d</p>",
        "Superseded",
        "adr/0001-x.md",
    ];
    let links = [next.as_str(), "href=\"adr.html#top\"", "Old text"];
    for needle in facts.iter().chain(&links) {
        assert!(old.contains(needle), "{needle} in {old}");
    }
    assert!(rec_section(&adrs, &rec_id("0003")).contains(&next));
}

#[test]
fn records_list_who_links_them_across_pages_and_drop_comments_and_repeated_titles() {
    let site = render(&mixed());
    let adrs = text(&site, "adr.html");
    let next = format!("href=\"adr.html#{}\"", rec_id("0002"));
    let issue = rec_section(&text(&site, "issue.html"), "rec-issues-0001-x-md");
    assert!(issue.contains(&next));
    let old = rec_section(&adrs, &rec_id("0001"));
    assert_eq!(old.matches("Old rule").count(), 1);
    for hidden in ["stamp", "spans", "<!--"] {
        assert!(!adrs.contains(hidden), "{hidden}");
    }
}

fn custom_settings() -> Settings {
    let mut settings = Settings::default();
    settings.theme.light.accent = "#ff0000".to_string();
    settings.theme.font = FONT.to_string();
    settings
}

#[test]
fn theme_css_holds_both_palettes_and_the_custom_accent() {
    let css = text(
        &render_with(&mixed(), &custom_settings()),
        "assets/theme.css",
    );
    let light = between(&css, ":root", "}");
    let dark = between(&css, "[data-theme=\"dark\"]", "}");
    let wanted = [
        "--sidebar: #f1f1ef;",
        "--sidebar-text: #1a1a1a;",
        "--accent: #ff0000;",
    ];
    for want in wanted {
        assert!(light.contains(want), "{want} in {light}");
    }
    assert!(dark.contains("--paper: #111214;") && dark.contains("--accent: #6d95ff;"));
    assert_eq!(css.matches("@font-face").count(), 2);
    assert!(css.contains("Inter-Regular.woff2") && css.contains("Inter-SemiBold.woff2"));
}

#[test]
fn theme_font_stack_is_escaped_for_a_css_string() {
    let css = text(
        &render_with(&mixed(), &custom_settings()),
        "assets/theme.css",
    );
    assert!(
        css.contains("--font: Inter, \"My \\\"Fancy Font, sans-serif\";"),
        "{css}"
    );
    let plain = text(&render(&mixed()), "assets/theme.css");
    let stack = "Inter, system-ui, -apple-system, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial";
    assert!(
        plain.contains(&format!("--font: {stack}, sans-serif;")),
        "{plain}"
    );
}

#[test]
fn theme_pages_carry_the_toggle_and_never_follow_the_system_scheme() {
    let site = render(&mixed());
    for (path, bytes) in &site.files {
        let content = String::from_utf8_lossy(bytes);
        assert!(!content.contains("prefers-color-scheme"), "{path:?}");
    }
    let page = text(&site, "adr.html");
    assert!(page.contains("id=\"theme\""));
    assert!(between(&page, "<head>", "</head>").contains("ld-theme"));
}

fn portuguese() -> Settings {
    Settings {
        locale: Locale::PtBr,
        ..Settings::default()
    }
}

#[test]
fn locale_picks_the_interface_language_on_every_page() {
    let (en, pt) = (render(&mixed()), render_with(&mixed(), &portuguese()));
    for (site, lang) in [(&en, "en"), (&pt, "pt-BR")] {
        for name in html_pages() {
            let tag = format!("<html lang=\"{lang}\">");
            assert!(text(site, &name).contains(&tag), "{name}");
        }
    }
    let (en_domain, pt_domain) = (text(&en, "domain.html"), text(&pt, "domain.html"));
    assert!(en_domain.contains("Domain glossary") && !en_domain.contains("Glossário"));
    assert!(pt_domain.contains("Glossário do domínio") && !pt_domain.contains("Domain glossary"));
}

#[test]
fn locale_never_changes_a_records_title_or_body() {
    let (en, pt) = (render(&mixed()), render_with(&mixed(), &portuguese()));
    let title = ("<h2 class=\"rec-title\">", "</h2>");
    for (from, to) in [title, ("<div class=\"body\">", "<aside")] {
        let chop = |site: &Site| {
            let page = text(site, "adr.html");
            between(&rec_section(&page, &rec_id("0002")), from, to)
        };
        assert!(chop(&en).len() > from.len());
        assert_eq!(chop(&en), chop(&pt));
    }
}
