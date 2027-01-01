// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! `fixed_counts_constant` (`SPEC.md` section G, part 4). It needs the
//! counting wrapper:
//!
//!     cargo test --release --features fixed-counts --test part4_counts -- --nocapture
//!
//! The counts it prints are the operation counts of the fixed-work walk,
//! by stage, at each set.

use prism_field::ParameterSet;
use rerandomizable_keys_walk::fixed::cases::{edges, tweak};
use rerandomizable_keys_walk::fixed::field::{counts, FixedSet, Op};
use rerandomizable_keys_walk::fixed::{Drawn, FixedKey, Observer, Row8, Stage};
use rerandomizable_keys_walk::vectors::{rows, unhex, SETS};
use rerandomizable_keys_walk::{at_fixed_set, check_public};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The seed and the number of fresh tweaks a key of `fixed_work_agrees`.
const SEED: u64 = 20_261_231;
const FRESH: u64 = 1_000;

// This file is built only with the feature that counts.
const _: () = assert!(counts::ENABLED);

type Counts = BTreeMap<Stage, [u64; 6]>;

/// Adds this thread's counts to the stage that just ended.
#[derive(Default)]
struct Counter(Counts);

impl Observer for Counter {
    fn after(&mut self, stage: Stage) {
        let taken = counts::take();
        let entry = self.0.entry(stage).or_insert([0; 6]);
        for (sum, count) in entry.iter_mut().zip(taken) {
            *sum += count;
        }
    }
}

fn vectors(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../vectors")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The counts of every walk of `fixed_work_agrees` and
/// `fixed_work_edges` on one key, in one form of row 8: all equal, and
/// returned once.
fn counts_on<S: FixedSet>(
    set: &str,
    key: &[u8],
    tweaks: &[Vec<u8>],
    row_8: Row8,
) -> (Counts, usize) {
    let checked = check_public::<S::Public>(key).expect("a checked key");
    let fixed = FixedKey::<S>::from_checked(&checked).expect("a fixed-work key");
    let mut reference: Option<Counts> = None;
    let mut walks = 0;
    let mut same = |counter: Counter, what: &str| {
        match &reference {
            None => reference = Some(counter.0),
            Some(expected) => assert_eq!(&counter.0, expected, "{set}: {row_8:?}, {what}"),
        }
        walks += 1;
    };
    for tweak in tweaks {
        let _ = counts::take();
        let mut counter = Counter::default();
        fixed
            .rerandomize_observed(tweak, row_8, &mut counter)
            .expect("a walk");
        same(counter, "a tweak");
    }
    for edge in edges(<S::Public as ParameterSet>::E) {
        let drawn = Drawn::new::<S>(edge.d, &edge.k1, &edge.k2).expect("drawn values");
        let _ = counts::take();
        let mut counter = Counter::default();
        // The entry from a tweak passes `Stream` first; it has no field
        // operation, and the entry from drawn values does not pass it.
        counter.after(Stage::Stream);
        fixed.walk(&drawn, row_8, &mut counter).expect("a walk");
        same(counter, "an edge");
    }
    (reference.expect("at least one walk"), walks)
}

fn fixed_counts_constant_at<S: FixedSet>(set: &str) {
    let text = vectors("keys.tsv");
    let keys: Vec<Vec<u8>> = rows(&text)
        .iter()
        .filter(|cells| cells[0] == set)
        .map(|cells| unhex(cells[1]).expect("hex"))
        .collect();
    assert_eq!(keys.len(), 4);
    // The committed walks' tweaks, by key.
    let committed = vectors(&format!("{set}.tsv"));
    let committed = rows(&committed);
    assert_eq!(committed.len(), 24);
    for row_8 in [Row8::Off, Row8::Variable] {
        let results: Vec<(Counts, usize)> = std::thread::scope(|scope| {
            let handles: Vec<_> = keys
                .iter()
                .enumerate()
                .map(|(number, key)| {
                    let mut tweaks: Vec<Vec<u8>> = committed
                        .iter()
                        .filter(|cells| unhex(cells[1]).as_deref() == Some(key.as_slice()))
                        .map(|cells| unhex(cells[2]).expect("hex"))
                        .collect();
                    tweaks.extend(
                        (0..FRESH)
                            .map(|index| tweak(SEED, 1_000_000 * number as u64 + index).to_vec()),
                    );
                    scope.spawn(move || counts_on::<S>(set, key, &tweaks, row_8))
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("a thread"))
                .collect()
        });
        let walks: usize = results.iter().map(|(_, walks)| walks).sum();
        assert_eq!(walks, 24 + 4 * FRESH as usize + 4 * 48, "{set}: every walk");
        // The same counts on every key, too.
        let (reference, _) = &results[0];
        for (counts, _) in &results {
            assert_eq!(counts, reference, "{set}: {row_8:?}, across keys");
        }
        let mut total = [0u64; 6];
        for stage in Stage::ALL {
            let Some(counts) = reference.get(&stage) else {
                assert!(
                    stage == Stage::Row8 && row_8 == Row8::Off,
                    "{set}: {row_8:?} passes {stage:?}"
                );
                continue;
            };
            for (sum, count) in total.iter_mut().zip(counts) {
                *sum += count;
            }
            println!(
                "COUNTS {set} {row_8:?} {:<12} {}",
                stage.name(),
                Op::ALL
                    .iter()
                    .zip(counts)
                    .map(|(op, count)| format!("{} {count}", op.name()))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        println!(
            "COUNTS {set} {row_8:?} {:<12} {} ({walks} walks, all equal)",
            "total",
            Op::ALL
                .iter()
                .zip(total)
                .map(|(op, count)| format!("{} {count}", op.name()))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

#[test]
fn fixed_counts_constant() {
    for set in SETS {
        at_fixed_set!(set, fixed_counts_constant_at(set));
    }
}
