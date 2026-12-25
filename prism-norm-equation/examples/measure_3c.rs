// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The measurements of part 3c for F7 and F9 (`docs/SIGNER_SPEC.md`
//! 3.10), through the crate's public surface.
//!
//! ```text
//! cargo run --release -p prism-norm-equation --example measure_3c -- <set> <calls> <ideals>
//! ```
//!
//! For the set: `calls` calls of F7 at the norm `D` and as many at one
//! challenge degree `q`, with the attempts each took and the calls that
//! reached the cap `root`; then `ideals` ideals of norm `D`, each sampled
//! by F7, reduced by Stage 2 and given to F9, with the parity and the bit
//! length of `n` and the count Stage 2 marked.
//!
//! The random source is SHAKE256 of a label that names the set and the
//! measurement, so a run repeats. An attempt of F7 is counted from the
//! bytes it draws: `⌈b(ℓ − 1)/8⌉ + 1` for each.
//!
//! Output is tab-separated, one fact a line. The values printed are
//! counts and bit lengths of public fixtures: no key is made here.

use std::collections::BTreeMap;

use prism_field::{P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, ReductionSet, Schedule};
use prism_ideal::GenericHnf;
use prism_int::{Int, SecretInt};
use prism_norm_equation::equivalent::shortest_equivalent;
use prism_norm_equation::sample::sample_root;
use prism_norm_equation::{Cap, Error, RandomSource, SourceRefused};
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::Shake256;

/// SHAKE256 of a label, read as a stream, with the bytes read counted.
struct Stream {
    reader: sha3::Shake256Reader,
    read: u64,
}

impl Stream {
    fn new(label: &str) -> Self {
        let mut hash = Shake256::default();
        hash.update(b"shekyl-prism stage 3c measurement: ");
        hash.update(label.as_bytes());
        Self {
            reader: hash.finalize_xof(),
            read: 0,
        }
    }
}

impl RandomSource for Stream {
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
        self.reader.read(buffer);
        self.read += buffer.len() as u64;
        Ok(())
    }
}

/// A value of a set's constants file, little-endian hex.
fn constant<const N: usize>(text: &str, name: &str) -> Int<N> {
    let hex = text
        .lines()
        .find_map(|line| line.strip_prefix(name))
        .expect("the constant is in the file")
        .trim();
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal"))
        .collect();
    Int::from_le_bytes(&bytes).expect("the constant fits")
}

/// The first challenge degree of the set in the oracle's file.
fn degree<const N: usize>(set: &str) -> Int<N> {
    let line = include_str!("../tests/data/ideal.tsv")
        .lines()
        .find(|line| line.starts_with(&format!("challenge\t{set}\t0\t")))
        .expect("the set has a challenge");
    let hex = line.rsplit('\t').next().expect("a degree");
    let digits = hex.strip_prefix("0x").expect("hexadecimal");
    let mut limbs = Vec::new();
    let mut end = digits.len();
    while end > 0 {
        let start = end.saturating_sub(16);
        limbs.push(u64::from_str_radix(&digits[start..end], 16).expect("hexadecimal"));
        end = start;
    }
    Int::from_le_limbs(&limbs, false).expect("the degree fits")
}

fn histogram(name: &str, set: &str, what: &str, counts: &BTreeMap<u64, u64>) {
    for (value, count) in counts {
        println!("{name}\t{set}\t{what}\t{value}\t{count}");
    }
}

/// F7 at one modulus: the attempts of each call.
fn sampler<const G: usize>(set: &str, what: &str, modulus: &Int<G>, prime: &Int<G>, calls: u64) {
    let per_attempt = u64::from(modulus.sub(&Int::one()).unwrap().bit_length().div_ceil(8)) + 1;
    let mut source = Stream::new(&format!("{set} F7 {what}"));
    let mut attempts = BTreeMap::new();
    let (mut exhausted, mut total) = (0u64, 0u64);
    for _ in 0..calls {
        let before = source.read;
        match sample_root(modulus, prime, &mut source) {
            Ok(_) => {
                let used = (source.read - before) / per_attempt;
                *attempts.entry(used).or_insert(0u64) += 1;
                total += used;
            }
            Err(Error::Exhausted(Cap::Root)) => exhausted += 1,
            Err(error) => panic!("F7 at {set}, {what}: {error:?}"),
        }
    }
    println!("f7-calls\t{set}\t{what}\t{calls}");
    println!("f7-modulus-bits\t{set}\t{what}\t{}", modulus.bit_length());
    println!("f7-exhausted\t{set}\t{what}\t{exhausted}");
    println!("f7-attempts-total\t{set}\t{what}\t{total}");
    histogram("f7-attempts", set, what, &attempts);
}

fn run<S, const W: usize, const D: usize, const G: usize>(text: &str, calls: u64, ideals: u64)
where
    S: ReductionSet<W, D>,
{
    let set = S::NAME;
    let prime_narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    let mut bytes = vec![0u8; 8 * W];
    prime_narrow
        .to_le_bytes(&mut bytes)
        .expect("the prime fits");
    let prime = Int::<G>::from_le_bytes(&bytes).expect("the prime fits");
    let norm = constant::<G>(text, "secret_norm ");
    sampler(set, "D", &norm, &prime, calls);
    sampler(set, "q", &degree::<G>(set), &prime, calls);

    // F9 on ideals of norm D: F7, then Stage 2's generic class, then F9.
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let narrow_norm = SecretInt::from_public(&constant::<W>(text, "secret_norm "));
    let mut source = Stream::new(&format!("{set} F9 norm D"));
    let (mut marked, mut even) = (0u64, 0u64);
    let mut lengths = BTreeMap::new();
    for _ in 0..ideals {
        let root = sample_root(&norm, &prime, &mut source).expect("a root");
        let lifted = root.generic::<W>().expect("the lift fits");
        let (u, v) = GenericHnf::from_norm_and_root(&narrow_norm, &lifted).generators();
        let reduced = Basis::from_intersection(&narrow_norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        match shortest_equivalent::<W, G>(&prime, &narrow_norm, &reduced) {
            Ok(ideal) => {
                even += u64::from(!ideal.norm().is_odd());
                *lengths
                    .entry(u64::from(ideal.norm().bit_length()))
                    .or_insert(0u64) += 1;
            }
            Err(Error::Invariant(_)) => marked += 1,
            Err(error) => panic!("F9 at {set}: {error:?}"),
        }
    }
    println!("f9-ideals\t{set}\tD\t{ideals}");
    println!("f9-refused\t{set}\tD\t{marked}");
    println!("f9-even\t{set}\tD\t{even}");
    println!(
        "f9-bound-bits\t{set}\tD\t{}",
        prime.shr(1).sqrt_floor().expect("a root").bit_length()
    );
    histogram("f9-bits", set, "D", &lengths);
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [set, calls, ideals] = &arguments[..] else {
        eprintln!("usage: measure_3c <set> <calls> <ideals>");
        std::process::exit(2);
    };
    let calls: u64 = calls.parse().expect("a count of calls");
    let ideals: u64 = ideals.parse().expect("a count of ideals");
    match set.as_str() {
        "p248" => run::<P248, 11, 22, 26>(
            include_str!("../../prism-vectors/data/signer/p248.txt"),
            calls,
            ideals,
        ),
        "p324" => run::<P324, 14, 28, 33>(
            include_str!("../../prism-vectors/data/signer/p324.txt"),
            calls,
            ideals,
        ),
        "p376" => run::<P376, 16, 32, 38>(
            include_str!("../../prism-vectors/data/signer/p376.txt"),
            calls,
            ideals,
        ),
        "p500" => run::<P500, 21, 42, 49>(
            include_str!("../../prism-vectors/data/signer/p500.txt"),
            calls,
            ideals,
        ),
        "p664" => run::<P664, 27, 54, 65>(
            include_str!("../../prism-vectors/data/signer/p664.txt"),
            calls,
            ideals,
        ),
        other => {
            eprintln!("no set {other}");
            std::process::exit(2);
        }
    }
}
