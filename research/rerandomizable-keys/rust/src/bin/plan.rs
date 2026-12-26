// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The plan of section F's positive control: which committed signatures
//! it starts from and which tweaks it walks.
//!
//!     plan [KEYS [LIMIT]] > ../vectors/control_plan.tsv
//!
//! 1. Every committed accepted signature is put to `check_public`. The
//!    ones whose key is in its least model are the control's inputs;
//!    they are listed on standard error with their keys.
//! 2. At each set, for the first `KEYS` distinct keys (2 when not
//!    given), tweaks `0, 1, 2, …` (`control::tweak`) are walked with
//!    `rerandomize_public`. The first tweak of each `d` whose challenge
//!    degree under the derived key is composite is an `ordinary` run,
//!    and the first whose degree is prime is a `prime` run. No tweak
//!    past `LIMIT` (4,000 when not given) is tried.
//!
//! Whether the degree is prime is read from the verifier, with no change
//! to it: `verify` on the derived key, the original message and the
//! unmoved signature makes its `Composite` refusal (row 13 of the crate
//! documentation's table) before any check that involves the
//! signature's points, and the rows before it pass for a signature that
//! was accepted and a key `check_public` accepts. So a refusal other
//! than `Composite` says the degree is prime. The name is recorded.

use prism_field::ParameterSet;
use rerandomizable_keys_walk::at_set;
use rerandomizable_keys_walk::control::{committed, tweak, Committed};
use rerandomizable_keys_walk::vectors::hex;
use rerandomizable_keys_walk::xonly::Scale;
use rerandomizable_keys_walk::{check_public, Trace};
use std::collections::BTreeMap;

fn least<L: ParameterSet>(key: &[u8]) -> bool {
    check_public::<L>(key).is_ok()
}

fn plan<L: ParameterSet>(set: &str, sources: &[&Committed], limit: u64) {
    for source in sources {
        let key = check_public::<L>(&source.key).expect("a key in its least model");
        let mut wanted: BTreeMap<String, ()> = ["0", "1", "2", "prime"]
            .into_iter()
            .map(|kind| (kind.to_string(), ()))
            .collect();
        for index in 0..limit {
            if wanted.is_empty() {
                break;
            }
            let mut trace = Trace::default();
            let derived = key
                .rerandomize(&tweak(index), &mut Scale::none(), Some(&mut trace))
                .expect("the walk returns a key");
            let d = trace.d.clone().expect("the walk drew d");
            let unmoved = prism_verify::verify::<L>(&derived, &source.message, &source.signature)
                .expect_err("verify refuses the unmoved signature under a derived key");
            let composite = unmoved == prism_verify::VerifyError::Composite;
            let kind = if composite {
                d.clone()
            } else {
                "prime".to_string()
            };
            if wanted.remove(&kind).is_none() {
                continue;
            }
            println!(
                "{set}\t{}\t{}\t{}\t{d}\t{}\t{}\t{unmoved:?}",
                source.name,
                if composite { "ordinary" } else { "prime" },
                hex(&tweak(index)),
                hex(&derived),
                index + 1,
            );
        }
        if !wanted.is_empty() {
            eprintln!(
                "{set} {}: not found within {limit} tweaks: {:?}",
                source.name,
                wanted.keys().collect::<Vec<_>>()
            );
        }
    }
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let keys: usize = arguments
        .next()
        .map_or(2, |text| text.parse().expect("KEYS"));
    let limit: u64 = arguments
        .next()
        .map_or(4_000, |text| text.parse().expect("LIMIT"));
    println!(
        "# The plan of the positive control (SPEC.md, section F). Written by rust/src/bin/plan.rs."
    );
    println!("# tried: the tweaks walked on this key up to and including this one.");
    println!("# unmoved: what verify says of the unmoved signature under the derived key.");
    println!("# set\tvector\tkind\ttweak\td\tderived\ttried\tunmoved");
    let all = committed();
    for set in ["p248", "p376", "p500"] {
        let inputs: Vec<&Committed> = all
            .iter()
            .filter(|vector| vector.set == set && at_set!(set, least(&vector.key)))
            .collect();
        let mut distinct: Vec<&Committed> = Vec::new();
        for input in &inputs {
            eprintln!("{set}\t{}\t{}", input.name, hex(&input.key));
            if !distinct.iter().any(|seen| seen.key == input.key) {
                distinct.push(input);
            }
        }
        eprintln!(
            "{set}: {} of {} committed signatures are under a key in its least model, {} distinct keys",
            inputs.len(),
            all.iter().filter(|vector| vector.set == set).count(),
            distinct.len()
        );
        distinct.truncate(keys);
        at_set!(set, plan(set, &distinct, limit));
    }
}
