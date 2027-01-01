// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The walk from a checked key, by the fixed-work methods of `SPEC.md`
//! B.9 (part 4 of the line).
//!
//! It returns the bytes and the refusals of [`crate::walk`]. What it
//! adds is a claim about the built binary: from the entry of
//! [`FixedKey::rerandomize`] to its exits, no branch and no memory
//! address depends on the tweak or on the key (B.9, W1 and W2). The
//! claim is tested on the binaries, not here: `REPORT.md`, part 4.
//!
//! The rules of this module, from the walk's entry to its exits:
//!
//! - no `bool`, `Option`, `Ordering`, early return or index computed from
//!   a secret value. A choice is a [`field::Mask`];
//! - every mask passes the value barrier (`prism-ct-barrier`), the ones
//!   the `fp2` crate returns included;
//! - scalars stay bytes;
//! - nothing allocates;
//! - one function for each row of B.9, named as [`crate::walk`] names
//!   them.
//!
//! The exits (W3) are [`Flags::verdict`], once, after the last step; and,
//! with [`Row8::Variable`] only, the entry to the basis search on the
//! derived key.
//!
//! A key is checked by [`crate::check_public`], in variable time, when an
//! address is first read (row 0). [`FixedKey::from_checked`] builds the
//! fixed-work key from the checked key's two models, and that is
//! variable time too. Neither is part of a payment.

pub mod cases;
pub mod field;
pub mod xonly;

use crate::stream::{field_width, set_id, TWEAK_LEN, WALK_DOMAIN};
use crate::walk::{row_8_derived_basis, second_point_b0, CheckedKey, Refusal, Stop};
use core::marker::PhantomData;
use field::{less, Fe, FixedSet, Mask, MAX_LEN};
use prism_field::ParameterSet;
use sha3::digest::core_api::CoreWrapper;
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::{CShake256, CShake256Core};
use xonly::{
    chain, multiply_public, sum_and_difference, three_point_ladder, Curve, Point, Scalar,
    SCALAR_LEN,
};

/// The bound of the search for the second point of hop 2 (B.6).
pub const SECOND_POINT_BOUND: u16 = crate::walk::SECOND_POINT_BOUND;

/// The two forms of B.9 row 8 this crate builds. Public: a caller's
/// choice, not a function of any secret value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row8 {
    /// Return `A′` without row 11 of B.1 (B.9, option 3).
    Off,
    /// The exit, then the verifier's search and test on the derived key
    /// in variable time (B.9, option 2).
    Variable,
}

/// The parts of a walk, for a caller that times or counts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    /// B.3: the stream and the three drawn values.
    Stream,
    /// B.9 rows 1 and 2: the model, the triple and the scalar of hop 1.
    Rows1And2,
    /// Hop 1's three-point ladder.
    Hop1Ladder,
    /// Hop 1's chain of `e` steps, carrying `C`.
    Hop1Chain,
    /// B.9 row 3: the affine `A₁` and its sign.
    Row3,
    /// B.9 row 7: the two class tests.
    Row7,
    /// B.9 row 4: the search for `P₂`.
    Row4,
    /// `P₂ = [f](x_n : 1)`.
    Cofactor,
    /// B.9 row 5: `D₂`.
    Row5,
    /// Hop 2's three-point ladder.
    Hop2Ladder,
    /// Hop 2's chain of `e` steps, and the affine endpoint.
    Hop2Chain,
    /// B.9 row 6: the model of `E′`.
    Row6,
    /// The encoding of `A′` and the verdict.
    Verdict,
    /// B.9 row 8, in its variable form.
    Row8,
}

impl Stage {
    /// The fourteen, in the order a walk passes them. `Row7` is passed
    /// twice.
    pub const ALL: [Self; 14] = [
        Self::Stream,
        Self::Rows1And2,
        Self::Hop1Ladder,
        Self::Hop1Chain,
        Self::Row3,
        Self::Row7,
        Self::Row4,
        Self::Cofactor,
        Self::Row5,
        Self::Hop2Ladder,
        Self::Hop2Chain,
        Self::Row6,
        Self::Verdict,
        Self::Row8,
    ];

    /// The stage's name in the reports.
    pub fn name(self) -> &'static str {
        match self {
            Self::Stream => "stream",
            Self::Rows1And2 => "rows 1, 2",
            Self::Hop1Ladder => "hop 1 ladder",
            Self::Hop1Chain => "hop 1 chain",
            Self::Row3 => "row 3",
            Self::Row7 => "row 7",
            Self::Row4 => "row 4",
            Self::Cofactor => "cofactor",
            Self::Row5 => "row 5",
            Self::Hop2Ladder => "hop 2 ladder",
            Self::Hop2Chain => "hop 2 chain",
            Self::Row6 => "row 6",
            Self::Verdict => "verdict",
            Self::Row8 => "row 8",
        }
    }
}

/// What is told when a stage of the walk ends. `()` is told nothing and
/// leaves no code behind.
pub trait Observer {
    /// `stage` has just ended.
    fn after(&mut self, stage: Stage);

    /// The choices of the walk that is ending. Told once, before the
    /// exits. The default drops them.
    #[inline(always)]
    fn choices(&mut self, choices: &Choices) {
        let _ = choices;
    }
}

impl Observer for () {
    #[inline(always)]
    fn after(&mut self, _stage: Stage) {}
}

/// The masked choices one walk made, as numbers. They are secret values:
/// a walk hands them to its observer and to nothing else, and `()` drops
/// them. Part 4's structural runs read them to report how often each
/// choice was exercised.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices {
    /// `d` (row 1; row 2 is `d = 2`).
    pub d: u64,
    /// Row 3: 1 when the chain's coefficient was negated.
    pub sign: u64,
    /// Row 4: the index `n`, or 0 when no candidate qualified.
    pub n: u64,
    /// Row 5: 1 when `D₂` is the second of the two abscissas as this
    /// walk formed them, `(Bxz − root)/Bzz`.
    pub difference: u64,
    /// Row 6: which of the six coefficients won, in the order `A`, `−A`,
    /// then the two from each root of `x² + A·x + 1`.
    pub model: u64,
}

/// A derived key's bytes, in a buffer of the longest set's length.
#[derive(Clone, Copy)]
pub struct Derived {
    bytes: [u8; MAX_LEN],
    len: usize,
}

impl Derived {
    /// The bare public key.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

/// A model of the key's curve with the walk's pair in it.
#[derive(Clone, Copy)]
struct Model<F> {
    a: F,
    p: Point<F>,
    q: Point<F>,
    r: Point<F>,
}

impl<F: Fe> Model<F> {
    fn select(clear: &Self, set: &Self, mask: Mask) -> Self {
        Self {
            a: F::select(clear.a, set.a, mask),
            p: Point::select(clear.p, set.p, mask),
            q: Point::select(clear.q, set.q, mask),
            r: Point::select(clear.r, set.r, mask),
        }
    }
}

/// What of a key is secret (W2): its bytes and both of its models.
#[derive(Clone, Copy)]
struct Secret<F> {
    bytes: [u8; MAX_LEN],
    given: Model<F>,
    turned: Model<F>,
}

/// A checked key, for the fixed-work walk.
pub struct FixedKey<S: FixedSet> {
    secret: Secret<S::Ext>,
    /// `u = 1 + b₀·i` (B.6). A function of the set.
    unit: S::Ext,
    set: PhantomData<S>,
}

/// The three drawn values of B.3, as bytes.
#[derive(Clone, Copy)]
pub struct Drawn {
    /// `k₁`, of `e − 1` bits.
    k1: [u8; SCALAR_LEN],
    /// `d`, in `{0, 1, 2}`.
    d: u64,
    /// `k₂`, of `e` bits.
    k2: [u8; SCALAR_LEN],
}

/// A value's place in memory, as an address and a length.
fn region_of<T>(value: &T) -> (usize, usize) {
    (
        core::ptr::from_ref(value) as usize,
        core::mem::size_of_val(value),
    )
}

/// Keep the low `bits` bits of a little-endian integer. `bits` is public.
fn keep_low_bits(bytes: &mut [u8; SCALAR_LEN], bits: usize) {
    for (index, byte) in bytes.iter_mut().enumerate() {
        let below = 8 * index;
        if below >= bits {
            *byte = 0;
        } else if bits - below < 8 {
            *byte &= (1u8 << (bits - below)) - 1;
        }
    }
}

impl Drawn {
    /// Where the three values are in memory. All of them are secret.
    pub fn watched_region(&self) -> (usize, usize) {
        region_of(self)
    }

    /// From `d` and the two scalars as little-endian bytes, as a test
    /// supplies them. Variable time: it refuses a `d` above 2 and a
    /// scalar wider than its field.
    pub fn new<S: FixedSet>(d: u8, k1: &[u8], k2: &[u8]) -> Option<Self> {
        let e = <S::Public as ParameterSet>::E as usize;
        if d > 2 || k1.len() > SCALAR_LEN || k2.len() > SCALAR_LEN {
            return None;
        }
        let mut drawn = Self {
            k1: [0; SCALAR_LEN],
            d: u64::from(d),
            k2: [0; SCALAR_LEN],
        };
        drawn.k1[..k1.len()].copy_from_slice(k1);
        drawn.k2[..k2.len()].copy_from_slice(k2);
        let (given_1, given_2) = (drawn.k1, drawn.k2);
        keep_low_bits(&mut drawn.k1, e - 1);
        keep_low_bits(&mut drawn.k2, e);
        (drawn.k1 == given_1 && drawn.k2 == given_2).then_some(drawn)
    }

    /// B.3's three fields of a stream of `3·W` bytes. Fixed work in the
    /// stream's bytes.
    fn from_stream<S: FixedSet>(stream: &[u8]) -> Self {
        let e = <S::Public as ParameterSet>::E as usize;
        let width = field_width::<S::Public>();
        let mut drawn = Self {
            k1: [0; SCALAR_LEN],
            d: 0,
            k2: [0; SCALAR_LEN],
        };
        drawn.k1[..width].copy_from_slice(&stream[..width]);
        keep_low_bits(&mut drawn.k1, e - 1);
        drawn.k2[..width].copy_from_slice(&stream[2 * width..3 * width]);
        keep_low_bits(&mut drawn.k2, e);
        // d = r mod 3 for r the low e + 1 bits of the second field. 256 is
        // 1 modulo 3, so r is the sum of its bytes modulo 3.
        let mut second = [0u8; SCALAR_LEN];
        second[..width].copy_from_slice(&stream[width..2 * width]);
        keep_low_bits(&mut second, e + 1);
        let sum = second.iter().fold(0u64, |sum, byte| sum + u64::from(*byte));
        // ⌊sum/3⌋ by a product: exact below 2^16, and the sum is below
        // 84·255.
        let quotient = (sum * 43_691) >> 17;
        drawn.d = sum - 3 * quotient;
        drawn
    }

    /// The scalar of hop 1's ladder: `2·k₁ + [d = 1]`, of `e` bits (B.4).
    fn hop_1_scalar(&self, e: u32) -> Scalar {
        let mut bytes = [0u8; SCALAR_LEN];
        let mut carry = Mask::from_equal(self.d, 1).choose_u64(0, 1);
        for (out, byte) in bytes.iter_mut().zip(self.k1.iter()) {
            let wide = (u64::from(*byte) << 1) | carry;
            *out = (wide & 0xff) as u8;
            carry = wide >> 8;
        }
        Scalar { bytes, bits: e }
    }
}

/// The masks a walk carries to its end (B.9 row 7, W4).
#[derive(Clone, Copy)]
pub struct Flags {
    /// Row 8 of B.1, `Intermediate`.
    pub intermediate: Mask,
    /// Row 9 of B.1, `SecondPoint`.
    pub second_point: Mask,
    /// Row 10 of B.1, `Endpoint`.
    pub endpoint: Mask,
    /// The six conditions the specification derives cannot occur, in
    /// W4's order.
    pub counterexample: [Mask; 6],
}

/// What W4's six conditions say, in its order.
const COUNTEREXAMPLES: [&str; 6] = [
    "B.5: no step of hop 1 has kernel (0,0)",
    "B.5: the codomain is a curve",
    "B.6: the abscissas of P₂ ± Q₂ are two field elements",
    "B.6: no step of hop 2 has kernel (0,0)",
    "B.7: the endpoint is a curve",
    "B.7: a curve reached by the walk has six coefficients",
];

impl Flags {
    /// No mask set.
    pub const NONE: Self = Self {
        intermediate: Mask::NONE,
        second_point: Mask::NONE,
        endpoint: Mask::NONE,
        counterexample: [Mask::NONE; 6],
    };

    /// The verdict as a number, without a branch: 0 for none; the row of
    /// the earliest refusal of B.1's order if a refusal's mask is set;
    /// and otherwise 64 plus a bit for each of the six that is.
    fn code(&self) -> u64 {
        let mut code = 0u64;
        for (index, mask) in self.counterexample.iter().enumerate() {
            code |= mask.choose_u64(0, 64 | (1 << index));
        }
        code = self.endpoint.choose_u64(code, Refusal::Endpoint as u64);
        code = self
            .second_point
            .choose_u64(code, Refusal::SecondPoint as u64);
        self.intermediate
            .choose_u64(code, Refusal::Intermediate as u64)
    }

    /// The verdict: an exit of the walk (W3). The earliest refusal of
    /// B.1's order if one is set, and otherwise a counterexample if any
    /// of the six is.
    pub fn verdict(&self) -> Result<(), Stop> {
        verdict_of(self.code())
    }
}

/// The verdict a code names. It branches on the code, which is secret:
/// it is called from the two exits and from nowhere else in a walk.
#[inline(always)]
fn verdict_of(code: u64) -> Result<(), Stop> {
    match code {
        0 => Ok(()),
        8 => Err(Refusal::Intermediate.into()),
        9 => Err(Refusal::SecondPoint.into()),
        10 => Err(Refusal::Endpoint.into()),
        other => {
            let first = (other & 63).trailing_zeros() as usize;
            Err(Stop::Counterexample(
                COUNTEREXAMPLES
                    .get(first)
                    .copied()
                    .unwrap_or("W4: a verdict outside its range"),
            ))
        }
    }
}

/// The first exit (W3): the branch on the verdict, and the walk's
/// result. Never inlined, and the walk returns what it returns without
/// looking at it, so that a tool that reads the built binary finds
/// every branch of the exit under this name.
#[inline(never)]
fn exit_verdict(code: u64, derived: Derived) -> Result<Derived, Stop> {
    match verdict_of(code) {
        Ok(()) => Ok(derived),
        Err(stop) => Err(stop),
    }
}

/// The second exit (W3), of row 8's variable form: the branch on the
/// verdict, then the verifier's search and test on the derived key.
/// Never inlined, for the same reason.
#[inline(never)]
fn exit_row_8<S: FixedSet>(code: u64, derived: Derived) -> Result<Derived, Stop> {
    match verdict_of(code) {
        Ok(()) => match row_8_derived_basis::<S::Public>(derived.as_bytes()) {
            Ok(()) => Ok(derived),
            Err(stop) => Err(stop),
        },
        Err(stop) => Err(stop),
    }
}

/// B.9 row 1: hop 1's direction. The triple `(base, step, difference)`
/// of the three-point ladder, selected by masks: `(P, Q, R)` for `d` of
/// 0 and 1, `(Q, P, R)` for 2. The complement point `C` is the step.
fn row_1_direction<F: Fe>(model: &Model<F>, is_two: Mask) -> (Point<F>, Point<F>, Point<F>) {
    (
        Point::select(model.p, model.q, is_two),
        Point::select(model.q, model.p, is_two),
        model.r,
    )
}

/// B.9 row 2: the model hop 1 starts from, selected by a mask: the
/// turned one when `d = 2`.
fn row_2_start<F: Fe>(secret: &Secret<F>, is_two: Mask) -> Model<F> {
    Model::select(&secret.given, &secret.turned, is_two)
}

/// B.9 row 3: the sign of `A₁` (B.5, condition 2). The lesser of the two
/// coefficients, and `x(Q₂)` in that model; and the mask of the choice.
fn row_3_sign<F: Fe>(a1: F, q2: Point<F>) -> (F, Point<F>, Mask) {
    let flip = less(a1.negate(), a1);
    (
        a1.cond_negate(flip),
        Point {
            x: q2.x.cond_negate(flip),
            z: q2.z,
        },
        flip,
    )
}

/// B.9 row 4: the search for `P₂` (B.6). Every candidate `x_n = n·u`,
/// `n = 1, …, bound`, is tested; the least `n` with `x_n² + A₁·x_n + 1`
/// a non-square is kept by a mask. Returns `x_n`, `n`, and whether none
/// qualified (then `x_n` is `u` and `n` is zero). `bound` is public.
pub fn row_4_second_point<F: Fe>(a1: F, unit: F, bound: u16) -> (F, u64, Mask) {
    let mut x = F::zero();
    let mut chosen = unit;
    let mut index = 0u64;
    let mut found = Mask::NONE;
    for n in 1..=u64::from(bound) {
        x = x.add(unit);
        let qualifies = x
            .square()
            .add(a1.mul(x))
            .add(F::one())
            .is_square()
            .negated();
        let take = qualifies.and(found.negated());
        chosen = F::select(chosen, x, take);
        index = take.choose_u64(index, n);
        found = found.or(qualifies);
    }
    (chosen, index, found.negated())
}

/// B.9 row 5: `D₂` (B.6), the lesser of the two abscissas of `P₂ ± Q₂`;
/// whether they are not two field elements; and the mask of the choice.
fn row_5_difference<F: Fe>(a1: F, p2: Point<F>, q2: Point<F>) -> (F, Mask, Mask) {
    let ([first, second], bad) = sum_and_difference(a1, p2, q2);
    let take_second = less(second, first);
    (F::select(first, second, take_second), bad, take_second)
}

/// B.9 row 6: the model of `E′` (B.7). The least of its six
/// coefficients; whether there are not six; and which one won.
fn row_6_endpoint_model<F: Fe>(a_end: F) -> (F, Mask, u64) {
    let (root, found) = a_end.square().sub(F::from_pair(4, 0)).sqrt();
    let mut bad = found.negated();
    let half = F::from_pair(2, 0).invert();
    let mut best = a_end;
    let mut winner = 0u64;
    let mut number = 0u64;
    let mut offer = |candidate: F| {
        number += 1;
        let take = less(candidate, best);
        best = F::select(best, candidate, take);
        winner = take.choose_u64(winner, number);
    };
    offer(a_end.negate());
    for alpha in [
        root.sub(a_end).mul(half),
        root.negate().sub(a_end).mul(half),
    ] {
        let (lambda, found) = alpha.square().sub(F::one()).sqrt();
        bad = bad.or(found.negated()).or(lambda.is_zero());
        let moved = alpha.add(alpha).add(alpha).add(a_end).mul(lambda.invert());
        offer(moved);
        offer(moved.negate());
    }
    (best, bad, winner)
}

/// B.9 row 7: the class test behind `Intermediate` and `Endpoint`, as a
/// mask: `A = 0`, `A² = 3` or `2·A² = 9`.
pub fn row_7_excluded<F: Fe>(coefficient: F) -> Mask {
    let square = coefficient.square();
    coefficient
        .is_zero()
        .or(square.equals(F::from_pair(3, 0)))
        .or(square.add(square).equals(F::from_pair(9, 0)))
}

fn decode_point<F: Fe>(x: &[u8], z: &[u8]) -> Option<Point<F>> {
    Some(Point {
        x: F::decode(x)?,
        z: F::decode(z)?,
    })
}

fn decode_model<F: Fe>(cells: &[Vec<u8>; 7]) -> Option<Model<F>> {
    Some(Model {
        a: F::decode(&cells[0])?,
        p: decode_point(&cells[1], &cells[2])?,
        q: decode_point(&cells[3], &cells[4])?,
        r: decode_point(&cells[5], &cells[6])?,
    })
}

impl<S: FixedSet> FixedKey<S> {
    /// The fixed-work key of a checked key: its bytes and its two
    /// models, crossed by their encodings. Variable time.
    pub fn from_checked(key: &CheckedKey<S::Public>) -> Option<Self> {
        let [given, turned] = key.models_encoded();
        let mut bytes = [0u8; MAX_LEN];
        bytes
            .get_mut(..key.as_bytes().len())?
            .copy_from_slice(key.as_bytes());
        Some(Self {
            secret: Secret {
                bytes,
                given: decode_model(&given)?,
                turned: decode_model(&turned)?,
            },
            unit: S::Ext::from_pair(1, second_point_b0::<S::Public>()?),
            set: PhantomData,
        })
    }

    /// Where the key's secret values are in memory, as an address and a
    /// length: its bytes and both models, and nothing public. For a
    /// tool that marks them (part 4's structural runs).
    pub fn watched_region(&self) -> (usize, usize) {
        region_of(&self.secret)
    }

    /// `u = 1 + b₀·i` of the set (B.6).
    pub fn unit(&self) -> S::Ext {
        self.unit
    }

    /// The stream of B.3, into a buffer of the longest set's length.
    fn stream(&self, tweak: &[u8; TWEAK_LEN], out: &mut [u8; 3 * SCALAR_LEN]) -> Option<usize> {
        let length = 3 * field_width::<S::Public>();
        let mut hash: CShake256 = CoreWrapper::from_core(CShake256Core::new(WALK_DOMAIN));
        hash.update(&set_id::<S::Public>()?);
        hash.update(
            self.secret
                .bytes
                .get(..<S::Public as ParameterSet>::PUBLIC_KEY_LEN)?,
        );
        hash.update(tweak);
        hash.finalize_xof().read(out.get_mut(..length)?);
        Some(length)
    }

    /// `rerandomize_public` for a caller that holds a checked key: rows 7
    /// to 11 of B.1, or rows 7 to 10 with [`Row8::Off`].
    pub fn rerandomize(&self, tweak: &[u8], row_8: Row8) -> Result<Derived, Stop> {
        self.rerandomize_observed(tweak, row_8, &mut ())
    }

    /// [`Self::rerandomize`], telling `observer` when each stage ends.
    pub fn rerandomize_observed(
        &self,
        tweak: &[u8],
        row_8: Row8,
        observer: &mut impl Observer,
    ) -> Result<Derived, Stop> {
        // The tweak's length is public.
        let Ok(tweak) = <&[u8; TWEAK_LEN]>::try_from(tweak) else {
            return Err(Refusal::TweakLength.into());
        };
        let mut stream = [0u8; 3 * SCALAR_LEN];
        let Some(length) = self.stream(tweak, &mut stream) else {
            return Err(Stop::Counterexample("B.3: e and f fit 16 bits"));
        };
        let drawn = Drawn::from_stream::<S>(&stream[..length]);
        observer.after(Stage::Stream);
        self.walk(&drawn, row_8, observer)
    }

    /// B.4 to B.7 from the three drawn values.
    pub fn walk(
        &self,
        drawn: &Drawn,
        row_8: Row8,
        observer: &mut impl Observer,
    ) -> Result<Derived, Stop> {
        let e = <S::Public as ParameterSet>::E;
        let cofactor = <S::Public as ParameterSet>::COFACTOR.value();
        let mut flags = Flags::NONE;

        // Hop 1 (B.4) and the intermediate curve's model (B.5).
        let is_two = Mask::from_equal(drawn.d, 2);
        let start = row_2_start(&self.secret, is_two);
        let (base, step, difference) = row_1_direction(&start, is_two);
        let scalar = drawn.hop_1_scalar(e);
        observer.after(Stage::Rows1And2);
        let curve = Curve::from_coefficient(start.a);
        let kernel = three_point_ladder(curve, &scalar, base, step, difference);
        observer.after(Stage::Hop1Ladder);
        let mut images = [step];
        let (codomain, bad) = chain(curve, kernel, e, &mut images);
        flags.counterexample[0] = bad;
        observer.after(Stage::Hop1Chain);
        let (raw, bad) = codomain.coefficient();
        flags.counterexample[1] = bad;
        let (a1, q2, sign) = row_3_sign(raw, images[0]);
        observer.after(Stage::Row3);
        flags.intermediate = row_7_excluded(a1);
        observer.after(Stage::Row7);

        // Hop 2 (B.6).
        let curve_1 = Curve::from_coefficient(a1);
        let (x_n, n, none) = row_4_second_point(a1, self.unit, SECOND_POINT_BOUND);
        flags.second_point = none;
        observer.after(Stage::Row4);
        let p2 = multiply_public(curve_1, Point::affine(x_n), cofactor);
        observer.after(Stage::Cofactor);
        let (d2, bad, difference) = row_5_difference(a1, p2, q2);
        flags.counterexample[2] = bad;
        observer.after(Stage::Row5);
        let scalar = Scalar {
            bytes: drawn.k2,
            bits: e,
        };
        let kernel_2 = three_point_ladder(curve_1, &scalar, p2, q2, Point::affine(d2));
        observer.after(Stage::Hop2Ladder);
        let (codomain, bad) = chain(curve_1, kernel_2, e, &mut []);
        flags.counterexample[3] = bad;
        let (a_end, bad) = codomain.coefficient();
        flags.counterexample[4] = bad;
        observer.after(Stage::Hop2Chain);

        // The derived key (B.7).
        flags.endpoint = row_7_excluded(a_end);
        observer.after(Stage::Row7);
        let (derived_key, bad, model) = row_6_endpoint_model(a_end);
        flags.counterexample[5] = bad;
        observer.after(Stage::Row6);
        let mut derived = Derived {
            bytes: [0; MAX_LEN],
            len: <S::Ext as Fe>::LEN,
        };
        derived_key.encode(&mut derived.bytes);
        let code = flags.code();
        observer.after(Stage::Verdict);
        observer.choices(&Choices {
            d: drawn.d,
            sign: sign.choose_u64(0, 1),
            n,
            difference: difference.choose_u64(0, 1),
            model,
        });

        // The exits (W3).
        match row_8 {
            Row8::Off => exit_verdict(code, derived),
            Row8::Variable => {
                let result = exit_row_8::<S>(code, derived);
                observer.after(Stage::Row8);
                result
            }
        }
    }
}
