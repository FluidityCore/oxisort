//! Reads RimSort's Steam Workshop Database (CC0):
//! https://github.com/RimSort/Steam-Workshop-Database
//!
//! Format: `{ "version": …, "database": { "<published file id>": { "packageId":
//! "…", "name": "…", "steamName": "…", "dependencies": { "<published file id>":
//! [name, url] }, "tags": [{ "tag": "Translation", … }] } } }`. The file is
//! ~50 MB, so it is read straight into small borrowed structs.
//!
//! Adapted from RimSort app/controllers/metadata_db_controller.py (GPL-3.0).

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use oxisort_core::CatalogMod;
use serde::Deserialize;
use serde::de::{Deserializer, IgnoredAny, MapAccess, Visitor};

pub const STEAM_DB_URL: &str =
    "https://raw.githubusercontent.com/RimSort/Steam-Workshop-Database/main/steamDB.json";

const TRANSLATION_TAG: &str = "translation";
const UTF8_BOM: &[u8] = &[0xef, 0xbb, 0xbf];

#[derive(Deserialize)]
struct Root<'a> {
    #[serde(borrow)]
    database: Entries<'a>,
}

#[derive(Deserialize)]
struct Entry<'a> {
    #[serde(rename = "packageId", borrow, default)]
    package_id: Option<Cow<'a, str>>,
    /// The mod's own name, from its About.xml; not every entry has one.
    #[serde(borrow, default)]
    name: Option<Cow<'a, str>>,
    /// The Workshop title, used when the entry has no `name`.
    #[serde(rename = "steamName", borrow, default)]
    steam_name: Option<Cow<'a, str>>,
    #[serde(default)]
    dependencies: Option<Keys>,
    #[serde(borrow, default)]
    tags: Option<Vec<Tag<'a>>>,
    #[serde(borrow, default)]
    blacklist: Option<Blacklist<'a>>,
}

/// RimSort's mark for mods the community advises against downloading.
#[derive(Deserialize)]
struct Blacklist<'a> {
    #[serde(default)]
    value: bool,
    #[serde(borrow, default)]
    comment: Option<Cow<'a, str>>,
}

#[derive(Deserialize)]
struct Tag<'a> {
    #[serde(borrow, default)]
    tag: Option<Cow<'a, str>>,
}

/// The entries of `database`, in file order.
struct Entries<'a>(Vec<(Cow<'a, str>, Entry<'a>)>);

impl<'de: 'a, 'a> Deserialize<'de> for Entries<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct EntriesVisitor<'a>(PhantomData<&'a ()>);

        impl<'de: 'a, 'a> Visitor<'de> for EntriesVisitor<'a> {
            type Value = Entries<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a map of published file ids to entries")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::with_capacity(map.size_hint().unwrap_or(0));
                while let Some(pair) = map.next_entry::<Cow<'a, str>, Entry<'a>>()? {
                    entries.push(pair);
                }
                Ok(Entries(entries))
            }
        }

        deserializer.deserialize_map(EntriesVisitor(PhantomData))
    }
}

/// The keys of a JSON object, ignoring its values.
struct Keys(Vec<String>);

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeysVisitor;

        impl<'de> Visitor<'de> for KeysVisitor {
            type Value = Keys;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a map keyed by published file id")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut keys = Vec::with_capacity(map.size_hint().unwrap_or(0));
                while let Some((key, IgnoredAny)) = map.next_entry::<String, IgnoredAny>()? {
                    keys.push(key);
                }
                Ok(Keys(keys))
            }
        }

        deserializer.deserialize_map(KeysVisitor)
    }
}

/// Parses the database. Entries with no name at all are skipped; package ids
/// are lowercased, like everywhere else in RimWorld. Translations list the
/// mods they translate (their dependencies) in `translation_of`.
pub fn parse_catalog(bytes: &[u8]) -> Result<Vec<CatalogMod>, String> {
    let bytes = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    let root: Root = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    Ok(root
        .database
        .0
        .into_iter()
        .filter_map(|(remote_id, entry)| catalog_mod(remote_id, entry))
        .collect())
}

fn catalog_mod(remote_id: Cow<'_, str>, entry: Entry<'_>) -> Option<CatalogMod> {
    let name = [entry.name, entry.steam_name]
        .into_iter()
        .flatten()
        .find(|name| !name.trim().is_empty())?;
    let requires = entry.dependencies.map(|keys| keys.0).unwrap_or_default();
    let translation_of = if is_translation(entry.tags.as_deref()) {
        requires.clone()
    } else {
        Vec::new()
    };
    Some(CatalogMod {
        remote_id: remote_id.into_owned(),
        mod_id: entry
            .package_id
            .filter(|id| !id.trim().is_empty())
            .map(|id| id.to_lowercase()),
        name: name.into_owned(),
        requires,
        translation_of,
        blacklist: entry
            .blacklist
            .filter(|blacklist| blacklist.value)
            .map(|blacklist| blacklist.comment.unwrap_or_default().into_owned()),
    })
}

fn is_translation(tags: Option<&[Tag<'_>]>) -> bool {
    tags.unwrap_or_default().iter().any(|tag| {
        tag.tag
            .as_deref()
            .is_some_and(|tag| tag.eq_ignore_ascii_case(TRANSLATION_TAG))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "version": 1790337009,
      "database": {
        "294100": {
          "appid": true,
          "url": "https://store.steampowered.com/app/294100",
          "packageid": "ludeon.rimworld",
          "name": "RimWorld",
          "packageId": "ludeon.rimworld"
        },
        "2009463077": {
          "url": "https://steamcommunity.com/sharedfiles/filedetails/?id=2009463077",
          "steamName": "Harmony",
          "packageId": "Brrainz.Harmony",
          "name": "Harmony",
          "authors": "Andreas Pardeike",
          "gameVersions": ["1.5", "1.6"],
          "dependencies": null,
          "tags": [{ "tag": "Mod", "display_name": "Mod" }]
        },
        "3001": {
          "steamName": "[1.6] Needy",
          "dependencies": {
            "2009463077": ["Harmony", "https://steamcommunity.com/sharedfiles/filedetails/?id=2009463077"],
            "1826140": ["RimWorld - Biotech", "https://store.steampowered.com/app/1826140"]
          },
          "tags": [{ "tag": "1.6" }]
        },
        "3002": {
          "name": "Needy (Spanish)",
          "packageId": "",
          "dependencies": { "3001": ["Needy", "https://example.test"] },
          "tags": [{ "tag": "Translation", "display_name": "Translation" }],
          "futureField": { "nested": [1, 2, 3] }
        },
        "3003": { "tags": [{ "tag": "Translation" }] },
        "3004": { "name": "  ", "steamName": "" },
        "3005": { "name": "Odd case", "tags": [{ "tag": "tRaNsLaTiOn" }], "dependencies": { "3001": [] } },
        "3006": { "name": "Bad mod", "blacklist": { "value": true, "comment": "Breaks saves" } },
        "3007": { "name": "Cleared", "blacklist": { "value": false, "comment": "was bad" } },
        "3008": { "name": "No reason", "blacklist": { "value": true } }
      }
    }"#;

    fn parse(text: &str) -> Vec<CatalogMod> {
        parse_catalog(text.as_bytes()).expect("sample parses")
    }

    fn find<'a>(mods: &'a [CatalogMod], remote_id: &str) -> &'a CatalogMod {
        mods.iter()
            .find(|found| found.remote_id == remote_id)
            .expect("mod in the catalog")
    }

    #[test]
    fn reads_ids_names_and_lowercases_package_ids() {
        let mods = parse(SAMPLE);
        let harmony = find(&mods, "2009463077");
        assert_eq!(harmony.mod_id.as_deref(), Some("brrainz.harmony"));
        assert_eq!(harmony.name, "Harmony");
        assert!(harmony.requires.is_empty() && harmony.translation_of.is_empty());
    }

    #[test]
    fn keeps_file_order() {
        let ids: Vec<_> = parse(SAMPLE).into_iter().map(|m| m.remote_id).collect();
        assert_eq!(
            ids,
            [
                "294100",
                "2009463077",
                "3001",
                "3002",
                "3005",
                "3006",
                "3007",
                "3008"
            ]
        );
    }

    #[test]
    fn falls_back_to_the_workshop_title_and_skips_nameless_entries() {
        let mods = parse(SAMPLE);
        let needy = find(&mods, "3001");
        assert_eq!(needy.name, "[1.6] Needy");
        assert_eq!(needy.mod_id, None);
        assert!(
            mods.iter()
                .all(|m| m.remote_id != "3003" && m.remote_id != "3004")
        );
    }

    #[test]
    fn dependencies_are_remote_ids() {
        let mods = parse(SAMPLE);
        let needy = find(&mods, "3001");
        assert_eq!(needy.requires, ["2009463077", "1826140"]);
        assert!(needy.translation_of.is_empty());
    }

    #[test]
    fn translations_list_the_mods_they_translate_in_any_case() {
        let mods = parse(SAMPLE);
        let spanish = find(&mods, "3002");
        assert_eq!(spanish.mod_id, None);
        assert_eq!(spanish.translation_of, ["3001"]);
        assert_eq!(find(&mods, "3005").translation_of, ["3001"]);
    }

    #[test]
    fn reads_the_blacklist_mark_and_its_reason() {
        let mods = parse(SAMPLE);
        assert_eq!(
            find(&mods, "3006").blacklist.as_deref(),
            Some("Breaks saves")
        );
        assert_eq!(find(&mods, "3008").blacklist.as_deref(), Some(""));
        assert_eq!(find(&mods, "3007").blacklist, None);
        assert_eq!(find(&mods, "2009463077").blacklist, None);
    }

    #[test]
    fn accepts_a_byte_order_mark() {
        let mut bytes = UTF8_BOM.to_vec();
        bytes.extend_from_slice(SAMPLE.as_bytes());
        assert_eq!(parse_catalog(&bytes).expect("parses").len(), 8);
    }

    #[test]
    fn rejects_other_json_and_garbage() {
        assert!(parse_catalog(br#"{"rules": {}}"#).is_err());
        assert!(parse_catalog(b"not json").is_err());
    }
}
