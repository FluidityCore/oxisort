//! Makes downloaded items visible to the game. The game doesn't read
//! SteamCMD's folder, so each item gets a link (a junction on Windows, a
//! symlink elsewhere) in the folder where the game loads mods from.
//!
//! Adapted from RimSort app/utils/steam/steamcmd/wrapper.py (GPL-3.0).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use oxisort_core::GameAdapter;

/// What to do for one downloaded item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Link,
    /// The link already points at the downloaded folder.
    AlreadyThere,
    /// A different folder already has the name in the mods folder: left
    /// alone, and that copy is the one the game keeps loading.
    NameTaken,
    /// SteamCMD has no folder for the item, or nothing in it to link.
    NoContent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planned {
    pub id: String,
    /// The link to create, named by the item's id.
    pub link: PathBuf,
    /// The folder SteamCMD downloaded.
    pub target: PathBuf,
    pub action: Action,
}

fn decide(target_is_dir: bool, link_taken: bool, same_folder: bool) -> Action {
    if !target_is_dir {
        Action::NoContent
    } else if !link_taken {
        Action::Link
    } else if same_folder {
        Action::AlreadyThere
    } else {
        Action::NameTaken
    }
}

/// Whether `link` already leads to `target`.
fn leads_to(link: &Path, target: &Path) -> bool {
    match (fs::canonicalize(link), fs::canonicalize(target)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// What to do to link each id's folders (`content_dir/<id>`, or the ones the
/// adapter picks inside it) into `install_dir`. At least one entry per id.
pub fn plan(
    content_dir: &Path,
    install_dir: &Path,
    ids: &[String],
    adapter: &dyn GameAdapter,
) -> Vec<Planned> {
    ids.iter()
        .flat_map(|id| plan_item(content_dir.join(id), install_dir, id, adapter))
        .collect()
}

fn plan_item(
    item: PathBuf,
    install_dir: &Path,
    id: &str,
    adapter: &dyn GameAdapter,
) -> Vec<Planned> {
    let links = if item.is_dir() {
        adapter.workshop_item_links(&item, id)
    } else {
        Vec::new()
    };
    if links.is_empty() {
        return vec![Planned {
            id: id.to_string(),
            link: install_dir.join(id),
            target: item,
            action: Action::NoContent,
        }];
    }
    links
        .into_iter()
        .map(|(target, name)| planned(id, install_dir.join(name), target))
        .collect()
}

fn planned(id: &str, link: PathBuf, target: PathBuf) -> Planned {
    // symlink_metadata sees a broken link too, which also blocks the name.
    let taken = link.symlink_metadata().is_ok();
    Planned {
        id: id.to_string(),
        action: decide(target.is_dir(), taken, leads_to(&link, &target)),
        link,
        target,
    }
}

/// Links `link` to the folder `target`.
#[cfg(unix)]
pub fn create(link: &Path, target: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

/// Links `link` to the folder `target` with a junction, which (unlike a
/// symlink) needs no special privilege. `std` can't make one, so `mklink` does.
#[cfg(windows)]
pub fn create(link: &Path, target: &Path) -> io::Result<()> {
    use std::process::Command;

    use crate::process::hide_console;

    let mut command = Command::new("cmd");
    command.args(["/C", "mklink", "/J"]).arg(link).arg(target);
    hide_console(&mut command);
    let output = command.output()?;
    if output.status.success() {
        return Ok(());
    }
    let reason = String::from_utf8_lossy(&output.stdout);
    Err(io::Error::other(reason.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use oxisort_rimworld::RimWorld;
    use oxisort_zomboid::Zomboid;

    use super::*;

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("oxisort-link-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            // Remove links first: deleting a link must not touch its target.
            for entry in fs::read_dir(self.0.join("mods"))
                .into_iter()
                .flatten()
                .flatten()
            {
                let _ = fs::remove_dir(entry.path()).or_else(|_| fs::remove_file(entry.path()));
            }
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn decides_by_what_exists() {
        assert_eq!(decide(true, false, false), Action::Link);
        assert_eq!(decide(true, true, true), Action::AlreadyThere);
        assert_eq!(decide(true, true, false), Action::NameTaken);
        assert_eq!(decide(false, false, false), Action::NoContent);
        assert_eq!(decide(false, true, false), Action::NoContent);
    }

    #[test]
    fn plans_each_id_by_what_is_on_disk() {
        let temp = Temp::new("plan");
        let (content, mods) = (temp.0.join("content"), temp.0.join("mods"));
        for dir in [content.join("1"), content.join("2"), mods.join("2")] {
            fs::create_dir_all(dir).expect("create dir");
        }
        let ids = ["1", "2", "3"].map(String::from);
        let actions: Vec<Action> = plan(&content, &mods, &ids, &RimWorld)
            .iter()
            .map(|planned| planned.action)
            .collect();
        assert_eq!(
            actions,
            // mods/2 is a folder of its own, not a link to the download.
            [Action::Link, Action::NameTaken, Action::NoContent]
        );
        assert_eq!(
            plan(&content, &mods, &ids, &RimWorld)[0].link,
            mods.join("1")
        );
    }

    #[test]
    fn a_link_shows_the_downloaded_folder() {
        let temp = Temp::new("create");
        let target = temp.0.join("content").join("7");
        let mods = temp.0.join("mods");
        fs::create_dir_all(target.join("About")).expect("create target");
        fs::write(target.join("About").join("About.xml"), "<x/>").expect("write file");
        fs::create_dir_all(&mods).expect("create mods");

        create(&mods.join("7"), &target).expect("create link");

        let through_link = fs::read_to_string(mods.join("7").join("About").join("About.xml"));
        assert_eq!(through_link.ok().as_deref(), Some("<x/>"));
        let again = plan(
            &temp.0.join("content"),
            &mods,
            &["7".to_string()],
            &RimWorld,
        );
        assert_eq!(again[0].action, Action::AlreadyThere);
    }

    #[test]
    fn a_zomboid_item_links_each_mod_it_holds() {
        let temp = Temp::new("zomboid");
        let (content, mods) = (temp.0.join("content"), temp.0.join("mods"));
        for dir in ["1/mods/TestA", "1/mods/TestB", "2/readme"] {
            fs::create_dir_all(content.join(dir)).expect("create dir");
        }
        let ids = ["1", "2"].map(String::from);
        let planned: Vec<(PathBuf, Action)> = plan(&content, &mods, &ids, &Zomboid)
            .into_iter()
            .map(|planned| (planned.link, planned.action))
            .collect();
        assert_eq!(
            planned,
            [
                (mods.join("TestA"), Action::Link),
                (mods.join("TestB"), Action::Link),
                (mods.join("2"), Action::NoContent),
            ]
        );
    }
}
