//! Installed Workshop modules: when Steam last updated each one, and how a
//! SteamCMD download is linked into `Modules/`.

use std::fs;
use std::path::{Path, PathBuf};

use oxisort_core::{AdapterError, GamePaths, Mod, RemoteVersion};

use crate::paths::STEAM_APP_ID;
use crate::scanner::submodule_xml;
use crate::submodule::parse_submodule;

/// The scanned Workshop mods Steam knows an update time for.
pub(crate) fn remote_versions(
    paths: &GamePaths,
    mods: &[Mod],
) -> Result<Vec<RemoteVersion>, AdapterError> {
    oxisort_adapter_kit::workshop::remote_versions(paths, mods, STEAM_APP_ID)
}

/// A downloaded item is one module; the game finds a module in `Modules/` by
/// a folder named like its `Id`, so the link takes that name. An item whose
/// `SubModule.xml` can't be read keeps the item id; one without it holds no
/// module (only a mod's logs or saves) and gets no link.
pub(crate) fn item_links(item_dir: &Path, item_id: &str) -> Vec<(PathBuf, String)> {
    let Some(submodule) = submodule_xml(item_dir) else {
        return Vec::new();
    };
    let id = fs::read_to_string(submodule)
        .ok()
        .and_then(|xml| parse_submodule(&xml).ok())
        .map(|module| module.id)
        .filter(|id| !id.contains(['/', '\\']) && id != "." && id != "..");
    vec![(
        item_dir.to_path_buf(),
        id.unwrap_or_else(|| item_id.to_string()),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;
    use crate::{paths_for_game, scan};

    const ACF: &str = r#""AppWorkshop"
{
	"WorkshopItemsInstalled"
	{
		"111"
		{
			"timeupdated"		"1700000000"
		}
	}
}"#;

    fn library(tmp: &TempDir) -> GamePaths {
        let content = "steamapps/workshop/content/261550";
        tmp.write(
            &format!("{content}/111/SubModule.xml"),
            r#"<Module><Id value="test.ws.a"/></Module>"#,
        );
        tmp.write(
            &format!("{content}/222/SubModule.xml"),
            r#"<Module><Id value="test.ws.b"/></Module>"#,
        );
        paths_for_game(tmp.path().join("steamapps/common/Game"), None)
    }

    #[test]
    fn maps_workshop_modules_to_their_update_time() {
        let tmp = TempDir::new("bl-workshop");
        let paths = library(&tmp);
        assert_eq!(remote_versions(&paths, &[]).expect("no acf yet"), []);
        tmp.write("steamapps/workshop/appworkshop_261550.acf", ACF);
        let found = remote_versions(&paths, &scan(&paths).mods).expect("readable acf");
        assert_eq!(
            found,
            [RemoteVersion {
                mod_id: "test.ws.a".into(),
                remote_id: "111".into(),
                local_updated: 1_700_000_000,
            }]
        );
        tmp.write(
            "steamapps/workshop/appworkshop_261550.acf",
            "\"AppWorkshop\" {",
        );
        assert!(matches!(
            remote_versions(&paths, &scan(&paths).mods),
            Err(AdapterError::Malformed { .. })
        ));
    }

    #[test]
    fn a_download_is_linked_under_its_module_id() {
        let tmp = TempDir::new("bl-links");
        library(&tmp);
        let item = tmp.path().join("steamapps/workshop/content/261550/111");
        assert_eq!(
            item_links(&item, "111"),
            [(item.clone(), "test.ws.a".to_string())]
        );
        tmp.write("broken/SubModule.xml", "<Mod");
        let broken = tmp.path().join("broken");
        assert_eq!(
            item_links(&broken, "333"),
            [(broken.clone(), "333".to_string())]
        );
    }

    #[test]
    fn an_item_without_a_module_is_not_linked() {
        let tmp = TempDir::new("bl-log-only");
        tmp.write("444/ExceptionSentry.config.json", "{}");
        tmp.write("444/Log/test.log", "");
        assert_eq!(item_links(&tmp.path().join("444"), "444"), []);
    }
}
