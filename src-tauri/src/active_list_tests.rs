use super::*;
use crate::settings::GameSettings;
use oxisort_rimworld::RimWorld;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const FIRST: &str = "rimworld";
const SECOND: &str = "rimworld@second";

struct Fixture {
    root: PathBuf,
    base: PathBuf,
    paths: GamePaths,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "oxisort-active-list-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let paths = GamePaths {
            game_dir: root.clone(),
            mod_roots: vec![],
            config_dir: Some(root.join("Config")),
        };
        let base = root.join("oxisort");
        let fixture = Self { root, base, paths };
        fixture.external(&["a", "b"]);
        fixture
    }

    fn external(&self, ids: &[&str]) {
        RimWorld.write_active(&self.paths, &strings(ids)).unwrap();
    }

    fn duplicates() -> Self {
        let mut fixture = Self::new();
        let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
            "../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld",
        );
        fixture.paths = oxisort_rimworld::paths_for_game(game, fixture.paths.config_dir.clone());
        fixture
    }

    fn load(&self, key: &str) -> Option<Vec<String>> {
        load(&self.base, key, &RimWorld, &self.paths).unwrap()
    }

    fn save(&self, key: &str, ids: &[&str]) {
        let _lock = lock(&self.paths).unwrap();
        write_unlocked(&self.base, key, &RimWorld, &self.paths, &strings(ids)).unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn strings(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).to_string()).collect()
}

#[test]
fn shared_game_paths_keep_each_instances_saved_order_across_switches() {
    let fixture = Fixture::new();
    fixture.load(FIRST);
    fixture.load(SECOND);
    fixture.save(FIRST, &["b", "a"]);
    fixture.save(SECOND, &["a"]);
    for _ in 0..2 {
        assert_eq!(fixture.load(FIRST), Some(strings(&["b", "a"])));
        assert_eq!(fixture.load(SECOND), Some(strings(&["a"])));
    }
}

#[test]
fn an_existing_instance_migrates_the_current_order_and_notifies_only_once() {
    let fixture = Fixture::new();
    assert!(saved(&fixture.base, FIRST).unwrap().is_none());
    assert!(!take_notice(&fixture.base, FIRST).unwrap());
    assert_eq!(fixture.load(FIRST), Some(strings(&["a", "b"])));
    assert!(fixture.base.join(FIRST).join(LIST).is_file());
    assert!(take_notice(&fixture.base, FIRST).unwrap());
    fixture.external(&["other"]);
    assert_eq!(fixture.load(FIRST), Some(strings(&["a", "b"])));
    assert!(!take_notice(&fixture.base, FIRST).unwrap());
    fixture.load(SECOND);
    assert!(take_notice(&fixture.base, SECOND).unwrap());
}

#[test]
fn only_the_last_writer_adopts_external_edits_even_if_another_instance_loads_first() {
    let fixture = Fixture::new();
    fixture.save(FIRST, &["a", "b"]);
    fixture.save(SECOND, &["b"]);
    fixture.external(&["external", "b"]);
    assert_eq!(fixture.load(FIRST), Some(strings(&["a", "b"])));
    assert_eq!(fixture.load(SECOND), Some(strings(&["external", "b"])));
    assert_eq!(fixture.load(SECOND), Some(strings(&["external", "b"])));
    fixture.save(FIRST, &["b", "a"]);
    assert_eq!(fixture.load(SECOND), Some(strings(&["external", "b"])));
}

#[test]
fn migrating_another_instance_does_not_claim_the_last_writers_external_edit() {
    let fixture = Fixture::new();
    fixture.save(FIRST, &["a"]);
    fixture.external(&["external"]);
    assert_eq!(fixture.load(SECOND), Some(strings(&["external"])));
    assert_eq!(fixture.load(FIRST), Some(strings(&["external"])));
}

#[test]
fn play_synchronizes_the_instances_saved_list_before_using_launch_arguments() {
    let fixture = Fixture::new();
    fixture.save(FIRST, &["b", "a"]);
    fixture.save(SECOND, &["a"]);
    let (launched, _) = synchronize(&fixture.base, FIRST, &RimWorld, &fixture.paths).unwrap();
    assert_eq!(launched, strings(&["b", "a"]));
    assert_eq!(
        RimWorld.read_active(&fixture.paths).unwrap(),
        Some(launched)
    );
    fixture.external(&["external"]);
    assert_eq!(fixture.load(FIRST), Some(strings(&["external"])));
    assert_eq!(fixture.load(SECOND), Some(strings(&["a"])));
}

#[test]
fn a_paths_seed_copies_the_source_order_instead_of_another_instances_game_order() {
    let fixture = Fixture::new();
    fixture.save(FIRST, &["a"]);
    fixture.save(SECOND, &["b"]);
    seed(&fixture.base, FIRST, "rimworld@third").unwrap();
    assert_eq!(fixture.load("rimworld@third"), Some(strings(&["a"])));
}

#[test]
fn a_corrupted_instance_list_is_reported_and_never_replaced_by_the_game_list() {
    let fixture = Fixture::new();
    fixture.load(FIRST);
    let own = fixture.base.join(FIRST).join(LIST);
    fs::write(&own, "broken").unwrap();
    assert!(load(&fixture.base, FIRST, &RimWorld, &fixture.paths).is_err());
    assert_eq!(fs::read_to_string(own).unwrap(), "broken");
}

#[test]
fn another_instances_unreadable_game_file_does_not_hide_the_owned_list() {
    let fixture = Fixture::new();
    fixture.save(FIRST, &["a"]);
    fixture.save(SECOND, &["b"]);
    let config = fixture.paths.config_dir.as_ref().unwrap();
    fs::write(config.join("ModsConfig.xml"), "broken xml").unwrap();
    assert_eq!(fixture.load(FIRST), Some(strings(&["a"])));
    assert!(load(&fixture.base, SECOND, &RimWorld, &fixture.paths).is_err());
}

#[test]
fn the_hash_distinguishes_absence_empty_lists_order_and_id_boundaries() {
    assert_ne!(hash(&None), hash(&Some(vec![])));
    assert_ne!(
        hash(&Some(strings(&["a", "b"]))),
        hash(&Some(strings(&["b", "a"])))
    );
    assert_ne!(
        hash(&Some(strings(&["a", "bc"]))),
        hash(&Some(strings(&["ab", "c"])))
    );
}

#[test]
fn instance_orders_keep_copy_selectors_but_load_canonical_ids() {
    let fixture = Fixture::duplicates();
    fixture.external(&["test.mod.a_steam"]);
    assert_eq!(fixture.load(FIRST), Some(strings(&["test.mod.a"])));
    assert_eq!(
        saved(&fixture.base, FIRST).unwrap().unwrap().ids,
        Some(strings(&["test.mod.a_steam"]))
    );
    fixture.save(SECOND, &["test.mod.a"]);
    for (key, external) in [
        (FIRST, "test.mod.a_steam"),
        (SECOND, "test.mod.a"),
        (FIRST, "test.mod.a_steam"),
    ] {
        let (launched, _) = synchronize(&fixture.base, key, &RimWorld, &fixture.paths).unwrap();
        assert_eq!(launched, strings(&[external]));
        assert_eq!(fixture.load(key), Some(strings(&["test.mod.a"])));
        let xml = fs::read_to_string(
            fixture
                .paths
                .config_dir
                .as_ref()
                .unwrap()
                .join("ModsConfig.xml"),
        )
        .unwrap();
        assert!(xml.contains(&format!("<li>{external}</li>")));
    }
}

#[test]
fn launching_publishes_a_new_copy_even_when_the_canonical_order_is_unchanged() {
    let fixture = Fixture::duplicates();
    fixture.external(&["test.mod.a"]);
    fixture.load(FIRST);
    let mods = RimWorld.scan_mods(&fixture.paths).mods;
    for (source, external) in [("workshop", "test.mod.a_steam"), ("local", "test.mod.a")] {
        let selected = mods
            .iter()
            .find(|found| found.id.id == "test.mod.a" && found.source == source)
            .unwrap();
        write_json(
            &fixture.base.join(FIRST).join("mod-copies.json"),
            &std::collections::HashMap::from([("test.mod.a", &selected.path)]),
        )
        .unwrap();
        let (launched, _) = synchronize(&fixture.base, FIRST, &RimWorld, &fixture.paths).unwrap();
        assert_eq!(launched, strings(&[external]));
        let actual = RimWorld.mod_list_ids(
            &strings(&["test.mod.a"]),
            &RimWorld.scan_mods(&fixture.paths).mods,
        );
        assert_eq!(actual, launched);
    }
}

const DAMAGED: &str = "<ModsConfigData><activeMods><li>a</li>";

impl Fixture {
    fn damage(&self) -> PathBuf {
        let file = self
            .paths
            .config_dir
            .as_ref()
            .unwrap()
            .join("ModsConfig.xml");
        fs::write(&file, DAMAGED).unwrap();
        file
    }

    fn backups(&self) -> Vec<PathBuf> {
        fs::read_dir(self.paths.config_dir.as_ref().unwrap())
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "bak"))
            .filter(|path| fs::read_to_string(path).is_ok_and(|text| text == DAMAGED))
            .collect()
    }
}

#[test]
fn saving_into_a_damaged_game_file_fails_with_a_typed_error_and_leaves_it() {
    let fixture = Fixture::new();
    let file = fixture.damage();
    let _lock = lock(&fixture.paths).unwrap();

    let error = write_unlocked(
        &fixture.base,
        FIRST,
        &RimWorld,
        &fixture.paths,
        &strings(&["a"]),
    )
    .unwrap_err();

    assert!(matches!(
        error,
        CommandError::DamagedGameFile { path, .. } if Path::new(&path) == file
    ));
    assert_eq!(fs::read_to_string(file).unwrap(), DAMAGED);
    assert!(fixture.backups().is_empty());
}

#[test]
fn regenerating_keeps_the_damaged_file_as_a_backup_and_writes_the_list() {
    let fixture = Fixture::new();
    let file = fixture.damage();
    let _lock = lock(&fixture.paths).unwrap();

    regenerate_unlocked(
        &fixture.base,
        FIRST,
        &RimWorld,
        &fixture.paths,
        &strings(&["x", "y"]),
    )
    .unwrap();

    assert_eq!(
        RimWorld.read_active(&fixture.paths).unwrap(),
        Some(strings(&["x", "y"]))
    );
    assert!(file.is_file());
    assert_eq!(fixture.backups().len(), 1);
    assert_eq!(
        saved(&fixture.base, FIRST).unwrap().unwrap().ids,
        Some(strings(&["x", "y"]))
    );
}

#[test]
fn regenerating_a_healthy_file_makes_no_extra_backup_of_the_damaged_kind() {
    let fixture = Fixture::new();
    let _lock = lock(&fixture.paths).unwrap();

    regenerate_unlocked(
        &fixture.base,
        FIRST,
        &RimWorld,
        &fixture.paths,
        &strings(&["z"]),
    )
    .unwrap();

    assert_eq!(
        RimWorld.read_active(&fixture.paths).unwrap(),
        Some(strings(&["z"]))
    );
    assert!(fixture.backups().is_empty());
}

#[test]
fn only_instances_that_share_the_game_config_folder_have_a_list_to_announce() {
    let fixture = Fixture::new();
    let game = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../crates/games/rimworld/tests/fixtures/steam-library/steamapps/common/RimWorld");
    let shared = GameSettings {
        game_dir: Some(game),
        config_dir: fixture.paths.config_dir.clone(),
        ..GameSettings::default()
    };
    settings::save(&fixture.base, FIRST, &shared).unwrap();
    assert!(!shares_config(&fixture.base, &RimWorld, FIRST));

    let seed = instances::Seed::Paths { from: FIRST.into() };
    let other = instances::create(&fixture.base, FIRST, "Other", &seed).unwrap();
    assert!(shares_config(&fixture.base, &RimWorld, FIRST));
    assert!(shares_config(&fixture.base, &RimWorld, &other.key));

    let own = GameSettings {
        config_dir: Some(fixture.root.join("own-config")),
        ..shared
    };
    settings::save(&fixture.base, &other.key, &own).unwrap();
    assert!(!shares_config(&fixture.base, &RimWorld, FIRST));
    assert!(!shares_config(&fixture.base, &RimWorld, &other.key));
}
