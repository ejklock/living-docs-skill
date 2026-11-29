use super::*;
use crate::settings::Settings;
use regex::Regex;
use std::collections::HashSet;

const FLOWCHART: &str = "flowchart LR\n  A[Start] --> B{Choice}\n  B --> C[End]\n";
const SEQUENCE: &str = "sequenceDiagram\n  Alice->>Bob: Hello\n  Bob-->>Alice: Hi\n";
const STATE: &str = "stateDiagram-v2\n  [*] --> Idle\n  Idle --> Busy\n  Busy --> [*]\n";
const INVALID: &str = "this is <b>not</b> a diagram & \"quoted\" </script><script>x</script>";

fn config() -> serde_json::Value {
    mermaid_config(&Settings::default().theme)
}

fn svg_of(source: &str, id: &str, config: &serde_json::Value) -> String {
    match render(source, id, config) {
        Diagram::Svg(svg) => svg,
        Diagram::Failed { error, .. } => panic!("`{source}` did not render: {error}"),
    }
}

fn captures(pattern: &str, text: &str) -> Vec<String> {
    let re = Regex::new(pattern).expect("pattern");
    re.captures_iter(text).map(|c| c[1].to_string()).collect()
}

/// Every id the SVG defines or points at, and every id its style rules select.
fn referenced_ids(svg: &str) -> Vec<String> {
    let mut found = captures(r#"\sid="([^"]+)""#, svg);
    found.extend(captures(r"url\(#([^)]+)\)", svg));
    found.extend(captures(r##"href="#([^"]+)""##, svg));
    let lists = captures(r#"aria-(?:labelledby|describedby)="([^"]*)""#, svg);
    found.extend(
        lists
            .iter()
            .flat_map(|l| l.split_whitespace().map(String::from)),
    );
    for style in captures(r"(?s)<style[^>]*>(.*?)</style>", svg) {
        for rule in style.split('}') {
            let selector = rule.split('{').next().unwrap_or_default();
            found.extend(captures(r"#([A-Za-z_][\w-]*)", selector));
        }
    }
    found
}

mod renders {
    use super::*;
    fn assert_clean_svg(source: &str) {
        let svg = svg_of(source, "alpha", &config());
        let root = Regex::new(r"^\s*<svg\b[^>]*>").expect("root");
        let tag = root.find(&svg).expect("root element is svg").as_str();
        assert!(tag.contains(r#"id="alpha""#), "root tag: {tag}");
        assert!(!svg.to_lowercase().contains("<script"));
        let namespaces = Regex::new(r#"xmlns(:\w+)?="[^"]*""#).expect("xmlns");
        assert!(!namespaces.replace_all(&svg, "").contains("http"));
    }

    #[test]
    fn a_flowchart_becomes_an_inline_svg() {
        assert_clean_svg(FLOWCHART);
    }

    #[test]
    fn a_sequence_diagram_becomes_an_inline_svg() {
        assert_clean_svg(SEQUENCE);
    }

    #[test]
    fn a_state_diagram_becomes_an_inline_svg() {
        assert_clean_svg(STATE);
    }
}

mod isolates {
    use super::*;
    #[test]
    fn two_diagrams_share_no_id_and_every_reference_carries_its_own_prefix() {
        let cfg = config();
        let one = svg_of(FLOWCHART, "alpha", &cfg);
        let two = svg_of(FLOWCHART, "beta", &cfg);
        for (svg, prefix) in [(&one, "alpha"), (&two, "beta")] {
            let ids = referenced_ids(svg);
            assert!(ids.len() > 3, "too few ids: {ids:?}");
            for id in &ids {
                assert!(id.starts_with(prefix), "`{id}` lacks prefix `{prefix}`");
            }
        }
        let first: HashSet<_> = referenced_ids(&one).into_iter().collect();
        let second: HashSet<_> = referenced_ids(&two).into_iter().collect();
        assert!(first.is_disjoint(&second));
    }

    const ACCESSIBLE: [&str; 5] = [
        "flowchart LR\n  accTitle: T\n  accDescr: D\n  A-->B\n",
        "sequenceDiagram\n  accTitle: T\n  accDescr: D\n  Alice->>Bob: Hi\n",
        "stateDiagram-v2\n  accTitle: T\n  accDescr: D\n  [*] --> Idle\n",
        "classDiagram\n  accTitle: T\n  accDescr: D\n  A <|-- B\n",
        "erDiagram\n  accTitle: T\n  accDescr: D\n  A ||--o{ B : has\n",
    ];

    #[test]
    fn an_accessible_title_and_description_still_resolve_after_scoping() {
        let cfg = config();
        for source in ACCESSIBLE {
            let one = svg_of(source, "alpha", &cfg);
            let two = svg_of(source, "beta", &cfg);
            let defined = captures(r#"\sid="([^"]+)""#, &one);
            let lists = captures(r#"aria-(?:labelledby|describedby)="([^"]*)""#, &one);
            assert!(!lists.is_empty(), "no aria reference in {one}");
            for token in lists.iter().flat_map(|list| list.split_whitespace()) {
                assert!(defined.iter().any(|d| d == token), "`{token}` dangles");
                assert!(token.starts_with("alpha"), "`{token}` lacks the prefix");
            }
            let first: HashSet<_> = referenced_ids(&one).into_iter().collect();
            let second: HashSet<_> = referenced_ids(&two).into_iter().collect();
            assert!(first.is_disjoint(&second), "{source}");
        }
    }

    #[test]
    fn a_page_link_written_in_the_source_is_left_alone() {
        let source = "flowchart LR\n  A-->B\n  click A href \"#x\"\n";
        let svg = svg_of(source, "alpha", &config());
        assert!(svg.contains("href=\"#x\""), "{svg}");
    }

    #[test]
    fn every_diagram_family_is_isolated() {
        let cfg = config();
        for source in [SEQUENCE, STATE] {
            let svg = svg_of(source, "gamma", &cfg);
            for id in referenced_ids(&svg) {
                assert!(id.starts_with("gamma"), "`{id}` lacks the prefix in {svg}");
            }
        }
    }
}

mod themes {
    use super::*;
    #[test]
    fn the_default_theme_maps_to_base_font_and_palette() {
        let theme = Settings::default().theme;
        let cfg = mermaid_config(&theme);
        assert_eq!(cfg["theme"], "base");
        assert_eq!(cfg["fontFamily"], theme.font.as_str());
        assert_eq!(cfg["flowchart"]["htmlLabels"], true);
        let l = &theme.light;
        let mapped = [
            ("primaryColor", &l.accent_soft),
            ("primaryBorderColor", &l.accent),
            ("primaryTextColor", &l.text),
            ("lineColor", &l.muted),
            ("background", &l.card),
            ("clusterBkg", &l.paper),
            ("clusterBorder", &l.line),
            ("actorBkg", &l.accent_soft),
            ("actorBorder", &l.accent),
        ];
        for (key, color) in mapped {
            assert_eq!(cfg["themeVariables"][key], color.as_str(), "{key}");
        }
    }

    #[test]
    fn a_custom_accent_reaches_the_svg_and_the_default_one_does_not() {
        let mut theme = Settings::default().theme;
        let default_accent = theme.light.accent.clone();
        theme.light.accent = "#ff0066".to_string();
        let svg = svg_of(FLOWCHART, "alpha", &mermaid_config(&theme)).to_lowercase();
        assert!(svg.contains("#ff0066"));
        assert!(!svg.contains(&default_accent));
    }
}

mod fails {
    use super::*;
    fn failure(source: &str) -> (String, String) {
        match render(source, "alpha", &config()) {
            Diagram::Failed { source, error } => (source, error),
            Diagram::Svg(_) => panic!("`{source}` should not render"),
        }
    }

    #[test]
    fn an_undrawable_block_keeps_its_escaped_source_and_the_error() {
        let (source, error) = failure(INVALID);
        assert!(!error.is_empty());
        assert!(!source.contains("</script>") && !source.contains('<') && !source.contains('>'));
        let escaped = "&lt;b&gt;not&lt;/b&gt; a diagram &amp; &quot;quoted&quot; &lt;/script&gt;";
        assert!(source.contains(escaped), "{source}");
    }

    #[test]
    fn empty_and_blank_input_fail_without_panicking() {
        for blank in ["", "   \n\t\n"] {
            let (source, error) = failure(blank);
            assert_eq!(source, blank);
            assert!(!error.is_empty());
        }
    }

    #[test]
    fn a_known_diagram_with_a_syntax_error_fails() {
        let (_, error) = failure("flowchart LR\n  A[unclosed --> \n");
        assert!(!error.is_empty());
    }
}

mod stable {
    use super::*;
    #[test]
    fn the_same_input_renders_the_same_bytes() {
        let cfg = config();
        for source in [FLOWCHART, SEQUENCE, STATE] {
            assert_eq!(svg_of(source, "alpha", &cfg), svg_of(source, "alpha", &cfg));
        }
    }

    #[test]
    fn diagram_ids_are_stable_valid_and_distinct() {
        assert_eq!(diagram_id("adr/1.md", 0), diagram_id("adr/1.md", 0));
        let valid = Regex::new(r"^[a-z][a-z0-9-]*$").expect("valid");
        let inputs = [("adr/1.md", 0), ("adr/1.md", 1), ("adr/2.md", 0)]
            .into_iter()
            .chain([("a-b.md", 0), ("a_b.md", 0), ("a.b.md", 0), ("A-B.md", 0)])
            .chain([("1.md", 0), ("", 0)]);
        let all: Vec<String> = inputs.map(|(path, n)| diagram_id(path, n)).collect();
        for id in &all {
            assert!(valid.is_match(id), "`{id}` is not a valid id");
        }
        let unique: HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), all.len(), "{all:?}");
    }
}

mod measures {
    use super::*;
    fn be(font: &[u8], at: usize, bytes: usize) -> usize {
        let field = &font[at..at + bytes];
        field.iter().fold(0, |sum, &b| sum << 8 | usize::from(b))
    }

    fn table(font: &[u8], tag: &[u8; 4]) -> usize {
        let mut record = (0..be(font, 4, 2)).map(|n| 12 + 16 * n);
        let at = record.find(|&at| &font[at..at + 4] == tag);
        be(font, at.expect("table") + 8, 4)
    }

    /// The glyph the BMP format-4 cmap subtable maps `ch` to.
    fn glyph(font: &[u8], ch: char) -> usize {
        let cmap = table(font, b"cmap");
        let sub = (0..be(font, cmap + 2, 2))
            .map(|n| cmap + 4 + 8 * n)
            .find(|&at| be(font, at, 4) == 0x0003_0001)
            .map(|at| cmap + be(font, at + 4, 4))
            .expect("format 4 subtable");
        let (segs, ends, code) = (be(font, sub + 6, 2) / 2, sub + 14, ch as usize);
        let seg = (0..segs).find(|&s| be(font, ends + 2 * s, 2) >= code);
        let field = |n: usize| ends + 2 + 2 * n * segs + 2 * seg.expect("segment");
        let (start, delta, range_at) = (be(font, field(1), 2), be(font, field(2), 2), field(3));
        let range = be(font, range_at, 2);
        let gid = if code < start || range == 0 {
            code
        } else {
            be(font, range_at + range + 2 * (code - start), 2)
        };
        (gid + delta) & 0xFFFF
    }

    /// The text's advance in pixels at `size`, summing glyph advances without kerning.
    fn advance(font: &[u8], text: &str, size: f64) -> f64 {
        let per_em = be(font, table(font, b"head") + 18, 2) as f64;
        let metrics = be(font, table(font, b"hhea") + 34, 2);
        let hmtx = table(font, b"hmtx");
        let units: usize = text
            .chars()
            .map(|ch| be(font, hmtx + 4 * glyph(font, ch).min(metrics - 1), 2))
            .sum();
        units as f64 * size / per_em
    }

    #[test]
    fn a_node_is_at_least_as_wide_as_its_label_in_the_embedded_font() {
        let label = "Supercalifragilisticexpialidocious_and_more";
        let cfg = config();
        let size = cfg["themeVariables"]["fontSize"].as_str().expect("size");
        let size: f64 = size.trim_end_matches("px").parse().expect("px size");
        let svg = svg_of(&format!("flowchart LR\n  A[\"{label}\"]\n"), "alpha", &cfg);
        let widest = captures(r#"<rect[^>]*\swidth="([\d.]+)""#, &svg)
            .iter()
            .map(|w| w.parse::<f64>().expect("width"))
            .fold(0.0, f64::max);
        let needed = advance(INTER_REGULAR, label, size);
        assert!(widest >= needed, "rect {widest} < label {needed}");
    }
}
