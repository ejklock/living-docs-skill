//! The colour variables of one colour scheme and the built-in light and dark
//! palettes.

use serde::{Deserialize, Serialize};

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

#[rustfmt::skip]
const LIGHT: [&str; 13] = [
    "#f1f1ef", "#1a1a1a", "#f7f7f5", "#ffffff", "#1a1a1a", "#5f6368", "#1e56d6",
    "#e6edfb", "#1d7f4e", "#a15c00", "#6b7280", "rgba(0, 0, 0, .10)", "rgba(0, 0, 0, .08)",
];

#[rustfmt::skip]
const DARK: [&str; 13] = [
    "#0a0a0a", "#d9dde3", "#111214", "#17191c", "#e8e9eb", "#9aa0a6", "#6d95ff",
    "#1c2742", "#3fb27f", "#e0a040", "#9aa0a6", "rgba(255, 255, 255, .10)", "rgba(255, 255, 255, .12)",
];

impl Palette {
    /// The built-in light palette.
    pub fn light() -> Self {
        Self::from_values(LIGHT)
    }

    /// The built-in dark palette.
    pub fn dark() -> Self {
        Self::from_values(DARK)
    }

    /// Every colour variable as its name (the key in the settings file and
    /// the CSS custom property) and its value, in declaration order.
    pub fn entries(&self) -> [(&'static str, &str); 13] {
        [
            ("sidebar", &self.sidebar),
            ("sidebar-text", &self.sidebar_text),
            ("paper", &self.paper),
            ("card", &self.card),
            ("text", &self.text),
            ("muted", &self.muted),
            ("accent", &self.accent),
            ("accent-soft", &self.accent_soft),
            ("ok", &self.ok),
            ("warn", &self.warn),
            ("gone", &self.gone),
            ("line", &self.line),
            ("side-line", &self.side_line),
        ]
    }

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
