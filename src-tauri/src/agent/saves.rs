//! Agent tools over the game's saves and servers that keep a mod list of their
//! own: which there are, how one's list differs from the draft, and writing
//! the draft into one (after a backup), as the app's "Save list into a save or
//! server…" does.

use serde::Deserialize;
use serde_json::{Value, json};

use super::session::{decode, invalid};
use crate::error::CommandError;
use crate::mod_lists;
use crate::other_lists;
use crate::state::AppState;

pub(super) const TOOLS: [&str; 3] = ["save_lists", "read_save_list", "write_save_list"];

/// A save or server: its path, or a name only it has.
#[derive(Deserialize)]
struct Target {
    target: String,
}

/// Runs a saves tool; `active` is the draft's load order. Like the app, only
/// its installed mods are compared with the save's or server's list and
/// written into it; the others come back as `not_installed`.
pub(super) fn execute(
    state: &AppState,
    key: &str,
    active: &[String],
    name: &str,
    args: Value,
) -> Result<Value, CommandError> {
    let adapter = state.adapter(key)?;
    let (paths, mods, installed) = state.with_game(key, |game| {
        (game.paths.clone(), game.mods.clone(), game.installed_ids())
    })?;
    if name == "save_lists" {
        return Ok(json!({ "lists": adapter.other_lists(&paths) }));
    }
    let list = other_lists::find(adapter.as_ref(), &paths, &decode::<Target>(args)?.target)?;
    let current = other_lists::read(adapter.as_ref(), &list)?;
    let draft = mod_lists::resolve(active.to_vec(), adapter.as_ref(), |id| {
        installed.contains(id)
    });
    let mut result = json!({
        "list": list,
        "added": missing_from(&draft.active, &current),
        "removed": missing_from(&current, &draft.active),
        "not_installed": draft.missing,
    });
    match name {
        "read_save_list" => result["mods"] = json!(current),
        "write_save_list" => {
            let unknown = other_lists::write(adapter.as_ref(), &list, &draft.active, &mods)?;
            result["unknown"] = json!(unknown);
        }
        _ => return Err(invalid(format!("unknown tool: {name}"))),
    }
    Ok(result)
}

/// The ids of `ids` that `other` doesn't have, in order.
fn missing_from<'a>(ids: &'a [String], other: &[String]) -> Vec<&'a String> {
    ids.iter().filter(|id| !other.contains(id)).collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use crate::agent::Agent;
    use crate::settings::{self, GameSettings};

    const GAME: &str = "zomboid";

    fn list_text(ids: &[&str]) -> String {
        let entries: String = ids.iter().map(|id| format!("    mod = {id},\n")).collect();
        format!("VERSION = 1,\n\nmods\n{{\n{entries}}}\n")
    }

    /// A Zomboid copy whose user folder is a private data folder (so the
    /// real `~/Zomboid` is never read), with two local mods, a save and a server.
    fn fixture(root: &Path) -> Agent {
        let _ = fs::remove_dir_all(root);
        let game = root.join("game");
        fs::create_dir_all(game.join("media/lua")).unwrap();
        let user = root.join("Zomboid");
        let files = [
            ("mods/TestA/mod.info", "name=Test A\nid=TestA\n".to_string()),
            ("mods/TestB/mod.info", "name=Test B\nid=TestB\n".to_string()),
            ("mods/default.txt", list_text(&["TestA"])),
            ("Saves/Sandbox/Test save/mods.txt", list_text(&["TestB"])),
            (
                "Server/test.ini",
                "Mods=TestB\r\nWorkshopItems=\r\n".to_string(),
            ),
        ];
        for (file, text) in files {
            fs::create_dir_all(user.join(file).parent().unwrap()).unwrap();
            fs::write(user.join(file), text).unwrap();
        }
        let config = root.join("oxisort");
        let configured = GameSettings {
            game_dir: Some(game),
            private_data_dir: Some(user),
            ..Default::default()
        };
        settings::save(&config, GAME, &configured).unwrap();
        Agent::new(config)
    }

    fn call(agent: &Agent, name: &str, mut args: Value) -> Value {
        args["game_id"] = json!(GAME);
        agent.execute(name, args).unwrap()
    }

    fn root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("oxisort-agent-saves-{name}-{}", std::process::id()))
    }

    #[test]
    fn lists_reads_and_writes_the_draft_into_a_save() {
        let root = root("write");
        let agent = fixture(&root);
        let lists = call(&agent, "save_lists", json!({}))["lists"].clone();
        let names: Vec<&str> = lists
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|list| list["name"].as_str())
            .collect();
        assert_eq!(names.len(), 2, "{lists}");
        assert!(names.contains(&"Test save") && names.contains(&"test"));

        let read = call(&agent, "read_save_list", json!({ "target": "Test save" }));
        assert_eq!(read["mods"], json!(["TestB"]));
        assert_eq!(read["added"], json!(["TestA"]));
        assert_eq!(read["removed"], json!(["TestB"]));
        assert_eq!(read["list"]["mode"], "Sandbox");

        let written = call(&agent, "write_save_list", json!({ "target": "Test save" }));
        assert_eq!(written["added"], json!(["TestA"]));
        let save = root.join("Zomboid/Saves/Sandbox/Test save/mods.txt");
        assert_eq!(fs::read_to_string(save).unwrap(), list_text(&["TestA"]));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn only_the_installed_active_mods_are_written_as_the_app_does() {
        let root = root("installed");
        let agent = fixture(&root);
        let main_list = root.join("Zomboid/mods/default.txt");
        fs::write(main_list, list_text(&["TestA", "TestGone"])).unwrap();

        let read = call(&agent, "read_save_list", json!({ "target": "Test save" }));
        assert_eq!(read["added"], json!(["TestA"]));
        assert_eq!(read["not_installed"], json!(["TestGone"]));

        let written = call(&agent, "write_save_list", json!({ "target": "Test save" }));
        assert_eq!(written["added"], json!(["TestA"]));
        assert_eq!(written["removed"], json!(["TestB"]));
        assert_eq!(written["not_installed"], json!(["TestGone"]));
        let save = root.join("Zomboid/Saves/Sandbox/Test save/mods.txt");
        assert_eq!(fs::read_to_string(save).unwrap(), list_text(&["TestA"]));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn an_unlisted_file_is_refused_and_left_alone() {
        let root = root("refused");
        let agent = fixture(&root);
        let main_list = root.join("Zomboid/mods/default.txt");
        let args = json!({ "game_id": GAME, "target": main_list.display().to_string() });
        let result = agent.execute("write_save_list", args);
        assert!(
            matches!(&result, Err(crate::error::CommandError::Unavailable(message)) if message.contains("isn't one of")),
            "{result:?}"
        );
        assert_eq!(
            fs::read_to_string(main_list).unwrap(),
            list_text(&["TestA"])
        );
        let _ = fs::remove_dir_all(root);
    }
}
