//! Translation mods installed next to the mod they translate, found through
//! the remote catalog.

use std::collections::{HashMap, HashSet};

use oxisort_core::RemoteVersion;
use serde::Serialize;

use crate::catalog::Catalog;

/// An installed translation and the installed mod it translates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct TranslationPair {
    pub translation_mod_id: String,
    pub target_mod_id: String,
}

/// What [`find`] can say: without a catalog nothing is known, which is not
/// the same as having no translations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "state", content = "pairs")]
pub enum InstalledTranslations {
    CatalogNeeded,
    Found(Vec<TranslationPair>),
}

/// The pairs among `mod_ids` (installed order). A translation is an installed
/// mod whose catalog entry (by remote id, else by mod id) translates the
/// remote id of another installed mod. A mod never translates itself.
pub fn find(
    mod_ids: &[String],
    installed: &[RemoteVersion],
    catalog: &Catalog,
) -> Vec<TranslationPair> {
    let remote_of: HashMap<&str, &str> = installed
        .iter()
        .map(|found| (found.mod_id.as_str(), found.remote_id.as_str()))
        .collect();
    let mut targets: HashMap<&str, Vec<&str>> = HashMap::new();
    for (mod_id, remote_id) in &remote_of {
        targets.entry(remote_id).or_default().push(mod_id);
    }
    let mut seen = HashSet::new();
    let mut pairs = Vec::new();
    for mod_id in mod_ids.iter().filter(|id| seen.insert(id.as_str())) {
        let entry = remote_of
            .get(mod_id.as_str())
            .and_then(|remote_id| catalog.by_remote_id(remote_id))
            .or_else(|| catalog.by_mod_id(mod_id));
        for translated in entry.iter().flat_map(|found| &found.translation_of) {
            let installed_targets = targets.get(translated.as_str()).into_iter().flatten();
            for target in installed_targets.filter(|target| **target != mod_id.as_str()) {
                pairs.push(TranslationPair {
                    translation_mod_id: mod_id.clone(),
                    target_mod_id: (*target).to_string(),
                });
            }
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use oxisort_core::CatalogMod;

    use super::*;

    fn item(remote_id: &str, mod_id: Option<&str>, translation_of: &[&str]) -> CatalogMod {
        CatalogMod {
            remote_id: remote_id.into(),
            mod_id: mod_id.map(Into::into),
            name: remote_id.into(),
            requires: Vec::new(),
            translation_of: translation_of.iter().map(|id| (*id).into()).collect(),
            blacklist: None,
        }
    }

    fn version(mod_id: &str, remote_id: &str) -> RemoteVersion {
        RemoteVersion {
            mod_id: mod_id.into(),
            remote_id: remote_id.into(),
            local_updated: 0,
        }
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).into()).collect()
    }

    fn pair(translation: &str, target: &str) -> TranslationPair {
        TranslationPair {
            translation_mod_id: translation.into(),
            target_mod_id: target.into(),
        }
    }

    #[test]
    fn pairs_a_translation_with_its_installed_target() {
        let catalog = Catalog::new(
            vec![
                item("1", Some("a.mod"), &[]),
                item("2", Some("a.es"), &["1"]),
            ],
            0,
        );
        let installed = [version("a.mod", "1"), version("a.es", "2")];
        let found = find(&ids(&["a.mod", "a.es"]), &installed, &catalog);
        assert_eq!(found, vec![pair("a.es", "a.mod")]);
    }

    #[test]
    fn ignores_translations_whose_target_is_not_installed() {
        let catalog = Catalog::new(vec![item("2", Some("a.es"), &["1"])], 0);
        let installed = [version("a.es", "2")];
        assert!(find(&ids(&["a.es"]), &installed, &catalog).is_empty());
    }

    #[test]
    fn falls_back_to_the_mod_id_without_a_remote_id() {
        let catalog = Catalog::new(
            vec![
                item("1", Some("a.mod"), &[]),
                item("2", Some("a.es"), &["1"]),
            ],
            0,
        );
        let installed = [version("a.mod", "1")];
        let found = find(&ids(&["a.mod", "a.es"]), &installed, &catalog);
        assert_eq!(found, vec![pair("a.es", "a.mod")]);
    }

    #[test]
    fn several_translations_and_never_itself() {
        let catalog = Catalog::new(
            vec![
                item("1", Some("a.mod"), &[]),
                item("2", Some("a.es"), &["1"]),
                item("3", Some("a.fr"), &["1", "3"]),
            ],
            0,
        );
        let installed = [
            version("a.mod", "1"),
            version("a.es", "2"),
            version("a.fr", "3"),
        ];
        let found = find(&ids(&["a.fr", "a.mod", "a.es"]), &installed, &catalog);
        assert_eq!(found, vec![pair("a.fr", "a.mod"), pair("a.es", "a.mod")]);
    }

    #[test]
    fn mods_unknown_to_the_catalog_have_no_translations() {
        let catalog = Catalog::new(Vec::new(), 0);
        let installed = [version("a.mod", "1")];
        assert!(find(&ids(&["a.mod"]), &installed, &catalog).is_empty());
    }
}
