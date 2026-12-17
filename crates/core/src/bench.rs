//! Comparing how fast a game runs with different mods or options: what a game
//! needs to measure itself, and the statistics of what it measured.

use std::path::PathBuf;

use serde::Serialize;

use crate::{ProbeOptions, WorldRound};

/// Frames longer than this are stutters, in milliseconds.
const STUTTER_MS: u32 = 50;

/// How a game measures a list: its probe mod starts a new game, goes through
/// the same phases every time and closes. The file its `round` ends with holds
/// the frames of each phase, as [`parse_phases`] reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchProbe {
    /// Options the game needs to keep playing with nobody at its window.
    pub options: Vec<ProbeOptions>,
    pub round: WorldRound,
    /// The config file of `key=value` lines whose options may be compared,
    /// relative to the data folder.
    pub settings_file: PathBuf,
    /// Options of that file the probe mod sets itself: changing them does nothing.
    pub fixed_options: &'static [&'static str],
}

/// The frames of one phase, grouped by how long each took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    pub name: String,
    /// What the game had to simulate at the end of it (e.g. enemies).
    pub entities: u32,
    /// Whether these are steps of the simulation, with frames drawn between
    /// them that weren't counted: their rate is no frame rate.
    ticks: bool,
    /// Milliseconds and how many frames took them, shortest first.
    frames: Vec<(u32, u32)>,
}

/// A number measured in a run, e.g. `idle.average_fps`.
#[derive(Debug, Clone, PartialEq)]
pub struct Measure {
    pub name: String,
    pub value: f64,
}

/// A measure over several runs, and against the same measure of the runs it
/// is compared with.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Compared {
    pub measure: String,
    pub median: f64,
    pub min: f64,
    pub max: f64,
    /// How far the median is from the other's. None without one, or when it is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change_percent: Option<f64>,
    /// Whether the two differ by more than their runs do: both have at least
    /// two, and their ranges don't overlap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clear: Option<bool>,
}

/// The phases in `text`, one per line: its name, its entities and its frames,
/// e.g. `idle 0 1:9356,2:2492` (9356 frames of 1 ms), and `ticks` after them when
/// they are steps of the simulation. Other lines are skipped.
pub fn parse_phases(text: &str) -> Vec<Phase> {
    text.lines().filter_map(parse_phase).collect()
}

fn parse_phase(line: &str) -> Option<Phase> {
    let mut words = line.split_whitespace();
    let (name, entities) = (words.next()?, words.next()?.parse().ok()?);
    let group = |group: &str| {
        let (ms, count) = group.split_once(':')?;
        Some((ms.parse().ok()?, count.parse().ok()?))
    };
    let mut frames: Vec<(u32, u32)> = words.next()?.split(',').map(group).collect::<Option<_>>()?;
    frames.sort_unstable();
    Some(Phase {
        name: name.to_string(),
        entities,
        ticks: words.next() == Some("ticks"),
        frames,
    })
}

impl Phase {
    /// Frames per second over the whole phase.
    pub fn average_fps(&self) -> Option<f64> {
        fps(&self.frames)
    }

    /// Frames per second during the slowest 1 % of the frames.
    pub fn low_fps(&self) -> Option<f64> {
        let total: u32 = self.frames.iter().map(|(_, count)| count).sum();
        let mut left = (total / 100).max(1);
        let mut slowest = Vec::new();
        for (ms, count) in self.frames.iter().rev() {
            let taken = left.min(*count);
            slowest.push((*ms, taken));
            left -= taken;
        }
        fps(&slowest)
    }

    /// Frames that took more than [`STUTTER_MS`].
    pub fn stutters(&self) -> u32 {
        let long = self.frames.iter().filter(|(ms, _)| *ms > STUTTER_MS);
        long.map(|(_, count)| count).sum()
    }

    /// The phase's measures, named after it.
    pub fn measures(&self) -> Vec<Measure> {
        let (average, low) = if self.ticks {
            ("average_ticks_per_second", "low_1_percent_ticks_per_second")
        } else {
            ("average_fps", "low_1_percent_fps")
        };
        let values = [
            (average, self.average_fps()),
            (low, self.low_fps()),
            ("stutters_over_50_ms", Some(f64::from(self.stutters()))),
        ];
        let named = values.into_iter().filter_map(|(measure, value)| {
            Some(Measure {
                name: format!("{}.{measure}", self.name),
                value: value?,
            })
        });
        named.collect()
    }
}

/// None when no time went by.
fn fps(frames: &[(u32, u32)]) -> Option<f64> {
    let count: u64 = frames.iter().map(|(_, count)| u64::from(*count)).sum();
    let time = frames
        .iter()
        .map(|(ms, count)| u64::from(*ms) * u64::from(*count))
        .sum::<u64>();
    (time > 0).then(|| 1000.0 * count as f64 / time as f64)
}

/// Every measure of `runs` against the same one of `baseline`, in the order
/// the first run that has it gives them. Numbers are rounded to one decimal.
pub fn compare(runs: &[Vec<Measure>], baseline: Option<&[Vec<Measure>]>) -> Vec<Compared> {
    let mut names: Vec<&str> = Vec::new();
    for measure in runs.iter().flatten() {
        if !names.contains(&measure.name.as_str()) {
            names.push(&measure.name);
        }
    }
    let compared = names.into_iter().filter_map(|name| {
        let own = spread(runs, name)?;
        let other = baseline.and_then(|baseline| spread(baseline, name));
        Some(Compared {
            measure: name.to_string(),
            median: rounded(own.median),
            min: rounded(own.min),
            max: rounded(own.max),
            change_percent: other.as_ref().and_then(|other| change(&own, other)),
            clear: other.as_ref().map(|other| differs(&own, other)),
        })
    });
    compared.collect()
}

struct Spread {
    runs: usize,
    median: f64,
    min: f64,
    max: f64,
}

/// The measure `name` over the runs that have it.
fn spread(runs: &[Vec<Measure>], name: &str) -> Option<Spread> {
    let found = runs.iter().flatten().filter(|measure| measure.name == name);
    let mut values: Vec<f64> = found.map(|measure| measure.value).collect();
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    let median = if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values.get(middle.checked_sub(1)?)? + values[middle]) / 2.0
    };
    Some(Spread {
        runs: values.len(),
        median,
        min: *values.first()?,
        max: *values.last()?,
    })
}

fn change(own: &Spread, other: &Spread) -> Option<f64> {
    (other.median != 0.0).then(|| rounded(100.0 * (own.median / other.median - 1.0)))
}

/// A single run says nothing of how much runs differ by themselves.
fn differs(own: &Spread, other: &Spread) -> bool {
    own.runs > 1 && other.runs > 1 && (own.min > other.max || own.max < other.min)
}

pub fn rounded(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phase(line: &str) -> Phase {
        parse_phase(line).unwrap()
    }

    #[test]
    fn phases_are_read_line_by_line_and_other_lines_are_skipped() {
        let text = "idle 0 2:10,1:90\r\n\nnothing here\nhorde 100 3:x\nhorde 100 20:5\n";
        let phases = parse_phases(text);
        assert_eq!(phases.len(), 2);
        assert_eq!((phases[0].name.as_str(), phases[0].entities), ("idle", 0));
        assert_eq!(phases[0].frames, [(1, 90), (2, 10)]);
        assert_eq!(phases[1].entities, 100);
        assert!(parse_phases("").is_empty());
    }

    #[test]
    fn the_average_is_frames_over_time_not_the_mean_of_each_frame_s_rate() {
        // 90 ms + 10 x 20 ms = 290 ms for 100 frames.
        let fps = phase("idle 0 1:90,20:10").average_fps().unwrap();
        assert!((fps - 344.827).abs() < 0.01, "{fps}");
        // Faster than the clock's millisecond: some frames take 0.
        assert_eq!(phase("idle 0 0:50,1:50").average_fps(), Some(2000.0));
        assert_eq!(phase("idle 0 0:50").average_fps(), None);
    }

    #[test]
    fn the_low_is_the_slowest_hundredth_across_groups() {
        // 200 frames: the two slowest are one of 100 ms and one of 20 ms.
        let low = phase("idle 0 1:189,20:10,100:1").low_fps().unwrap();
        assert!((low - 1000.0 * 2.0 / 120.0).abs() < 1e-9, "{low}");
        // Fewer than a hundred frames: the slowest one.
        assert_eq!(phase("idle 0 1:9,10:1").low_fps(), Some(100.0));
    }

    #[test]
    fn a_stutter_takes_more_than_fifty_milliseconds() {
        assert_eq!(phase("travel 0 1:9,50:3,51:2,400:1").stutters(), 3);
        let measures = phase("travel 0 10:100").measures();
        let names: Vec<&str> = measures.iter().map(|found| found.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "travel.average_fps",
                "travel.low_1_percent_fps",
                "travel.stutters_over_50_ms"
            ]
        );
        assert_eq!(measures[0].value, 100.0);
    }

    fn runs(name: &str, values: &[f64]) -> Vec<Vec<Measure>> {
        let measure = |value: &f64| {
            vec![Measure {
                name: name.into(),
                value: *value,
            }]
        };
        values.iter().map(measure).collect()
    }

    fn compared(values: &[f64], baseline: &[f64]) -> Compared {
        compare(&runs("fps", values), Some(&runs("fps", baseline))).remove(0)
    }

    #[test]
    fn a_measure_gets_its_median_and_range_over_the_runs() {
        let alone = compare(&runs("fps", &[30.0, 10.04, 20.0]), None).remove(0);
        assert_eq!((alone.median, alone.min, alone.max), (20.0, 10.0, 30.0));
        assert_eq!((alone.change_percent, alone.clear), (None, None));
        let even = compare(&runs("fps", &[40.0, 10.0, 20.0, 30.0]), None).remove(0);
        assert_eq!(even.median, 25.0);
        assert!(compare(&[], Some(&runs("fps", &[1.0]))).is_empty());
    }

    #[test]
    fn a_difference_is_clear_only_when_the_ranges_do_not_overlap() {
        let faster = compared(&[120.0, 130.0, 125.0], &[100.0, 110.0, 90.0]);
        assert_eq!(faster.change_percent, Some(25.0));
        assert_eq!(faster.clear, Some(true));
        assert_eq!(compared(&[50.0, 60.0], &[90.0, 100.0]).clear, Some(true));
        assert_eq!(compared(&[95.0, 130.0], &[90.0, 100.0]).clear, Some(false));
        assert_eq!(compared(&[100.0, 130.0], &[90.0, 100.0]).clear, Some(false));
    }

    #[test]
    fn one_run_is_never_a_clear_difference() {
        let one = compared(&[200.0], &[100.0, 101.0]);
        assert_eq!((one.change_percent, one.clear), (Some(99.0), Some(false)));
    }

    #[test]
    fn a_change_from_zero_has_no_percentage() {
        let stutters = compared(&[3.0, 4.0], &[0.0, 0.0]);
        assert_eq!(
            (stutters.change_percent, stutters.clear),
            (None, Some(true))
        );
    }

    #[test]
    fn a_measure_only_some_runs_have_keeps_the_others_in_order() {
        let mut both = runs("load_seconds", &[40.0, 42.0]);
        both[1].extend(runs("idle.average_fps", &[60.0]).remove(0));
        let compared = compare(&both, None);
        let names: Vec<&str> = compared.iter().map(|one| one.measure.as_str()).collect();
        assert_eq!(names, ["load_seconds", "idle.average_fps"]);
        assert_eq!(compared[1].median, 60.0);
    }

    #[test]
    fn steps_of_the_simulation_are_not_called_frames() {
        let names = |text: &str| -> Vec<String> {
            let measures = parse_phases(text)[0].measures();
            measures.into_iter().map(|measure| measure.name).collect()
        };
        assert_eq!(names("idle 0 33:30")[0], "idle.average_fps");
        let ticks = names("idle 0 33:30 ticks");
        assert_eq!(ticks[0], "idle.average_ticks_per_second");
        assert_eq!(ticks[1], "idle.low_1_percent_ticks_per_second");
    }
}
