//! Pure Workshop selection and per-instance export persistence.
use std::collections::{HashMap, HashSet};
use std::path::Path;

use oxisort_core::Mod;
use serde::{Deserialize, Serialize};

use crate::commands::unsubscribe::{WORKSHOP_ID_KEY, WORKSHOP_SOURCE};
use crate::error::CommandError;
use crate::{settings, steam_helper};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    FriendsOnly,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct CollectionDetails {
    pub title: String,
    pub description: String,
    pub visibility: Visibility,
    pub collection_id: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct Selection {
    pub items: Vec<String>,
    /// Display names, including unavailable ids, in their active order.
    pub excluded: Vec<String>,
}

/// Uses the same first scanned copy as other mod actions; local copies stay excluded.
pub fn select(mods: &[Mod], active: &[String]) -> Selection {
    let mut indexed = HashMap::new();
    for found in mods {
        indexed.entry(found.id.id.as_str()).or_insert(found);
    }
    let mut seen = HashSet::new();
    let mut selection = Selection {
        items: vec![],
        excluded: vec![],
    };
    for id in active {
        let found = indexed.get(id.as_str());
        let item = found
            .filter(|found| found.source == WORKSHOP_SOURCE)
            .and_then(|found| found.extra.get(WORKSHOP_ID_KEY))
            .and_then(|id| id.as_str())
            .filter(|id| valid_id(id));
        if let Some(item) = item {
            if seen.insert(item) {
                selection.items.push(item.to_string());
            }
        } else {
            selection
                .excluded
                .push(found.map_or(id.as_str(), |found| &found.name).to_string());
        }
    }
    selection
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| b.is_ascii_digit())
        && id.parse::<u64>().is_ok_and(|id| id > 0)
}

pub fn saved(base: &Path, instance: &str) -> Option<CollectionDetails> {
    settings::read_json(&base.join(instance).join("workshop-collection.json"))
}

fn payload(details: &CollectionDetails, items: &[String]) -> Result<String, CommandError> {
    if details.title.trim().is_empty()
        || details.title.len() > 128
        || details.description.len() > 8000
        || details.title.contains('\0')
        || details.description.contains('\0')
        || items.is_empty()
        || details
            .collection_id
            .as_deref()
            .is_some_and(|id| !valid_id(id))
    {
        return Err(CommandError::Unavailable(
            "Invalid collection details or no Workshop mods".into(),
        ));
    }
    let visibility = match details.visibility {
        Visibility::Public => 0,
        Visibility::FriendsOnly => 1,
        Visibility::Private => 2,
    };
    serde_json::to_string(&serde_json::json!({
        "title": details.title.trim(), "description": details.description,
        "visibility": visibility, "collection_id": details.collection_id, "items": items,
    }))
    .map_err(|e| CommandError::Internal(e.to_string()))
}

pub async fn export(
    base: &Path,
    instance: &str,
    app: u32,
    mut details: CollectionDetails,
    selection: Selection,
) -> Result<steam_helper::CollectionOutcome, CommandError> {
    let result = steam_helper::export_collection(app, payload(&details, &selection.items)?).await?;
    if !valid_id(&result.collection_id) {
        return Err(CommandError::Internal(
            "Steam returned an invalid collection id".into(),
        ));
    }
    details.collection_id = Some(result.collection_id.clone());
    // Retain the id even after a partial failure so the user can retry updating it.
    settings::write_json(
        &base.join(instance).join("workshop-collection.json"),
        &details,
    )?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxisort_core::{GameId, ModId};

    fn found(id: &str, source: &str, item: &str) -> Mod {
        serde_json::from_value(serde_json::json!({
            "id": ModId { game: GameId::new("example"), id: id.into() }, "name": format!("Name {id}"),
            "version": null, "authors": [], "path": "mods", "source": source,
            "supported_versions": [], "requires": [], "load_after": [], "load_before": [],
            "incompatible_with": [], "extra": {"workshop_id": item}
        })).unwrap()
    }

    #[test]
    fn selects_workshop_once_in_active_order_and_names_every_exclusion() {
        let mods = vec![
            found("a", "workshop", "11"),
            found("b", "workshop", "22"),
            found("local", "local", "33"),
            found("official", "official", "44"),
            found("github", "github", "55"),
            found("invalid", "workshop", "0"),
        ];
        let active = [
            "b", "local", "a", "b", "official", "github", "missing", "invalid",
        ]
        .map(String::from);
        let selection = select(&mods, &active);
        assert_eq!(selection.items, ["22", "11"]);
        assert_eq!(
            selection.excluded,
            [
                "Name local",
                "Name official",
                "Name github",
                "missing",
                "Name invalid"
            ]
        );
        assert!(select(&mods, &[]).items.is_empty());
    }

    #[test]
    fn serializes_metadata_as_json_with_numeric_visibility() {
        let details = CollectionDetails {
            title: " Título \"uno\" ".into(),
            description: "line\nline".into(),
            visibility: Visibility::Private,
            collection_id: Some("33".into()),
        };
        let json: serde_json::Value =
            serde_json::from_str(&payload(&details, &["22".into(), "11".into()]).unwrap()).unwrap();
        assert_eq!(json["items"], serde_json::json!(["22", "11"]));
        assert_eq!(json["visibility"], 2);
        assert_eq!(json["title"], "Título \"uno\"");
        assert!(payload(&details, &[]).is_err());
    }

    #[test]
    fn invalid_items_are_excluded_and_duplicate_items_use_the_first_active_position() {
        let mods = vec![
            found("a", "workshop", "11"),
            found("alias", "workshop", "11"),
            found("overflow", "workshop", "18446744073709551616"),
            found("url", "workshop", "https://example.com"),
            found("first", "local", "22"),
            found("first", "workshop", "22"),
        ];
        let active = ["alias", "overflow", "a", "url", "first"].map(String::from);
        let selection = select(&mods, &active);
        assert_eq!(selection.items, ["11"]);
        assert_eq!(
            selection.excluded,
            ["Name overflow", "Name url", "Name first"]
        );
    }

    #[test]
    fn saved_collections_are_scoped_to_the_instance() {
        let base =
            std::env::temp_dir().join(format!("oxisort-collection-saved-{}", std::process::id()));
        let details = CollectionDetails {
            title: "Title".into(),
            description: "Description".into(),
            visibility: Visibility::Private,
            collection_id: Some("33".into()),
        };
        settings::write_json(&base.join("example@one/workshop-collection.json"), &details).unwrap();
        assert_eq!(
            saved(&base, "example@one")
                .unwrap()
                .collection_id
                .as_deref(),
            Some("33")
        );
        assert!(saved(&base, "example@two").is_none());
        std::fs::remove_dir_all(base).unwrap();
    }
}
