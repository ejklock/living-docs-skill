use super::*;
use sha2::{Digest, Sha256};

const REMOTE_LABELS: [&str; 10] = [
    "<img src='https://tracker.example/p.png'>",
    "<img src=//cdn.example/p.png>",
    "<svg><image href='https://tracker.example/p.png'/></svg>",
    "<a href='https://tracker.example/x'>go</a>",
    "<table background='https://tracker.example/b'><tr><td background='//cdn.example/c'>x</td></tr></table>",
    "<svg><rect filter='url(https://tracker.example/f)' mask='url(//cdn.example/m)' clip-path='url(https://tracker.example/c)' marker-end='url(https://tracker.example/k)'/></svg>",
    "<span style='background:\\75 rl(https://tracker.example/x)'>x</span>",
    "<style>@\\69mport 'https://tracker.example/s.css';</style>x",
    "<span style='background:image-set(https://tracker.example/i.png 1x)'>x</span>",
    "<svg><animate attributeName='href' to='https://tracker.example/a'/><set attributeName='href' to='//cdn.example/a'/></svg>",
];

fn namespaces() -> Regex {
    Regex::new(r#"xmlns(:xlink)?="http://www\.w3\.org/[0-9a-z/]+""#).unwrap()
}

#[test]
fn deterministic_output_without_external_urls_or_the_bundle_path() {
    let body = "[x](https://example.org/a)\n\n```mermaid\ngraph TD; A-->B\n```";
    let files = vec![adr("0001", "One", "Accepted", "", body)];
    let (first, second) = (render(&files), render(&files));
    assert_eq!(first.files, second.files);
    for (path, bytes) in &first.files {
        let content = String::from_utf8_lossy(bytes);
        let bare = namespaces().replace_all(&content, "");
        let bare = bare.replace("https://example.org/a", "");
        assert!(
            !bare.contains("http://") && !bare.contains("https://"),
            "{path:?}"
        );
        assert!(!content.contains("secret-location"), "{path:?}");
    }
}

#[test]
fn deterministic_output_carries_no_date_or_time() {
    let files = mixed();
    let stamp = Regex::new(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}|\d{2}:\d{2}:\d{2}").unwrap();
    for (path, bytes) in &render(&files).files {
        let content = String::from_utf8_lossy(bytes);
        assert!(!stamp.is_match(&content), "{path:?}");
    }
}

#[test]
fn deterministic_diagram_labels_never_reference_a_remote_url() {
    for label in REMOTE_LABELS {
        let body = format!("```mermaid\ngraph TD; A[\"{label}\"]-->B\n```");
        let site = render(&vec![adr("0001", "One", "Accepted", "", &body)]);
        let page = text(&site, "adr.html");
        let section = rec_section(&page, &rec_id("0001"));
        assert!(
            section.contains("<figure class=\"diagram\">"),
            "{label}: {section}"
        );
        let bare = namespaces().replace_all(&section, "");
        let remotes = [
            "http://",
            "https://",
            "//cdn",
            "tracker.example",
            "<img",
            "<image",
        ];
        for remote in remotes {
            assert!(!bare.contains(remote), "{label}: {remote} in {section}");
        }
    }
}

#[test]
fn deterministic_pages_allow_only_their_own_files_and_the_head_script_by_hash() {
    let site = render(&mixed());
    for name in html_pages() {
        let page = text(&site, &name);
        assert!(page.contains("http-equiv=\"Content-Security-Policy\" content=\"default-src"));
        let policy = between(&page, "default-src", "\">");
        assert!(policy.contains("default-src 'none'"), "{policy}");
        assert!(!policy.contains("http"), "{policy}");
        let head = between(&page, "<head>", "</head>");
        let script = between(&head, "<script>", "</script>")["<script>".len()..].to_string();
        let digest = pages::base64(&Sha256::digest(script.as_bytes()));
        let expected = format!(
            "default-src 'none'; img-src 'self' file: data:; style-src 'self' file: 'unsafe-inline'; font-src 'self' file:; script-src 'self' file: 'sha256-{digest}'"
        );
        assert_eq!(policy, expected, "{name}");
    }
}

#[test]
fn deterministic_every_registry_type_has_a_display_name_in_both_locales() {
    for locale in [Locale::En, Locale::PtBr] {
        let strings = strings::Strings::for_locale(locale);
        for spec in crate::doc_type::DOC_TYPES {
            let name = strings.names.get(spec.frontmatter);
            assert!(
                name.is_some_and(|name| !name.is_empty()),
                "{} {locale:?}",
                spec.token
            );
        }
    }
}

#[test]
fn deterministic_base64_matches_the_standard_alphabet_and_padding() {
    for (input, expected) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
    ] {
        assert_eq!(pages::base64(input.as_bytes()), expected, "{input}");
    }
}
