// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Operation counts of the variable-time walk from a checked key, by
//! stage, at the five sets: part 4's cost table.
//!
//!     cargo run --release --features variable-counts,prism-field/op-count \
//!         --bin variable_counts -- [RUNS]
//!
//! `prism-field`'s counter is measuring equipment and no manifest turns
//! it on (`scripts/ci/check_op_count_isolation.py`): the command line
//! asks for it. The counts are of `F_p²` operations, as the fixed-work
//! walk's are (`fixed_counts_constant`); they vary with the tweak, so
//! the least, the median and the greatest of `RUNS` walks are printed
//! (default 201, over the four test keys, the tweaks of the seeded list).

#[path = "common/staged.rs"]
mod staged;

use prism_field::ops::{self, Counts};
use rerandomizable_keys_walk::fixed::{cases, Stage};
use rerandomizable_keys_walk::vectors::{rows, unhex, SETS};
use rerandomizable_keys_walk::xonly::Scale;
use rerandomizable_keys_walk::{at_set, check_public};
use std::collections::BTreeMap;
use std::path::PathBuf;

const SEED: u64 = 20_261_231;

fn taken() -> [u64; 5] {
    let sum = ops::take()
        .iter()
        .fold(Counts::default(), |sum, slot| sum.plus(slot.ext));
    [sum.mul, sum.square, sum.inv, sum.sqrt, sum.is_square]
}

fn spread(mut values: Vec<u64>) -> String {
    values.sort_unstable();
    let (least, median, greatest) = (
        values[0],
        values[values.len() / 2],
        values[values.len() - 1],
    );
    if least == greatest {
        format!("{median}")
    } else {
        format!("{least}/{median}/{greatest}")
    }
}

fn run<L: prism_field::ParameterSet>(name: &str, keys: &[Vec<u8>], runs: usize) {
    let checked: Vec<_> = keys
        .iter()
        .map(|key| check_public::<L>(key).expect("a test key"))
        .collect();
    let mut by_stage: BTreeMap<Stage, Vec<[u64; 5]>> = BTreeMap::new();
    let mut totals = Vec::new();
    for index in 0..runs {
        let key = &checked[index % checked.len()];
        let tweak = cases::tweak(SEED, index as u64);
        let mut walk: BTreeMap<Stage, [u64; 5]> = BTreeMap::new();
        let _ = ops::take();
        let (bytes, _) = staged::walk(key, &tweak, &mut |stage| {
            let counts = taken();
            let entry = walk.entry(stage).or_insert([0; 5]);
            for (sum, count) in entry.iter_mut().zip(counts) {
                *sum += count;
            }
        });
        let own = key
            .rerandomize(&tweak, &mut Scale::none(), None)
            .expect("a walk");
        assert_eq!(bytes, own, "{name}: the staged walk is the walk");
        let mut total = [0u64; 5];
        for (stage, counts) in &walk {
            by_stage.entry(*stage).or_default().push(*counts);
            for (sum, count) in total.iter_mut().zip(counts) {
                *sum += count;
            }
        }
        totals.push(total);
    }
    let names = ["mul", "square", "invert", "sqrt", "character"];
    let line = |label: &str, samples: &[[u64; 5]]| {
        let cells: Vec<String> = names
            .iter()
            .enumerate()
            .map(|(op, name)| format!("{name} {}", spread(samples.iter().map(|s| s[op]).collect())))
            .collect();
        println!("VCOUNTS {name} {label}: {}", cells.join(", "));
    };
    for stage in Stage::ALL {
        line(stage.name(), &by_stage[&stage]);
    }
    line("walk", &totals);
}

fn main() {
    let runs = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(201);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vectors/keys.tsv");
    let text = std::fs::read_to_string(&path).expect("vectors/keys.tsv");
    println!("VCOUNTS least/median/greatest of {runs} walks a set, F_p² operations");
    for name in SETS {
        let keys: Vec<Vec<u8>> = rows(&text)
            .iter()
            .filter(|cells| cells[0] == name)
            .map(|cells| unhex(cells[1]).expect("hex"))
            .collect();
        at_set!(name, run(name, &keys, runs));
    }
}
