//! A bundle's optional settings file, `living-docs.json` at the bundle root:
//! interface language, the `manage html` output directory and the
//! page theme. The file is parsed at this boundary into typed values; every
//! key has a default, an unknown key, a wrong type or an unsafe value is
//! refused with the key's JSON path and the reason, and the tool never
//! writes the file.

use crate::store::DocStore;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fmt;
use std::io;
use std::path::{Component, Path, PathBuf};

const FILE_NAME: &str = "living-docs.json";
const SCHEMA_KEY: &str = "$schema";
const FONT: &str =
    "Inter, system-ui, -apple-system, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial, sans-serif";

/// The interface language of generated pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locale {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
}

/// Where `manage html` writes, relative to the bundle root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HtmlSettings {
    pub out: PathBuf,
}

/// The colour variables of one colour scheme, each a CSS value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Palette {
    pub sidebar: String,
    pub sidebar_text: String,
    pub paper: String,
    pub card: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub accent_soft: String,
    pub ok: String,
    pub warn: String,
    pub gone: String,
    pub line: String,
    pub side_line: String,
}

/// The font and the light and dark palettes of generated pages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Theme {
    pub font: String,
    pub light: Palette,
    pub dark: Palette,
}

/// A bundle's settings. `html` is `None` when the file has no `html` key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub locale: Locale,
    pub html: Option<HtmlSettings>,
    pub theme: Theme,
}

/// A refused settings file: the JSON path of the key and why it was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError {
    pub key: String,
    pub reason: String,
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{FILE_NAME}: `{}`: {}", self.key, self.reason)
    }
}

impl std::error::Error for SettingsError {}

impl Palette {
    fn from_values(values: [&str; 13]) -> Self {
        let [sidebar, sidebar_text, paper, card, text, muted, accent, accent_soft, ok, warn, gone, line, side_line] =
            values.map(String::from);
        Self {
            sidebar,
            sidebar_text,
            paper,
            card,
            text,
            muted,
            accent,
            accent_soft,
            ok,
            warn,
            gone,
            line,
            side_line,
        }
    }
}

#[rustfmt::skip]
const LIGHT: [&str; 13] = [
    "#0a0a0a", "#d9dde3", "#f7f7f5", "#ffffff", "#1a1a1a", "#5f6368", "#1e56d6",
    "#e6edfb", "#1d7f4e", "#a15c00", "#6b7280", "rgba(0, 0, 0, .10)", "rgba(255, 255, 255, .12)",
];

#[rustfmt::skip]
const DARK: [&str; 13] = [
    "#0a0a0a", "#d9dde3", "#111214", "#17191c", "#e8e9eb", "#9aa0a6", "#6d95ff",
    "#1c2742", "#3fb27f", "#e0a040", "#9aa0a6", "rgba(255, 255, 255, .10)", "rgba(255, 255, 255, .12)",
];

impl Default for Settings {
    fn default() -> Self {
        let theme = Theme {
            font: FONT.to_string(),
            light: Palette::from_values(LIGHT),
            dark: Palette::from_values(DARK),
        };
        Self {
            locale: Locale::En,
            html: None,
            theme,
        }
    }
}

/// Reads `<bundle>/living-docs.json` through the store. A missing file yields
/// the defaults; invalid content is refused naming the key and the reason.
pub fn load(store: &dyn DocStore, bundle: &Path) -> Result<Settings, SettingsError> {
    let text = match store.read(&bundle.join(FILE_NAME)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(error) => return Err(refusal(FILE_NAME, error)),
    };
    let Value::Object(mut user) =
        serde_json::from_str(&text).map_err(|error| refusal(FILE_NAME, error))?
    else {
        return Err(refusal(FILE_NAME, "expected a JSON object"));
    };
    if matches!(user.remove(SCHEMA_KEY), Some(value) if !value.is_string()) {
        return Err(refusal(SCHEMA_KEY, "expected a string"));
    }
    let has_html = user.contains_key("html");
    let mut merged = defaults_with_html();
    merge(&mut merged, &user, "")?;
    let mut settings: Settings =
        serde_json::from_value(Value::Object(merged)).map_err(|error| refusal(FILE_NAME, error))?;
    if !has_html {
        settings.html = None;
    }
    Ok(settings)
}

fn refusal(key: &str, reason: impl fmt::Display) -> SettingsError {
    SettingsError {
        key: key.to_string(),
        reason: reason.to_string(),
    }
}

fn defaults_with_html() -> Map<String, Value> {
    let settings = Settings {
        html: Some(HtmlSettings {
            out: PathBuf::from("html"),
        }),
        ..Settings::default()
    };
    match serde_json::to_value(settings) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

/// Overlays `user` on `base`: the defaults' own keys are the allowed keys, so
/// the key set lives in the types alone.
fn merge(
    base: &mut Map<String, Value>,
    user: &Map<String, Value>,
    path: &str,
) -> Result<(), SettingsError> {
    for (name, value) in user {
        let key = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}.{name}")
        };
        match (base.get_mut(name), value) {
            (None, _) => return Err(refusal(&key, "unknown key")),
            (Some(Value::Object(inner)), Value::Object(user_inner)) => {
                merge(inner, user_inner, &key)?
            }
            (Some(Value::Object(_)), _) => return Err(refusal(&key, "expected an object")),
            (Some(slot), Value::String(text)) => {
                check_leaf(&key, text)?;
                *slot = value.clone();
            }
            (Some(_), _) => return Err(refusal(&key, "expected a string")),
        }
    }
    Ok(())
}

fn check_leaf(key: &str, text: &str) -> Result<(), SettingsError> {
    match key {
        "locale" => serde_json::from_value::<Locale>(Value::String(text.to_string()))
            .map(drop)
            .map_err(|error| refusal(key, error)),
        "html.out" => check_contained(text).map_err(|reason| refusal(key, reason)),
        "theme.font" => check_font(text).map_err(|reason| refusal(key, reason)),
        _ => check_colour(text).map_err(|reason| refusal(key, reason)),
    }
}

/// A font is written into a stylesheet, so it must not close the declaration
/// or the style block; it may hold quotes, which the writer escapes.
fn check_font(text: &str) -> Result<(), String> {
    check_value(text, &[';', '{', '}', '<', '>', '\n', '\r'])
}

/// A colour is written into a stylesheet and into SVG attributes, so on top
/// of the font rules it must not hold a quote, a backslash or a comment
/// opener.
fn check_colour(text: &str) -> Result<(), String> {
    check_value(
        text,
        &[';', '{', '}', '<', '>', '\n', '\r', '"', '\'', '\\'],
    )?;
    if text.contains("/*") {
        return Err("must not contain \"/*\": the value is written into a stylesheet".to_string());
    }
    Ok(())
}

fn check_value(text: &str, forbidden: &[char]) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("must not be empty".to_string());
    }
    match text.chars().find(|c| forbidden.contains(c)) {
        Some(bad) => Err(format!(
            "must not contain {bad:?}: the value is written into a stylesheet"
        )),
        None => Ok(()),
    }
}

/// A contained relative path: no root, drive or backslash (a colon is
/// refused anywhere), no `..` segment, and at least one normal component so
/// the bundle root itself cannot be named.
fn check_contained(text: &str) -> Result<(), String> {
    if text.is_empty() {
        return Err("must not be empty".to_string());
    }
    if text.contains([':', '\\']) || Path::new(text).has_root() {
        return Err("must be a path relative to the bundle root".to_string());
    }
    let components = || Path::new(text).components();
    if components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("must stay inside the bundle: `..` is not allowed".to_string());
    }
    if !components().any(|c| matches!(c, Component::Normal(_))) {
        return Err("must name a directory inside the bundle, not the bundle root".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
