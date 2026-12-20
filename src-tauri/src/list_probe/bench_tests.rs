use oxisort_bannerlord::Bannerlord;
use oxisort_core::GameAdapter;
use oxisort_zomboid::Zomboid;
use serde_json::json;

use super::*;
use crate::list_probe::tests::{sandbox, zomboid_fixture};

/// The variants of `ids` in a Zomboid copy with `TestLocal` installed.
fn zomboid_variants(ids: &[&str], specs: &[&str]) -> Result<Vec<Variant>, CommandError> {
    let base = sandbox(&format!("bench-{}", specs.join("").len()));
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Zomboid,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let owned = |texts: &[&str]| {
        texts
            .iter()
            .map(|text| text.to_string())
            .collect::<Vec<_>>()
    };
    let probe = Zomboid.bench_probe().unwrap();
    let found = variants(&game, &probe, &owned(ids), &owned(specs));
    fs::remove_dir_all(base).unwrap();
    found
}

#[test]
fn a_variant_changes_the_mods_and_options_of_the_list() {
    let found = zomboid_variants(
        &["TestGone"],
        &[
            "more:+TestLocal",
            "other: -TestGone, termsOfServiceVersion=2",
        ],
    )
    .unwrap();
    let names: Vec<&str> = found.iter().map(|variant| variant.name.as_str()).collect();
    assert_eq!(names, ["baseline", "more", "other"]);
    assert_eq!(found[0].ids, ["TestGone"]);
    assert_eq!(found[1].ids, ["TestGone", "TestLocal"]);
    assert!(found[2].ids.is_empty());
    assert_eq!(
        found[2].options,
        [("termsOfServiceVersion".to_string(), "2".to_string())]
    );
}

#[test]
fn a_variant_that_cannot_change_anything_is_refused_before_the_game_starts() {
    assert!(matches!(
        zomboid_variants(&[], &["a:+Missing"]),
        Err(CommandError::UnknownMod(id)) if id == "Missing"
    ));
    for (specs, why) in [
        (vec!["a:+TestLocal"], "TestLocal is already in the list"),
        (vec!["ab:-Missing"], "Missing isn't in the list"),
        (
            vec!["abc:vsyn=false"],
            "options.ini has no option named vsyn",
        ),
        (vec!["abcd:vsync=false"], "every run sets vsync itself"),
        (vec!["abcde:"], "a change is"),
        (vec!["abcdefg"], "a variant is"),
        (vec![":-TestLocal,x=1"], "a variant is"),
        (
            vec!["baseline:-TestLocal"],
            "two variants are named baseline",
        ),
    ] {
        match zomboid_variants(&["TestLocal"], &specs) {
            Err(CommandError::Unavailable(message)) => {
                assert!(message.contains(why), "{specs:?}: {message}");
            }
            other => panic!("{specs:?}: {other:?}"),
        }
    }
}

#[test]
fn a_game_without_a_bench_probe_is_refused_and_nothing_is_prepared() {
    let base = sandbox("bench-unsupported");
    let (settings, paths, mods) = zomboid_fixture(&base);
    let game = ProbeGame {
        adapter: &Bannerlord,
        settings: &settings,
        paths: &paths,
        mods: &mods,
    };
    let dir = base.join("list-test");
    let request = BenchRequest {
        runs: 1,
        variants: Vec::new(),
    };
    let result = run(&game, &dir, &[], &request, Duration::from_secs(1));
    assert!(matches!(result, Err(CommandError::Unavailable(why)) if why.contains("can't measure")));
    assert!(!dir.exists());
    fs::remove_dir_all(base).unwrap();
}

fn plain(name: &str) -> Variant {
    Variant {
        name: name.into(),
        ids: Vec::new(),
        options: Vec::new(),
    }
}

#[test]
fn variants_take_turns() {
    let variants = [plain("baseline"), plain("other")];
    let mut order = Vec::new();
    let done = in_turns(&variants, 2, |number, variant| {
        order.push(format!("{number} {}", variant.name));
        Ok(number)
    });
    assert_eq!(order, ["1 baseline", "2 other", "3 baseline", "4 other"]);
    assert_eq!(done.unwrap(), [[1, 3], [2, 4]]);
}

/// A run whose `idle` phase had 1000 frames of `ms` milliseconds.
fn ran(outcome: ProbeOutcome, ms: u32) -> BenchRun {
    let report = ProbeReport {
        outcome,
        seconds: 150,
        mods_with_errors: Vec::new(),
        errors: Vec::new(),
        not_loaded: Vec::new(),
        disabled: Vec::new(),
        limited: Vec::new(),
        not_approved: Vec::new(),
        skipped: Vec::new(),
        folder: None,
        log: None,
        dialog: None,
    };
    let load = Measure {
        name: "load_seconds".into(),
        value: 40.04,
    };
    let phases = parse_phases(&format!("idle 7 {ms}:1000"));
    bench_run(report, vec![load], &phases)
}

#[test]
fn each_variant_is_compared_with_the_list_over_its_good_runs_only() {
    let loaded = |ms| ran(ProbeOutcome::Loaded, ms);
    let report = report(
        vec![plain("baseline"), plain("faster"), plain("broken")],
        vec![
            vec![loaded(10), loaded(20), loaded(20)],
            vec![loaded(5), loaded(4), ran(ProbeOutcome::Crashed, 1)],
            vec![ran(ProbeOutcome::Closed, 1)],
        ],
    );
    let [baseline, faster, broken] = report.variants.as_slice() else {
        panic!("one report per variant");
    };
    assert_eq!((baseline.good_runs, baseline.problem), (3, None));
    assert_eq!(
        json!(baseline.measures[1]),
        json!({ "measure": "idle.average_fps", "median": 50.0, "min": 50.0, "max": 100.0 })
    );
    assert_eq!((faster.good_runs, faster.runs.len()), (2, 3));
    assert_eq!(
        json!(faster.measures[1]),
        json!({ "measure": "idle.average_fps", "median": 225.0, "min": 200.0, "max": 250.0,
            "change_percent": 350.0, "clear": true })
    );
    assert_eq!(json!(faster.measures[0])["clear"], json!(false));
    assert_eq!(broken.problem, Some(NO_GOOD_RUN));
    assert!(broken.measures.is_empty());
    assert_eq!(broken.runs.len(), 1);
}

#[test]
fn a_run_s_json_names_its_measures_and_what_each_phase_simulated() {
    let run = json!(ran(ProbeOutcome::Loaded, 10));
    assert_eq!(run["outcome"], "loaded");
    assert_eq!(run["entities"], json!({ "idle": 7 }));
    assert_eq!(
        run["measures"],
        json!({ "load_seconds": 40.0, "idle.average_fps": 100.0,
            "idle.low_1_percent_fps": 100.0, "idle.stutters_over_50_ms": 0.0 })
    );
}
