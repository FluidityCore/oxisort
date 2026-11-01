use super::*;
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
    let launched = synchronize(&fixture.base, FIRST, &RimWorld, &fixture.paths).unwrap();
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
