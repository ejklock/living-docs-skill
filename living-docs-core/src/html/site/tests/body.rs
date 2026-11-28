use super::*;

fn view(name: &str, title: &str, kind: &str) -> (String, String) {
    let front = format!("type: Architecture View\ntitle: {title}\ndescription: d\nkind: {kind}");
    file(&format!("architecture/{name}.md"), &front, "body")
}

fn adr_page(files: &Files) -> String {
    text(&render(files), "adr.html")
}

fn one_body(body: &str) -> String {
    adr_page(&vec![adr("0001", "Alpha", "Accepted", "", body)])
}

fn places(html: &str, needles: &[&str]) -> Vec<usize> {
    needles
        .iter()
        .map(|needle| html.find(needle).unwrap_or_else(|| panic!("{needle}")))
        .collect()
}

#[test]
fn a_type_page_lists_records_by_status_vocabulary_order() {
    let files = vec![
        adr("0001", "Alpha accepted", "Accepted", "", "b"),
        adr("0002", "Bravo proposed", "Proposed", "", "b"),
    ];

    let order = places(&adr_page(&files), &["Bravo proposed", "Alpha accepted"]);

    assert!(order[0] < order[1], "{order:?}");
}

#[test]
fn architecture_views_follow_the_kind_order() {
    let files = vec![
        view("a", "View deployment", "deployment"),
        view("b", "View sequence", "sequence"),
        view("c", "View context", "context"),
        view("d", "View data", "data-model"),
        view("e", "View container", "container"),
    ];
    let titles = [
        "View context",
        "View container",
        "View sequence",
        "View data",
        "View deployment",
    ];

    let order = places(&text(&render(&files), "view.html"), &titles);

    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}");
}

#[test]
fn a_successor_declaring_only_supersedes_is_linked_by_its_predecessor() {
    let files = vec![
        adr("0001", "Old rule", "Superseded", "", "b"),
        adr("0002", "New rule", "Accepted", "supersedes: \"0001\"", "b"),
    ];

    let old = rec_section(&adr_page(&files), &rec_id("0001"));

    assert!(
        old.contains(&format!("href=\"adr.html#{}\"", rec_id("0002"))),
        "{old}"
    );
}

#[test]
fn inline_raw_html_in_a_paragraph_is_shown_as_text() {
    let html = one_body("text <img src=x onerror=alert(1)> text");

    assert!(!html.contains("<img"), "{html}");
    assert!(
        html.contains("text &lt;img src=x onerror=alert(1)&gt; text"),
        "{html}"
    );
}

#[test]
fn only_web_mail_fragment_and_relative_links_keep_their_destination() {
    let body = "[a](javascript:alert(1)) [b](JaVaScRiPt:alert(1)) [c](data:text/html,x) [d](vbscript:x) [e](https://example.org/x)";

    let html = one_body(body);

    assert_eq!(html.matches("href=\"#\"").count(), 4, "{html}");
    assert!(html.contains("href=\"https://example.org/x\""), "{html}");
    assert!(!html.to_lowercase().contains("script:"), "{html}");
}

#[test]
fn an_image_is_reduced_to_its_alt_text() {
    let html = one_body("![shown alt](https://example.org/a.png)");

    assert!(!html.contains("<img"), "{html}");
    assert!(!html.contains("a.png"), "{html}");
    assert!(html.contains("shown alt"), "{html}");
}

#[test]
fn body_headings_never_outrank_the_record_title() {
    let html = one_body("# Big\n\n## Mid");

    for outranking in ["<h1>Big", "<h2>Big", "<h2>Mid", "<h1>Mid"] {
        assert!(!html.contains(outranking), "{outranking}");
    }
    assert!(html.contains("Big</h"), "{html}");
    assert!(html.contains("Mid</h"), "{html}");
}

#[test]
fn a_view_shows_its_title_once_and_other_headings_stay() {
    let front = "type: Architecture View\ntitle: Context Map\ndescription: d\nkind: context";
    let files = vec![file("architecture/a.md", front, "# Context Map\n\nintro")];

    let page = text(&render(&files), "view.html");

    let record = between(&page, "<section class=\"rec\"", "</section>");
    assert_eq!(record.matches("Context Map").count(), 1, "{record}");
    let other = adr_page(&vec![adr(
        "0002",
        "Other",
        "Accepted",
        "",
        "# Different\n\nx",
    )]);
    assert!(other.contains("Different</h"), "{other}");
}

#[test]
fn statuses_differing_only_in_case_share_one_group_and_one_overview_column() {
    let files = vec![
        adr("0001", "Alpha", "Accepted", "", "b"),
        adr("0002", "Bravo", "accepted", "", "b"),
    ];
    let site = render(&files);

    let page = text(&site, "adr.html");

    assert_eq!(page.matches("<tr class=\"grp\"").count(), 1, "{page}");
    let overview = text(&site, "index.html");
    let heads = between(&overview, "<thead>", "</thead>");
    assert_eq!(heads.matches("<th>").count(), 3, "{heads}");
    let row = between(&overview, "href=\"adr.html\"", "</tr>");
    assert!(
        row.ends_with("num strong\">2</td><td class=\"num\">2</td>"),
        "{row}"
    );
}

#[test]
fn backlinks_list_every_record_that_links_the_target() {
    let linker = "see [t](/adr/0003-x.md)";
    let files = vec![
        adr("0003", "Linked target", "Accepted", "", "b"),
        adr("0004", "First linker", "Accepted", "", linker),
        adr("0005", "Second linker", "Accepted", "", linker),
    ];

    let target = rec_section(&adr_page(&files), &rec_id("0003"));

    for linker in ["0004", "0005"] {
        let href = format!("href=\"adr.html#{}\"", rec_id(linker));
        assert!(target.contains(&href), "{target}");
    }
}
