// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F8 of `docs/SIGNER_SPEC.md` 3.5.2 against `scripts/stage3c_oracle.py`,
//! through the crate's public surface, at every set.
//!
//! On the ideal of norm `D` of eight sampled roots, and on one ideal of
//! a class just inside admission's guard: Stage 2 reduces the generic
//! pair, F8 takes what it returns and the recorded stream, and the
//! candidates drawn, the refusals by kind, the coefficients, `N'`, the
//! element and the admitted pair and form are the oracle's, with the
//! stream used to its last byte. The postconditions P-a and P-b are
//! recomputed here on each output. P-d is the oracle's: it computes
//! `I·conj(β)/T` as a product of lattices in unbounded integers, and its
//! ideal is the one whose pair is compared here.
//!
//! Then the cap `box`, a refusing source, and a marked input.
//!
//! Every value here is a public fixture: a fixed stream, no key.

#[path = "support/fixture.rs"]
mod fixture;
#[path = "support/stream.rs"]
mod stream;

use fixture::{int, lines, public_fixture};
use prism_field::{DegreeLimbs, P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, ReductionSet, Schedule};
use prism_ideal::GenericHnf;
use prism_int::{Int, SecretInt};
use prism_norm_equation::equivalent::{
    small_prime_equivalent, Equivalent, Refusal, BOX_CANDIDATES, BOX_RADIUS,
};
use prism_norm_equation::number::is_probable_prime;
use prism_norm_equation::{Cap, Error, RandomSource, SourceRefused};
use stream::{stream, Recorded};

/// The width of the primality test: 1,024 bits, above `B` at every set.
type Test = DegreeLimbs<16>;

/// The set's field prime at the general width.
fn field_prime<S: ReductionSet<W, D>, const W: usize, const D: usize, const G: usize>() -> Int<G> {
    let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
    int::<G>(&narrow.public_hex())
}

/// Stage 2's terminal pair and form of the ideal of this norm and root.
fn reduce<const W: usize, const D: usize>(
    norm: &Int<W>,
    root: [&str; 2],
    bounds: &Bounds<W, D>,
) -> Reduced<W> {
    let norm = SecretInt::from_public(norm);
    let root = root.map(|text| SecretInt::from_public(&int::<W>(text)));
    let (u, v) = GenericHnf::from_norm_and_root(&norm, &root).generators();
    Basis::from_intersection(&norm, u, v, Class::Generic, bounds).reduce(Schedule::StepTable)
}

/// A vector of Stage 2's, public, at the general width.
fn wide<const W: usize, const G: usize>(values: &[SecretInt<W>; 4], at: &str) -> [Int<G>; 4] {
    values.each_ref().map(|value| {
        let public = public_fixture(value).unwrap_or_else(|| panic!("{at}: a marked value"));
        int::<G>(&public.public_hex())
    })
}

/// `x₀·y₀ + x₁·y₁ + p·(x₂·y₂ + x₃·y₃)`.
fn inner<const G: usize>(prime: &Int<G>, x: &[Int<G>; 4], y: &[Int<G>; 4]) -> Int<G> {
    let low = x[0]
        .mul(&y[0])
        .unwrap()
        .add(&x[1].mul(&y[1]).unwrap())
        .unwrap();
    let high = x[2]
        .mul(&y[2])
        .unwrap()
        .add(&x[3].mul(&y[3]).unwrap())
        .unwrap();
    low.add(&prime.mul(&high).unwrap()).unwrap()
}

/// P-a and P-b of 3.5.2, recomputed on an output from the input pair.
fn postconditions<S, const W: usize, const D: usize, const G: usize>(
    found: &Equivalent<S, W, D, G>,
    prime: &Int<G>,
    norm: &Int<G>,
    input: &Reduced<W>,
    at: &str,
) where
    S: ReductionSet<W, D>,
{
    let radius = Int::<G>::from_u64(BOX_RADIUS);
    let [a0, a1, b0, b1] = found.coefficients();
    for coefficient in found.coefficients() {
        assert!(
            *coefficient >= radius.neg() && *coefficient <= radius,
            "{at}: P-a, the box"
        );
    }
    // a·U + b·V on the columns U, JU, V, JV.
    let (u, v) = (wide::<W, G>(&input.u, at), wide::<W, G>(&input.v, at));
    let turned = |x: &[Int<G>; 4]| [x[1].neg(), x[0].clone(), x[3].neg(), x[2].clone()];
    let (ju, jv) = (turned(&u), turned(&v));
    for (at_entry, entry) in found.element().iter().enumerate() {
        let want = a0
            .mul(&u[at_entry])
            .unwrap()
            .add(&a1.mul(&ju[at_entry]).unwrap())
            .unwrap()
            .add(&b0.mul(&v[at_entry]).unwrap())
            .unwrap()
            .add(&b1.mul(&jv[at_entry]).unwrap())
            .unwrap();
        assert!(*entry == want, "{at}: P-a, the element");
    }
    // nrd(β) = T·N' is N4(2β) = 4·T·N'.
    let four = norm.mul(found.norm()).unwrap().shl(2).unwrap();
    assert!(
        inner(prime, found.element(), found.element()) == four,
        "{at}: P-b, the norm"
    );
    let bound = Int::<G>::one()
        .shl(prime.bit_length().div_ceil(2) + 32)
        .unwrap();
    assert!(found.norm().is_odd() && *found.norm() < bound, "{at}: Q4");
    assert!(
        is_probable_prime::<Test, G>(found.norm()) == Ok(true),
        "{at}: P-b, prime"
    );
}

/// The lines `equivalent` of one set. Returns the refusals by kind,
/// summed over the lines.
fn run_set<S, const W: usize, const D: usize, const G: usize>(set: &'static str) -> [u32; 5]
where
    S: ReductionSet<W, D>,
{
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let prime = field_prime::<S, W, D, G>();
    let found = lines("equivalent", set);
    assert_eq!(found.len(), 9, "{set}");
    let mut refused = [0; 5];
    for (index, (operands, results)) in found.iter().enumerate() {
        let at = format!("{set} line {index}");
        let norm = int::<W>(operands[0]);
        let input = reduce(&norm, [operands[1], operands[2]], &bounds);
        let mut source = Recorded {
            bytes: stream(operands[3]),
            used: 0,
        };
        let output =
            small_prime_equivalent::<S, Test, W, D, G>(&prime, &norm, &input, &bounds, &mut source)
                .unwrap_or_else(|error| panic!("{at}: {error}"));
        assert_eq!(source.used, source.bytes.len(), "{at}: the stream");
        assert_eq!(results.len(), 29, "{at}");
        assert_eq!(
            output.candidates().to_string(),
            results[0],
            "{at}: candidates"
        );
        let mut all = 1;
        for (kind, want) in Refusal::ALL.iter().zip(&results[1..6]) {
            assert_eq!(
                output.refused(*kind).to_string(),
                *want,
                "{at}: {}",
                kind.name()
            );
            refused[kind.name_index()] += output.refused(*kind);
            all += output.refused(*kind);
        }
        assert_eq!(
            all,
            output.candidates(),
            "{at}: every candidate is counted once"
        );
        for (value, want) in output.coefficients().iter().zip(&results[6..10]) {
            assert!(*value == int::<G>(want), "{at}: a coefficient");
        }
        assert!(*output.norm() == int::<G>(results[10]), "{at}: the norm");
        for (value, want) in output.element().iter().zip(&results[13..17]) {
            assert!(*value == int::<G>(want), "{at}: the element");
        }
        let reduced = output.reduced();
        let admitted = reduced.u.iter().chain(&reduced.v).chain(&reduced.form);
        for (value, want) in admitted.zip(&results[17..29]) {
            let value = public_fixture(value).unwrap_or_else(|| panic!("{at}: a marked output"));
            assert!(value == int::<W>(want), "{at}: the admitted pair or form");
        }
        postconditions(&output, &prime, &int::<G>(operands[0]), &input, &at);
        let _admitted = output.into_ideal();
    }
    refused
}

/// The position of a kind in [`Refusal::ALL`].
trait NameIndex {
    fn name_index(self) -> usize;
}

impl NameIndex for Refusal {
    fn name_index(self) -> usize {
        Refusal::ALL
            .iter()
            .position(|kind| *kind == self)
            .expect("every kind is listed")
    }
}

#[test]
fn the_equivalent_ideal_agrees_with_the_oracle_at_every_set() {
    let sets = [
        run_set::<P248, 11, 22, 26>("p248"),
        run_set::<P324, 14, 28, 33>("p324"),
        run_set::<P376, 16, 32, 38>("p376"),
        run_set::<P500, 21, 42, 49>("p500"),
        run_set::<P664, 27, 54, 65>("p664"),
    ];
    for [even, above, composite, coprime, admission] in sets {
        // What a call that returns can meet. The other three are reached
        // elsewhere: a norm at or above 2^B and a pair that is not
        // coprime at toy size, and admission's refusal on a class outside
        // the guard, from which no call returns (the crate's own tests).
        assert!(even > 100 && composite > 50);
        assert_eq!([above, coprime, admission], [0, 0, 0]);
    }
}

/// Every byte is the same, and the bytes asked for are counted.
struct Constant {
    byte: u8,
    filled: u64,
}

impl RandomSource for Constant {
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
        buffer.fill(self.byte);
        self.filled += buffer.len() as u64;
        Ok(())
    }
}

/// The first `equivalent` line of `p248`: an input F8 returns on.
fn first_input() -> (Int<26>, Int<11>, Reduced<11>, Bounds<11, 22>, Vec<u8>) {
    let bounds = Bounds::<11, 22>::new::<P248>().expect("the set's bounds fit");
    let (operands, _) = &lines("equivalent", "p248")[0];
    let norm = int::<11>(operands[0]);
    let input = reduce(&norm, [operands[1], operands[2]], &bounds);
    (
        field_prime::<P248, 11, 22, 26>(),
        norm,
        input,
        bounds,
        stream(operands[3]),
    )
}

#[test]
fn a_stream_of_refused_candidates_exhausts_the_box_and_is_not_retried() {
    let (prime, norm, input, bounds, _) = first_input();
    // The byte 64 is the coefficient zero: every candidate is the zero
    // element, whose norm is even.
    let mut source = Constant {
        byte: 64,
        filled: 0,
    };
    let found = small_prime_equivalent::<P248, Test, 11, 22, 26>(
        &prime,
        &norm,
        &input,
        &bounds,
        &mut source,
    );
    assert!(found.err() == Some(Error::Exhausted(Cap::Box)));
    // Four draws of one byte for each candidate of the cap, and no more.
    assert_eq!(source.filled, 4 * u64::from(BOX_CANDIDATES));
    assert_eq!(BOX_CANDIDATES, 65_536);
}

#[test]
fn a_source_that_refuses_is_an_error() {
    let (prime, norm, input, bounds, bytes) = first_input();
    for kept in [0, 3, bytes.len() - 1] {
        let mut source = Recorded {
            bytes: bytes[..kept].to_vec(),
            used: 0,
        };
        let found = small_prime_equivalent::<P248, Test, 11, 22, 26>(
            &prime,
            &norm,
            &input,
            &bounds,
            &mut source,
        );
        assert!(found.err() == Some(Error::Source), "{kept} bytes");
    }
}

#[test]
fn a_marked_value_or_a_norm_that_is_not_positive_is_an_invariant() {
    let (prime, norm, input, bounds, bytes) = first_input();
    let call = |norm: &Int<11>, input: &Reduced<11>| {
        let mut source = Recorded {
            bytes: bytes.clone(),
            used: 0,
        };
        let found = small_prime_equivalent::<P248, Test, 11, 22, 26>(
            &prime,
            norm,
            input,
            &bounds,
            &mut source,
        );
        match found {
            Ok(_) => "returned".to_string(),
            Err(error) => error.to_string(),
        }
    };
    assert_eq!(call(&norm, &input), "returned");
    let set = SecretInt::<1>::zero().ct_eq(&SecretInt::zero());
    for place in 0..12 {
        let mut marked = Reduced {
            u: input.u.clone(),
            v: input.v.clone(),
            form: input.form.clone(),
        };
        let value = match place {
            0..=3 => &mut marked.u[place],
            4..=7 => &mut marked.v[place - 4],
            _ => &mut marked.form[place - 8],
        };
        value.mark_if(&set);
        assert!(call(&norm, &marked).contains("is marked"), "place {place}");
    }
    for wrong in [Int::<11>::zero(), norm.neg()] {
        assert!(call(&wrong, &input).contains("the norm is not positive"));
    }
}
