// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F7 of `docs/SIGNER_SPEC.md` 3.4 against `scripts/stage3c_oracle.py`.
//!
//! Three things. The sampler gives what the oracle gives on every `root`
//! line, at one and two limbs and at the general width of every set: the
//! residues, the lift, the bytes used, and each refusal. At toy sizes,
//! run on every pair `(y, σ)`, it gives each left ideal of the norm
//! exactly once, the ideals being those the oracle enumerates as
//! lattices closed under the order with no use of the root form
//! (O-3.9). And at every set its two forms of one output name the same
//! ideal to Stage 2: the residues, which the guarded intersection takes,
//! and the lift, which the generic normal form takes.
//!
//! Every value here is a public fixture: a fixed stream, no key.

#[path = "support/fixture.rs"]
mod fixture;

use fixture::{int, lines, public_fixture};
use prism_field::{P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, ReductionSet, Schedule};
use prism_ideal::{GenericHnf, GuardedIdeal};
use prism_int::{Int, IntError, SecretInt};
use prism_norm_equation::sample::{sample_root, Root, ROOT_ATTEMPTS};
use prism_norm_equation::{Cap, Error, RandomSource, SourceRefused};

/// A byte stream of the file: pieces joined by `+`, each hexadecimal or
/// `byte*count`; `-` is the empty stream.
fn stream(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    if text == "-" {
        return bytes;
    }
    for piece in text.split('+') {
        if let Some((byte, count)) = piece.split_once('*') {
            let byte = u8::from_str_radix(byte, 16).expect("a byte");
            bytes.resize(bytes.len() + count.parse::<usize>().expect("a count"), byte);
        } else {
            assert!(piece.len() % 2 == 0, "an odd number of digits: {piece}");
            for at in (0..piece.len()).step_by(2) {
                bytes.push(u8::from_str_radix(&piece[at..at + 2], 16).expect("hexadecimal"));
            }
        }
    }
    bytes
}

/// The recorded bytes, in order, then a refusal.
struct Recorded {
    bytes: Vec<u8>,
    used: usize,
}

impl RandomSource for Recorded {
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
        let end = self.used.checked_add(buffer.len()).ok_or(SourceRefused)?;
        let taken = self.bytes.get(self.used..end).ok_or(SourceRefused)?;
        buffer.copy_from_slice(taken);
        self.used = end;
        Ok(())
    }
}

fn show<const N: usize>(value: &Int<N>) -> String {
    value.public_hex()
}

/// The lines `root` of one width, each run and compared. Returns how
/// many gave a root, how many reached the cap, and how many refused the
/// modulus.
fn run_roots<const N: usize>(tag: &'static str) -> [usize; 3] {
    let mut counts = [0; 3];
    let found = lines("root", tag);
    assert!(!found.is_empty(), "no root line at {tag} limbs");
    for (index, (operands, results)) in found.iter().enumerate() {
        let mut source = Recorded {
            bytes: stream(operands[2]),
            used: 0,
        };
        let got = sample_root(&int::<N>(operands[0]), &int::<N>(operands[1]), &mut source);
        let at = format!("root line {index} at {tag} limbs");
        match got {
            Ok(root) => {
                let [r0, r1] = root.residues();
                let [x, y] = root.lift().expect("the lift fits");
                let shown = [
                    show(r0),
                    show(r1),
                    show(&x),
                    show(&y),
                    source.used.to_string(),
                ];
                assert!(
                    shown.iter().map(String::as_str).eq(results.iter().copied()),
                    "{at}"
                );
                assert!(*root.modulus() == int::<N>(operands[0]), "{at}");
                counts[0] += 1;
            }
            Err(error) => {
                let want = match results[..] {
                    ["exhausted:root"] => Error::Exhausted(Cap::Root),
                    ["modulus"] => Error::Int(IntError::Modulus),
                    ["source"] => Error::Source,
                    _ => panic!("the oracle has a root and the crate an error: {at}"),
                };
                assert!(error == want, "{at}: {error:?}");
                counts[1] += usize::from(want == Error::Exhausted(Cap::Root));
                counts[2] += usize::from(want == Error::Int(IntError::Modulus));
            }
        }
    }
    counts
}

/// Every `root` line, at each width. Each width has roots, a call that
/// reached the cap and a refused modulus.
#[test]
fn the_sampler_agrees_with_the_oracle() {
    let all = [
        run_roots::<1>("1"),
        run_roots::<2>("2"),
        run_roots::<26>("26"),
        run_roots::<33>("33"),
        run_roots::<38>("38"),
        run_roots::<49>("49"),
        run_roots::<65>("65"),
    ];
    for (width, counts) in all.iter().enumerate() {
        assert!(counts.iter().all(|count| *count > 0), "{width}: {counts:?}");
    }
    assert_eq!(ROOT_ATTEMPTS, 256);
}

/// O-3.9. At each toy prime `p` and each prime `ℓ` that is 3 modulo 4
/// below the oracle's bound, the sampler is run on every pair `(y, σ)`,
/// `y` over every value the masked draw can take. One attempt is given
/// to it: a source of those two bytes and no more, so a failed attempt
/// is the source's refusal at the next draw. The roots produced are the
/// oracle's `ℓ + 1` ideals, each exactly once, and `ℓ − 1` pairs with
/// `y < ℓ` fail.
#[test]
fn every_ideal_of_a_toy_norm_is_produced_exactly_once() {
    let found = lines("ideals", "toy");
    assert_eq!(found.len(), 17);
    let mut norms = 0;
    for (operands, results) in &found {
        let (prime, modulus) = (int::<1>(operands[0]), int::<1>(operands[1]));
        let ell = modulus.low_bits(64).unwrap();
        let ideals: Vec<(u64, u64)> = results
            .chunks(2)
            .map(|pair| {
                let [r0, r1] = [pair[0], pair[1]].map(|text| int::<1>(text).low_bits(64).unwrap());
                (r0, r1)
            })
            .collect();
        assert_eq!(ideals.len() as u64, ell + 1, "the oracle's count");
        let mut produced = Vec::new();
        let mut failed = 0;
        for y in 0..1u64 << (u64::BITS - (ell - 1).leading_zeros()) {
            for coin in [0u8, 1] {
                let mut source = Recorded {
                    bytes: vec![u8::try_from(y).unwrap(), coin],
                    used: 0,
                };
                match sample_root(&modulus, &prime, &mut source) {
                    Ok(root) => {
                        let [r0, r1] = root.residues().each_ref().map(|v| v.low_bits(64).unwrap());
                        assert!(r1 == y, "p and l: {operands:?}, y {y}, coin {coin}");
                        produced.push((r0, r1));
                    }
                    Err(error) => {
                        assert!(
                            error == Error::Source,
                            "p and l: {operands:?}, y {y}, coin {coin}"
                        );
                        failed += u64::from(y < ell);
                    }
                }
                assert_eq!(source.used, 2);
            }
        }
        produced.sort_unstable();
        assert!(produced == ideals, "p and l: {operands:?}");
        assert!(failed == ell - 1, "p and l: {operands:?}");
        norms += 1;
    }
    assert_eq!(norms, 17);
}

/// The norm and the root of the first key of Stage 2's corpus for the
/// set (`prism-ideal/examples/stage2c/ideals`), which its own tests show
/// admission takes.
fn corpus_key<const W: usize>(set: &str) -> [Int<W>; 3] {
    let text = match set {
        "p248" => include_str!("../../prism-ideal/examples/stage2c/ideals/p248.txt"),
        "p324" => include_str!("../../prism-ideal/examples/stage2c/ideals/p324.txt"),
        "p376" => include_str!("../../prism-ideal/examples/stage2c/ideals/p376.txt"),
        "p500" => include_str!("../../prism-ideal/examples/stage2c/ideals/p500.txt"),
        "p664" => include_str!("../../prism-ideal/examples/stage2c/ideals/p664.txt"),
        other => panic!("no set {other}"),
    };
    let mut fields = text.lines().next().expect("a key").split_whitespace();
    std::array::from_fn(|_| int(&format!("0x{}", fields.next().expect("a key's integer"))))
}

/// A value at another width.
fn at_width<const A: usize, const B: usize>(value: &Int<A>) -> Int<B> {
    let text = value.public_hex();
    int(&text)
}

/// `vector`, numerators `(a, b, c, d)`, is in the lattice whose column
/// normal form is `(2q, 0, 0, 0)`, `(0, 2q, 0, 0)`, `(x, y, 1, 0)`,
/// `(2q − y, x, 0, 1)`: `a ≡ c·x − d·y` and `b ≡ c·y + d·x` modulo `2q`.
/// The products are taken at the double width, where they fit.
fn in_generic<const W: usize, const D: usize>(
    vector: &[Int<W>; 4],
    degree: &Int<W>,
    root: &[Int<W>; 2],
) -> bool {
    let pivot = at_width::<W, D>(degree).shl(1).unwrap();
    let [a, b, c, d] = vector.each_ref().map(at_width::<W, D>);
    let [x, y] = root.each_ref().map(at_width::<W, D>);
    let first = a
        .sub(&c.mul(&x).unwrap())
        .unwrap()
        .add(&d.mul(&y).unwrap())
        .unwrap();
    let second = b
        .sub(&c.mul(&y).unwrap())
        .unwrap()
        .sub(&d.mul(&x).unwrap())
        .unwrap();
    first.rem_euclid(&pivot).unwrap().is_zero() && second.rem_euclid(&pivot).unwrap().is_zero()
}

fn public_vector<const W: usize>(vector: &[SecretInt<W>; 4], at: &str) -> [Int<W>; 4] {
    vector
        .each_ref()
        .map(|value| public_fixture(value).unwrap_or_else(|| panic!("a marked output: {at}")))
}

/// At one set: a guarded ideal `I` (the first key of Stage 2's corpus),
/// three challenge degrees `q`,
/// and for each the roots F7 samples from the oracle's streams.
///
/// The residues go to `GuardedIdeal::intersection`, which returns
/// generators of `I ∩ J`. The lift goes to
/// `GenericHnf::from_norm_and_root`, whose pair the generic class of the
/// reducer accepts (it tests the parity, the range and the congruence
/// modulo `4q`). Both generators of the intersection lie in the lattice
/// of the generic form: the two forms name one ideal `J`. The control is
/// the conjugate root `(q − r₀, r₁)`, another ideal of the same norm:
/// the intersection's second generator is not in its lattice, and the
/// intersection Stage 2 computes from it differs.
///
/// Returns the roots compared.
fn both_forms_name_one_ideal<S, const W: usize, const D: usize, const G: usize>(
    set: &'static str,
) -> usize
where
    S: ReductionSet<W, D>,
{
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let [norm, x, y] = corpus_key::<W>(set).map(|value| SecretInt::from_public(&value));
    let prime = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    let prime_text = prime.public_hex();
    let (key, _): (GuardedIdeal<S, W, D>, _) =
        Basis::secret_candidate::<S>(&norm, &[x, y], &bounds)
            .unwrap_or_else(|| panic!("{set}: admission refuses the corpus's key"));
    let general: &'static str = Box::leak(G.to_string().into_boxed_str());
    let roots = lines("root", general);
    let challenges = lines("challenge", set);
    assert_eq!(challenges.len(), 3, "{set}");
    let mut compared = 0;
    for (index, (_, results)) in challenges.iter().enumerate() {
        let mut scalar = vec![0u8; S::S_LEN];
        int::<W>(results[0])
            .to_le_bytes(&mut scalar)
            .expect("the scalar fits the challenge");
        let degree_text = results[1];
        let degree = int::<W>(degree_text);
        let wide_degree = int::<G>(degree_text);
        let lines_of_degree = roots.iter().filter(|(operands, results)| {
            operands[0] == degree_text && operands[1] == prime_text && results.len() == 5
        });
        for (line, (operands, _)) in lines_of_degree.enumerate() {
            let at = format!("{set}, challenge {index}, root {line}");
            let mut source = Recorded {
                bytes: stream(operands[2]),
                used: 0,
            };
            let root: Root<G> = sample_root(&wide_degree, &int::<G>(operands[1]), &mut source)
                .unwrap_or_else(|error| panic!("{at}: {error:?}"));
            let residues = root.gaussian::<W>().expect("the residues fit");
            let lift = root.generic::<W>().expect("the lift fits");
            let public_lift = lift
                .each_ref()
                .map(|value| public_fixture(value).expect("unmarked"));

            // The lift, to the generic normal form and the reducer.
            let hnf = GenericHnf::from_norm_and_root(&SecretInt::from_public(&degree), &lift);
            let (u, v) = hnf.generators();
            let reduced = Basis::from_intersection(
                &SecretInt::from_public(&degree),
                u,
                v,
                Class::Generic,
                &bounds,
            )
            .reduce(Schedule::StepTable);
            public_vector(&reduced.u, &at);
            public_vector(&reduced.v, &at);

            // The residues, to the guarded intersection.
            let meet = key
                .intersection(&scalar, &residues)
                .unwrap_or_else(|| panic!("{at}: the challenge is refused"));
            let first = public_vector(&meet.u, &at);
            let second = public_vector(&meet.v, &at);
            assert!(in_generic::<W, D>(&first, &degree, &public_lift), "{at}");
            assert!(in_generic::<W, D>(&second, &degree, &public_lift), "{at}");
            // The reduced pair of the generic form is in its own lattice:
            // the membership test is the lattice's.
            assert!(
                in_generic::<W, D>(&public_vector(&reduced.u, &at), &degree, &public_lift),
                "{at}"
            );

            // The control: the conjugate root names another ideal.
            let [r0, r1] = root.residues();
            if r0.is_zero() {
                continue;
            }
            let other = [wide_degree.sub(r0).unwrap(), r1.clone()];
            let other_lift = [
                if other[0].is_odd() {
                    other[0].add(&wide_degree).unwrap()
                } else {
                    other[0].clone()
                },
                root.lift().unwrap()[1].clone(),
            ]
            .map(|value| int::<W>(&value.public_hex()));
            assert!(!in_generic::<W, D>(&second, &degree, &other_lift), "{at}");
            let other_residues = other
                .each_ref()
                .map(|value| SecretInt::from_public(&int::<W>(&value.public_hex())));
            let other_meet = key
                .intersection(&scalar, &other_residues)
                .expect("the challenge is taken");
            let other_second = public_vector(&other_meet.v, &at);
            assert!(
                in_generic::<W, D>(&other_second, &degree, &other_lift),
                "{at}"
            );
            assert!(other_second != second, "{at}");
            compared += 1;
        }
    }
    compared
}

/// Both forms, at every set: at least 16 roots a set, over three
/// challenge degrees.
#[test]
fn both_forms_of_a_root_name_one_ideal_at_every_set() {
    let compared = [
        both_forms_name_one_ideal::<P248, 11, 22, 26>("p248"),
        both_forms_name_one_ideal::<P324, 14, 28, 33>("p324"),
        both_forms_name_one_ideal::<P376, 16, 32, 38>("p376"),
        both_forms_name_one_ideal::<P500, 21, 42, 49>("p500"),
        both_forms_name_one_ideal::<P664, 27, 54, 65>("p664"),
    ];
    assert!(compared.iter().all(|count| *count >= 16), "{compared:?}");
}
