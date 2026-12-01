// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

use prism_ideal::reduce::{Basis, Bounds, Class, ReductionSet, Schedule};
use std::hint::black_box;
use std::time::Instant;

#[cfg(test)]
#[path = "intersection_oracle.rs"]
mod intersection_oracle;

#[path = "../../tests/support/corpus_rows.rs"]
mod corpus_rows;
use corpus_rows::ReductionRow;

#[path = "g7.rs"]
mod g7;

#[cfg(test)]
#[path = "../../tests/support/signer_fixtures.rs"]
mod signer_fixtures;

struct Fixture<const W: usize> {
    class: Class,
    row: ReductionRow<W>,
}

impl<const W: usize> Fixture<W> {
    fn parse(line: &str) -> Self {
        let row = ReductionRow::parse(line);
        let token = &row.class;
        let class = Class::from_token(token).unwrap_or_else(|| panic!("unknown class {token}"));
        Self { class, row }
    }
}

const SCHEDULES: [Schedule; 2] = [Schedule::StepTable, Schedule::Pr45Baseline];

/// Smoke-bench samples per schedule. Odd, so each schedule leads the pair
/// once more than it follows across the whole run. This is not the leakage
/// measurement; that one is [`contrasts`].
const SMOKE_SAMPLES: usize = 41;

/// Repeats per fixture contrast. Two is the smallest sample whose standard
/// deviation is defined. The published run passes a larger count.
const MIN_CONTRAST_REPEATS: usize = 2;

/// First row of the class in corpus order. The same index as
/// `REFERENCE_INDEX` in `scripts/stage2c_fixtures.py`.
const REFERENCE_INDEX: usize = 0;

#[derive(Clone, Copy)]
pub enum Mode {
    Check,
    G7(g7::Experiment),
    Bench,
    Timing { repeats: usize },
}

pub fn mode() -> Mode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => Mode::Check,
        [mode] if mode == "bench" => Mode::Bench,
        [mode, repeats] if mode == "timing" => {
            let repeats = repeats.parse::<usize>().expect("repeat count");
            assert!(
                repeats >= MIN_CONTRAST_REPEATS,
                "a contrast needs at least {MIN_CONTRAST_REPEATS} repeats"
            );
            Mode::Timing { repeats }
        }
        _ => Mode::G7(g7::Experiment::parse(&args)),
    }
}

/// Even repeats run the reference first. The summarizer rejects a row that
/// breaks this, so the file cannot claim an order the binary did not run.
fn reference_runs_first(repeat: usize) -> bool {
    repeat.is_multiple_of(2)
}

/// Nanoseconds to admit `case`, reduce it on `schedule`, and drop the inputs
/// and the result. Cloning into the black-boxed tuple happens before the
/// clock starts.
fn time_reduction<const W: usize, const D: usize>(
    case: &Fixture<W>,
    bounds: &Bounds<W, D>,
    schedule: Schedule,
) -> u128 {
    let input = black_box((
        case.row.norm.clone(),
        case.row.u.clone(),
        case.row.v.clone(),
    ));
    let started = Instant::now();
    let (norm, u, v) = input;
    drop(black_box(
        Basis::from_intersection(&norm, u, v, case.class, bounds).reduce(schedule),
    ));
    drop(norm);
    started.elapsed().as_nanos()
}

fn of_class<const W: usize>(fixtures: &[Fixture<W>], class: Class) -> Vec<&Fixture<W>> {
    fixtures
        .iter()
        .filter(|fixture| fixture.class == class)
        .collect()
}

/// One paired difference per other fixture, repeated `repeats` times.
///
/// The pair is always the reference row against one later row of the same
/// class, schedule, and width. Repeating a four-fixture mixture and calling
/// the draw count an independent sample is a different experiment; this is
/// not that experiment.
fn contrasts<const W: usize, const D: usize>(
    name: &str,
    cases: &[&Fixture<W>],
    bounds: &Bounds<W, D>,
    repeats: usize,
) {
    assert!(
        cases.len() > REFERENCE_INDEX + 1,
        "a contrast needs the reference and another fixture"
    );
    let reference = cases[REFERENCE_INDEX];
    for case in cases {
        black_box(time_reduction(case, bounds, Schedule::StepTable));
    }
    for (index, other) in cases.iter().enumerate().skip(REFERENCE_INDEX + 1) {
        for repeat in 0..repeats {
            let reference_first = reference_runs_first(repeat);
            let (first, second) = if reference_first {
                (reference, *other)
            } else {
                (*other, reference)
            };
            let first_ns = time_reduction(first, bounds, Schedule::StepTable);
            let second_ns = time_reduction(second, bounds, Schedule::StepTable);
            let (reference_ns, other_ns) = if reference_first {
                (first_ns, second_ns)
            } else {
                (second_ns, first_ns)
            };
            println!(
                "timing,{name},{},{},{index},{repeat},{reference_first},{reference_ns},{other_ns}",
                reference.class.token(),
                Schedule::StepTable.token(),
            );
        }
    }
}

/// Print the set's public counts, then time its rows if asked to.
///
/// The comparisons with the oracle's recorded values are tests of the crate
/// (`prism-ideal/src/corpus.rs`). This entry only reads the same files, so
/// the log it prints states what was timed.
pub fn run<S: ReductionSet<W, D>, const W: usize, const D: usize>(
    corpus: &str,
    ideals: &str,
    mode: Mode,
) {
    if matches!(mode, Mode::G7(_)) && S::NAME != "p248" {
        return;
    }
    let bounds = Bounds::new::<S>().expect("the set's bounds");
    let fixtures: Vec<_> = corpus.lines().map(Fixture::parse).collect();
    println!(
        "stage2d {} secret_steps={} guarded_intersections={}",
        S::NAME,
        S::SECRET_IDEAL_STEPS,
        ideals.lines().count()
    );
    // CI compares these schedules to the independent count oracle.
    println!(
        "stage2c {} limbs={} guarded={} generic={} bases={}",
        S::NAME,
        S::LIMBS,
        bounds.steps(Class::Guarded).count(Schedule::StepTable),
        bounds.steps(Class::Generic).count(Schedule::StepTable),
        fixtures.len()
    );
    match mode {
        Mode::Check => {}
        Mode::G7(experiment) => g7::run::<S, W, D>(experiment, &fixtures, ideals, &bounds),
        Mode::Timing { repeats } => {
            for class in [Class::Guarded, Class::Generic] {
                contrasts(S::NAME, &of_class(&fixtures, class), &bounds, repeats);
            }
        }
        Mode::Bench => {
            // Paired smoke measurement on committed inputs. Alternate which
            // schedule runs first so a warm cache does not always favor the
            // shorter one. The interval is the same `time_reduction` as `contrasts`.
            for class in [Class::Guarded, Class::Generic] {
                let cases = of_class(&fixtures, class);
                let mut times = [Vec::new(), Vec::new()];
                for i in 0..SMOKE_SAMPLES {
                    let fixture = cases[i % cases.len()];
                    for j in [i % 2, 1 - i % 2] {
                        times[j].push(time_reduction(fixture, &bounds, SCHEDULES[j]));
                    }
                }
                for (schedule, mut samples) in SCHEDULES.into_iter().zip(times) {
                    let steps = bounds.steps(class).count(schedule);
                    samples.sort();
                    let median = std::time::Duration::from_nanos(
                        u64::try_from(samples[samples.len() / 2]).expect("sample fits in u64"),
                    );
                    println!(
                        "{} {} {}, {steps} steps, median {median:?} including setup and drop ({} samples)",
                        S::NAME,
                        class.token(),
                        schedule.token(),
                        samples.len()
                    );
                }
            }
        }
    }
}
