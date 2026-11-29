use super::*;
use crate::test_support::MapStore;
use std::collections::BTreeSet;

fn load_text(text: &str) -> Result<Settings, SettingsError> {
    let (store, _) = MapStore::seeded(&[("docs/living-docs.json", text)]);
    load(&store, Path::new("docs"))
}

fn refused(text: &str) -> SettingsError {
    load_text(text).expect_err("the content must be refused")
}

#[test]
fn defaults_when_the_file_is_missing() {
    let (store, _) = MapStore::seeded(&[]);
    let settings = load(&store, Path::new("docs")).unwrap();
    assert_eq!(settings, Settings::default());
    assert_eq!(settings.locale, Locale::En);
    assert_eq!(settings.html, None);
    let expected = serde_json::json!({
        "font": "Inter, system-ui, -apple-system, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial, sans-serif",
        "light": {
            "sidebar": "#f1f1ef", "sidebar-text": "#1a1a1a", "paper": "#f7f7f5",
            "card": "#ffffff", "text": "#1a1a1a", "muted": "#5f6368", "accent": "#1e56d6",
            "accent-soft": "#e6edfb", "ok": "#1d7f4e", "warn": "#a15c00", "gone": "#6b7280",
            "line": "rgba(0, 0, 0, .10)", "side-line": "rgba(0, 0, 0, .08)"
        },
        "dark": {
            "sidebar": "#0a0a0a", "sidebar-text": "#d9dde3", "paper": "#111214",
            "card": "#17191c", "text": "#e8e9eb", "muted": "#9aa0a6", "accent": "#6d95ff",
            "accent-soft": "#1c2742", "ok": "#3fb27f", "warn": "#e0a040", "gone": "#9aa0a6",
            "line": "rgba(255, 255, 255, .10)", "side-line": "rgba(255, 255, 255, .12)"
        }
    });
    assert_eq!(serde_json::to_value(&settings.theme).unwrap(), expected);
}

struct FailingStore;

impl DocStore for FailingStore {
    fn list(&self, _root: &Path) -> io::Result<Vec<PathBuf>> {
        Ok(Vec::new())
    }
    fn read(&self, _path: &Path) -> io::Result<String> {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "disk unreadable",
        ))
    }
    fn write(&self, _path: &Path, _contents: &str) -> io::Result<()> {
        Ok(())
    }
    fn rename(&self, _from: &Path, _to: &Path) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn defaults_are_not_assumed_when_the_read_fails() {
    let error = load(&FailingStore, Path::new("docs")).unwrap_err();
    assert_eq!(error.key, "living-docs.json");
    assert!(error.reason.contains("disk unreadable"));
}

#[test]
fn defaults_for_an_empty_object() {
    assert_eq!(load_text("{}").unwrap(), Settings::default());
}

#[test]
fn defaults_html_out_when_html_is_empty() {
    let settings = load_text(r#"{"html":{}}"#).unwrap();
    assert_eq!(
        settings.html,
        Some(HtmlSettings {
            out: PathBuf::from("html")
        })
    );
}

#[test]
fn defaults_accept_the_locale_and_the_schema_key() {
    let settings = load_text(r#"{"$schema":"x","locale":"pt-BR"}"#).unwrap();
    assert_eq!(settings.locale, Locale::PtBr);
}

#[test]
fn defaults_change_only_the_named_colour() {
    let settings = load_text(r##"{"theme":{"light":{"accent":"#ff0000"}}}"##).unwrap();
    let mut expected = Settings::default();
    expected.theme.light.accent = "#ff0000".to_string();
    assert_eq!(settings, expected);
}

#[test]
fn defaults_accept_contained_output_paths() {
    for out in ["site", "out/html", "./html"] {
        let settings = load_text(&format!(r#"{{"html":{{"out":"{out}"}}}}"#)).unwrap();
        assert_eq!(settings.html.unwrap().out, PathBuf::from(out));
    }
}

#[test]
fn refuses_unknown_keys_with_their_path() {
    assert_eq!(refused(r#"{"colour":1}"#).key, "colour");
    let error = refused(r##"{"theme":{"light":{"acent":"#fff"}}}"##);
    assert_eq!(error.key, "theme.light.acent");
    assert!(error.to_string().contains("theme.light.acent"));
}

#[test]
fn refuses_wrong_types_and_locales() {
    assert_eq!(refused(r#"{"locale":3}"#).key, "locale");
    let error = refused(r#"{"locale":"fr"}"#);
    assert_eq!(error.key, "locale");
    assert!(error.reason.contains("fr"));
    assert_eq!(refused(r#"{"html":"x"}"#).key, "html");
}

#[test]
fn refuses_malformed_json() {
    assert!(!refused("{").reason.is_empty());
    assert!(!refused("[]").reason.is_empty());
}

#[test]
fn refuses_output_paths_outside_the_bundle() {
    for out in ["/tmp/x", "../x", "html/../../x", "", "C:\\x"] {
        let error = refused(&format!(
            r#"{{"html":{{"out":{}}}}}"#,
            serde_json::json!(out)
        ));
        assert_eq!(error.key, "html.out", "{out}");
    }
}

#[test]
fn refuses_values_that_break_out_of_a_declaration() {
    let broken = [
        "red;x", "a{", "a}", "<b", "b>", "a\nb", "", "a(b", "c)", ")(",
    ];
    for bad in broken {
        let colour = serde_json::json!({"theme": {"dark": {"text": bad}}}).to_string();
        assert_eq!(refused(&colour).key, "theme.dark.text", "{bad:?}");
        let font = serde_json::json!({"theme": {"font": bad}}).to_string();
        assert_eq!(refused(&font).key, "theme.font", "{bad:?}");
    }
}

const REFUSED_COLOURS: [&str; 12] = [
    "red;x", "a{", "a}", "<b", "b>", "a\nb", "", "  ", "a\"b", "a'b", "a\\b", "a/*b",
];
const ACCEPTED_COLOURS: [&str; 4] = ["rgba(0, 0, 0, .10)", "#1e56d6", "a/b", "f((x))"];
#[rustfmt::skip]
const REFUSED_PATHS: [&str; 14] = [
    "/tmp/x", "../x", "html/../../x", "", "C:\\x", "C:x", ".", "./", "./.", "a/..", "..", "a\\b",
    "./..", "/",
];
const ACCEPTED_PATHS: [&str; 7] = [
    "site", "out/html", "./html", "a/./b", "..hidden", "a..b/c", "html/",
];

#[test]
fn refuses_colours_that_could_break_an_attribute_or_a_stylesheet() {
    for bad in REFUSED_COLOURS {
        let body = format!(
            r#"{{"theme":{{"light":{{"accent":{}}}}}}}"#,
            serde_json::json!(bad)
        );
        assert_eq!(refused(&body).key, "theme.light.accent", "{bad:?}");
    }
    for good in ACCEPTED_COLOURS {
        let body = format!(
            r#"{{"theme":{{"light":{{"accent":{}}}}}}}"#,
            serde_json::json!(good)
        );
        assert!(load_text(&body).is_ok(), "{good:?}");
    }
}

#[test]
fn refuses_output_paths_without_a_normal_component() {
    for out in [".", "./", "./."] {
        let error = refused(&format!(r#"{{"html":{{"out":"{out}"}}}}"#));
        assert_eq!(error.key, "html.out", "{out}");
    }
}

#[test]
fn refuses_a_schema_key_that_is_not_a_string() {
    assert_eq!(refused(r#"{"$schema":3}"#).key, "$schema");
}

#[test]
fn refuses_nothing_in_the_default_font() {
    let font = Settings::default().theme.font;
    let body = format!(r#"{{"theme":{{"font":{}}}}}"#, serde_json::json!(font));
    assert_eq!(load_text(&body).unwrap().theme.font, font);
}

fn schema_value() -> Value {
    serde_json::from_str(include_str!("../../../schema/living-docs.schema.json")).unwrap()
}

fn schema_rule_accepts(rule: &Value, input: &str) -> bool {
    let matches = |pattern: &Value| {
        let pattern = pattern.as_str().expect("a pattern is a string");
        regex::Regex::new(pattern)
            .expect("the pattern compiles")
            .is_match(input)
    };
    let required = rule.get("pattern").is_none_or(matches);
    let forbidden = rule.get("not").is_some_and(|not| matches(&not["pattern"]));
    required && !forbidden
}

#[test]
fn schema_patterns_agree_with_the_rust_rules() {
    let schema = schema_value();
    let out = &schema["properties"]["html"]["properties"]["out"];
    for input in REFUSED_PATHS.into_iter().chain(ACCEPTED_PATHS) {
        let rust = check_contained(input).is_ok();
        assert_eq!(schema_rule_accepts(out, input), rust, "html.out {input:?}");
    }
    let colour = &schema["$defs"]["cssColour"];
    for input in REFUSED_COLOURS.into_iter().chain(ACCEPTED_COLOURS) {
        let rust = check_colour(input).is_ok();
        assert_eq!(schema_rule_accepts(colour, input), rust, "colour {input:?}");
    }
    let font = &schema["$defs"]["cssFont"];
    let default_font = Settings::default().theme.font;
    let fonts = REFUSED_COLOURS
        .into_iter()
        .chain(ACCEPTED_COLOURS)
        .chain([default_font.as_str()]);
    for input in fonts {
        assert_eq!(
            schema_rule_accepts(font, input),
            check_font(input).is_ok(),
            "font {input:?}"
        );
    }
}

#[test]
fn schema_id_is_the_raw_published_location() {
    assert_eq!(
        schema_value()["$id"],
        "https://raw.githubusercontent.com/ejklock/living-docs-skill/main/schema/living-docs.schema.json"
    );
}

fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}.{name}")
    }
}

fn schema_keys(schema: &Value, node: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    let node = match node.get("$ref").and_then(Value::as_str) {
        Some(reference) => &schema["$defs"][reference.trim_start_matches("#/$defs/")],
        None => node,
    };
    if node.get("type") == Some(&Value::from("object")) {
        assert_eq!(node["additionalProperties"], Value::Bool(false), "{prefix}");
    }
    for (name, child) in node["properties"].as_object().into_iter().flatten() {
        let path = join(prefix, name);
        out.insert(path.clone());
        schema_keys(schema, child, &path, out);
    }
}

fn value_keys(node: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    for (name, child) in node.as_object().into_iter().flatten() {
        let path = join(prefix, name);
        out.insert(path.clone());
        value_keys(child, &path, out);
    }
}

#[test]
fn schema_names_exactly_the_settings_keys() {
    let schema = schema_value();
    let mut declared = BTreeSet::new();
    schema_keys(&schema, &schema, "", &mut declared);
    declared.remove(SCHEMA_KEY);
    let settings = Settings {
        html: Some(HtmlSettings {
            out: PathBuf::from("html"),
        }),
        ..Settings::default()
    };
    let mut actual = BTreeSet::new();
    value_keys(&serde_json::to_value(settings).unwrap(), "", &mut actual);
    assert_eq!(declared, actual);
}
