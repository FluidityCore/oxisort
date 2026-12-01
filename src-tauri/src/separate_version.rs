//! Link an instance's own data to its game installation through the adapter.

use std::fs;
use std::path::Path;

use oxisort_core::{GameAdapter, InstanceData};

use crate::error::CommandError;
use crate::instances::{self, Instance, Seed};
use crate::launch_options::{format_launch, with_managed_args};
use crate::settings::{self, GameSettings};

pub fn create(
    base: &Path,
    adapter: &dyn GameAdapter,
    name: &str,
    seed: &Seed,
) -> Result<Instance, CommandError> {
    let game = adapter.id();
    let ordinary = if matches!(seed, Seed::Separate { .. }) {
        &Seed::Empty
    } else {
        seed
    };
    let instance = instances::create(base, game.as_str(), name, ordinary)?;
    let result = match seed {
        Seed::Separate {
            from,
            game_dir,
            copy_config,
        } => check_source(base, game.as_str(), from)
            .and_then(|()| configure(base, adapter, &instance.key, from, game_dir, *copy_config)),
        _ => rebind(base, adapter, &instance.key),
    };
    if let Err(error) = result {
        let _ = instances::delete(base, &instance.key);
        return Err(error);
    }
    Ok(instance)
}

fn check_source(base: &Path, game: &str, key: &str) -> Result<(), CommandError> {
    if instances::split_key(key).is_some_and(|(id, _)| id == game) && instances::exists(base, key) {
        Ok(())
    } else {
        Err(CommandError::UnknownGame(key.to_string()))
    }
}

pub fn configure(
    base: &Path,
    adapter: &dyn GameAdapter,
    key: &str,
    from: &str,
    game_dir: &Path,
    copy_config: bool,
) -> Result<(), CommandError> {
    let target = adapter.paths_from_game_dir(game_dir)?;
    if adapter.executable(&target).is_none() {
        return Err(CommandError::GameNotFound(format!(
            "no executable in {}",
            game_dir.display()
        )));
    }
    let data_dir = base.join(key).join("game-data");
    let layout = adapter
        .instance_data(&data_dir)
        .ok_or_else(|| CommandError::Unavailable("private game data is unsupported".into()))?;
    let source = settings::load(base, from);
    let mut current = settings::load(base, key);
    prepare_data(adapter, &source, &mut current, &layout, copy_config)?;
    current.game_dir = Some(game_dir.to_path_buf());
    current.config_dir = Some(layout.config_dir);
    current.private_data_dir = Some(data_dir);
    current.launch_via_steam = false;
    let options = if key == from {
        &current.launch_args
    } else {
        &source.launch_args
    };
    current.launch_args = format_launch(&with_managed_args(options, &layout.launch_args));
    settings::save(base, key, &current)
}

fn prepare_data(
    adapter: &dyn GameAdapter,
    source: &GameSettings,
    current: &mut GameSettings,
    layout: &InstanceData,
    copy_config: bool,
) -> Result<(), CommandError> {
    let old_paths = settings::resolve_paths(adapter, source).ok();
    fs::create_dir_all(&layout.config_dir).map_err(file_error)?;
    if let Some(paths) = old_paths {
        if copy_config && let Some(config) = paths.config_dir.as_deref() {
            seed_config(config, layout)?;
        }
        current.extra_mod_roots = paths
            .mod_roots
            .into_iter()
            .filter(|root| !root.path.starts_with(&paths.game_dir))
            .filter(|root| !layout.mod_roots.iter().any(|own| own.label == root.label))
            .collect();
    }
    Ok(())
}

/// Clones and restored backups must point at the new owned folder, never the source instance.
pub fn rebind(base: &Path, adapter: &dyn GameAdapter, key: &str) -> Result<(), CommandError> {
    let mut saved = settings::load(base, key);
    if saved.private_data_dir.is_none() {
        return Ok(());
    }
    let data_dir = base.join(key).join("game-data");
    let layout = adapter
        .instance_data(&data_dir)
        .ok_or_else(|| CommandError::Unavailable("private game data is unsupported".into()))?;
    fs::create_dir_all(&layout.config_dir).map_err(file_error)?;
    saved.config_dir = Some(layout.config_dir);
    saved.private_data_dir = Some(data_dir);
    saved.launch_via_steam = false;
    saved.launch_args = format_launch(&with_managed_args(&saved.launch_args, &layout.launch_args));
    settings::save(base, key, &saved)
}

/// Keeps the private data argument authoritative when launch options are edited.
pub fn launch_options(adapter: &dyn GameAdapter, settings: &GameSettings, text: &str) -> String {
    let Some(layout) = settings
        .private_data_dir
        .as_deref()
        .and_then(|dir| adapter.instance_data(dir))
    else {
        return text.trim().to_string();
    };
    format_launch(&with_managed_args(text, &layout.launch_args))
}

pub(crate) fn seed_config(source: &Path, layout: &InstanceData) -> Result<(), CommandError> {
    for name in &layout.seed_files {
        let from = source.join(name);
        let to = layout.config_dir.join(name);
        if from.is_file() && !to.exists() {
            if let Some(dir) = to.parent() {
                fs::create_dir_all(dir).map_err(file_error)?;
            }
            fs::copy(&from, &to).map_err(file_error)?;
        }
    }
    Ok(())
}

fn file_error(error: std::io::Error) -> CommandError {
    CommandError::File(error.to_string())
}

#[cfg(test)]
#[path = "separate_version_tests.rs"]
mod tests;
