// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F9 of `docs/SIGNER_SPEC.md` 2.4.2 and 3.5.3 against
//! `scripts/stage3c_oracle.py`.
//!
//! At every set, on ideals of the two sizes F9 is given (the norm `D` of
//! key generation, and a norm `N'·q` of a signing intersection's size):
//! Stage 2 reduces the generic pair, F9 takes what it returns, and `n`,
//! `g` and `ε` are the oracle's. At toy sizes, on the oracle's pairs
//! given whole: every unit, even and odd `n`, and each refusal.
//!
//! Every value here is a public fixture: a fixed stream, no key.

#[path = "support/fixture.rs"]
mod fixture;

use fixture::{int, lines, public_fixture};
use prism_field::{P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, ReductionSet, Schedule};
use prism_ideal::GenericHnf;
use prism_int::{Int, SecretInt};
use prism_norm_equation::equivalent::{shortest_equivalent, Shortest};
use prism_norm_equation::Error;

/// The five integers of an output, in the oracle's order.
fn shown<const G: usize>(found: &Shortest<G>) -> [String; 5] {
    let [g0, g1] = found.generator();
    let [e0, e1] = found.unit();
    [found.norm(), g0, g1, e0, e1].map(Int::public_hex)
}

/// `n² ≤ ⌊p/2⌋`, recomputed here on an output.
fn within_bound<const G: usize>(found: &Shortest<G>, prime: &Int<G>) -> bool {
    let n = found.norm();
    !n.is_negative() && !n.is_zero() && n.mul(n).unwrap() <= prime.shr(1)
}

fn secret<const W: usize>(text: &str) -> SecretInt<W> {
    SecretInt::from_public(&int(text))
}

/// The lines `shortest` of one set. Returns how many ideals of each of
/// the two sizes were compared, and how many had an even `n`.
fn run_set<S, const W: usize, const D: usize, const G: usize>(set: &'static str) -> [usize; 3]
where
    S: ReductionSet<W, D>,
{
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let prime_narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    let prime = int::<G>(&prime_narrow.public_hex());
    // The norm D has 2·WIDTH_BITS + 1 bits; a signing norm is longer at
    // p248 and p376 to p664 and is told apart by not being the first.
    let found = lines("shortest", set);
    assert_eq!(found.len(), 16, "{set}");
    let fixed = found[0].0[0];
    let mut counts = [0; 3];
    for (index, (operands, results)) in found.iter().enumerate() {
        let at = format!("{set}, shortest line {index}");
        let norm = secret::<W>(operands[0]);
        let root = [secret::<W>(operands[1]), secret::<W>(operands[2])];
        let (u, v) = GenericHnf::from_norm_and_root(&norm, &root).generators();
        let reduced: Reduced<W> = Basis::from_intersection(&norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        let ideal = shortest_equivalent::<W, G>(&prime, &norm, &reduced)
            .unwrap_or_else(|error| panic!("{at}: {error:?}"));
        assert!(
            shown(&ideal)
                .iter()
                .map(String::as_str)
                .eq(results.iter().copied()),
            "{at}"
        );
        assert!(within_bound(&ideal, &prime), "{at}");
        // n is the first entry of the form Stage 2 returned (2.4.3).
        let first = public_fixture(&reduced.form[0]).unwrap_or_else(|| panic!("{at}: marked"));
        assert!(int::<G>(&first.public_hex()) == *ideal.norm(), "{at}");
        counts[usize::from(operands[0] != fixed)] += 1;
        counts[2] += usize::from(!ideal.norm().is_odd());

        // The control: the same pair with another norm is refused.
        let other = norm.add(&SecretInt::from_u64(2));
        assert!(
            matches!(
                shortest_equivalent::<W, G>(&prime, &other, &reduced),
                Err(Error::Invariant(_))
            ),
            "{at}"
        );
    }
    counts
}

/// F9 on what Stage 2 returns, at every set: 8 ideals of norm `D` and 8
/// of a signing intersection's size.
#[test]
fn the_shortest_ideal_is_the_oracles_at_every_set() {
    let all = [
        run_set::<P248, 11, 22, 26>("p248"),
        run_set::<P324, 14, 28, 33>("p324"),
        run_set::<P376, 16, 32, 38>("p376"),
        run_set::<P500, 21, 42, 49>("p500"),
        run_set::<P664, 27, 54, 65>("p664"),
    ];
    for counts in all {
        assert_eq!(counts[..2], [8, 8]);
    }
    // n is even about two times in five (2.4.2): some of the 80 are.
    let even: usize = all.iter().map(|counts| counts[2]).sum();
    assert!(even > 8 && even < 72, "{even}");
}

/// The toy lines: pairs given whole, at one limb into two. Every unit
/// appears, `n` is even on some and odd on others, and every refusal of
/// the oracle is an `Invariant` here.
#[test]
fn the_toy_pairs_agree_with_the_oracle() {
    let found = lines("shortest", "toy");
    let mut units = std::collections::BTreeSet::new();
    let mut counts = [0usize; 3];
    for (index, (operands, results)) in found.iter().enumerate() {
        let at = format!("toy shortest line {index}");
        assert_eq!(operands.len(), 14, "{at}");
        let prime = int::<2>(operands[0]);
        let norm = secret::<1>(operands[1]);
        let part = |from: usize| -> [SecretInt<1>; 4] {
            std::array::from_fn(|offset| secret(operands[from + offset]))
        };
        let reduced = Reduced {
            u: part(2),
            v: part(6),
            form: part(10),
        };
        match shortest_equivalent::<1, 2>(&prime, &norm, &reduced) {
            Ok(ideal) => {
                let values = shown(&ideal);
                assert!(
                    values
                        .iter()
                        .map(String::as_str)
                        .eq(results.iter().copied()),
                    "{at}"
                );
                assert!(within_bound(&ideal, &prime), "{at}");
                units.insert((values[3].clone(), values[4].clone()));
                counts[usize::from(ideal.norm().is_odd())] += 1;
            }
            Err(Error::Invariant(_)) => {
                assert!(results[..] == ["invariant"], "{at}");
                counts[2] += 1;
            }
            Err(error) => panic!("{at}: {error:?}"),
        }
    }
    assert_eq!(units.len(), 4, "every unit");
    assert!(counts[0] > 20 && counts[1] > 20, "{counts:?}");
    assert_eq!(counts[2], 41, "the oracle's refusals");
}
