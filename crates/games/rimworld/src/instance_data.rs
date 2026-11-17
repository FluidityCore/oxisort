//! RimWorld's private save-data folder and missing supportedVersions declarations.

use std::path::Path;

use oxisort_core::{InstanceData, Issue, IssueKind, Mod, Severity};

// Adapted from RimSort app/services/instance_service.py (GPL-3.0).
pub fn layout(data_dir: &Path) -> InstanceData {
    InstanceData {
        config_dir: data_dir.join("Config"),
        launch_args: vec![format!("-savedatafolder={}", data_dir.display())],
        seed_files: ["ModsConfig.xml", "Prefs.xml", "KeyPrefs.xml"]
            .into_iter()
            .map(Into::into)
            .collect(),
        mod_roots: Vec::new(),
    }
}

pub fn undeclared_versions(active: &[Mod], version: &str) -> Vec<Issue> {
    active
        .iter()
        .filter(|m| m.source != crate::paths::OFFICIAL_SOURCE && m.supported_versions.is_empty())
        .map(|m| Issue {
            kind: IssueKind::UnsupportedVersion,
            severity: Severity::Warning,
            mod_id: m.id.clone(),
            related: vec![version.to_string()],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RimWorld, test_support::TempDir};
    use oxisort_core::{GameAdapter, validate};

    #[test]
    fn data_root_links_config_saves_and_one_argument_even_with_spaces() {
        let root = Path::new("private data");
        let layout = RimWorld.instance_data(root).unwrap();
        assert_eq!(layout.config_dir, root.join("Config"));
        assert_eq!(layout.launch_args, ["-savedatafolder=private data"]);
        let paths = crate::paths_for_game("game".into(), Some(layout.config_dir));
        assert_eq!(RimWorld.saves_dir(&paths), Some(root.join("Saves")));
        assert_eq!(RimWorld.log_dir(&paths), Some(root.to_path_buf()));
        assert!(layout.seed_files.iter().all(|file| file.is_relative()));
    }

    #[test]
    fn only_undeclared_non_official_mods_add_warnings() {
        let temp = TempDir::new("instance-versions");
        for (id, versions) in [
            ("missing", ""),
            ("supported", "<li>1.6</li>"),
            ("newer", "<li>1.7</li>"),
        ] {
            temp.write(&format!("Mods/{id}/About/About.xml"), &format!(
                "<ModMetaData><packageId>test.{id}</packageId><supportedVersions>{versions}</supportedVersions></ModMetaData>"));
        }
        let paths = crate::paths_for_game(temp.path().into(), None);
        let mods = RimWorld.scan_mods(&paths).mods;
        let extra = RimWorld.additional_version_issues(&mods, "1.6");
        assert_eq!(extra.len(), 1);
        assert_eq!(extra[0].mod_id.id, "test.missing");
        let generic = validate(&mods, &mods, Some("1.6"), true);
        assert!(generic.iter().any(|issue| issue.mod_id.id == "test.newer"));
        let mut official = mods[0].clone();
        official.source = "official".into();
        official.supported_versions.clear();
        assert!(
            RimWorld
                .additional_version_issues(&[official], "1.6")
                .is_empty()
        );
    }
}
