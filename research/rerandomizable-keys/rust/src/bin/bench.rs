// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Wall-clock medians on the machine it runs on, at the five sets.
//!
//!     bench [RUNS] [LEAK_RUNS]
//!
//! One thread, the four test keys of each set in turn, `RUNS` calls a
//! set (default 201), the tweaks of the seeded list. The figures are
//! this machine's; they are not the floor device's.
//!
//! - `BENCH`: `check_public` and `rerandomize_public` (part 2's line).
//! - `WALK`: the walk from a checked key in variable time, by fixed work
//!   with row 8 off, and by fixed work with row 8 in its variable form.
//! - `STAGE`: the same walks by stage, in both implementations.
//! - `ROW4`: row 4 for one candidate.
//! - `ROW8FIXED`: what row 8 would cost by fixed work. It is not built
//!   (`SPEC.md` B.9): `2·N` character tests and `6e` doublings on a
//!   derived key stand in for it here, and nowhere in the library.
//! - `LEAK`: the variable-time walk's median by row 4's `n`, and row 4's
//!   own time in it, over `LEAK_RUNS` calls (default 2001).

#[path = "common/staged.rs"]
mod staged;

use rerandomizable_keys_walk::fixed::field::{Fe, FixedSet};
use rerandomizable_keys_walk::fixed::xonly as fixed_xonly;
use rerandomizable_keys_walk::fixed::{cases, FixedKey, Observer, Row8, Stage, SECOND_POINT_BOUND};
use rerandomizable_keys_walk::vectors::{rows, unhex, SETS};
use rerandomizable_keys_walk::xonly::Scale;
use rerandomizable_keys_walk::{at_fixed_set, check_public, rerandomize_public};
use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

const SEED: u64 = 20_261_231;

type Public<S> = <S as FixedSet>::Public;

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).expect("a time"));
    samples[samples.len() / 2]
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1e3
}

/// The time each stage took, in milliseconds.
struct Laps {
    last: Instant,
    stages: BTreeMap<Stage, f64>,
}

impl Laps {
    fn new() -> Self {
        Self {
            last: Instant::now(),
            stages: BTreeMap::new(),
        }
    }

    fn lap(&mut self, stage: Stage) {
        let now = Instant::now();
        *self.stages.entry(stage).or_insert(0.0) += (now - self.last).as_secs_f64() * 1e3;
        self.last = now;
    }
}

impl Observer for Laps {
    fn after(&mut self, stage: Stage) {
        self.lap(stage);
    }
}

/// `N` of row 8's fixed-work cost (`SPEC.md` B.10): the candidates a
/// fixed-work basis search would test, twice.
fn row_8_candidates(name: &str) -> u32 {
    match name {
        "p248" => 256,
        "p324" | "p376" => 384,
        "p500" => 512,
        _ => 768,
    }
}

fn run<S: FixedSet>(name: &str, keys: &[Vec<u8>], runs: usize, leak_runs: usize) {
    let e = <Public<S> as prism_field::ParameterSet>::E;
    let checked: Vec<_> = keys
        .iter()
        .map(|key| check_public::<Public<S>>(key).expect("a test key"))
        .collect();
    let fixed: Vec<_> = checked
        .iter()
        .map(|key| FixedKey::<S>::from_checked(key).expect("a fixed-work key"))
        .collect();

    // Part 2's line.
    let (mut check, mut whole) = (Vec::new(), Vec::new());
    // The walk from a checked key, three ways.
    let (mut variable, mut off, mut with_row_8) = (Vec::new(), Vec::new(), Vec::new());
    let mut variable_stages: BTreeMap<Stage, Vec<f64>> = BTreeMap::new();
    let mut fixed_stages: BTreeMap<Stage, Vec<f64>> = BTreeMap::new();
    let (mut variable_candidate, mut row_8_fixed) = (Vec::new(), Vec::new());
    for index in 0..runs {
        let key = &keys[index % keys.len()];
        let (held, held_fixed) = (&checked[index % keys.len()], &fixed[index % keys.len()]);
        let tweak = cases::tweak(SEED, index as u64);

        let start = Instant::now();
        black_box(check_public::<Public<S>>(black_box(key))).expect("a test key");
        check.push(ms(start));
        let start = Instant::now();
        black_box(rerandomize_public::<Public<S>>(
            black_box(key),
            black_box(&tweak),
        ))
        .expect("a walk");
        whole.push(ms(start));

        let start = Instant::now();
        let bytes = black_box(held.rerandomize(black_box(&tweak), &mut Scale::none(), None))
            .expect("a walk");
        variable.push(ms(start));
        let start = Instant::now();
        let derived =
            black_box(held_fixed.rerandomize(black_box(&tweak), Row8::Off)).expect("a walk");
        off.push(ms(start));
        assert_eq!(
            derived.as_bytes(),
            &bytes[..],
            "{name}: the two walks agree"
        );
        let start = Instant::now();
        black_box(held_fixed.rerandomize(black_box(&tweak), Row8::Variable)).expect("a walk");
        with_row_8.push(ms(start));

        // By stage.
        let mut laps = Laps::new();
        let (staged_bytes, n) = staged::walk(held, black_box(&tweak), &mut |stage| laps.lap(stage));
        assert_eq!(staged_bytes, bytes, "{name}: the staged walk is the walk");
        variable_candidate.push(laps.stages[&Stage::Row4] / f64::from(n));
        for (stage, time) in laps.stages {
            variable_stages.entry(stage).or_default().push(time);
        }
        let mut laps = Laps::new();
        black_box(held_fixed.rerandomize_observed(black_box(&tweak), Row8::Variable, &mut laps))
            .expect("a walk");
        for (stage, time) in laps.stages {
            fixed_stages.entry(stage).or_default().push(time);
        }

        // Row 8 by fixed work, costed: 2·N character tests of the kind
        // row 4 makes and 6e doublings, on the derived key.
        let a = <S::Ext as Fe>::decode(derived.as_bytes()).expect("a derived key");
        let unit = held_fixed.unit();
        let count = row_8_candidates(name);
        let start = Instant::now();
        let (mut x, mut found) = (<S::Ext as Fe>::zero(), 0u64);
        for _ in 0..2 * count {
            x = x.add(unit);
            let value = x.square().add(a.mul(x)).add(<S::Ext as Fe>::one());
            found += value.is_square().choose_u64(0, 1);
        }
        let curve = fixed_xonly::Curve::from_coefficient(a);
        let point = fixed_xonly::double_times(curve, fixed_xonly::Point::affine(x), 6 * e);
        black_box((found, point));
        row_8_fixed.push(ms(start));
    }
    let (variable, off, with_row_8) = (median(variable), median(off), median(with_row_8));
    println!(
        "BENCH {name}: {runs} calls; median check_public {:.3} ms; rerandomize_public {:.3} ms",
        median(check),
        median(whole),
    );
    println!(
        "WALK {name}: {runs} calls; from a checked key: variable {variable:.3} ms; fixed, row 8 off \
         {off:.3} ms ({:.2}x); fixed, row 8 variable {with_row_8:.3} ms ({:.2}x)",
        off / variable,
        with_row_8 / variable,
    );
    let (mut variable_sum, mut fixed_sum) = (0.0, 0.0);
    for stage in Stage::ALL {
        let (v, f) = (
            median(variable_stages[&stage].clone()),
            median(fixed_stages[&stage].clone()),
        );
        variable_sum += v;
        fixed_sum += f;
        println!(
            "STAGE {name} {}: variable {:.1} us; fixed {:.1} us",
            stage.name(),
            v * 1e3,
            f * 1e3
        );
    }
    println!(
        "STAGE {name} sum of the medians: variable {:.1} us; fixed {:.1} us",
        variable_sum * 1e3,
        fixed_sum * 1e3
    );
    println!(
        "ROW4 {name}: one candidate: variable {:.2} us; fixed {:.2} us ({} candidates every walk)",
        median(variable_candidate) * 1e3,
        median(fixed_stages[&Stage::Row4].clone()) * 1e3 / f64::from(SECOND_POINT_BOUND),
        SECOND_POINT_BOUND,
    );
    let row_8_fixed = median(row_8_fixed);
    println!(
        "ROW8FIXED {name}: 2·{} character tests and {} doublings: {row_8_fixed:.3} ms; {:.2}x the \
         fixed walk with row 8 off; row 8 variable is {:.3} ms",
        row_8_candidates(name),
        6 * e,
        row_8_fixed / off,
        median(fixed_stages[&Stage::Row8].clone()),
    );

    // The size of row 4's leak: the variable-time walk by n, and row 4's
    // own time in it.
    let mut by_n: BTreeMap<u16, (Vec<f64>, Vec<f64>)> = BTreeMap::new();
    for index in 0..leak_runs {
        let held = &checked[index % keys.len()];
        let tweak = cases::tweak(SEED, index as u64);
        let mut laps = Laps::new();
        let (_, n) = staged::walk(held, &tweak, &mut |stage| laps.lap(stage));
        let start = Instant::now();
        black_box(held.rerandomize(black_box(&tweak), &mut Scale::none(), None)).expect("a walk");
        let entry = by_n.entry(n.min(4)).or_default();
        entry.0.push(ms(start));
        entry.1.push(laps.stages[&Stage::Row4]);
    }
    let cells: Vec<String> = by_n
        .into_iter()
        .map(|(n, (walks, row_4))| {
            let label = if n == 4 {
                ">=4".to_owned()
            } else {
                n.to_string()
            };
            format!(
                "n {label}: walk {:.4} ms, row 4 alone {:.1} us ({} walks)",
                median(walks.clone()),
                median(row_4) * 1e3,
                walks.len()
            )
        })
        .collect();
    println!(
        "LEAK {name}: {leak_runs} calls; variable walk by row 4's n: {}",
        cells.join("; ")
    );
}

fn main() {
    let argument = |index: usize, default: usize| {
        std::env::args()
            .nth(index)
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    };
    let (runs, leak_runs) = (argument(1, 201), argument(2, 2001));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vectors/keys.tsv");
    let text = std::fs::read_to_string(&path).expect("vectors/keys.tsv");
    for name in SETS {
        let keys: Vec<Vec<u8>> = rows(&text)
            .iter()
            .filter(|cells| cells[0] == name)
            .map(|cells| unhex(cells[1]).expect("hex"))
            .collect();
        at_fixed_set!(name, run(name, &keys, runs, leak_runs));
    }
}
