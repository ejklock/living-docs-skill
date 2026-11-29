use super::*;

const TITLE: &str = "</script><script>alert(1)</script> \\\"q\\\" 'x' &";

fn hostile_files() -> Files {
    let body =
        "<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\ntext <b onclick=x>b</b>\n\n\
                ```mermaid\ngraph TD; A[\"<script>alert(2)</script>\"]-->B\n```";
    let front = format!(
        "type: ADR\ntitle: \"{TITLE}\"\ndescription: \"<b>desc</b> & more\"\nstatus: \"<i>st</i>\""
    );
    vec![file("adr/0001-a&b<i>.md", &front, body)]
}

#[test]
fn hostile_record_text_is_escaped_in_html_and_runs_no_script() {
    let page = text(&render(&hostile_files()), "adr.html");
    let calm = text(
        &render(&vec![adr("0001", "Calm", "Accepted", "", "text")]),
        "adr.html",
    );
    assert_eq!(
        page.matches("<script").count(),
        calm.matches("<script").count(),
        "{page}"
    );
    for raw in ["<img", "<b onclick", "<script>alert"] {
        assert!(!page.contains(raw), "{raw}");
    }
}

#[test]
fn hostile_title_description_status_and_file_name_are_escaped_where_shown() {
    let page = text(&render(&hostile_files()), "adr.html");
    assert!(
        page.contains("&lt;/script&gt;&lt;script&gt;alert(1)&lt;/script&gt;"),
        "{page}"
    );
    for escaped in [
        "&lt;b&gt;desc&lt;/b&gt; &amp; more",
        "&lt;i&gt;st&lt;/i&gt;",
        "a&amp;b&lt;i&gt;",
    ] {
        assert!(page.contains(escaped), "{escaped}");
    }
    for raw in ["<b>desc", "<i>st", "a&b<i>"] {
        assert!(!page.contains(raw), "{raw}");
    }
}

#[test]
fn hostile_record_text_cannot_end_the_data_script() {
    let data = text(&render(&hostile_files()), "assets/data.js");
    assert!(
        !data.contains('<') && !data.contains('>') && !data.contains('&'),
        "{data}"
    );
    for escaped in ["\\u003c/script\\u003e", "\\u0026", "\\u003ci\\u003est"] {
        assert!(data.contains(escaped), "{escaped} in {data}");
    }
    let line = data
        .lines()
        .next()
        .unwrap()
        .trim_start_matches("window.LIVING_DOCS = ");
    let records: serde_json::Value = serde_json::from_str(line.trim_end_matches(';')).unwrap();
    assert_eq!(
        records[0]["title"],
        "</script><script>alert(1)</script> \"q\" 'x' &"
    );
    assert_eq!(records[0]["status"], "<i>st</i>");
}
