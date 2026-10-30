//! How the app looks: light or dark, accent colors, font and font size. Saved
//! in the app-wide settings; the UI turns each choice into CSS.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    /// Follows the operating system's color scheme.
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    /// The neutral palette the app ships with.
    #[default]
    Default,
    Blue,
    Green,
    Rose,
    Amber,
    Violet,
    Teal,
    Orange,
    /// Cool grey surfaces tinted blue.
    Slate,
    /// An arctic, bluish palette.
    Nord,
    /// Maximum text contrast, for low vision.
    Contrast,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum FontFamily {
    /// The font the app ships with.
    #[default]
    Default,
    /// The operating system's interface font.
    System,
    Serif,
    Mono,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum FontSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

/// The user's look-and-feel choices; the defaults are how the app always looked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct Appearance {
    pub theme_mode: ThemeMode,
    pub color_theme: ColorTheme,
    pub font_family: FontFamily,
    pub font_size: FontSize,
}
