// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Wall-clock medians of `check_public` and `rerandomize_public` on the
//! machine it runs on, at the five sets.
//!
//!     bench [RUNS]
//!
//! One thread, the four test keys of each set in turn, `RUNS` calls a
//! set (default 201). The figures are this machine's and variable-time
//! code's; they are not the floor device's and not a fixed-work walk's.

use rerandomizable_keys_walk::at_set;
use rerandomizable_keys_walk::vectors::{rows, unhex, SETS};
use rerandomizable_keys_walk::xonly::Scale;
use rerandomizable_keys_walk::{check_public, rerandomize_public};
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).expect("a time"));
    samples[samples.len() / 2]
}

fn run<L: prism_field::ParameterSet>(name: &str, keys: &[Vec<u8>], runs: usize) {
    let (mut check, mut whole, mut held) = (Vec::new(), Vec::new(), Vec::new());
    for index in 0..runs {
        let key = &keys[index % keys.len()];
        let mut tweak = [0u8; 32];
        tweak[..8].copy_from_slice(&(index as u64).to_le_bytes());
        let start = Instant::now();
        let checked = black_box(check_public::<L>(black_box(key))).expect("a test key");
        check.push(start.elapsed().as_secs_f64() * 1e3);
        let start = Instant::now();
        black_box(rerandomize_public::<L>(black_box(key), black_box(&tweak))).expect("a walk");
        whole.push(start.elapsed().as_secs_f64() * 1e3);
        let start = Instant::now();
        black_box(checked.rerandomize(black_box(&tweak), &mut Scale::none(), None))
            .expect("a walk");
        held.push(start.elapsed().as_secs_f64() * 1e3);
    }
    println!(
        "BENCH {name}: {runs} calls; median check_public {:.3} ms; rerandomize_public {:.3} ms; \
         rerandomize from a checked key {:.3} ms",
        median(check),
        median(whole),
        median(held)
    );
}

fn main() {
    let runs = std::env::args()
        .nth(1)
        .and_then(|text| text.parse().ok())
        .unwrap_or(201);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../vectors/keys.tsv");
    let text = std::fs::read_to_string(&path).expect("vectors/keys.tsv");
    for name in SETS {
        let keys: Vec<Vec<u8>> = rows(&text)
            .iter()
            .filter(|cells| cells[0] == name)
            .map(|cells| unhex(cells[1]).expect("hex"))
            .collect();
        at_set!(name, run(name, &keys, runs));
    }
}
