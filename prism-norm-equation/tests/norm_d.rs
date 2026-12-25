// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! O-3.2 of `docs/SIGNER_SPEC.md` 3.11: Stage 2's reducer takes the ideal
//! of norm `D`, the first norm of key generation, at every parameter set.
//!
//! The generic class of `Basis::from_intersection` accepts the generic
//! pair `(2D, 0, 0, 0)`, `(x, y, 1, 0)`, and `reduce` at the generic
//! class's count of the step table ends in the terminal state: no output
//! is marked, and the pair and the form are the ones the exact step of
//! `scripts/stage2c_oracle.py` reaches. The roots are the oracle's
//! (`scripts/stage3c_oracle.py`, lines `norm-d`), sampled as F7 samples
//! them from a fixed stream.
//!
//! Every value here is a public fixture, so a failing line is printed.

#[path = "support/fixture.rs"]
mod fixture;

use fixture::{int, lines, public_fixture};
use prism_field::{P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, ReductionSet, Schedule};
use prism_ideal::GenericHnf;
use prism_int::{Int, SecretInt};

/// The norm `D` of the set, from the committed constants.
fn secret_norm<const W: usize>(set: &str) -> Int<W> {
    let text = match set {
        "p248" => include_str!("../../prism-vectors/data/signer/p248.txt"),
        "p324" => include_str!("../../prism-vectors/data/signer/p324.txt"),
        "p376" => include_str!("../../prism-vectors/data/signer/p376.txt"),
        "p500" => include_str!("../../prism-vectors/data/signer/p500.txt"),
        "p664" => include_str!("../../prism-vectors/data/signer/p664.txt"),
        other => panic!("no set {other}"),
    };
    let hex = text
        .lines()
        .find_map(|line| line.strip_prefix("secret_norm "))
        .expect("the set has a secret norm");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal"))
        .collect();
    Int::from_le_bytes(&bytes).expect("the norm fits the coordinate width")
}

/// The number of roots the oracle writes for each set.
const ROOTS: usize = 48;

fn reducer_takes_norm_d<S: ReductionSet<W, D>, const W: usize, const D: usize>(set: &'static str) {
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let norm = SecretInt::from_public(&secret_norm::<W>(set));
    let found = lines("norm-d", set);
    assert_eq!(found.len(), ROOTS, "{set}");
    for (index, (operands, results)) in found.iter().enumerate() {
        let root = [
            SecretInt::from_public(&int::<W>(operands[0])),
            SecretInt::from_public(&int::<W>(operands[1])),
        ];
        let (u, v) = GenericHnf::from_norm_and_root(&norm, &root).generators();
        let reduced = Basis::from_intersection(&norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        let got: Vec<Option<Int<W>>> = reduced
            .u
            .iter()
            .chain(&reduced.v)
            .chain(&reduced.form)
            .map(public_fixture)
            .collect();
        assert_eq!(results.len(), got.len());
        // The control: the same root with `y` two higher is no root, and
        // every output of its reduction is marked.
        let wrong = [root[0].clone(), root[1].add(&SecretInt::from_u64(2))];
        let (u, v) = GenericHnf::from_norm_and_root(&norm, &wrong).generators();
        let refused = Basis::from_intersection(&norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        for value in refused.u.iter().chain(&refused.v).chain(&refused.form) {
            assert!(
                public_fixture(value).is_none(),
                "{set} root {index}: a wrong root's output is not marked"
            );
        }
        for (at, (value, want)) in got.iter().zip(results).enumerate() {
            let value = value
                .as_ref()
                .unwrap_or_else(|| panic!("{set} root {index}: output {at} is marked"));
            assert!(
                *value == int::<W>(want),
                "{set} root {index}: output {at} is {} and the oracle has {want}",
                value.public_hex()
            );
        }
    }
}

#[test]
fn the_reducer_takes_the_ideal_of_norm_d_at_every_set() {
    reducer_takes_norm_d::<P248, 11, 22>("p248");
    reducer_takes_norm_d::<P324, 14, 28>("p324");
    reducer_takes_norm_d::<P376, 16, 32>("p376");
    reducer_takes_norm_d::<P500, 21, 42>("p500");
    reducer_takes_norm_d::<P664, 27, 54>("p664");
}
