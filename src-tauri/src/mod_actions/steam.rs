//! The actions that ask Steam through the helper, and the file work around them.

use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::deletion::trash_all;
use crate::error::CommandError;
use crate::steam_helper::{self, Outcome, Request};

use super::ModActionResult;
use super::files;
use super::kind::{Kind, Target};

/// The targets Steam accepted, and the mod id and reason of each it didn't.
#[derive(Debug, Default)]
struct Asked {
    accepted: Vec<Target>,
    refused: Vec<(String, String)>,
}

/// Runs `work` off the async runtime's threads, since it touches the disk.
pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| CommandError::Internal(error.to_string()))
}

/// Asks Steam to apply `request` to the Workshop item of each target. Nothing
/// is sent if one of them has no valid item id.
async fn ask(request: Request, app_id: u32, targets: Vec<Target>) -> Result<Asked, CommandError> {
    if targets.is_empty() {
        return Ok(Asked::default());
    }
    let ids = targets
        .iter()
        .map(|target| target.item_id().map(str::to_string))
        .collect::<Result<_, _>>()?;
    let outcome = steam_helper::run(request, app_id, ids).await?;
    Ok(split(targets, &outcome))
}

/// Sorts the targets by what the helper reported on their items. Items it left out failed.
fn split(targets: Vec<Target>, outcome: &Outcome) -> Asked {
    let mut asked = Asked::default();
    for target in targets {
        let id = target.workshop_id.clone().unwrap_or_default();
        let failure = outcome.failed.iter().find(|failure| failure.id == id);
        if failure.is_none() && outcome.succeeded.contains(&id) {
            asked.accepted.push(target);
            continue;
        }
        let reason = failure.map_or("Steam didn't report on it", |found| &found.reason);
        asked.refused.push((target.mod_id, reason.to_string()));
    }
    asked
}

impl Asked {
    /// A result with the refusals as failures, each starting with `context`.
    fn refusals(&self, context: &str) -> ModActionResult {
        let mut result = ModActionResult::default();
        for (mod_id, reason) in &self.refused {
            result.fail(mod_id, format!("{context}{reason}"));
        }
        result
    }
}

/// Moves each folder to the recycle bin; a folder that is already gone counts
/// as deleted. A failure starts with `context`.
fn trash_folders(targets: Vec<Target>, context: &str) -> ModActionResult {
    let mut result = ModActionResult::default();
    let (missing, present): (Vec<Target>, Vec<Target>) = targets
        .into_iter()
        .partition(|target| !target.path.exists());
    result
        .done
        .extend(missing.into_iter().map(|target| target.mod_id));
    let folders = present
        .into_iter()
        .map(|target| (target.mod_id, target.path))
        .collect();
    let trashed = trash_all(folders);
    result.done.extend(trashed.deleted);
    for failure in trashed.failed {
        result.fail(&failure.mod_id, format!("{context}{}", failure.reason));
    }
    result
}

/// Moves everything of each mod to the recycle bin, but its `.dds` files when `keep_dds`.
pub fn clear_out(targets: &[Target], keep_dds: bool) -> ModActionResult {
    let mut result = ModActionResult::default();
    for target in targets {
        match files::trash_contents(&target.path, keep_dds) {
            Ok(()) => result.done.push(target.mod_id.clone()),
            Err(error) => result.fail(
                &target.mod_id,
                format!("{}: {error}", target.path.display()),
            ),
        }
    }
    result
}

/// Asks Steam for `request`, then deletes the folder of each accepted mod.
async fn ask_then_trash(
    request: Request,
    app_id: u32,
    targets: Vec<Target>,
    trash_failure: &'static str,
) -> Result<ModActionResult, CommandError> {
    let asked = ask(request, app_id, targets).await?;
    let mut result = asked.refusals("");
    let trashed = blocking(move || trash_folders(asked.accepted, trash_failure)).await?;
    result.merge(trashed);
    Ok(result)
}

/// Unsubscribes from Workshop mods and deletes their folders at once.
pub async fn delete_and_unsubscribe(
    app_id: u32,
    targets: Vec<Target>,
) -> Result<ModActionResult, CommandError> {
    let failure = "unsubscribed, but its folder couldn't be deleted: ";
    ask_then_trash(Request::Unsubscribe, app_id, targets, failure).await
}

/// Subscribes to the Workshop item of local mods, then deletes the local copies.
pub async fn convert_to_workshop(
    app_id: u32,
    targets: Vec<Target>,
) -> Result<ModActionResult, CommandError> {
    let failure = "subscribed, but the local copy couldn't be deleted: ";
    ask_then_trash(Request::Subscribe, app_id, targets, failure).await
}

/// Unsubscribes and subscribes again to Workshop mods so Steam downloads them
/// afresh, after clearing out their folders (but for the `.dds` files when `keep_dds`).
pub async fn resubscribe(
    app_id: u32,
    targets: Vec<Target>,
    keep_dds: bool,
) -> Result<ModActionResult, CommandError> {
    let asked = ask(Request::Unsubscribe, app_id, targets).await?;
    let mut result = asked.refusals("");
    let (cleared, failed) = blocking(move || clear_all(asked.accepted, keep_dds)).await?;
    result.merge(failed);
    let subscribed = ask(Request::Subscribe, app_id, cleared).await?;
    result.merge(subscribed.refusals("unsubscribed, but couldn't subscribe again: "));
    result
        .done
        .extend(subscribed.accepted.into_iter().map(|target| target.mod_id));
    Ok(result)
}

/// The targets whose folder was cleared out, and the failures of the others.
fn clear_all(targets: Vec<Target>, keep_dds: bool) -> (Vec<Target>, ModActionResult) {
    let mut failed = ModActionResult::default();
    let mut cleared = Vec::new();
    for target in targets {
        match files::trash_contents(&target.path, keep_dds) {
            Ok(()) => cleared.push(target),
            Err(error) => failed.fail(
                &target.mod_id,
                format!("{}: {error}", target.path.display()),
            ),
        }
    }
    (cleared, failed)
}

/// Converts Workshop and SteamCMD mods to local ones: copies each into the
/// game's mods folder, then unsubscribes from the Workshop ones and removes
/// the link of the SteamCMD ones.
pub async fn convert_to_local(
    app_id: u32,
    install_dir: PathBuf,
    targets: Vec<Target>,
) -> Result<ModActionResult, CommandError> {
    let (mut result, workshop) = blocking(move || copy_all(&install_dir, targets)).await?;
    let asked = ask(Request::Unsubscribe, app_id, workshop).await?;
    result.merge(asked.refusals("copied, but couldn't unsubscribe: "));
    result
        .done
        .extend(asked.accepted.into_iter().map(|target| target.mod_id));
    Ok(result)
}

/// Copies every target into `install_dir`, and unlinks the SteamCMD ones. The
/// Workshop ones copied are returned, still to unsubscribe from.
fn copy_all(install_dir: &Path, targets: Vec<Target>) -> (ModActionResult, Vec<Target>) {
    let mut result = ModActionResult::default();
    let mut workshop = Vec::new();
    for target in targets {
        if let Err(reason) = copy_to_local(install_dir, &target) {
            result.fail(&target.mod_id, reason);
        } else if target.kind != Kind::SteamCmd {
            workshop.push(target);
        } else if let Err(error) = files::remove_link(&target.path) {
            let reason = format!("copied, but its link couldn't be removed: {error}");
            result.fail(&target.mod_id, reason);
        } else {
            result.done.push(target.mod_id);
        }
    }
    (result, workshop)
}

/// Copies the folder of `target` to a new folder of `install_dir` named after the mod.
fn copy_to_local(install_dir: &Path, target: &Target) -> Result<(), String> {
    let name = files::folder_name(&target.name)
        .or_else(|| target.workshop_id.clone())
        .unwrap_or_else(|| target.mod_id.clone());
    let destination = install_dir.join(name);
    if destination.exists() {
        return Err(format!("{} already exists", destination.display()));
    }
    fs::create_dir_all(install_dir)
        .and_then(|()| files::copy_folder(&target.path, &destination))
        .map_err(|error| format!("{}: {error}", destination.display()))
}

#[cfg(test)]
mod tests {
    use crate::steam_helper::Failure;

    use super::*;

    fn target(mod_id: &str, kind: Kind, path: PathBuf, item: Option<&str>) -> Target {
        Target {
            mod_id: mod_id.into(),
            name: format!("Mod {mod_id}"),
            path,
            kind,
            workshop_id: item.map(str::to_string),
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxisort-steam-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn mod_folder(dir: &Path) {
        fs::create_dir_all(dir.join("About")).expect("create About");
        fs::write(dir.join("About").join("About.xml"), "<x/>").expect("write About");
    }

    #[test]
    fn splits_the_targets_by_what_steam_reported() {
        let targets = vec![
            target("a", Kind::Workshop, PathBuf::new(), Some("11")),
            target("b", Kind::Workshop, PathBuf::new(), Some("22")),
            target("c", Kind::Workshop, PathBuf::new(), Some("33")),
        ];
        let outcome = Outcome {
            succeeded: vec!["11".into()],
            failed: vec![Failure {
                id: "22".into(),
                reason: "Access denied".into(),
            }],
        };
        let asked = split(targets, &outcome);
        let accepted: Vec<&str> = asked.accepted.iter().map(|t| t.mod_id.as_str()).collect();
        assert_eq!(accepted, ["a"]);
        let refused = [
            ("b".to_string(), "Access denied".to_string()),
            ("c".to_string(), "Steam didn't report on it".to_string()),
        ];
        assert_eq!(asked.refused, refused);
        let result = asked.refusals("x: ");
        assert_eq!(result.failed[0].reason, "x: Access denied");
    }

    #[test]
    fn deleting_while_keeping_textures_reports_a_missing_folder() {
        let dir = temp("delete");
        let missing = dir.join("gone");
        let deleted = clear_out(&[target("a", Kind::Local, missing, None)], true);
        assert!(deleted.done.is_empty());
        assert_eq!(deleted.failed.len(), 1);
        assert_eq!(deleted.failed[0].mod_id, "a");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_is_already_gone_counts_as_deleted() {
        let dir = temp("gone");
        let gone = target("a", Kind::Workshop, dir.join("missing"), Some("11"));
        let result = trash_folders(vec![gone], "context: ");
        assert_eq!(result.done, ["a"]);
        assert!(result.failed.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn converting_copies_workshop_mods_and_unlinks_steamcmd_ones() {
        let dir = temp("convert");
        let (mods, content) = (dir.join("Mods"), dir.join("content"));
        let (shared, downloaded) = (dir.join("workshop").join("11"), content.join("22"));
        for folder in [&shared, &downloaded] {
            mod_folder(folder);
        }
        fs::create_dir_all(&mods).expect("create mods");
        let link = mods.join("22");
        crate::steamcmd::link::create(&link, &downloaded).expect("link");
        let targets = vec![
            target("shared", Kind::Workshop, shared.clone(), Some("11")),
            target("cmd", Kind::SteamCmd, link.clone(), Some("22")),
        ];

        let (result, workshop) = copy_all(&mods, targets);

        assert_eq!(result.done, ["cmd"]);
        assert!(result.failed.is_empty());
        assert_eq!(workshop.len(), 1);
        assert_eq!(workshop[0].mod_id, "shared");
        for copy in ["Mod shared", "Mod cmd"] {
            assert!(mods.join(copy).join("About").join("About.xml").is_file());
        }
        assert!(!link.exists());
        assert!(downloaded.join("About").join("About.xml").is_file());
        assert!(shared.join("About").join("About.xml").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn converting_never_overwrites_a_local_folder() {
        let dir = temp("exists");
        let (mods, shared) = (dir.join("Mods"), dir.join("11"));
        mod_folder(&shared);
        mod_folder(&mods.join("Mod shared"));
        let targets = vec![target("shared", Kind::Workshop, shared, Some("11"))];

        let (result, workshop) = copy_all(&mods, targets);

        assert!(result.done.is_empty() && workshop.is_empty());
        assert!(result.failed[0].reason.contains("already exists"));
        let _ = fs::remove_dir_all(&dir);
    }
}
