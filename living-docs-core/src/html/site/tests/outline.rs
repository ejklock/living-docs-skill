use super::*;

const CONTEXT: &str = "type: Context\ntitle: Screen\ndescription: d";
const ISSUE: &str = "type: Issue\ntitle: Work\ndescription: d\nstatus: open";

/// The level and text of every heading in the body of the only record of
/// `page`.
fn outline(files: &Files, page: &str) -> Vec<(u8, String)> {
    let page = text(&render(files), page);
    let body = between(&page, "<div class=\"body\">", "<aside");
    Regex::new(r"<h([1-6])[^>]*>(.*?)</h[1-6]>")
        .unwrap()
        .captures_iter(&body)
        .map(|hit| (hit[1].parse().unwrap(), hit[2].to_string()))
        .collect()
}

fn levels(front: &str, name: &str, page: &str, body: &str) -> Vec<(u8, String)> {
    outline(&vec![file(name, front, body)], page)
}

fn owned(expected: &[(u8, &str)]) -> Vec<(u8, String)> {
    expected.iter().map(|(n, t)| (*n, t.to_string())).collect()
}

#[test]
fn a_group_of_rules_sits_one_level_above_its_rules() {
    let body = "# Screen\n\n## Layout\n\n### Rows are fixed\n\n## Menu\n\n### One click\n";
    let found = levels(CONTEXT, "context/screen.md", "domain.html", body);
    let expected = [
        (3, "Layout"),
        (4, "Rows are fixed"),
        (3, "Menu"),
        (4, "One click"),
    ];
    assert_eq!(found, owned(&expected));
}

#[test]
fn a_body_that_starts_at_a_deeper_level_keeps_the_same_outline() {
    let body = "## 0001. Work\n\n### Plan\n\n#### Slice\n\n# References\n";
    let found = levels(ISSUE, "issues/0001-x.md", "issue.html", body);
    assert_eq!(
        found,
        owned(&[(3, "Plan"), (4, "Slice"), (3, "References")])
    );
}

#[test]
fn a_body_whose_only_headings_are_first_level_sits_below_the_title() {
    let body = "text\n\n# References\n";
    let found = levels(CONTEXT, "context/screen.md", "domain.html", body);
    assert_eq!(found, owned(&[(3, "References")]));
}

#[test]
fn a_heading_deeper_than_the_page_can_show_stops_at_the_last_level_with_its_text() {
    let body = "## A\n\n### B\n\n#### C\n\n##### D\n\n###### E\n";
    let found = levels(CONTEXT, "context/screen.md", "domain.html", body);
    let expected = [(3, "A"), (4, "B"), (5, "C"), (6, "D"), (6, "E")];
    assert_eq!(found, owned(&expected));
}

#[test]
fn the_domain_page_is_named_for_its_rules_and_terms_in_each_locale() {
    let names = [
        (Settings::default(), "Rules and terms"),
        (portuguese(), "Regras e termos"),
    ];
    for (settings, name) in names {
        let site = render_with(&mixed(), &settings);
        let page = text(&site, "domain.html");
        assert!(page.contains(&format!("<h1>{name}</h1>")), "{name}");
        assert!(page.contains(&format!("<title>{name} · ")), "{name}");
        for path in ["index.html", "assets/data.js"] {
            assert!(text(&site, path).contains(name), "{name} in {path}");
        }
    }
}

#[test]
fn a_record_without_a_status_shows_no_status_fact_and_one_with_it_does() {
    let site = render(&mixed());
    let term = rec_section(&text(&site, "domain.html"), "rec-domain-term-md");
    assert!(!term.contains("<dt>Status</dt>"), "{term}");
    assert!(term.contains("<dt>File</dt>"), "{term}");
    let adr = rec_section(&text(&site, "adr.html"), &rec_id("0002"));
    assert!(adr.contains("<dt>Status</dt><dd><span class=\"st st-accepted\">"));
}

#[test]
fn the_overview_names_every_column_and_still_counts_a_record_without_a_status() {
    let overview = text(&render(&mixed()), "index.html");
    assert!(!overview.contains("<th></th>"), "{overview}");
    let row = between(&overview, "href=\"domain.html\"", "</tr>");
    assert!(row.contains("<td class=\"num strong\">1</td>"), "{row}");
    let heads = between(&overview, "<thead>", "</thead>")
        .matches("<th>")
        .count();
    assert_eq!(row.matches("<td").count() + 1, heads, "{row}");
}

#[test]
fn a_group_written_at_the_first_level_sits_above_its_rules() {
    let body =
        "# Screen\n\n# Layout\n\n## Rows are fixed\n\n# Menu\n\n## One click\n\n# References\n";
    let found = levels(CONTEXT, "context/screen.md", "domain.html", body);
    let expected = [
        (3, "Layout"),
        (4, "Rows are fixed"),
        (3, "Menu"),
        (4, "One click"),
        (3, "References"),
    ];
    assert_eq!(found, owned(&expected));
}

#[test]
fn a_blank_status_counts_as_no_status() {
    let front = format!("{CONTEXT}\nstatus: \"  \"");
    let site = render(&vec![file("context/screen.md", &front, "text")]);
    assert!(!text(&site, "domain.html").contains("<dt>Status</dt>"));
    assert!(!text(&site, "index.html").contains("class=\"st "));
}

#[test]
fn the_index_of_a_type_without_statuses_has_no_status_column() {
    let site = render(&mixed());
    let bare = between(
        &text(&site, "domain.html"),
        "<table class=\"idx\">",
        "</table>",
    );
    assert!(!bare.contains("<th>Status</th>"), "{bare}");
    assert!(bare.contains("<th colspan=\"2\">"), "{bare}");
    assert!(!bare.contains("<td></td>"), "{bare}");
    let kept = between(
        &text(&site, "adr.html"),
        "<table class=\"idx\">",
        "</table>",
    );
    assert!(kept.contains("<th>Status</th>"), "{kept}");
    assert!(kept.contains("<th colspan=\"3\">"), "{kept}");
}

#[test]
fn the_index_keeps_the_status_column_when_only_some_records_have_one() {
    let files = vec![
        file("context/a.md", CONTEXT, "text"),
        file("context/b.md", &format!("{CONTEXT}\nstatus: Draft"), "text"),
    ];
    let page = text(&render(&files), "domain.html");
    let table = between(&page, "<table class=\"idx\">", "</table>");
    assert!(table.contains("<th>Status</th>"), "{table}");
    assert_eq!(table.matches("<th colspan=\"3\">").count(), 2, "{table}");
    assert_eq!(table.matches("<td>").count(), 4, "{table}");
}

#[test]
fn the_search_data_gives_a_blank_status_as_none() {
    let front = format!("{CONTEXT}\nstatus: \"  \"");
    let site = render(&vec![file("context/screen.md", &front, "text")]);
    let data = text(&site, "assets/data.js");
    assert!(data.contains("\"status\":\"\""), "{data}");
}
