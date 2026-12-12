//! Parses `mod.info`, a `key=value` file with one key per line.
//!
//! Keys checked against the game's own reader (`ChooseGameInfo`, build 42.21).

use thiserror::Error;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModInfo {
    pub id: String,
    pub name: Option<String>,
    /// Every `description=` line, with `<LINE>` turned into a line break.
    pub description: Option<String>,
    pub author: Option<String>,
    pub mod_version: Option<String>,
    pub url: Option<String>,
    /// First `poster=` line; a mod may list several.
    pub poster: Option<String>,
    pub require: Vec<String>,
    pub incompatible: Vec<String>,
    pub load_after: Vec<String>,
    pub load_before: Vec<String>,
    pub version_min: Option<String>,
    pub version_max: Option<String>,
    /// The mod's Java code, which ZombieBuddy loads.
    pub java_jar_file: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ModInfoError {
    #[error("mod.info has no id")]
    MissingId,
}

pub fn parse_mod_info(text: &str) -> Result<ModInfo, ModInfoError> {
    let mut info = ModInfo::default();
    let lines = text.trim_start_matches('\u{feff}').lines();
    for (key, value) in lines.filter_map(|line| line.split_once('=')) {
        apply(&mut info, key.trim(), value.trim());
    }
    info.description = info.description.as_deref().and_then(line_breaks);
    if info.id.is_empty() {
        return Err(ModInfoError::MissingId);
    }
    Ok(info)
}

fn apply(info: &mut ModInfo, key: &str, value: &str) {
    match key {
        "id" => info.id = value.into(),
        "name" => set(&mut info.name, value),
        "description" => add_description_line(&mut info.description, value),
        "author" => set(&mut info.author, value),
        "modversion" => set(&mut info.mod_version, value),
        "url" => set(&mut info.url, value),
        "poster" if info.poster.is_none() => set(&mut info.poster, value),
        "require" => info.require = id_list(value),
        "incompatible" => info.incompatible = id_list(value),
        "loadModAfter" => info.load_after = id_list(value),
        "loadModBefore" => info.load_before = id_list(value),
        "versionMin" => set(&mut info.version_min, value),
        "versionMax" => set(&mut info.version_max, value),
        "javaJarFile" => set(&mut info.java_jar_file, value),
        _ => {}
    }
}

fn set(field: &mut Option<String>, value: &str) {
    *field = Some(value.to_string()).filter(|v| !v.is_empty());
}

/// The line break of the game's rich text (`ISRichTextPanel`), the only tag
/// seen in Workshop `mod.info` descriptions; the others stay as written.
const LINE_TAG: &str = "<LINE>";

/// The game (`ChooseGameInfo`, build 42) glues `description=` lines with
/// nothing between them and breaks only at `<LINE>`. Mods that write one line
/// per row read right with a break between lines, so one is added unless the
/// text already ends in a tag.
fn add_description_line(description: &mut Option<String>, line: &str) {
    let text = description.get_or_insert_with(String::new);
    if !text.is_empty() && !text.ends_with(LINE_TAG) {
        text.push('\n');
    }
    text.push_str(line);
}

/// `raw` with each `<LINE>` as a line break, without the spaces around it
/// that the game doesn't show; `None` when nothing is left.
fn line_breaks(raw: &str) -> Option<String> {
    let parts: Vec<&str> = raw
        .split(LINE_TAG)
        .map(|part| part.trim_matches(' '))
        .collect();
    let text = parts.join("\n");
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Comma-separated ids. Build 42 mods often write `\ModId`; the backslash
/// is not part of the id.
fn id_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|id| id.trim().trim_start_matches('\\').trim())
        .filter(|id| !id.is_empty())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_known_key() {
        let text = "\u{feff}name=Test Mod A\nid=TestModA\nauthor=Tester\nmodversion=1.2\n\
            url=https://example.com\nposter=poster.png\nposter=poster2.png\n\
            require=\\TestLib, \\TestCore\nincompatible=TestBad\nloadModAfter=TestLib\n\
            loadModBefore=TestLast\nversionMin=42.0.0\nversionMax=42.99.0\n\
            javaJarFile=media/java/client/Test.jar\ndescription=Fake mod = for tests\npack=ignored\n";
        let info = parse_mod_info(text).expect("valid mod.info");
        assert_eq!(info.id, "TestModA");
        assert_eq!(info.name.as_deref(), Some("Test Mod A"));
        assert_eq!(info.poster.as_deref(), Some("poster.png"));
        assert_eq!(info.require, ["TestLib", "TestCore"]);
        assert_eq!(info.incompatible, ["TestBad"]);
        assert_eq!(info.load_after, ["TestLib"]);
        assert_eq!(info.load_before, ["TestLast"]);
        assert_eq!(info.version_min.as_deref(), Some("42.0.0"));
        assert_eq!(
            info.java_jar_file.as_deref(),
            Some("media/java/client/Test.jar")
        );
        assert_eq!(info.description.as_deref(), Some("Fake mod = for tests"));
    }

    fn description(text: &str) -> Option<String> {
        parse_mod_info(&format!("id=TestDesc\n{text}"))
            .expect("valid mod.info")
            .description
    }

    #[test]
    fn each_description_line_is_a_line() {
        let text = "description=A fake mod for tests.\ndescription=\n\
            description=Features:\ndescription=- One fake thing\n";
        assert_eq!(
            description(text).as_deref(),
            Some("A fake mod for tests.\n\nFeatures:\n- One fake thing")
        );
    }

    #[test]
    fn line_tags_break_lines_as_in_the_game() {
        let text = "description=Adds fake outfits. <LINE> <LINE>\r\n\
            description=Not with Test Lite. <LINE><LINE>\r\ndescription=\r\n\
            description=Safe mid game <LINE> Really.\r\n";
        assert_eq!(
            description(text).as_deref(),
            Some("Adds fake outfits.\n\nNot with Test Lite.\n\nSafe mid game\nReally.")
        );
    }

    #[test]
    fn a_line_tag_is_a_space_in_the_summary() {
        let text = description("description=Adds fake<LINE>outfits for tests. Safe.\n");
        assert_eq!(
            text.as_deref()
                .and_then(|text| oxisort_core::summarize(
                    text,
                    oxisort_core::DescriptionMarkup::Plain
                ))
                .as_deref(),
            Some("Adds fake outfits for tests.")
        );
    }

    #[test]
    fn blank_description_lines_are_no_description() {
        assert_eq!(description("description=\ndescription= <LINE> \n"), None);
    }

    #[test]
    fn handles_crlf_and_blank_values() {
        let info = parse_mod_info("id=TestB\r\nname=\r\nrequire=,\r\n").expect("valid");
        assert_eq!(info.id, "TestB");
        assert_eq!(info.name, None);
        assert!(info.require.is_empty());
    }

    #[test]
    fn missing_id_is_an_error() {
        assert_eq!(parse_mod_info("name=No Id\n"), Err(ModInfoError::MissingId));
    }
}
