use super::*;

const CONTEXT: &str = "type: Context\ntitle: Fees\ndescription: d";
const RULES: &str =
    "# Fees\n\n## Rules\n\n### Late fee\n\nx\n\n### Taxa & ação\n\nx\n\n### Late fee\n\nx\n";
const FEES: &str = "rec-context-fees-md";

/// The hrefs of the links in the body of the one ADR, whose text is `links`,
/// beside a domain record holding `RULES`.
fn hrefs(links: &str) -> Vec<String> {
    let site = render(&vec![
        file("context/fees.md", CONTEXT, RULES),
        adr("0001", "Alpha", "Accepted", "", links),
    ]);
    let body = between(&text(&site, "adr.html"), "<div class=\"body\">", "<aside");
    Regex::new("href=\"([^\"]*)\"")
        .unwrap()
        .captures_iter(&body)
        .map(|hit| hit[1].to_string())
        .collect()
}

fn ids(files: &Files, page: &str) -> Vec<String> {
    let page = text(&render(files), page);
    Regex::new("<h[3-6] id=\"([^\"]*)\">")
        .unwrap()
        .captures_iter(&page)
        .map(|hit| hit[1].to_string())
        .collect()
}

#[test]
fn every_heading_of_a_body_has_the_anchor_that_check_accepts() {
    let found = ids(
        &vec![file("context/fees.md", CONTEXT, RULES)],
        "domain.html",
    );
    let expected = ["rules", "late-fee", "taxa--ação", "late-fee-1"];
    assert_eq!(found, expected.map(|slug| format!("{FEES}_{slug}")));
}

#[test]
fn a_heading_that_repeats_the_dropped_title_keeps_its_numbered_anchor() {
    let body = "# Fees\n\n## Fees\n\nx\n";
    let found = ids(&vec![file("context/fees.md", CONTEXT, body)], "domain.html");
    assert_eq!(found, [format!("{FEES}_fees-1")]);
}

#[test]
fn the_same_heading_in_two_records_of_a_page_has_two_anchors() {
    let files = vec![
        file("context/a.md", CONTEXT, "## Rules\n\nx"),
        file("context/b.md", CONTEXT, "## Rules\n\nx"),
    ];
    assert_eq!(
        ids(&files, "domain.html"),
        ["rec-context-a-md_rules", "rec-context-b-md_rules"]
    );
}

#[test]
fn a_link_to_a_heading_of_another_record_goes_to_that_heading() {
    let found = hrefs("[a](../context/fees.md#late-fee-1) [b](/context/fees.md#late-fee)");
    let expected = ["late-fee-1", "late-fee"];
    assert_eq!(
        found,
        expected.map(|slug| format!("domain.html#{FEES}_{slug}"))
    );
}

#[test]
fn an_accented_heading_is_found_plain_or_percent_encoded() {
    let found =
        hrefs("[a](../context/fees.md#taxa--ação) [b](../context/fees.md#taxa--a%C3%A7%C3%A3o)");
    let expected = format!("domain.html#{FEES}_taxa--a%C3%A7%C3%A3o");
    assert_eq!(found, [expected.clone(), expected]);
}

#[test]
fn a_link_to_the_title_or_to_no_heading_goes_to_the_record() {
    let found = hrefs("[a](../context/fees.md#fees) [b](../context/fees.md#gone)");
    let record = format!("domain.html#{FEES}");
    assert_eq!(found, [record.clone(), record]);
}

#[test]
fn a_link_inside_the_same_record_never_leaves_it() {
    let found = hrefs("## Plan\n\n[a](#plan) [b](#gone)");
    let record = format!("adr.html#{}", rec_id("0001"));
    assert_eq!(found, [format!("{record}_plan"), record]);
}

#[test]
fn a_record_stays_shown_while_one_of_its_headings_is_the_target() {
    let style = text(&render(&mixed()), "assets/style.css");
    for rule in [
        ".rec:target, .rec:has(:target) { display: grid;",
        "body:has(.rec:target, .rec :target) .idx-block { display: none; }",
    ] {
        assert!(style.contains(rule), "{rule}");
    }
}
