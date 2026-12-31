// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F10 of `docs/SIGNER_SPEC.md` 3.6 against `scripts/stage3d_oracle.py`,
//! at the five sets, through the public function.
//!
//! On each line of `tests/data/equation.tsv` at a set: Stage 2 reduces
//! the generic pair of the line's norm and root, F10 takes what it
//! returns, and the witness, the tally and the bytes used are the
//! oracle's. The lines at toy primes and the order's at each set are
//! the module's own tests, which give the caps.
//!
//! Every value here is a public fixture: a fixed stream, no key.

#[path = "support/fixture.rs"]
#[allow(dead_code)]
mod fixture;
#[path = "support/stream.rs"]
mod stream;

use fixture::int;
use prism_field::{DegreeLimbs, P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, ReductionSet, Schedule};
use prism_ideal::GenericHnf;
use prism_int::{Int, SecretInt};
use prism_norm_equation::equation::{norm_equation, Event, Solution};
use prism_norm_equation::{Cap, Error};
use stream::{stream, Recorded};

/// `tests/data/equation.tsv`, which `scripts/stage3d_oracle.py` writes.
const EQUATION: &str = include_str!("data/equation.tsv");

/// The width of the primality test at every set: 1,024 bits hold `e + 2`.
type Test = DegreeLimbs<16>;

/// The fifteen integers of a witness, in the oracle's order.
fn shown<const G: usize>(found: &Solution<G>) -> Vec<String> {
    let mut out: Vec<String> = found
        .first()
        .iter()
        .chain(found.second())
        .chain(found.theta())
        .chain(found.degrees())
        .map(Int::public_hex)
        .collect();
    out.push(format!("0x{}", u8::from(found.halved())));
    out
}

/// The tally as the oracle writes it.
fn tallied<const G: usize>(found: &Solution<G>) -> Vec<String> {
    let mut out: Vec<String> = Event::ALL
        .iter()
        .map(|event| (event.name(), found.count(*event)))
        .chain([
            ("generators", found.generators()),
            ("passes", found.passes()),
        ])
        .filter(|(_, count)| *count > 0)
        .map(|(name, count)| format!("{name}={count}"))
        .collect();
    out.sort();
    out
}

/// The lines of one set, the order's apart. Returns how many ended in a witness, how many
/// of those have `b = 1`, and how many ended at the cap.
fn run_set<S, const W: usize, const D: usize, const G: usize>(set: &'static str) -> [usize; 3]
where
    S: ReductionSet<W, D>,
{
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let prime_narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    let prime = int::<G>(&prime_narrow.public_hex());
    let mut counts = [0; 3];
    for (index, line) in EQUATION
        .lines()
        .filter(|line| line.split('\t').next() == Some(set))
        .enumerate()
    {
        let fields: Vec<&str> = line.split('\t').collect();
        let at = format!("{set}, {} line {index}", fields[1]);
        assert_eq!(fields[7], "=", "{at}");
        let norm = SecretInt::<W>::from_public(&int(fields[2]));
        let root = [3, 4].map(|at| SecretInt::<W>::from_public(&int(fields[at])));
        let exponent: u32 = fields[5].parse().expect("t");
        let (u, v) = GenericHnf::from_norm_and_root(&norm, &root).generators();
        let reduced: Reduced<W> = Basis::from_intersection(&norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        let mut source = Recorded {
            bytes: stream(fields[6]),
            used: 0,
        };
        let results = &fields[8..];
        match norm_equation::<S, Test, W, D, G>(&prime, &norm, &reduced, exponent, &mut source) {
            Ok(found) => {
                assert_eq!(shown(&found), results[..15], "{at}");
                assert_eq!(tallied(&found), results[15..], "{at}");
                counts[0] += 1;
                counts[1] += usize::from(found.halved());
            }
            Err(Error::Exhausted(Cap::Passes)) => {
                assert_eq!(results[0], "exhausted:passes", "{at}");
                counts[2] += 1;
            }
            Err(error) => panic!("{at}: {error:?}"),
        }
        assert_eq!(source.used, source.bytes.len(), "{at}: the bytes used");
    }
    counts
}

/// Every line of a set. Each set has seven lines or more that end in a
/// witness, two or more of them with `b = 1`, and none at the cap. One
/// test a set, so that the five run at once.
fn every_line_of<S, const W: usize, const D: usize, const G: usize>(set: &'static str)
where
    S: ReductionSet<W, D>,
{
    let [witnesses, halved, capped] = run_set::<S, W, D, G>(set);
    assert!(witnesses >= 7, "{set}: {witnesses}");
    assert!(halved >= 2, "{set}: {halved}");
    assert_eq!(capped, 0, "{set}");
}

#[test]
fn the_solutions_are_the_oracles_at_p248() {
    every_line_of::<P248, 11, 22, 26>("p248");
}

#[test]
fn the_solutions_are_the_oracles_at_p324() {
    every_line_of::<P324, 14, 28, 33>("p324");
}

#[test]
fn the_solutions_are_the_oracles_at_p376() {
    every_line_of::<P376, 16, 32, 38>("p376");
}

#[test]
fn the_solutions_are_the_oracles_at_p500() {
    every_line_of::<P500, 21, 42, 49>("p500");
}

#[test]
fn the_solutions_are_the_oracles_at_p664() {
    every_line_of::<P664, 27, 54, 65>("p664");
}
