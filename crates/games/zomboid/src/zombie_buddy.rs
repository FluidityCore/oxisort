//! ZombieBuddy, the Java agent that loads mods' Java code (`javaJarFile` in
//! `mod.info`). Checked on 42.22.2 with ZombieBuddy 2.3.4.
//!
//! Its installer copies the agent into the game folder and adds it to the
//! launcher's `vmArgs`. Before loading a mod's JAR it asks the user, and
//! keeps each answer by the JAR's SHA-256 in `~/.zombie_buddy/mod_approvals.json`.

use std::collections::{HashMap, HashSet};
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
/// (with `setup`, when ZombieBuddy is active) and JARs not approved in `approvals`.
pub(crate) fn issues(
    paths: &GamePaths,
    active: &[Mod],
    setup: Option<&AgentSetup>,
    approvals: Option<&Path>,
) -> Vec<Issue> {
    let agent = active.iter().find(|found| found.id.id == MOD_ID);
    let mut issues: Vec<Issue> = agent
        .zip(setup)
        .and_then(|(agent, setup)| agent_issue(&paths.game_dir, agent, setup))
        .into_iter()
        .collect();
    if let Some(decisions) = approvals.and_then(read_approvals) {
        let trusted = approvals.map(trusted_authors).unwrap_or_default();
        issues.extend(jar_issues(active, &decisions, &trusted));
    }
    issues
}

/// The agent not set up in `game_dir`, or older than the Workshop mod's own JAR.
fn agent_issue(game_dir: &Path, agent: &Mod, setup: &AgentSetup) -> Option<Issue> {
    let missing: Vec<String> = setup
        .files
        .iter()
        .filter(|file| !game_dir.join(file).is_file())
        .map(|file| file.to_string())
        .collect();
    if !missing.is_empty() {
        return Some(issue(agent, NOT_INSTALLED, Severity::Error, missing));
    }
    if !loads_agent(&game_dir.join(setup.config), setup.arg) {
        let detail = format!("{}: {}", setup.config, setup.arg);
        return Some(issue(agent, NOT_INSTALLED, Severity::Error, vec![detail]));
    }
    let installed = sha256(&game_dir.join(AGENT_JAR))?;
    let shipped = sha256(&agent.path.join(agent.extra["java_jar"].as_str()?))?;
    (installed != shipped).then(|| issue(agent, OUTDATED, Severity::Warning, Vec::new()))
}

/// Whether the launcher config's `vmArgs` hold `arg`.
fn loads_agent(config: &Path, arg: &str) -> bool {
    agent_options(config, arg).is_some()
}

/// The options `arg` has in the launcher config's `vmArgs` (`=a=1,b=2` without
/// the first `=`), or `None` when it isn't there.
fn agent_options(config: &Path, arg: &str) -> Option<String> {
    let json: Value = serde_json::from_str(&fs::read_to_string(config).ok()?).ok()?;
    json["vmArgs"].as_array()?.iter().find_map(|entry| {
        let rest = entry.as_str()?.strip_prefix(arg)?;
        (rest.is_empty() || rest.starts_with('=')).then(|| rest.trim_start_matches('=').into())
    })
}

/// The JVM option that loads the agent so it skips every JAR the user hasn't
/// approved instead of asking (its `policy=deny-new`), with the launcher
/// config's other options. ZombieBuddy keeps the first agent it finds, so this
/// has to come before the launcher's, as `JAVA_TOOL_OPTIONS` does. `None` when
/// the agent isn't set up: the JVM wouldn't start without its file.
pub(crate) fn unattended(game_dir: &Path, setup: &AgentSetup) -> Option<String> {
    let installed = setup.files.iter().all(|file| game_dir.join(file).is_file());
    let options = agent_options(&game_dir.join(setup.config), setup.arg).filter(|_| installed)?;
    let kept = options
        .split(',')
        .filter(|option| !option.is_empty() && !option.starts_with("policy="));
    let options: Vec<&str> = kept.chain(["policy=deny-new"]).collect();
    Some(format!("{}={}", setup.arg, options.join(",")))
}

/// Whether ZombieBuddy would ask the user about a JAR of `active`: one with no
/// decision in `approvals` and no signature by a trusted author. With a stored
/// decision it doesn't ask again (its `Loader`, 2.3.4). Unreadable decisions
/// count as yes.
pub(crate) fn would_ask(active: &[Mod], approvals: Option<&Path>) -> bool {
    let Some((path, decisions)) = approvals.and_then(|path| Some((path, read_approvals(path)?)))
    else {
        return true;
    };
    let not_approved = IssueKind::GameSpecific {
        code: NOT_APPROVED.into(),
    };
    jar_issues(active, &decisions, &trusted_authors(path))
        .iter()
        .any(|issue| issue.kind == not_approved)
}

/// Ids of the `active` Java mods signed by a trusted author: ZombieBuddy runs
/// them without asking, but skips them too under `policy=deny-new`.
pub(crate) fn trusted_code(active: &[Mod], approvals: Option<&Path>) -> Vec<String> {
    let trusted = approvals.map(trusted_authors).unwrap_or_default();
    active
        .iter()
        .filter(|found| signed_by(found, &trusted))
        .map(|found| found.id.id.clone())
        .collect()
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

/// The authors whose signed JARs ZombieBuddy loads without asking, even over
/// a rejection: `trusted_authors` (Steam ids) in `config.json`, next to the
/// approvals file. ZombieBuddy adds one when the user trusts an author in its
/// dialog, and keeps no approval of those JARs (its `Loader`, 2.3.4).
fn trusted_authors(approvals: &Path) -> HashSet<u64> {
    let config = approvals.with_file_name("config.json");
    let json: Value = fs::read_to_string(config)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let ids = json["trusted_authors"].as_array().into_iter().flatten();
    ids.filter_map(Value::as_u64).collect()
}

/// Whether the JAR of `found` has a `<jar>.zbs` signature by a `trusted` author.
// ponytail: reads the signer's Steam id without checking the signature (Ed25519 with the keys in `authors.json`), which needs a new crate; ZombieBuddy checks it and asks when it fails.
fn signed_by(found: &Mod, trusted: &HashSet<u64>) -> bool {
    let Some(jar) = found.extra["java_jar"].as_str() else {
        return false;
    };
    let zbs = fs::read_to_string(found.path.join(format!("{jar}.zbs"))).unwrap_or_default();
    zbs.lines()
        .filter_map(|line| line.strip_prefix("SteamID64:")?.trim().parse().ok())
        .any(|author| trusted.contains(&author))
}

/// Active Java mods whose JAR the user hasn't approved, or rejected. The
/// game client skips server-only JARs, so they need no approval.
fn jar_issues(
    active: &[Mod],
    decisions: &HashMap<String, bool>,
    trusted: &HashSet<u64>,
) -> Vec<Issue> {
    active
        .iter()
        .filter(|found| found.id.id != MOD_ID && !signed_by(found, trusted))
        .filter_map(|found| {
            let jar = found.extra["java_jar"]
                .as_str()
                .filter(|jar| !jar.contains(SERVER_ONLY))?;
            let (code, severity) = match decisions.get(&sha256(&found.path.join(jar))?) {
                Some(true) => return None,
                Some(false) => (REJECTED, Severity::Error),
                None => (NOT_APPROVED, Severity::Warning),
            };
            Some(issue(found, code, severity, vec![jar.to_string()]))
        })
        .collect()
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
