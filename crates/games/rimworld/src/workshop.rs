//! Installed Workshop mods and when Steam last updated each of them.

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use oxisort_core::{AdapterError, GamePaths, Mod, RemoteVersion};

use crate::acf;
use crate::paths::STEAM_APP_ID;

const WORKSHOP_LABEL: &str = "workshop";

/// `<steamapps>/workshop/appworkshop_<app id>.acf`, two levels above the
/// Workshop content folder `<steamapps>/workshop/content/<app id>`.
fn acf_path(paths: &GamePaths) -> Option<PathBuf> {
    let content = &paths
        .mod_roots
        .iter()
        .find(|root| root.label == WORKSHOP_LABEL)?
        .path;
    let workshop = content.parent()?.parent()?;
    Some(workshop.join(format!("appworkshop_{STEAM_APP_ID}.acf")))
}

/// The scanned Workshop `mods` that Steam knows an update time for. Empty when
/// there is no Workshop folder or no `.acf` yet; mods missing from the `.acf`
/// are skipped.
pub fn remote_versions(
    paths: &GamePaths,
    mods: &[Mod],
) -> Result<Vec<RemoteVersion>, AdapterError> {
    let Some(path) = acf_path(paths) else {
        return Ok(Vec::new());
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(AdapterError::Io {
                path,
                message: error.to_string(),
            });
        }
    };
    let times = acf::workshop_times(&text).map_err(|message| AdapterError::Malformed {
        path: path.clone(),
        message,
    })?;
    let mut seen = HashSet::new();
    Ok(mods
        .iter()
        .filter(|found| found.source == WORKSHOP_LABEL)
        .filter_map(|found| {
            let remote_id = found.extra.get("workshop_id")?.as_str()?;
            let local_updated = *times.get(remote_id)?;
            seen.insert(remote_id).then(|| RemoteVersion {
                mod_id: found.id.id.clone(),
                remote_id: remote_id.to_string(),
                local_updated,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::paths_for_game;
    use crate::scanner;
    use crate::test_support::TempDir;

    const ACF: &str = r#""AppWorkshop"
{
	"WorkshopItemsInstalled"
	{
		"111"
		{
			"timeupdated"		"1700000000"
		}
		"222"
		{
			"timeupdated"		"1600000000"
		}
	}
}"#;

    fn about(package_id: &str) -> String {
        format!(
            "<ModMetaData><name>{package_id}</name><packageId>{package_id}</packageId></ModMetaData>"
        )
    }

    /// A Steam library with Workshop mods 111, 222 and 333, and a local mod.
    fn library(name: &str) -> (TempDir, GamePaths) {
        let dir = TempDir::new(name);
        for (folder, package_id) in [
            ("111", "Author.One"),
            ("222", "Author.Two"),
            ("333", "Author.Three"),
        ] {
            dir.write(
                &format!("steamapps/workshop/content/294100/{folder}/About/About.xml"),
                &about(package_id),
            );
        }
        dir.write(
            "steamapps/common/RimWorld/Mods/local/About/About.xml",
            &about("Author.Local"),
        );
        let game_dir = dir.path().join("steamapps/common/RimWorld");
        let paths = paths_for_game(game_dir, None);
        (dir, paths)
    }

    fn versions(paths: &GamePaths) -> Result<Vec<RemoteVersion>, AdapterError> {
        remote_versions(paths, &scanner::scan(paths, None).mods)
    }

    #[test]
    fn maps_workshop_mods_to_their_update_time() {
        let (dir, paths) = library("workshop-versions");
        dir.write("steamapps/workshop/appworkshop_294100.acf", ACF);
        let mut found = versions(&paths).expect("readable acf");
        found.sort_by(|a, b| a.remote_id.cmp(&b.remote_id));
        // 333 is missing from the acf and the local mod isn't from the Workshop.
        assert_eq!(
            found,
            vec![
                RemoteVersion {
                    mod_id: "author.one".into(),
                    remote_id: "111".into(),
                    local_updated: 1_700_000_000,
                },
                RemoteVersion {
                    mod_id: "author.two".into(),
                    remote_id: "222".into(),
                    local_updated: 1_600_000_000,
                },
            ]
        );
    }

    #[test]
    fn missing_acf_means_no_versions() {
        let (_dir, paths) = library("workshop-no-acf");
        assert_eq!(versions(&paths).expect("no acf is fine"), vec![]);
    }

    #[test]
    fn install_without_workshop_folder_has_no_versions() {
        let paths = paths_for_game(PathBuf::from("manual").join("RimWorld"), None);
        assert_eq!(versions(&paths).expect("no workshop"), vec![]);
    }

    #[test]
    fn malformed_acf_is_an_error() {
        let (dir, paths) = library("workshop-bad-acf");
        dir.write(
            "steamapps/workshop/appworkshop_294100.acf",
            "\"AppWorkshop\" {",
        );
        assert!(matches!(
            versions(&paths),
            Err(AdapterError::Malformed { .. })
        ));
    }

    #[test]
    fn unreadable_acf_is_an_error() {
        let (dir, paths) = library("workshop-dir-acf");
        // A folder where the file should be can't be read as text.
        dir.write("steamapps/workshop/appworkshop_294100.acf/keep", "");
        assert!(matches!(versions(&paths), Err(AdapterError::Io { .. })));
    }
}
