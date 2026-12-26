// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The measurements of part 3c (`docs/SIGNER_SPEC.md` 3.10), through the
//! crate's public surface.
//!
//! ```text
//! cargo run --release -p prism-norm-equation --example measure_3c -- <set> <calls> <ideals> <keys>
//! ```
//!
//! For the set: `calls` calls of F7 at the norm `D` and as many at one
//! challenge degree `q`, with the attempts each took and the calls that
//! reached the cap `root`; then `ideals` ideals of norm `D`, each sampled
//! by F7, reduced by Stage 2 and given to F9, with the parity and the bit
//! length of `n` and the count Stage 2 marked.
//!
//! Then `keys` keys. Each is an ideal of norm `D` sampled by F7, reduced
//! by Stage 2 and given to F8: the candidates the call drew, the
//! refusals by kind, the bit length of the accepted norm, the calls that
//! reached the cap `box`, and the least norm of the key's class, from F9
//! on the same input. Each key is then intersected with eight challenge
//! ideals, sampled by F7 at the oracle's three challenge degrees in
//! turn, and each intersection is reduced by Stage 2 in the guarded
//! class and given to F9: the parity and the bit length of `n`.
//!
//! The random source is SHAKE256 of a label that names the set and the
//! measurement, so a run repeats. An attempt of F7 is counted from the
//! bytes it draws: `⌈b(ℓ − 1)/8⌉ + 1` for each.
//!
//! Output is tab-separated, one fact a line. The values printed are
//! counts and bit lengths of public fixtures: no key is made here.

use std::collections::BTreeMap;

use prism_field::{DegreeLimbs, P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, ReductionSet, Schedule};
use prism_ideal::GenericHnf;
use prism_int::{Int, SecretInt};
use prism_norm_equation::equivalent::{
    shortest_equivalent, small_prime_equivalent, Refusal, BOX_CANDIDATES,
};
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
    challenge(set, 0)[1].clone()
}

/// A challenge of the set in the oracle's file: its scalar and its degree.
fn challenge<const N: usize>(set: &str, index: usize) -> [Int<N>; 2] {
    let line = include_str!("../tests/data/ideal.tsv")
        .lines()
        .find(|line| line.starts_with(&format!("challenge\t{set}\t{index}\t")))
        .expect("the set has a challenge");
    let mut fields = line.rsplit('\t');
    let degree = fields.next().expect("a degree");
    let scalar = fields.next().expect("a scalar");
    [hexadecimal(scalar), hexadecimal(degree)]
}

/// An integer of the oracle's file.
fn hexadecimal<const N: usize>(hex: &str) -> Int<N> {
    let digits = hex.strip_prefix("0x").expect("hexadecimal");
    let mut limbs = Vec::new();
    let mut end = digits.len();
    while end > 0 {
        let start = end.saturating_sub(16);
        limbs.push(u64::from_str_radix(&digits[start..end], 16).expect("hexadecimal"));
        end = start;
    }
    Int::from_le_limbs(&limbs, false).expect("the value fits")
}

/// The challenge ideals each key is intersected with, and the oracle's
/// challenge degrees they are sampled at in turn.
const CHALLENGE_IDEALS: usize = 8;
const CHALLENGE_DEGREES: usize = 3;

/// The width of F8's primality test: 1,024 bits, above `B` at every set.
type Test = DegreeLimbs<16>;

/// F8 on `keys` ideals of norm `D`, and F9 on each key's intersections.
fn keys_and_intersections<S, const W: usize, const D: usize, const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    narrow: &Int<W>,
    keys: u64,
) where
    S: ReductionSet<W, D>,
{
    let set = S::NAME;
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let secret_norm = SecretInt::from_public(narrow);
    let challenges: Vec<(Vec<u8>, Int<G>)> = (0..CHALLENGE_DEGREES)
        .map(|index| {
            let [scalar, degree] = challenge::<G>(set, index);
            let mut bytes = vec![0u8; S::S_LEN];
            // The scalar is shorter than the general width: its low
            // bytes are all of it.
            let mut wide = vec![0u8; 8 * G];
            scalar.to_le_bytes(&mut wide).expect("the scalar fits");
            assert!(wide[S::S_LEN..].iter().all(|byte| *byte == 0));
            bytes.copy_from_slice(&wide[..S::S_LEN]);
            (bytes, degree)
        })
        .collect();
    let mut source = Stream::new(&format!("{set} F8 keys"));
    let (mut exhausted, mut candidates, mut most) = (0u64, 0u64, 0u64);
    let mut refused_class = 0u64;
    let mut refused = [0u64; Refusal::ALL.len()];
    let (mut spread, mut lengths, mut class) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let (mut meets, mut unmet, mut marked, mut even) = (0u64, 0u64, 0u64, 0u64);
    let mut shortest = BTreeMap::new();
    for _ in 0..keys {
        let root = sample_root(norm, prime, &mut source).expect("a root");
        let lifted = root.generic::<W>().expect("the lift fits");
        let (u, v) = GenericHnf::from_norm_and_root(&secret_norm, &lifted).generators();
        let reduced = Basis::from_intersection(&secret_norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        // The least norm of the key's class, whatever F8 then does.
        let least = shortest_equivalent::<W, G>(prime, &secret_norm, &reduced).expect("F9");
        *class
            .entry(u64::from(least.norm().bit_length()))
            .or_insert(0u64) += 1;
        let found = match small_prime_equivalent::<S, Test, W, D, G>(
            prime,
            narrow,
            &reduced,
            &bounds,
            &mut source,
        ) {
            Ok(found) => found,
            Err(Error::Exhausted(Cap::Box)) => {
                exhausted += 1;
                continue;
            }
            Err(Error::RefusedClass) => {
                refused_class += 1;
                continue;
            }
            Err(error) => panic!("F8 at {set}: {error:?}"),
        };
        let drawn = u64::from(found.candidates());
        candidates += drawn;
        most = most.max(drawn);
        // By the power of two below the count: 1, 2 to 3, 4 to 7, ...
        *spread.entry(u64::from(drawn.ilog2())).or_insert(0u64) += 1;
        for (count, kind) in refused.iter_mut().zip(Refusal::ALL) {
            *count += u64::from(found.refused(kind));
        }
        *lengths
            .entry(u64::from(found.norm().bit_length()))
            .or_insert(0u64) += 1;
        let (key, _) = found.into_ideal();
        for index in 0..CHALLENGE_IDEALS {
            let (scalar, degree) = &challenges[index % CHALLENGE_DEGREES];
            let root = sample_root(degree, prime, &mut source).expect("a root");
            let residues = root.gaussian::<W>().expect("the residues fit");
            let Some(meet) = key.intersection(scalar, &residues) else {
                unmet += 1;
                continue;
            };
            meets += 1;
            let total = meet.norm.clone();
            let reduced = Basis::from_intersection(&total, meet.u, meet.v, Class::Guarded, &bounds)
                .reduce(Schedule::StepTable);
            match shortest_equivalent::<W, G>(prime, &total, &reduced) {
                Ok(ideal) => {
                    even += u64::from(!ideal.norm().is_odd());
                    *shortest
                        .entry(u64::from(ideal.norm().bit_length()))
                        .or_insert(0u64) += 1;
                }
                Err(Error::Invariant(_)) => marked += 1,
                Err(error) => panic!("F9 at {set}: {error:?}"),
            }
        }
    }
    println!("f8-keys\t{set}\t{keys}");
    println!("f8-cap\t{set}\t{BOX_CANDIDATES}");
    println!("f8-exhausted\t{set}\t{exhausted}");
    println!("f8-refused-class\t{set}\t{refused_class}");
    println!("f8-candidates-total\t{set}\t{candidates}");
    println!("f8-candidates-most\t{set}\t{most}");
    histogram("f8-candidates-log2", set, "D", &spread);
    for (count, kind) in refused.iter().zip(Refusal::ALL) {
        println!("f8-refused\t{set}\t{}\t{count}", kind.name());
    }
    println!(
        "f8-bound-bits\t{set}\t{}",
        prime.bit_length().div_ceil(2) + 32
    );
    histogram("f8-norm-bits", set, "D", &lengths);
    histogram("f8-class-least-bits", set, "D", &class);
    println!("f9-intersections\t{set}\t{meets}");
    println!("f9-intersection-refused\t{set}\t{unmet}");
    println!("f9-refused\t{set}\tsigning\t{marked}");
    println!("f9-even\t{set}\tsigning\t{even}");
    histogram("f9-bits", set, "signing", &shortest);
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

fn run<S, const W: usize, const D: usize, const G: usize>(
    text: &str,
    calls: u64,
    ideals: u64,
    keys: u64,
) where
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
    keys_and_intersections::<S, W, D, G>(&prime, &norm, &constant::<W>(text, "secret_norm "), keys);
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [set, calls, ideals, keys] = &arguments[..] else {
        eprintln!("usage: measure_3c <set> <calls> <ideals> <keys>");
        std::process::exit(2);
    };
    let keys: u64 = keys.parse().expect("a count of keys");
    let calls: u64 = calls.parse().expect("a count of calls");
    let ideals: u64 = ideals.parse().expect("a count of ideals");
    match set.as_str() {
        "p248" => run::<P248, 11, 22, 26>(
            include_str!("../../prism-vectors/data/signer/p248.txt"),
            calls,
            ideals,
            keys,
        ),
        "p324" => run::<P324, 14, 28, 33>(
            include_str!("../../prism-vectors/data/signer/p324.txt"),
            calls,
            ideals,
            keys,
        ),
        "p376" => run::<P376, 16, 32, 38>(
            include_str!("../../prism-vectors/data/signer/p376.txt"),
            calls,
            ideals,
            keys,
        ),
        "p500" => run::<P500, 21, 42, 49>(
            include_str!("../../prism-vectors/data/signer/p500.txt"),
            calls,
            ideals,
            keys,
        ),
        "p664" => run::<P664, 27, 54, 65>(
            include_str!("../../prism-vectors/data/signer/p664.txt"),
            calls,
            ideals,
            keys,
        ),
        other => {
            eprintln!("no set {other}");
            std::process::exit(2);
        }
    }
}
