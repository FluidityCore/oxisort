//! The Workshop items that Steam and SteamCMD record in their
//! `appworkshop_<app id>.acf` files, joined with the scanned mods, and their
//! export as CSV.
//!
//! Adapted from RimSort app/views/acf_log_reader.py (GPL-3.0).

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use oxisort_core::{GamePaths, Mod};
use oxisort_steam::acf::{self, WorkshopItem};
use oxisort_steam::appworkshop_acf_path;
use serde::{Deserialize, Serialize};

use crate::commands::deletion::PROTECTED_SOURCES;
use crate::commands::unsubscribe::{WORKSHOP_ID_KEY, WORKSHOP_SOURCE};
use crate::error::CommandError;
use crate::steamcmd::Layout;

const CSV_HEADER: [&str; 7] = [
    "Workshop ID",
    "Mod",
    "Source",
    "Updated",
    "Touched",
    "Size (bytes)",
    "Active",
];

/// Which program's `.acf` an item comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum AcfSource {
    Steam,
    SteamCmd,
}

/// One Workshop item of an `.acf`, and the scanned mod it installed, if any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct AcfEntry {
    pub workshop_id: String,
    /// The scanned mod of this item: a Workshop mod for Steam, the mod linked
    /// into the game's mods folder for SteamCMD.
    pub mod_id: Option<String>,
    pub mod_name: Option<String>,
    pub source: AcfSource,
    /// Seconds since the Unix epoch.
    pub time_updated: Option<u64>,
    /// Seconds since the Unix epoch.
    pub time_touched: Option<u64>,
    /// Bytes on disk.
    pub size: Option<u64>,
    /// Whether the mod is in the game's active list.
    pub active: bool,
}

/// The entries of both `.acf` files for the game with Steam app id `app_id`:
/// Steam's first, then SteamCMD's, each in file order. A file that doesn't
/// exist yet has no entries.
pub fn load(
    paths: &GamePaths,
    mods: &[Mod],
    active_ids: &[String],
    app_id: u32,
    layout: &Layout,
) -> Result<Vec<AcfEntry>, CommandError> {
    let steam_path = paths
        .mod_roots
        .iter()
        .find(|root| root.label == WORKSHOP_SOURCE)
        .and_then(|root| appworkshop_acf_path(&root.path, app_id));
    let steamcmd_path = appworkshop_acf_path(&layout.content_dir(app_id), app_id);
    let steam = steam_path.map_or_else(|| Ok(Vec::new()), |path| read_items(&path))?;
    let steamcmd = steamcmd_path.map_or_else(|| Ok(Vec::new()), |path| read_items(&path))?;
    let active: HashSet<String> = active_ids.iter().map(|id| id.to_lowercase()).collect();
    let mut entries = entries_of(AcfSource::Steam, steam, mods, &active);
    entries.extend(entries_of(AcfSource::SteamCmd, steamcmd, mods, &active));
    Ok(entries)
}

fn read_items(path: &Path) -> Result<Vec<WorkshopItem>, CommandError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(CommandError::File(format!("{}: {error}", path.display()))),
    };
    acf::workshop_items(&text).map_err(|message| {
        CommandError::File(format!("{} is malformed: {message}", path.display()))
    })
}

fn entries_of(
    source: AcfSource,
    items: Vec<WorkshopItem>,
    mods: &[Mod],
    active: &HashSet<String>,
) -> Vec<AcfEntry> {
    items
        .into_iter()
        .map(|item| {
            let installed = installed_mod(mods, &item.id, source);
            AcfEntry {
                active: installed.is_some_and(|found| active.contains(&found.id.id.to_lowercase())),
                mod_id: installed.map(|found| found.id.id.clone()),
                mod_name: installed.map(|found| found.name.clone()),
                workshop_id: item.id,
                source,
                time_updated: item.time_updated,
                time_touched: item.time_touched,
                size: item.size,
            }
        })
        .collect()
}

/// The first scanned copy of the mod installed from Workshop item `id` by
/// `source`: Steam installs in the Workshop folder, SteamCMD's items are
/// linked into the game's other mods folder.
fn installed_mod<'a>(mods: &'a [Mod], id: &str, source: AcfSource) -> Option<&'a Mod> {
    mods.iter().find(|found| {
        let in_workshop = found.source == WORKSHOP_SOURCE;
        let from_source = match source {
            AcfSource::Steam => in_workshop,
            AcfSource::SteamCmd => !PROTECTED_SOURCES.contains(&found.source.as_str()),
        };
        from_source && found.extra.get(WORKSHOP_ID_KEY).and_then(|v| v.as_str()) == Some(id)
    })
}

/// The entries as RFC 4180 CSV: a header, then a row per entry, with times in
/// ISO 8601 (UTC).
pub fn to_csv(entries: &[AcfEntry]) -> String {
    let mut csv = row(CSV_HEADER.iter().map(|name| name.to_string()));
    for entry in entries {
        csv.push_str(&row([
            entry.workshop_id.clone(),
            entry.mod_name.clone().unwrap_or_default(),
            source_name(entry.source).into(),
            entry.time_updated.map(iso_utc).unwrap_or_default(),
            entry.time_touched.map(iso_utc).unwrap_or_default(),
            entry.size.map(|size| size.to_string()).unwrap_or_default(),
            entry.active.to_string(),
        ]));
    }
    csv
}

fn source_name(source: AcfSource) -> &'static str {
    match source {
        AcfSource::Steam => "Steam",
        AcfSource::SteamCmd => "SteamCMD",
    }
}

fn row(fields: impl IntoIterator<Item = String>) -> String {
    let fields: Vec<String> = fields.into_iter().map(|field| quote(&field)).collect();
    format!("{}\r\n", fields.join(","))
}

/// Wraps fields holding a comma, quote or line break in quotes, doubling the
/// quotes inside.
fn quote(field: &str) -> String {
    if field.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// `1970-01-01T00:00:00Z` form of seconds since the Unix epoch.
fn iso_utc(seconds: u64) -> String {
    let (days, time) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3_600,
        time % 3_600 / 60,
        time % 60
    )
}

/// Year, month and day of the day count since 1970-01-01 (proleptic Gregorian,
/// after Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use oxisort_core::{GameId, ModId, ModRoot};

    use crate::steamcmd::SteamCmdSettings;

    use super::*;

    fn installed(id: &str, source: &str, workshop_id: Option<&str>) -> Mod {
        Mod {
            id: ModId::new(GameId::new("testgame"), id),
            name: format!("Name of {id}"),
            version: None,
            description: None,
            url: None,
            preview: None,
            authors: Vec::new(),
            path: PathBuf::from("mods").join(source).join(id),
            source: source.into(),
            supported_versions: Vec::new(),
            requires: Vec::new(),
            alternatives: Default::default(),
            load_after: Vec::new(),
            load_before: Vec::new(),
            incompatible_with: Vec::new(),
            extra: serde_json::json!({ "workshop_id": workshop_id }),
        }
    }

    fn item(id: &str) -> WorkshopItem {
        WorkshopItem {
            id: id.into(),
            size: Some(10),
            time_updated: Some(1_700_000_000),
            time_touched: None,
        }
    }

    fn entry(workshop_id: &str, mod_name: Option<&str>) -> AcfEntry {
        AcfEntry {
            workshop_id: workshop_id.into(),
            mod_id: None,
            mod_name: mod_name.map(String::from),
            source: AcfSource::Steam,
            time_updated: Some(1_700_000_000),
            time_touched: None,
            size: Some(2_048),
            active: true,
        }
    }

    #[test]
    fn joins_each_source_with_its_own_kind_of_mod() {
        let mods = [
            installed("steam.mod", "workshop", Some("11")),
            installed("cmd.mod", "local", Some("11")),
            installed("core", "official", None),
        ];
        let active = HashSet::from(["cmd.mod".to_string()]);
        let steam = entries_of(
            AcfSource::Steam,
            vec![item("11"), item("99")],
            &mods,
            &active,
        );
        let steamcmd = entries_of(AcfSource::SteamCmd, vec![item("11")], &mods, &active);
        assert_eq!(steam[0].mod_id.as_deref(), Some("steam.mod"));
        assert_eq!(steam[0].mod_name.as_deref(), Some("Name of steam.mod"));
        assert!(!steam[0].active);
        assert_eq!(steam[1].mod_id, None);
        assert_eq!(steamcmd[0].mod_id.as_deref(), Some("cmd.mod"));
        assert!(steamcmd[0].active);
    }

    #[test]
    fn active_ids_match_without_regard_to_case() {
        let mods = [installed("Author.Mod", "workshop", Some("11"))];
        let active = HashSet::from(["author.mod".to_string()]);
        let found = entries_of(AcfSource::Steam, vec![item("11")], &mods, &active);
        assert!(found[0].active);
    }

    #[test]
    fn reads_both_acf_files_and_tolerates_missing_ones() {
        let dir = std::env::temp_dir().join(format!("oxisort-acf-{}", std::process::id()));
        let content = dir.join("steam").join("workshop").join("content").join("7");
        let config = dir.join("config");
        let layout = Layout::new(&config, &SteamCmdSettings::default());
        let acf = |id: &str| {
            format!(
                "\"AppWorkshop\" {{ \"WorkshopItemsInstalled\" {{ \"{id}\" {{ \"size\" \"5\" }} }} }}"
            )
        };
        let steam_acf = content
            .parent()
            .and_then(Path::parent)
            .expect("workshop folder");
        fs::create_dir_all(&content).expect("create workshop");
        fs::write(steam_acf.join("appworkshop_7.acf"), acf("111")).expect("write steam acf");
        let paths = GamePaths {
            game_dir: dir.clone(),
            mod_roots: vec![ModRoot {
                label: "workshop".into(),
                path: content,
            }],
            config_dir: None,
        };
        let steam_only = load(&paths, &[], &[], 7, &layout).expect("steam acf only");
        let ids: Vec<_> = steam_only
            .iter()
            .map(|entry| entry.workshop_id.as_str())
            .collect();
        assert_eq!(ids, ["111"]);
        assert_eq!(steam_only[0].size, Some(5));

        let cmd_acf = layout.download_dir().join("steamapps").join("workshop");
        fs::create_dir_all(&cmd_acf).expect("create steamcmd");
        fs::write(cmd_acf.join("appworkshop_7.acf"), acf("222")).expect("write steamcmd acf");
        let both = load(&paths, &[], &[], 7, &layout).expect("both acf files");
        let sources: Vec<_> = both
            .iter()
            .map(|entry| (entry.workshop_id.as_str(), entry.source))
            .collect();
        assert_eq!(
            sources,
            [("111", AcfSource::Steam), ("222", AcfSource::SteamCmd)]
        );

        fs::write(cmd_acf.join("appworkshop_7.acf"), "not vdf").expect("break acf");
        assert!(matches!(
            load(&paths, &[], &[], 7, &layout),
            Err(CommandError::File(_))
        ));
        fs::remove_dir_all(dir).expect("remove fixture");
    }

    #[test]
    fn quotes_fields_with_commas_quotes_and_line_breaks() {
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote("a,b"), "\"a,b\"");
        assert_eq!(quote("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(quote("two\nlines"), "\"two\nlines\"");
        assert_eq!(quote("two\r\nlines"), "\"two\r\nlines\"");
        assert_eq!(quote(""), "");
    }

    #[test]
    fn csv_has_a_header_and_a_row_per_entry() {
        let csv = to_csv(&[
            entry("111", Some("Plain, \"Quoted\" mod")),
            entry("222", None),
        ]);
        assert_eq!(
            csv,
            "Workshop ID,Mod,Source,Updated,Touched,Size (bytes),Active\r\n\
             111,\"Plain, \"\"Quoted\"\" mod\",Steam,2023-11-14T22:13:20Z,,2048,true\r\n\
             222,,Steam,2023-11-14T22:13:20Z,,2048,true\r\n"
        );
    }

    #[test]
    fn formats_dates_in_utc() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_utc(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(iso_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_utc(4_102_444_799), "2099-12-31T23:59:59Z");
    }
}
