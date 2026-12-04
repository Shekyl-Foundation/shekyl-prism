// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The public corpora of the stage 2c example, as tests of the crate.
//!
//! `examples/stage2c/vectors/<set>.txt` holds reduction inputs with the
//! basis and form the oracle recorded. `examples/stage2c/ideals/<set>.txt`
//! holds one key and one challenge for each guarded row, in the same order.
//! The example times these rows. The comparisons are here, so that
//! `cargo test` runs them and the mutation job sees them.

use crate::corpus_rows::{magnitude, scalar, ReductionRow};
use crate::reduce::{Basis, Bounds, Class, Reduced, ReductionSet, Schedule};
use crate::signer_fixtures::{check_bit, check_invalid, public_bit};
use crate::{field_prime, geometry, GenericHnf, GuardedIdeal, Vector};
use prism_field::{P248, P324, P376, P500, P664};
use prism_int::{Int, SecretInt};
use std::path::Path;

type Scalar<const W: usize> = SecretInt<W>;

/// Guarded rows of a reduction corpus, and so keys of an ideal corpus.
const GUARDED_ROWS: usize = 6;

/// Both schedules a row is reduced on.
const SCHEDULES: [Schedule; 2] = [Schedule::StepTable, Schedule::Pr45Baseline];

fn corpus<S: ReductionSet<W, D>, const W: usize, const D: usize>(kind: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples/stage2c")
        .join(kind)
        .join(format!("{}.txt", S::NAME));
    std::fs::read_to_string(path).expect("corpus file")
}

pub(crate) struct Fixture<const W: usize> {
    pub(crate) class: Class,
    pub(crate) row: ReductionRow<W>,
}

impl<const W: usize> Fixture<W> {
    fn parse(line: &str) -> Self {
        let row = ReductionRow::parse(line);
        let class = Class::from_token(&row.class).expect("class token");
        Self { class, row }
    }

    pub(crate) fn input<const D: usize>(&self, bounds: &Bounds<W, D>) -> Basis<W, D> {
        Basis::from_intersection(
            &self.row.norm,
            self.row.u.clone(),
            self.row.v.clone(),
            self.class,
            bounds,
        )
    }

    pub(crate) fn check(&self, result: &Reduced<W>) {
        for (x, want) in result
            .u
            .iter()
            .chain(&result.v)
            .chain(&result.form)
            .zip(&self.row.expected)
        {
            check_bit(x.ct_eq(want), true);
        }
    }
}

pub(crate) fn fixtures<S: ReductionSet<W, D>, const W: usize, const D: usize>() -> Vec<Fixture<W>> {
    corpus::<S, W, D>("vectors")
        .lines()
        .map(Fixture::parse)
        .collect()
}

/// One row of an ideal corpus: a key as key generation holds it, and the
/// challenge its guarded row was intersected with.
pub(crate) struct Key<const W: usize> {
    pub(crate) norm: Scalar<W>,
    pub(crate) root: [Scalar<W>; 2],
    pub(crate) u: Vector<W>,
    pub(crate) v: Vector<W>,
    challenge: Vec<u8>,
    challenge_root: [Scalar<W>; 2],
}

/// Integers of a key before its challenge: the norm, the root and the pair.
const KEY_INTEGERS: usize = 11;

impl<const W: usize> Key<W> {
    fn parse<S: ReductionSet<W, D>, const D: usize>(line: &str) -> Self {
        let mut fields = line.split_whitespace();
        let mut values = fields.by_ref().take(KEY_INTEGERS).map(scalar);
        let mut next = || values.next().expect("key integer");
        let norm = next();
        let root = [next(), next()];
        let u = std::array::from_fn(|_| next());
        let v = std::array::from_fn(|_| next());
        let mut challenge = magnitude(fields.next().expect("challenge"));
        challenge.resize((S::CHALLENGE_BITS as usize).div_ceil(8), 0);
        let challenge_root = std::array::from_fn(|_| scalar(fields.next().expect("root")));
        assert!(fields.next().is_none());
        Self {
            norm,
            root,
            u,
            v,
            challenge,
            challenge_root,
        }
    }
}

pub(crate) fn keys<S: ReductionSet<W, D>, const W: usize, const D: usize>() -> Vec<Key<W>> {
    let keys: Vec<_> = corpus::<S, W, D>("ideals")
        .lines()
        .map(Key::parse::<S, D>)
        .collect();
    assert_eq!(keys.len(), GUARDED_ROWS);
    keys
}

fn guarded<const W: usize>(fixtures: &[Fixture<W>]) -> Vec<&Fixture<W>> {
    let rows: Vec<_> = fixtures
        .iter()
        .filter(|f| f.class == Class::Guarded)
        .collect();
    assert_eq!(rows.len(), GUARDED_ROWS);
    rows
}

fn coordinates<const W: usize>(found: &crate::Intersection<W>) -> impl Iterator<Item = &Scalar<W>> {
    found.u.iter().chain(&found.v).chain([&found.norm])
}

/// Key generation and import reach the same admitted ideal, the same
/// intersection and the reduced basis the oracle recorded, and admission
/// refuses each altered offer.
fn check_key<S: ReductionSet<W, D>, const W: usize, const D: usize>(
    key: &Key<W>,
    expected: &Fixture<W>,
    bounds: &Bounds<W, D>,
) {
    let Key {
        norm: n,
        root,
        u,
        v,
        ..
    } = key;
    let hnf = GenericHnf::from_norm_and_root(n, root);
    let (generated_key, generated) =
        Basis::secret_candidate::<S>(n, root, bounds).expect("admitted candidate");
    for (got, want) in generated
        .u
        .iter()
        .chain(&generated.v)
        .zip(u.iter().chain(v))
    {
        check_bit(got.ct_eq(want), true);
    }
    let imported = GuardedIdeal::<S, W, D>::admit(n.clone(), hnf.columns(), u.clone(), v.clone())
        .expect("imported ideal");
    let intersection = imported
        .intersection(&key.challenge, &key.challenge_root)
        .unwrap();
    let from_generation = generated_key
        .intersection(&key.challenge, &key.challenge_root)
        .unwrap();
    for (got, want) in coordinates(&from_generation).zip(coordinates(&intersection)) {
        check_bit(got.ct_eq(want), true);
    }
    let recorded = expected
        .row
        .u
        .iter()
        .chain(&expected.row.v)
        .chain([&expected.row.norm]);
    for (got, want) in coordinates(&intersection).zip(recorded) {
        check_bit(got.ct_eq(want), true);
    }
    let result = Basis::from_intersection(
        &intersection.norm,
        intersection.u,
        intersection.v,
        Class::Guarded,
        bounds,
    )
    .reduce(Schedule::StepTable);
    expected.check(&result);

    assert!(imported.intersection(&[], &key.challenge_root).is_none());
    let z = Scalar::zero;
    let invalid = imported.intersection(&key.challenge, &[z(), z()]).unwrap();
    coordinates(&invalid).for_each(check_invalid);

    let admit =
        |columns: &[Vector<W>; 4], a, b| GuardedIdeal::<S, W, D>::admit(n.clone(), columns, a, b);
    // A unimodular shear within the same ideal keeps its normal form and
    // index, and takes the second generator beyond the guard.
    let past_guard = geometry::GUARD_BITS + 1;
    let long = std::array::from_fn(|i| v[i].add(&n.mul(&u[i]).shl(past_guard)));
    assert!(admit(hnf.columns(), u.clone(), long).is_none());
    // Shearing the ambient O0 numerator lattice by z1 += 2*z2 keeps its
    // index, parity and Gaussian span. The new span fails left closure.
    let step = geometry::ORDER_DENOMINATOR_BITS;
    let shear = |w: &Vector<W>| {
        [
            w[0].add(&w[2].shl(step)),
            w[1].add(&w[3].shl(step)),
            w[2].clone(),
            w[3].clone(),
        ]
    };
    let mut unstable = hnf.columns().clone();
    let pivot = hnf.pivot().clone();
    let bumped = unstable[2][0].add(&Scalar::from_u64(1u64 << step));
    let bumped = Scalar::select(&bumped.sub(&pivot), &bumped, &bumped.ct_lt(&pivot));
    unstable[2][0] = bumped.clone();
    unstable[3][1] = bumped;
    assert!(admit(&unstable, shear(u), shear(v)).is_none());
    let mut wrong = hnf.columns().clone();
    wrong[2][0] = wrong[2][0].add(&Scalar::one());
    assert!(admit(&wrong, u.clone(), v.clone()).is_none());
    assert!(admit(hnf.columns(), u.clone(), u.clone()).is_none());
    // One past the exclusive Q4 limit. Generation and import share the refusal.
    let prime = field_prime::<S, W, D>().expect("field prime");
    let excessive = Scalar::from_public(
        &Int::one()
            .shl(geometry::secret_norm_bits(prime.bit_length()))
            .unwrap()
            .add(&Int::one())
            .unwrap(),
    );
    let excessive_hnf = GenericHnf::from_norm_and_root(&excessive, root);
    let (pivot_column, root_column) = excessive_hnf.generators();
    assert!(GuardedIdeal::<S, W, D>::admit(
        excessive.clone(),
        excessive_hnf.columns(),
        pivot_column,
        root_column,
    )
    .is_none());
    assert!(Basis::secret_candidate::<S>(&excessive, root, bounds).is_none());
}

fn keys_at<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
    let bounds = Bounds::new::<S>().expect("the set's bounds");
    let fixtures = fixtures::<S, W, D>();
    for (key, expected) in keys::<S, W, D>().iter().zip(guarded(&fixtures)) {
        check_key::<S, W, D>(key, expected, &bounds);
    }
}

fn rows_at<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
    let bounds = Bounds::new::<S>().expect("the set's bounds");
    for f in &fixtures::<S, W, D>() {
        for schedule in SCHEDULES {
            f.check(&f.input(&bounds).reduce(schedule));
        }
    }
}

/// A start the constructor must refuse marks every output of the reduction.
fn invalid_starts_at<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
    let bounds = Bounds::new::<S>().expect("the set's bounds");
    let fixtures = fixtures::<S, W, D>();
    for class in [Class::Guarded, Class::Generic] {
        let f = &fixtures.iter().find(|f| f.class == class).unwrap().row;
        let mut wrong_parity = f.v.clone();
        wrong_parity[1] = wrong_parity[1].add(&Scalar::one());
        for (norm, v) in [
            (Scalar::zero(), f.v.clone()),
            (f.norm.neg(), f.v.clone()),
            (f.norm.shl(1), f.v.clone()),
            (f.norm.clone(), wrong_parity),
            (f.norm.clone(), f.v.each_ref().map(|x| x.shl(1))),
        ] {
            let invalid = Basis::from_intersection(&norm, f.u.clone(), v, class, &bounds)
                .reduce(Schedule::StepTable);
            for x in invalid.u.iter().chain(&invalid.v).chain(&invalid.form) {
                check_invalid(x);
            }
        }
    }
}

/// Steps until `basis` first tests terminal, looking no further than `limit`.
fn steps_to_terminal<const W: usize, const D: usize>(
    mut basis: Basis<W, D>,
    limit: usize,
) -> usize {
    let mut steps = 0;
    while !public_bit(basis.is_terminal()) {
        assert!(steps < limit, "not terminal within {limit} steps");
        basis.step();
        steps += 1;
    }
    steps
}

/// Each row is run one step short of its first terminal state, and is
/// marked. At that state's own count it is the oracle's basis.
fn one_short_at<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
    let bounds = Bounds::new::<S>().expect("the set's bounds");
    for f in &fixtures::<S, W, D>() {
        let full = bounds.steps(f.class).count(Schedule::StepTable);
        let needed = steps_to_terminal(f.input(&bounds), full);
        assert!(needed > 0, "a corpus row starts reduced");
        let short = f.input(&bounds).reduce_steps(needed - 1);
        for x in short.u.iter().chain(&short.v).chain(&short.form) {
            check_invalid(x);
        }
        f.check(&f.input(&bounds).reduce_steps(needed));
    }
}

/// Key generation's count is enough for each corpus key, and one step
/// fewer than a key needs refuses its candidate.
fn short_candidates_at<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
    let bounds = Bounds::new::<S>().expect("the set's bounds");
    for key in &keys::<S, W, D>() {
        let (u, v) = GenericHnf::from_norm_and_root(&key.norm, &key.root).generators();
        let start = Basis::from_intersection(&key.norm, u, v, Class::Generic, &bounds);
        let needed = steps_to_terminal(start, S::SECRET_IDEAL_STEPS);
        assert!(needed > 0, "a generic start is reduced");
        let candidate =
            |steps| Basis::candidate::<S>(&key.norm, &key.root, &bounds, steps).is_some();
        assert!(!candidate(needed - 1));
        assert!(candidate(needed));
    }
}

macro_rules! at_every_set {
    ($check:ident) => {
        $check::<P248, _, _>();
        $check::<P324, _, _>();
        $check::<P376, _, _>();
        $check::<P500, _, _>();
        $check::<P664, _, _>();
    };
}

#[test]
fn every_row_reduces_to_the_oracles_basis_on_both_schedules() {
    at_every_set!(rows_at);
}

#[test]
fn key_generation_and_import_agree_on_every_corpus_key() {
    at_every_set!(keys_at);
}

#[test]
fn an_invalid_start_marks_every_output() {
    at_every_set!(invalid_starts_at);
}

#[test]
fn a_count_one_short_of_terminal_is_marked() {
    at_every_set!(one_short_at);
}

#[test]
fn key_generation_refuses_a_candidate_reduced_too_little() {
    at_every_set!(short_candidates_at);
}
