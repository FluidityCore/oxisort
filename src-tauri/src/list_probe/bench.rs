//! Measures a list against variants of it (other mods or game options): every
//! run starts the game on a new game, in a folder emptied first, and its probe
//! mod goes through the same phases. Variants take turns, so whatever changes
//! on the computer meanwhile falls on all of them alike.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::{Duration, SystemTime};

use oxisort_core::Mod;
use oxisort_core::bench::{BenchProbe, Compared, Measure, Phase, compare, parse_phases, rounded};
use serde::{Deserialize, Serialize, Serializer};

use super::{
    DisabledMod, ModErrors, ProbeGame, ProbeOutcome, ProbeReport, RunLog, file_error, keep_log,
    place, set_all_options, set_options, test,
};
use crate::error::CommandError;

/// The name of the list as it is, which every variant is compared with.
const BASELINE: &str = "baseline";
const NO_GOOD_RUN: &str = "no run ended well, so there is nothing to compare";
const MEGABYTE: f64 = 1024.0 * 1024.0;

#[derive(Debug, Deserialize)]
pub struct BenchRequest {
    /// Runs of each variant.
    pub runs: u32,
    /// `<name>:<changes>`, the changes separated by commas: `+<mod id>` adds a
    /// mod at the end of the list, `-<mod id>` removes it and
    /// `<option>=<value>` sets a game option.
    #[serde(default)]
    pub variants: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct BenchReport {
    /// The list as it is first, then the variants.
    pub variants: Vec<VariantReport>,
}

#[derive(Debug, Serialize)]
pub struct VariantReport {
    pub name: String,
    /// Runs that ended `loaded`: the measures come from them alone.
    pub good_runs: usize,
    /// Why there are no measures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<&'static str>,
    pub measures: Vec<Compared>,
    pub runs: Vec<BenchRun>,
}

/// One start of the game. What it says of the mods is as in
/// [`super::ProbeReport`].
#[derive(Debug, Serialize)]
pub struct BenchRun {
    pub outcome: ProbeOutcome,
    /// The seconds from the launch until the player was in the world, the most
    /// memory the game committed (where it can be read) and, in a run that
    /// ended well, the numbers of each phase.
    #[serde(serialize_with = "as_map")]
    pub measures: Vec<Measure>,
    /// What the game had to simulate at the end of each phase, e.g. enemies.
    pub entities: BTreeMap<String, u32>,
    pub mods_with_errors: Vec<ModErrors>,
    pub not_loaded: Vec<String>,
    pub disabled: Vec<DisabledMod>,
    pub limited: Vec<DisabledMod>,
    pub not_approved: Vec<String>,
    pub dialog: Option<String>,
    pub log: Option<String>,
}

fn as_map<S: Serializer>(measures: &[Measure], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(
        measures
            .iter()
            .map(|measure| (&measure.name, rounded(measure.value))),
    )
}

/// A list and the options it runs with.
#[derive(Debug, PartialEq, Eq)]
struct Variant {
    name: String,
    ids: Vec<String>,
    options: Vec<(String, String)>,
}

/// Measures `ids` and each variant of `request` in `dir`, emptied first.
pub(super) fn run(
    game: &ProbeGame,
    dir: &Path,
    ids: &[String],
    request: &BenchRequest,
    timeout: Duration,
) -> Result<BenchReport, CommandError> {
    let probe = game
        .adapter
        .bench_probe()
        .ok_or_else(|| invalid("this game can't measure a mod list"))?;
    let variants = variants(game, &probe, ids, &request.variants)?;
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(|error| file_error(dir, error))?;
    }
    let runs = in_turns(&variants, request.runs, |number, variant| {
        run_once(game, dir, &probe, variant, number, timeout)
    })?;
    Ok(report(variants, runs))
}

/// The runs of each variant, made one of each at a time (A B, A B…) with
/// `run`, which gets the number of the run.
fn in_turns<T>(
    variants: &[Variant],
    runs: u32,
    mut run: impl FnMut(usize, &Variant) -> Result<T, CommandError>,
) -> Result<Vec<Vec<T>>, CommandError> {
    let mut done: Vec<Vec<T>> = variants.iter().map(|_| Vec::new()).collect();
    let mut number = 0;
    for _ in 0..runs {
        for (variant, done) in variants.iter().zip(&mut done) {
            number += 1;
            done.push(run(number, variant)?);
        }
    }
    Ok(done)
}

/// Starts the game once with `variant`. Its log stays in `dir`, next to the
/// folder the game ran in, which the next run empties.
fn run_once(
    game: &ProbeGame,
    dir: &Path,
    probe: &BenchProbe,
    variant: &Variant,
    number: usize,
    timeout: Duration,
) -> Result<BenchRun, CommandError> {
    let folder = dir.join("run");
    let place = place(game, &folder, &probe.round.probe, &variant.ids)?;
    set_all_options(&folder, &probe.options)?;
    let options: Vec<(&str, &str)> = variant
        .options
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    set_options(&folder.join(&probe.settings_file), &options)?;
    let watch = RunLog {
        round: Some(&probe.round),
        ..RunLog::new(game, &folder, &probe.round.probe)
    };
    let launched = SystemTime::now();
    let report = test(&watch, &place, &variant.ids, timeout)?;
    let phases = match report.outcome {
        ProbeOutcome::Loaded => parse_phases(&watch.ready_text()),
        _ => Vec::new(),
    };
    Ok(bench_run(
        keep_log(report, dir, &format!("run-{number}")),
        whole_run(&watch, launched),
        &phases,
    ))
}

/// What is measured of the game as a whole, however the run ended.
fn whole_run(watch: &RunLog, launched: SystemTime) -> Vec<Measure> {
    let entered = watch.round.and_then(|round| watch.written(&round.entered));
    let load = entered.and_then(|entered| entered.duration_since(launched).ok());
    let values = [
        ("load_seconds", load.map(|load| load.as_secs_f64())),
        (
            "peak_memory_mb",
            watch
                .memory
                .bytes
                .get()
                .map(|bytes| bytes as f64 / MEGABYTE),
        ),
    ];
    let named = values.into_iter().filter_map(|(name, value)| {
        Some(Measure {
            name: name.into(),
            value: value?,
        })
    });
    named.collect()
}

fn bench_run(report: ProbeReport, mut measures: Vec<Measure>, phases: &[Phase]) -> BenchRun {
    measures.extend(phases.iter().flat_map(Phase::measures));
    BenchRun {
        outcome: report.outcome,
        measures,
        entities: phases
            .iter()
            .map(|phase| (phase.name.clone(), phase.entities))
            .collect(),
        mods_with_errors: report.mods_with_errors,
        not_loaded: report.not_loaded,
        disabled: report.disabled,
        limited: report.limited,
        not_approved: report.not_approved,
        dialog: report.dialog,
        log: report.log,
    }
}

/// The runs of each variant with its measures against the first one's.
fn report(variants: Vec<Variant>, runs: Vec<Vec<BenchRun>>) -> BenchReport {
    let good: Vec<Vec<Vec<Measure>>> = runs.iter().map(|runs| good_measures(runs)).collect();
    let reports = variants.into_iter().zip(runs).enumerate();
    let reports = reports.map(|(index, (variant, runs))| {
        let baseline = good.first().filter(|_| index > 0);
        VariantReport {
            name: variant.name,
            good_runs: good[index].len(),
            problem: good[index].is_empty().then_some(NO_GOOD_RUN),
            measures: compare(&good[index], baseline.map(Vec::as_slice)),
            runs,
        }
    });
    BenchReport {
        variants: reports.collect(),
    }
}

fn good_measures(runs: &[BenchRun]) -> Vec<Vec<Measure>> {
    runs.iter()
        .filter(|run| run.outcome == ProbeOutcome::Loaded)
        .map(|run| run.measures.clone())
        .collect()
}

/// The list as it is, and the variants `specs` ask for.
fn variants(
    game: &ProbeGame,
    probe: &BenchProbe,
    ids: &[String],
    specs: &[String],
) -> Result<Vec<Variant>, CommandError> {
    let mut variants = vec![Variant {
        name: BASELINE.into(),
        ids: ids.to_vec(),
        options: Vec::new(),
    }];
    let known = known_options(game, probe)?;
    for spec in specs {
        let variant = variant(spec, ids, game.mods)?;
        if variants.iter().any(|other| other.name == variant.name) {
            return Err(invalid(format!("two variants are named {}", variant.name)));
        }
        for (option, _) in &variant.options {
            check_option(option, probe, known.as_ref())?;
        }
        variants.push(variant);
    }
    Ok(variants)
}

/// The variant of `ids` that `spec` describes (see [`BenchRequest::variants`]).
fn variant(spec: &str, ids: &[String], mods: &[Mod]) -> Result<Variant, CommandError> {
    let (name, changes) = spec
        .split_once(':')
        .map(|(name, changes)| (name.trim(), changes))
        .filter(|(name, _)| !name.is_empty())
        .ok_or_else(|| invalid(format!("a variant is <name>:<changes>, not {spec}")))?;
    let mut variant = Variant {
        name: name.into(),
        ids: ids.to_vec(),
        options: Vec::new(),
    };
    for change in changes.split(',') {
        apply(&mut variant, change.trim(), mods)?;
    }
    Ok(variant)
}

/// A change that would leave the list as it was is refused: the variant would
/// be measured against itself.
fn apply(variant: &mut Variant, change: &str, mods: &[Mod]) -> Result<(), CommandError> {
    let active = |id: &str| variant.ids.iter().any(|active| active == id);
    if let Some(id) = change.strip_prefix('+') {
        if !mods.iter().any(|found| found.id.id == id) {
            return Err(CommandError::UnknownMod(id.into()));
        } else if active(id) {
            return Err(invalid(format!("{id} is already in the list")));
        }
        variant.ids.push(id.into());
    } else if let Some(id) = change.strip_prefix('-') {
        if !active(id) {
            return Err(invalid(format!("{id} isn't in the list")));
        }
        variant.ids.retain(|active| active != id);
    } else if let Some((option, value)) = change.split_once('=') {
        variant
            .options
            .push((option.trim().into(), value.trim().into()));
    } else {
        return Err(invalid(format!(
            "a change is +<mod id>, -<mod id> or <option>=<value>, not {change:?}"
        )));
    }
    Ok(())
}

/// The options the user's settings file has, or None if there is no file yet.
fn known_options(
    game: &ProbeGame,
    probe: &BenchProbe,
) -> Result<Option<Vec<String>>, CommandError> {
    let Some(config) = game.paths.config_dir.as_deref() else {
        return Ok(None);
    };
    let file = config.join(&probe.settings_file);
    match fs::read_to_string(&file) {
        Ok(text) => {
            let keys = text.lines().filter_map(|line| line.split_once('='));
            Ok(Some(keys.map(|(key, _)| key.trim().to_string()).collect()))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(file_error(&file, error)),
    }
}

/// A misspelled option, or one the probe mod sets itself, would change
/// nothing and look like no difference.
fn check_option(
    option: &str,
    probe: &BenchProbe,
    known: Option<&Vec<String>>,
) -> Result<(), CommandError> {
    if probe.fixed_options.contains(&option) {
        Err(invalid(format!("every run sets {option} itself")))
    } else if known.is_some_and(|known| !known.iter().any(|known| known == option)) {
        let file = probe.settings_file.display();
        Err(invalid(format!("{file} has no option named {option}")))
    } else {
        Ok(())
    }
}

fn invalid(message: impl Into<String>) -> CommandError {
    CommandError::Unavailable(message.into())
}

#[cfg(test)]
#[path = "bench_tests.rs"]
mod tests;
