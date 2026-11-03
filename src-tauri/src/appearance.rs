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
    /// Rust on warm iron, after the app's name.
    Oxide,
    /// The user's own accent, kept in [`Appearance::custom_accent`].
    Custom,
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

/// How much the whole window is zoomed, images and borders included.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum UiScale {
    P80,
    P90,
    #[default]
    P100,
    P110,
    P125,
    P150,
}

/// How tight paddings, gaps and row heights are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
    Spacious,
}

/// How round cards, buttons and fields are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Corners {
    Sharp,
    #[default]
    Rounded,
    Round,
}

/// How visible the game's artwork behind the app is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum BackdropStrength {
    #[default]
    Subtle,
    Medium,
    Strong,
}

/// The user's look-and-feel choices; the defaults are how the app always looked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct Appearance {
    pub theme_mode: ThemeMode,
    pub color_theme: ColorTheme,
    /// The accent of the `custom` color theme, as `#rrggbb`.
    pub custom_accent: String,
    pub font_family: FontFamily,
    pub font_size: FontSize,
    pub ui_scale: UiScale,
    pub density: Density,
    pub corners: Corners,
    /// Show the open game's artwork, faded, behind the app.
    pub game_backdrop: bool,
    pub backdrop_strength: BackdropStrength,
    /// Turn off transitions and animations.
    pub reduce_motion: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::default(),
            color_theme: ColorTheme::default(),
            custom_accent: "#d97706".to_string(),
            font_family: FontFamily::default(),
            font_size: FontSize::default(),
            ui_scale: UiScale::default(),
            density: Density::default(),
            corners: Corners::default(),
            game_backdrop: false,
            backdrop_strength: BackdropStrength::default(),
            reduce_motion: false,
        }
    }
}

impl Appearance {
    /// Whether the custom accent is a `#rrggbb` color the UI can use.
    pub fn has_valid_accent(&self) -> bool {
        let hex = self.custom_accent.strip_prefix('#').unwrap_or_default();
        hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_six_digit_hex_accents_are_valid() {
        let with = |accent: &str| Appearance {
            custom_accent: accent.into(),
            ..Appearance::default()
        };
        assert!(Appearance::default().has_valid_accent());
        assert!(with("#A1b2C3").has_valid_accent());
        for bad in [
            "a1b2c3",
            "#a1b2c",
            "#a1b2c3d",
            "#ggg000",
            "red; background: url(x)",
        ] {
            assert!(!with(bad).has_valid_accent(), "{bad}");
        }
    }
}
