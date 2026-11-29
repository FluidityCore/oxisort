//! Parses a mod's `info.json`.

use serde::Deserialize;

use crate::dependency::{FactorioDependency, parse_dependency};

/// The fields of `info.json` Oxisort uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModInfo {
    pub name: String,
    pub version: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub homepage: Option<String>,
    /// The game's major.minor the mod is made for, e.g. `2.0`.
    pub factorio_version: Option<String>,
    pub dependencies: Vec<FactorioDependency>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum InfoError {
    #[error("invalid info.json: {0}")]
    Json(String),
    #[error("info.json has an empty name")]
    EmptyName,
}

#[derive(Deserialize)]
struct RawInfo {
    name: String,
    version: String,
    title: Option<String>,
    author: Option<String>,
    description: Option<String>,
    homepage: Option<String>,
    factorio_version: Option<String>,
    dependencies: Option<Vec<String>>,
}

/// Mods that list no dependencies depend on `base`.
const DEFAULT_DEPENDENCY: &str = "base";

pub fn parse_info(text: &str) -> Result<ModInfo, InfoError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let raw: RawInfo = serde_json::from_str(text).map_err(|e| InfoError::Json(e.to_string()))?;
    if raw.name.trim().is_empty() {
        return Err(InfoError::EmptyName);
    }
    let listed = raw
        .dependencies
        .unwrap_or_else(|| vec![DEFAULT_DEPENDENCY.to_string()]);
    // An entry Oxisort can't read is skipped rather than guessed at.
    let dependencies = listed
        .iter()
        .filter_map(|entry| parse_dependency(entry))
        .collect();
    Ok(ModInfo {
        name: raw.name,
        version: raw.version,
        title: non_empty(raw.title),
        author: non_empty(raw.author),
        description: non_empty(raw.description),
        homepage: non_empty(raw.homepage),
        factorio_version: non_empty(raw.factorio_version),
        dependencies,
    })
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dependency::DependencyKind;

    #[test]
    fn reads_the_fields_oxisort_uses() {
        let info = parse_info(
            r#"{"name":"test-mod-a","version":"1.2.3","title":"Test Mod A","author":"Tester",
                "factorio_version":"2.0","dependencies":["base >= 2.0","? test-mod-b"]}"#,
        )
        .expect("valid info.json");
        assert_eq!(info.name, "test-mod-a");
        assert_eq!(info.version, "1.2.3");
        assert_eq!(info.title.as_deref(), Some("Test Mod A"));
        assert_eq!(info.author.as_deref(), Some("Tester"));
        assert_eq!(info.factorio_version.as_deref(), Some("2.0"));
        let names: Vec<&str> = info.dependencies.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["base", "test-mod-b"]);
        assert_eq!(info.dependencies[1].kind, DependencyKind::Optional);
    }

    #[test]
    fn no_dependencies_means_base() {
        let info = parse_info(r#"{"name":"test-mod-a","version":"0.1.0"}"#).expect("valid");
        assert_eq!(info.dependencies.len(), 1);
        assert_eq!(info.dependencies[0].name, "base");
        assert_eq!(info.dependencies[0].kind, DependencyKind::Required);
    }

    #[test]
    fn an_empty_list_has_no_dependencies() {
        let info =
            parse_info(r#"{"name":"base","version":"2.0.0","dependencies":[]}"#).expect("valid");
        assert!(info.dependencies.is_empty());
    }

    #[test]
    fn accepts_a_byte_order_mark() {
        assert!(parse_info("\u{feff}{\"name\":\"a\",\"version\":\"1.0.0\"}").is_ok());
    }

    #[test]
    fn reads_the_space_age_dependencies_of_2_1() {
        let info = parse_info(
            r#"{"name":"space-age","version":"2.1.25","dependencies":["base >= 2.1.0",
                "elevated-rails >= 2.1.0","+ quality >= 2.1.0","recycler >= 2.1.0"]}"#,
        )
        .expect("valid info.json");
        let deps: Vec<(&str, DependencyKind)> = info
            .dependencies
            .iter()
            .map(|d| (d.name.as_str(), d.kind))
            .collect();
        assert_eq!(
            deps,
            [
                ("base", DependencyKind::Required),
                ("elevated-rails", DependencyKind::Required),
                ("quality", DependencyKind::Optional),
                ("recycler", DependencyKind::Required),
            ]
        );
    }

    #[test]
    fn skips_dependencies_it_cannot_read() {
        let info = parse_info(
            r#"{"name":"a","version":"1.0.0","dependencies":["! ","* test-x","test-mod-b"]}"#,
        )
        .expect("valid info.json");
        let names: Vec<&str> = info.dependencies.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["test-mod-b"]);
    }

    #[test]
    fn rejects_broken_files() {
        assert!(matches!(parse_info("{not json"), Err(InfoError::Json(_))));
        assert!(matches!(
            parse_info(r#"{"version":"1.0.0"}"#),
            Err(InfoError::Json(_))
        ));
        assert_eq!(
            parse_info(r#"{"name":" ","version":"1.0.0"}"#),
            Err(InfoError::EmptyName)
        );
    }
}
