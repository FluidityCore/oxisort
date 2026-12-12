//! ZombieBuddy, the Java agent that loads mods' Java code (`javaJarFile` in
//! `mod.info`). Checked on 42.22.2 with ZombieBuddy 2.3.4.
//!
//! Its installer copies the agent into the game folder and adds it to the
//! launcher's `vmArgs`. Before loading a mod's JAR it asks the user, and
//! keeps each answer by the JAR's SHA-256 in `~/.zombie_buddy/mod_approvals.json`.

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use oxisort_core::{GamePaths, Issue, IssueKind, Mod, Severity};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::layout::Layout;

/// The agent's own mod id. Its JAR is the agent, not a mod to approve.
const MOD_ID: &str = "ZombieBuddy";
const AGENT_JAR: &str = "ZombieBuddy.jar";
/// ZombieBuddy skips JARs whose path has this on the game client (its
/// ModdingGuide, "Client/server JAR paths"; seen in console.txt on 42.22.2).
const SERVER_ONLY: &str = "media/java/server/";

/// [`IssueKind::GameSpecific`] codes, worded by the UI.
const NOT_INSTALLED: &str = "zombiebuddy_not_installed";
const OUTDATED: &str = "zombiebuddy_outdated";
const NOT_APPROVED: &str = "java_mod_not_approved";
const REJECTED: &str = "java_mod_rejected";

/// How ZombieBuddy's installer sets up the game on one OS.
pub(crate) struct AgentSetup {
    /// Files it copies into the game folder.
    files: &'static [&'static str],
    /// The game folder's launcher config, whose `vmArgs` load the agent.
    config: &'static str,
    /// The `vmArgs` entry, alone or followed by `=<options>`.
    arg: &'static str,
}

const WINDOWS: AgentSetup = AgentSetup {
    files: &[AGENT_JAR, "zbNative.dll"],
    config: "ProjectZomboid64.json",
    arg: "-agentlib:zbNative",
};

/// The setup on this OS, if known.
// ponytail: Windows only (checked on 42.22.2); Linux and macOS load `-javaagent:ZombieBuddy.jar` from other game folders, add them once checked on an install.
pub(crate) fn this_os() -> Option<&'static AgentSetup> {
    cfg!(windows).then_some(&WINDOWS)
}

/// `~/.zombie_buddy/mod_approvals.json`, on every OS.
pub(crate) fn approvals_file() -> Option<PathBuf> {
    Some(
        oxisort_steam::home()?
            .join(".zombie_buddy")
            .join("mod_approvals.json"),
    )
}

/// Where the game finds the JAR `file` of the mod in `dir`, relative to
/// `dir` with `/` separators. `javaJarFile` is relative to the version
/// folder in use (Viewpoint's `common/mod.info` names a JAR in `42/`), or to
/// the `mod.info` folder when there is none.
pub(crate) fn jar_in_mod(dir: &Path, layout: &Layout, file: &str) -> String {
    let base = match &layout.version_dir {
        Some(version) => PathBuf::from(version),
        None => layout
            .manifest_dir
            .strip_prefix(dir)
            .map(Path::to_path_buf)
            .unwrap_or_default(),
    };
    let mut parts: Vec<String> = Vec::new();
    for part in base.join(file).components() {
        match part {
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    parts.join("/")
}

/// Problems loading the Java code of `active`: the agent missing or outdated
/// (with `setup`) and JARs not approved in `approvals`.
pub(crate) fn issues(
    paths: &GamePaths,
    active: &[Mod],
    setup: Option<&AgentSetup>,
    approvals: Option<&Path>,
) -> Vec<Issue> {
    let mut issues = setup
        .map(|setup| agent_issues(&paths.game_dir, active, setup))
        .unwrap_or_default();
    if let Some(decisions) = approvals.and_then(read_approvals) {
        issues.extend(jar_issues(active, &decisions));
    }
    issues
}

/// The agent's problems, on ZombieBuddy when it is active. The agent loads
/// every active mod's JAR whether or not its own mod is in the list (its
/// patch of `ZomboidFileSystem.loadMods`, 2.3.4), so with ZombieBuddy
/// inactive a missing agent is reported on each active Java mod instead.
fn agent_issues(game_dir: &Path, active: &[Mod], setup: &AgentSetup) -> Vec<Issue> {
    if let Some(agent) = active.iter().find(|found| found.id.id == MOD_ID) {
        return agent_issue(game_dir, agent, setup).into_iter().collect();
    }
    let Some(missing) = missing_setup(game_dir, setup) else {
        return Vec::new();
    };
    active
        .iter()
        .filter(|found| client_jar(found).is_some())
        .map(|found| issue(found, NOT_INSTALLED, Severity::Error, missing.clone()))
        .collect()
}

/// What `game_dir` lacks to load the agent: its files, else its `vmArgs` entry.
fn missing_setup(game_dir: &Path, setup: &AgentSetup) -> Option<Vec<String>> {
    let missing: Vec<String> = setup
        .files
        .iter()
        .filter(|file| !game_dir.join(file).is_file())
        .map(|file| file.to_string())
        .collect();
    if !missing.is_empty() {
        return Some(missing);
    }
    (!loads_agent(&game_dir.join(setup.config), setup.arg))
        .then(|| vec![format!("{}: {}", setup.config, setup.arg)])
}

/// The agent not set up in `game_dir`, or older than the Workshop mod's own JAR.
fn agent_issue(game_dir: &Path, agent: &Mod, setup: &AgentSetup) -> Option<Issue> {
    if let Some(missing) = missing_setup(game_dir, setup) {
        return Some(issue(agent, NOT_INSTALLED, Severity::Error, missing));
    }
    let installed = sha256(&game_dir.join(AGENT_JAR))?;
    let shipped = sha256(&agent.path.join(agent.extra["java_jar"].as_str()?))?;
    (installed != shipped).then(|| issue(agent, OUTDATED, Severity::Warning, Vec::new()))
}

/// Whether the launcher config's `vmArgs` hold `arg`.
fn loads_agent(config: &Path, arg: &str) -> bool {
    let Some(json) = fs::read_to_string(config)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        return false;
    };
    json["vmArgs"].as_array().is_some_and(|args| {
        args.iter().filter_map(Value::as_str).any(|entry| {
            entry
                .strip_prefix(arg)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
        })
    })
}

/// The user's decisions by JAR hash (lowercase hex): `true` approved, `false`
/// rejected. A missing file holds none; an unreadable one gives `None`.
fn read_approvals(path: &Path) -> Option<HashMap<String, bool>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Some(HashMap::new()),
        Err(_) => return None,
    };
    let json: Value = serde_json::from_str(&text).ok()?;
    let entries = json["mods"].as_array()?;
    Some(
        entries
            .iter()
            .filter_map(|entry| {
                let hash = entry["jar_hash"].as_str()?.to_ascii_lowercase();
                Some((hash, entry["decision"].as_bool()?))
            })
            .collect(),
    )
}

/// Active Java mods whose JAR the user hasn't approved, or rejected. The
/// game client skips server-only JARs, so they need no approval.
fn jar_issues(active: &[Mod], decisions: &HashMap<String, bool>) -> Vec<Issue> {
    active
        .iter()
        .filter(|found| found.id.id != MOD_ID)
        .filter_map(|found| {
            let jar = client_jar(found)?;
            let (code, severity) = match decisions.get(&sha256(&found.path.join(jar))?) {
                Some(true) => return None,
                Some(false) => (REJECTED, Severity::Error),
                None => (NOT_APPROVED, Severity::Warning),
            };
            Some(issue(found, code, severity, vec![jar.to_string()]))
        })
        .collect()
}

/// The JAR of `found` that the game client loads; none for a server-only one.
fn client_jar(found: &Mod) -> Option<&str> {
    found.extra["java_jar"]
        .as_str()
        .filter(|jar| !jar.contains(SERVER_ONLY))
}

/// The file's SHA-256 in lowercase hex, as ZombieBuddy writes it.
fn sha256(path: &Path) -> Option<String> {
    Some(format!("{:x}", Sha256::digest(fs::read(path).ok()?)))
}

fn issue(found: &Mod, code: &str, severity: Severity, related: Vec<String>) -> Issue {
    Issue {
        kind: IssueKind::GameSpecific { code: code.into() },
        severity,
        mod_id: found.id.clone(),
        related,
    }
}

#[cfg(test)]
#[path = "zombie_buddy_tests.rs"]
mod tests;
