use super::*;
use crate::html::diagram::diagram_id;

fn diagram_files() -> Files {
    let two = "```mermaid\ngraph TD; A-->B\n```\n\n```mermaid\nflowchart LR\n X --> Y\n```\n";
    let bad = "```mermaid\nnot a diagram <b>x</b>\n```\n";
    vec![
        adr("0001", "Two", "Accepted", "", two),
        adr("0002", "Bad", "Accepted", "", bad),
    ]
}

fn one_diagram(source: &str) -> String {
    let body = format!("```mermaid\n{source}\n```\n");
    let site = render(&vec![adr("0001", "One", "Accepted", "", &body)]);
    rec_section(&text(&site, "adr.html"), &rec_id("0001"))
}

#[test]
fn diagrams_are_inline_svgs_with_their_own_ids_and_an_invalid_one_shows_its_source() {
    let site = render(&diagram_files());
    let adrs = text(&site, "adr.html");
    let two = rec_section(&adrs, &rec_id("0001"));
    let figures = two.matches("<figure class=\"diagram\"><svg").count();
    assert_eq!(figures, 2, "{two}");
    for index in 0..2 {
        let id = diagram_id("adr/0001-x.md", index);
        assert!(two.contains(&format!("id=\"{id}\"")));
    }
    let bad = rec_section(&adrs, &rec_id("0002"));
    assert!(bad.contains("<pre class=\"diagram-error\">"), "{bad}");
    assert!(bad.contains("not a diagram &lt;b&gt;x&lt;/b&gt;"), "{bad}");
    for bytes in site.files.values() {
        assert!(!String::from_utf8_lossy(bytes).contains("mermaid."));
    }
}

#[test]
fn diagrams_palette_colours_become_variables_with_the_value_as_fallback() {
    let settings = Settings::default();
    let site = render_with(&diagram_files(), &settings);
    let two = rec_section(&text(&site, "adr.html"), &rec_id("0001"));
    assert!(two.contains("var(--accent-soft, #e6edfb)"), "{two}");
    let left = Regex::new(r"var\(--[a-z-]+, #[0-9a-fA-F]+\)")
        .unwrap()
        .replace_all(&two, "");
    let light = settings.theme.light.entries();
    for (key, value) in light.iter().filter(|(_, v)| v.starts_with('#')) {
        assert!(!left.to_lowercase().contains(value), "{key} {value} left");
    }
}

#[test]
fn diagrams_colliding_values_use_the_content_key_and_label_text_is_untouched() {
    let section = one_diagram("graph TD; A[\"accent is #1e56d6 here\"]-->B");
    assert!(section.contains("accent is #1e56d6 here"), "{section}");
    assert!(section.contains("var(--text, #1a1a1a)"), "{section}");
    assert!(!section.contains("var(--sidebar-text"), "{section}");
}

#[test]
fn diagrams_near_black_text_fills_follow_the_text_variable() {
    let section = one_diagram("flowchart TD\n subgraph S[Group]\n  A-->B\n end");
    let raw = Regex::new(r"(fill|color|stroke):\s*#(000000|000|08080a)\b").unwrap();
    assert!(!raw.is_match(&section), "{section}");
    assert!(section.contains("var(--text, #"), "{section}");
}

fn scrubbed(markup: &str) -> String {
    svg::scrub(markup, &Settings::default().theme.light)
}

#[test]
fn diagrams_scrub_removes_every_spelling_of_an_external_reference() {
    let forms = [
        "<table background=\"https://t.example/a\"><td background='//t.example/b'>x</td></table>",
        "<rect filter=\"url(https://t.example/f)\" mask=\"url(//t.example/m)\" clip-path=\"url('https://t.example/c')\" marker-end=\"url( https://t.example/k )\"/>",
        "<style>.a{background:\\75 rl(https://t.example/x)} @\\69mport \"https://t.example/s.css\";</style>",
        "<style>.a{background:U\\52L(https://t.example/x)}</style>",
        "<div style=\"background:image-set('https://t.example/i.png' 1x)\">x</div>",
        "<animate attributeName=\"href\" to=\"https://t.example/a\"/><set attributeName=\"href\" to=\"//t.example/a\"/>",
        "<animateMotion path=\"M0 0\"/><animateTransform/><discard/>",
        "<object data=\"https://t.example/o\"/><a xlink:href=\"https://t.example/l\" HREF=\"//t.example/l\">x</a>",
        "<video poster=\"https://t.example/p\"/><form action=\"https://t.example/a\"><button formaction=\"//t.example/b\"/></form>",
    ];
    for form in forms {
        let out = scrubbed(form);
        assert!(!out.contains("t.example"), "{form} -> {out}");
        for tag in ["<set", "<animate", "<discard"] {
            assert!(!out.contains(tag), "{form} -> {out}");
        }
    }
}

#[test]
fn diagrams_scrub_keeps_same_document_references() {
    let markup = "<a href=\"#x\"><use xlink:href=\"#y\"/></a><path marker-end=\"url(#arrow)\" fill=\"url( '#g' )\"/><style>.a{clip-path:url(#c)}</style>";
    assert_eq!(scrubbed(markup), markup);
}
