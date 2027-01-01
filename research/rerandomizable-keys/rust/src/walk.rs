// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! `check_public` and `rerandomize_public` (`SPEC.md` B.1 to B.7).
//!
//! Variable time. Each row of table B.9 is one function, named `row_N_…`
//! after it, and nothing else decides what that row decides.

use crate::order::{class_coefficients, excluded_class, least, less, lesser, two_torsion_roots};
use crate::stream::{bits_hex, fields, stream, Fields, TWEAK_LEN};
use crate::xonly::{
    chain, double_times, multiply_small, sum_and_difference, three_point_ladder, Curve, Point,
    Scale,
};
use core::marker::PhantomData;
use prism_field::{Field, ParameterSet};
use prism_verify::basis::BasisHint;
use prism_verify::prepared::PreparedKey;
use prism_verify::VerifyError;

/// The bound of the search for the second point of hop 2 (B.6).
pub const SECOND_POINT_BOUND: u16 = 128;

/// The refusals of B.1, in its order. The discriminant is the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Refusal {
    /// Row 1, `Length`: the key is not the set's key length.
    KeyLength = 1,
    /// Row 2, `Canonical`: a field component is not in `[0, p)`.
    Canonical = 2,
    /// Row 3, `Origin`: `A = 0`.
    Origin = 3,
    /// Row 4, `Singular`: `A² = 4`.
    Singular = 4,
    /// Row 5, `Model`: `A² − 4` is not a square, `A² = 3`, `2·A² = 9`, or
    /// `A` is not the least coefficient of its class.
    Model = 5,
    /// Row 6, `Basis`: the key gives no basis of `E[2^e]`.
    KeyBasis = 6,
    /// Row 7, `Length`: the tweak is not 32 bytes.
    TweakLength = 7,
    /// Row 8, `Intermediate`: the intermediate curve has `j ∈ {0, 1728}`.
    Intermediate = 8,
    /// Row 9, `SecondPoint`: no candidate within the bound.
    SecondPoint = 9,
    /// Row 10, `Endpoint`: the endpoint has `j ∈ {0, 1728}`.
    Endpoint = 10,
    /// Row 11, `Basis`: the derived key gives no basis of `E[2^e]`.
    DerivedBasis = 11,
}

impl Refusal {
    /// The row of B.1.
    pub fn row(self) -> u8 {
        self as u8
    }

    /// The refusal's name in B.1. Rows 1 and 7 share one, and rows 6 and 11.
    pub fn name(self) -> &'static str {
        match self {
            Self::KeyLength | Self::TweakLength => "Length",
            Self::Canonical => "Canonical",
            Self::Origin => "Origin",
            Self::Singular => "Singular",
            Self::Model => "Model",
            Self::KeyBasis | Self::DerivedBasis => "Basis",
            Self::Intermediate => "Intermediate",
            Self::SecondPoint => "SecondPoint",
            Self::Endpoint => "Endpoint",
        }
    }
}

/// Why a call returned no bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A refusal of B.1.
    Refused(Refusal),
    /// A statement the specification derives did not hold on this input.
    /// No input is known to reach it, and one that does is a finding
    /// about the specification. It is an error value and not a panic,
    /// because the key's bytes are not trusted.
    Counterexample(&'static str),
}

impl From<Refusal> for Stop {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

fn derived<T>(value: Option<T>, statement: &'static str) -> Result<T, Stop> {
    value.ok_or(Stop::Counterexample(statement))
}

/// Every intermediate value of one walk, in the form of the vectors
/// file: a field element is the hex of its encoding, a scalar a hex
/// integer. A value the walk did not reach is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// `k₁`.
    pub k1: Option<String>,
    /// `d`.
    pub d: Option<String>,
    /// `k₂`.
    pub k2: Option<String>,
    /// `x(P)`, cleared.
    pub x_p: Option<String>,
    /// `x(R)`, cleared.
    pub x_r: Option<String>,
    /// `x(Q)`, the walk's.
    pub x_q: Option<String>,
    /// `x(K₁)`.
    pub x_k1: Option<String>,
    /// `A₁`.
    pub a1: Option<String>,
    /// `x(Q₂)`.
    pub x_q2: Option<String>,
    /// The second-point index `n`.
    pub n: Option<String>,
    /// `x(P₂)`.
    pub x_p2: Option<String>,
    /// `D₂`.
    pub d2: Option<String>,
    /// `x(K₂)`.
    pub x_k2: Option<String>,
    /// `j(E′)`.
    pub j_end: Option<String>,
    /// `A′`.
    pub derived: Option<String>,
    /// The top of `ψ₁(C)` was `(0,0)` in the model the chain returned (B.5).
    pub codomain_zero_is_dual: Option<bool>,
    /// `P₂` has order `2^e` and a top other than `(0,0)` (B.6).
    pub second_point_ok: Option<bool>,
    /// The top of `K₂` is not `(0,0)`: hop 2 does not backtrack (B.6).
    pub never_backtracks: Option<bool>,
}

impl Trace {
    /// The cells of a vectors line after `stream`, in its column order.
    pub fn cells(&self) -> Vec<String> {
        [
            &self.k1,
            &self.d,
            &self.k2,
            &self.x_p,
            &self.x_r,
            &self.x_q,
            &self.x_k1,
            &self.a1,
            &self.x_q2,
            &self.n,
            &self.x_p2,
            &self.d2,
            &self.x_k2,
            &self.j_end,
            &self.derived,
        ]
        .iter()
        .map(|cell| (*cell).clone().unwrap_or_else(|| "-".to_string()))
        .collect()
    }

    /// The names of those cells.
    pub const COLUMNS: [&'static str; 15] = [
        "k1", "d", "k2", "xP", "xR", "xQ", "xK1", "A1", "xQ2", "n", "xP2", "D2", "xK2", "jE",
        "derived",
    ];
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn element_hex<L: ParameterSet>(value: L::Ext) -> String {
    hex(&L::ext_encode(value))
}

fn point_hex<L: ParameterSet>(point: Point<L::Ext>) -> Option<String> {
    point.x_affine().map(element_hex::<L>)
}

/// Hop 1's result from one model of the key's curve, encoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedHop {
    /// `A₁`.
    pub a1: Vec<u8>,
    /// `x(Q₂)`.
    pub x_q2: Vec<u8>,
}

/// A model of the key's curve with the walk's pair in it.
#[derive(Clone, Copy, Debug)]
pub struct Model<F> {
    /// The coefficient.
    pub a: F,
    /// `x(P)`.
    pub p: Point<F>,
    /// `x(Q)`.
    pub q: Point<F>,
    /// `x(R)`, `R = P − Q`.
    pub r: Point<F>,
}

/// A key that passed `check_public`.
///
/// It holds the walk's pair `(P, Q)` with `R` (B.2, A1) in two models of
/// the curve, both computed from the key alone: the given one, and the
/// one with the top of `P` at `(0,0)` (B.9 row 2).
#[derive(Clone, Debug)]
pub struct CheckedKey<L: ParameterSet> {
    bytes: Vec<u8>,
    hint: BasisHint,
    given: Model<L::Ext>,
    turned: Model<L::Ext>,
    set: PhantomData<L>,
}

/// B.1 rows 1 to 4: the key's coefficient.
fn decode_key<L: ParameterSet>(key_bytes: &[u8]) -> Result<L::Ext, Refusal> {
    if key_bytes.len() != L::PUBLIC_KEY_LEN {
        return Err(Refusal::KeyLength);
    }
    let a = L::ext_decode(key_bytes).ok_or(Refusal::Canonical)?;
    if a.is_zero() {
        return Err(Refusal::Origin);
    }
    if a.square().same(L::Ext::from_u64(4)) {
        return Err(Refusal::Singular);
    }
    Ok(a)
}

/// B.1 row 5: the least-model test.
fn model_row<L: ParameterSet>(a: L::Ext) -> Result<(), Refusal> {
    let candidates = class_coefficients(a).ok_or(Refusal::Model)?;
    if excluded_class(a) {
        return Err(Refusal::Model);
    }
    match least::<L>(&candidates) {
        Some(best) if best.same(a) => Ok(()),
        _ => Err(Refusal::Model),
    }
}

/// B.9 row 0, and B.1 row 6: the basis-index search on a key, and the
/// test that the points it names are a basis. The verifier's, unchanged.
fn row_0_key_basis<L: ParameterSet>(key_bytes: &[u8]) -> Result<BasisHint, Stop> {
    match PreparedKey::<L>::prepare(key_bytes) {
        Ok(prepared) => Ok(prepared.hint()),
        Err(VerifyError::Basis) => Err(Refusal::KeyBasis.into()),
        Err(_) => Err(Stop::Counterexample(
            "a key that passed rows 1 to 4 is refused by the verifier for another reason than Basis",
        )),
    }
}

/// B.9 row 8, and B.1 row 11: the same search and test on the derived key.
pub fn row_8_derived_basis<L: ParameterSet>(derived_bytes: &[u8]) -> Result<(), Stop> {
    match PreparedKey::<L>::prepare(derived_bytes) {
        Ok(_) => Ok(()),
        Err(VerifyError::Basis) => Err(Refusal::DerivedBasis.into()),
        Err(_) => Err(Stop::Counterexample(
            "a derived key is refused by the verifier for another reason than Basis (B.7: rows 1 to 5 hold by construction)",
        )),
    }
}

/// The uncleared abscissas of `P` and `R` (B.2).
fn named_abscissas<L: ParameterSet>(a: L::Ext, hint: BasisHint) -> Option<(L::Ext, L::Ext)> {
    let index = L::Ext::from_u64(u64::from(hint.index()));
    let x = if hint.coefficient_is_square() {
        // −A/(1 + i·b)
        let denominator = L::Ext::one().add(L::ext_i().mul(index));
        a.negate().mul(denominator.inv()?)
    } else {
        index.mul(a)
    };
    Some((x, x.negate().sub(a)))
}

/// The walk's pair in the given model: `P`, `R`, and the walk's `Q`, the
/// lesser of the two abscissas of `P ± R` (B.2, A1).
fn walk_pair<L: ParameterSet>(
    a: L::Ext,
    hint: BasisHint,
    scale: &mut Scale<'_, L::Ext>,
) -> Result<Model<L::Ext>, Stop> {
    let curve = scale.curve(Curve::from_coefficient(a));
    let (x_p, x_r) = derived(named_abscissas::<L>(a, hint), "B.2: 1 + i·b has an inverse")?;
    let f = L::COFACTOR.value();
    let p = multiply_small(curve, scale.point(Point::affine(x_p)), f, scale);
    let r = multiply_small(curve, scale.point(Point::affine(x_r)), f, scale);
    let [first, second] = derived(
        sum_and_difference(a, p, r),
        "B.2: the abscissas of P ± R are two field elements",
    )?;
    let q = scale.point(Point::affine(lesser::<L>(first, second)));
    Ok(Model { a, p, q, r })
}

/// What `q_is_above_zero` looks at, for any key the verifier accepts,
/// least model or not.
#[derive(Clone, Copy, Debug)]
pub struct KeyPoints<F> {
    /// The key's coefficient.
    pub a: F,
    /// `P`, cleared.
    pub p: Point<F>,
    /// `R`, cleared.
    pub r: Point<F>,
    /// The two candidates for `Q`, `P − R` and `P + R` in some order: the
    /// lesser abscissa first, which is the walk's `Q` (A1).
    pub candidates: [Point<F>; 2],
    /// The verifier's `Q`: `prism_isogeny::torsion::even_basis`'s
    /// `difference`, from the coordinates its ladder returns (ledger O21).
    pub verifier_q: Point<F>,
}

/// `P`, `R`, both candidates for `Q` and the verifier's `Q`, for a key
/// that passes rows 1 to 4 and row 6. Row 5 is not applied.
pub fn key_points<L: ParameterSet>(key_bytes: &[u8]) -> Result<KeyPoints<L::Ext>, Stop> {
    let a = decode_key::<L>(key_bytes)?;
    let hint = row_0_key_basis::<L>(key_bytes)?;
    let scale = &mut Scale::none();
    let curve = Curve::from_coefficient(a);
    let (x_p, x_r) = derived(named_abscissas::<L>(a, hint), "B.2: 1 + i·b has an inverse")?;
    let f = L::COFACTOR.value();
    let p = multiply_small(curve, Point::affine(x_p), f, scale);
    let r = multiply_small(curve, Point::affine(x_r), f, scale);
    let [first, second] = derived(
        sum_and_difference(a, p, r),
        "B.2: the abscissas of P ± R are two field elements",
    )?;
    let (low, high) = if less::<L>(second, first) {
        (second, first)
    } else {
        (first, second)
    };
    let even = derived(
        prism_isogeny::torsion::even_basis::<L>(a, hint.index(), hint.coefficient_is_square()),
        "the verifier's basis exists for a key it accepts",
    )?;
    Ok(KeyPoints {
        a,
        p,
        r,
        candidates: [Point::affine(low), Point::affine(high)],
        verifier_q: Point {
            x: even.difference.x,
            z: even.difference.z,
        },
    })
}

/// B.9 row 2, the key's part: the model with the top of `P` at `(0,0)`,
/// and the walk's pair in it. `x → (x − α)/λ` with `λ² = α² − 1`.
fn turned_model<L: ParameterSet>(
    given: &Model<L::Ext>,
    scale: &mut Scale<'_, L::Ext>,
) -> Result<Model<L::Ext>, Stop> {
    let curve = scale.curve(Curve::from_coefficient(given.a));
    let top = double_times(curve, given.p, L::E - 1, scale);
    let alpha = derived(top.x_affine(), "B.2: P has order 2^e")?;
    let lambda = derived(
        alpha.square().sub(L::Ext::one()).sqrt(),
        "B.7: λ is in the field for a point of order 2 of a key",
    )?;
    let inverse = derived(lambda.inv(), "B.2: λ is not zero")?;
    let a = alpha.mul(L::Ext::from_u64(3)).add(given.a).mul(inverse);
    let mut moved = |point: Point<L::Ext>| {
        scale.point(Point {
            x: point.x.sub(alpha.mul(point.z)),
            z: lambda.mul(point.z),
        })
    };
    Ok(Model {
        a,
        p: moved(given.p),
        q: moved(given.q),
        r: moved(given.r),
    })
}

/// `check_public` (B.1): a checked key, or the first refusal of rows 1 to 6.
pub fn check_public<L: ParameterSet>(key_bytes: &[u8]) -> Result<CheckedKey<L>, Stop> {
    check_public_scaled::<L>(key_bytes, &mut Scale::none())
}

/// `check_public`, with every projective value rescaled by `scale`.
pub fn check_public_scaled<L: ParameterSet>(
    key_bytes: &[u8],
    scale: &mut Scale<'_, L::Ext>,
) -> Result<CheckedKey<L>, Stop> {
    let a = decode_key::<L>(key_bytes)?;
    model_row::<L>(a)?;
    let hint = row_0_key_basis::<L>(key_bytes)?;
    let given = walk_pair::<L>(a, hint, scale)?;
    let turned = turned_model::<L>(&given, scale)?;
    Ok(CheckedKey {
        bytes: key_bytes.to_vec(),
        hint,
        given,
        turned,
        set: PhantomData,
    })
}

/// `rerandomize_public` (B.1): the derived key's bytes, or the first
/// refusal of rows 1 to 11.
pub fn rerandomize_public<L: ParameterSet>(
    key_bytes: &[u8],
    tweak: &[u8],
) -> Result<Vec<u8>, Stop> {
    check_public::<L>(key_bytes)?.rerandomize(tweak, &mut Scale::none(), None)
}

/// What the three-point ladder of hop 1 takes, and the complement point.
pub struct Direction<F> {
    base: Point<F>,
    step: Point<F>,
    difference: Point<F>,
    scalar: Vec<bool>,
    /// The complement point `C`.
    pub complement: Point<F>,
}

impl<F: Field> Direction<F> {
    /// The kernel generator `K₁`.
    pub fn kernel(&self, curve: Curve<F>, scale: &mut Scale<'_, F>) -> Point<F> {
        three_point_ladder(
            curve,
            &self.scalar,
            self.base,
            self.step,
            self.difference,
            scale,
        )
    }
}

/// B.9 row 1: hop 1's direction. The triple `(base, step, difference)`
/// and the scalar of the three-point ladder, for `d` and `k₁` (B.4):
/// `P + [2k₁]Q`, `P + [2k₁ + 1]Q` or `Q + [2k₁]P`; and the complement
/// point `C`.
pub fn row_1_direction<F: Field>(model: &Model<F>, d: u8, k1: &[bool]) -> Direction<F> {
    let mut scalar = Vec::with_capacity(k1.len() + 1);
    scalar.push(d == 1);
    scalar.extend_from_slice(k1);
    if d == 2 {
        // x(Q − P) = x(P − Q) = x(R)
        Direction {
            base: model.q,
            step: model.p,
            difference: model.r,
            scalar,
            complement: model.p,
        }
    } else {
        Direction {
            base: model.p,
            step: model.q,
            difference: model.r,
            scalar,
            complement: model.q,
        }
    }
}

/// B.9 row 2: the model hop 1 starts from. The kernel `[2k₁]P + Q` is
/// above `(0,0)` in the given model; in the turned one its top is not
/// `(0,0)`, and one isogeny routine serves all three directions.
pub fn row_2_start<L: ParameterSet>(key: &CheckedKey<L>, d: u8) -> &Model<L::Ext> {
    if d == 2 {
        &key.turned
    } else {
        &key.given
    }
}

/// B.9 row 3: the sign of `A₁` (B.5, condition 2). The lesser of the two
/// coefficients, and `x(Q₂)` in that model.
pub fn row_3_sign<L: ParameterSet>(
    a1: L::Ext,
    q2: Point<L::Ext>,
    scale: &mut Scale<'_, L::Ext>,
) -> (L::Ext, Point<L::Ext>) {
    if less::<L>(a1.negate(), a1) {
        let flipped = Point {
            x: q2.x.negate(),
            z: q2.z,
        };
        (a1.negate(), scale.point(flipped))
    } else {
        (a1, q2)
    }
}

/// B.9 row 4: the search for `P₂` (B.6). The least `n ≤ bound` with
/// `x_n² + A₁·x_n + 1` a non-square, for `x_n = n·(1 + b₀·i)`; and `x_n`.
pub fn row_4_second_point<L: ParameterSet>(a1: L::Ext, bound: u16) -> Option<(u16, L::Ext)> {
    let u = second_point_unit::<L>()?;
    let mut x = L::Ext::zero();
    for n in 1..=bound {
        x = x.add(u);
        if !x.square().add(a1.mul(x)).add(L::Ext::one()).is_square() {
            return Some((n, x));
        }
    }
    None
}

/// `b₀`: the least positive integer with `1 + b₀²` a non-square modulo `p`.
pub fn second_point_b0<L: ParameterSet>() -> Option<u64> {
    (1..=u64::from(u16::MAX)).find(|b| {
        let square = L::Base::from_u64(*b).square();
        !L::Base::one().add(square).is_square()
    })
}

/// `u = 1 + b₀·i`.
fn second_point_unit<L: ParameterSet>() -> Option<L::Ext> {
    let b0 = L::Ext::from_u64(second_point_b0::<L>()?);
    Some(L::Ext::one().add(L::ext_i().mul(b0)))
}

/// B.9 row 5: `D₂` (B.6), the lesser of the two abscissas of `P₂ ± Q₂`.
pub fn row_5_difference<L: ParameterSet>(
    a1: L::Ext,
    p2: Point<L::Ext>,
    q2: Point<L::Ext>,
) -> Option<L::Ext> {
    let [first, second] = sum_and_difference(a1, p2, q2)?;
    Some(lesser::<L>(first, second))
}

/// B.9 row 6: the model of `E′` (B.7). The least of its six coefficients.
pub fn row_6_endpoint_model<L: ParameterSet>(a_end: L::Ext) -> Option<L::Ext> {
    let candidates = class_coefficients(a_end)?;
    if candidates.len() != 6 {
        return None;
    }
    least::<L>(&candidates)
}

/// B.9 row 7: the class test behind `Intermediate` and `Endpoint`.
/// `SecondPoint` is the search of row 4 ending empty.
pub fn row_7_excluded<F: Field>(coefficient: F) -> bool {
    excluded_class(coefficient)
}

/// `256·(A² − 3)³/(A² − 4)`.
fn j_invariant<F: Field>(a: F) -> Option<F> {
    let square = a.square();
    let cube = square.sub(F::from_u64(3));
    let numerator = cube.square().mul(cube).mul(F::from_u64(256));
    Some(numerator.mul(square.sub(F::from_u64(4)).inv()?))
}

impl<L: ParameterSet> CheckedKey<L> {
    /// The key's bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The index and the branch the verifier's search found.
    pub fn hint(&self) -> BasisHint {
        self.hint
    }

    /// The abscissas of `P`, the walk's `Q`, and `R`, in that order, in
    /// the given model.
    pub fn pair(&self) -> [Point<L::Ext>; 3] {
        [self.given.p, self.given.q, self.given.r]
    }

    /// The key's coefficient.
    pub fn coefficient(&self) -> L::Ext {
        self.given.a
    }

    /// The two models of B.9 row 2, encoded, for part 4's fixed-work key
    /// ([`crate::fixed::FixedKey`]): the given one, then the one with the
    /// top of `P` at `(0,0)`. Each is `A`, then `X` and `Z` of `P`, of
    /// the walk's `Q` and of `R`, as this key holds them.
    pub fn models_encoded(&self) -> [[Vec<u8>; 7]; 2] {
        [&self.given, &self.turned].map(|model| {
            [
                model.a, model.p.x, model.p.z, model.q.x, model.q.z, model.r.x, model.r.z,
            ]
            .map(L::ext_encode)
        })
    }

    /// `rerandomize_public` for a caller that holds a checked key: rows 7
    /// to 11.
    pub fn rerandomize(
        &self,
        tweak: &[u8],
        scale: &mut Scale<'_, L::Ext>,
        trace: Option<&mut Trace>,
    ) -> Result<Vec<u8>, Stop> {
        if tweak.len() != TWEAK_LEN {
            return Err(Refusal::TweakLength.into());
        }
        let bytes = derived(stream::<L>(&self.bytes, tweak), "B.3: e and f fit 16 bits")?;
        let drawn = derived(fields::<L>(&bytes), "B.3: the stream is 3·W bytes")?;
        self.walk(&drawn, scale, trace)
    }

    /// Hop 1 from any model of the key's curve in which the kernel's top
    /// is not `(0,0)`: the intermediate coefficient in the model of B.5
    /// and `x(Q₂)`. Used by the walk, and by `model_is_pinned`.
    fn hop_1(
        model: &Model<L::Ext>,
        d: u8,
        k1: &[bool],
        scale: &mut Scale<'_, L::Ext>,
        trace: &mut Option<&mut Trace>,
    ) -> Result<(L::Ext, Point<L::Ext>), Stop> {
        let curve = scale.curve(Curve::from_coefficient(model.a));
        let direction = row_1_direction(model, d, k1);
        let kernel = direction.kernel(curve, scale);
        let (codomain, images) = derived(
            chain(curve, kernel, L::E, &[direction.complement], scale),
            "B.5: no step of hop 1 has kernel (0,0)",
        )?;
        let q2 = images[0];
        if let Some(trace) = trace {
            // B.5, condition 1, "reached for free": checked when traced.
            let top = double_times(codomain, q2, L::E - 1, scale);
            trace.codomain_zero_is_dual = Some(top.is_zero_zero());
        }
        let raw = derived(codomain.coefficient(), "B.5: the codomain is a curve")?;
        Ok(row_3_sign::<L>(raw, q2, scale))
    }

    /// B.4 to B.7 from the three drawn values.
    pub fn walk(
        &self,
        drawn: &Fields,
        scale: &mut Scale<'_, L::Ext>,
        mut trace: Option<&mut Trace>,
    ) -> Result<Vec<u8>, Stop> {
        let e = L::E;
        if drawn.d > 2 || drawn.k1.len() != e as usize - 1 || drawn.k2.len() != e as usize {
            return Err(Stop::Counterexample(
                "B.3: the drawn values have their widths",
            ));
        }
        if let Some(trace) = trace.as_deref_mut() {
            trace.k1 = Some(bits_hex(&drawn.k1));
            trace.d = Some(format!("{:x}", drawn.d));
            trace.k2 = Some(bits_hex(&drawn.k2));
            trace.x_p = point_hex::<L>(self.given.p);
            trace.x_r = point_hex::<L>(self.given.r);
            trace.x_q = point_hex::<L>(self.given.q);
        }

        // Hop 1 (B.4) and the intermediate curve's model (B.5).
        let start = row_2_start(self, drawn.d);
        let (a1, q2) = Self::hop_1(start, drawn.d, &drawn.k1, scale, &mut trace)?;
        if let Some(trace) = trace.as_deref_mut() {
            // x(K₁) in the given model, whichever model hop 1 ran from.
            let curve = Curve::from_coefficient(self.given.a);
            let in_given = row_1_direction(&self.given, drawn.d, &drawn.k1).kernel(curve, scale);
            trace.x_k1 = point_hex::<L>(in_given);
        }
        if row_7_excluded(a1) {
            return Err(Refusal::Intermediate.into());
        }
        if let Some(trace) = trace.as_deref_mut() {
            trace.a1 = Some(element_hex::<L>(a1));
            trace.x_q2 = point_hex::<L>(q2);
        }

        // Hop 2 (B.6).
        let curve_1 = scale.curve(Curve::from_coefficient(a1));
        let (n, x_n) =
            row_4_second_point::<L>(a1, SECOND_POINT_BOUND).ok_or(Refusal::SecondPoint)?;
        let p2 = multiply_small(
            curve_1,
            scale.point(Point::affine(x_n)),
            L::COFACTOR.value(),
            scale,
        );
        let d2 = derived(
            row_5_difference::<L>(a1, p2, q2),
            "B.6: the abscissas of P₂ ± Q₂ are two field elements",
        )?;
        let difference = scale.point(Point::affine(d2));
        let kernel_2 = three_point_ladder(curve_1, &drawn.k2, p2, q2, difference, scale);
        if let Some(trace) = trace.as_deref_mut() {
            trace.n = Some(format!("{n:x}"));
            trace.x_p2 = point_hex::<L>(p2);
            trace.d2 = Some(element_hex::<L>(d2));
            trace.x_k2 = point_hex::<L>(kernel_2);
            let top = double_times(curve_1, p2, e - 1, scale);
            let twice = double_times(curve_1, top, 1, scale);
            trace.second_point_ok =
                Some(!top.is_infinity() && twice.is_infinity() && !top.is_zero_zero());
            let kernel_top = double_times(curve_1, kernel_2, e - 1, scale);
            trace.never_backtracks = Some(!kernel_top.is_infinity() && !kernel_top.is_zero_zero());
        }
        let (codomain, _) = derived(
            chain(curve_1, kernel_2, e, &[], scale),
            "B.6: no step of hop 2 has kernel (0,0)",
        )?;
        let a_end = derived(codomain.coefficient(), "B.7: the endpoint is a curve")?;

        // The derived key (B.7).
        if row_7_excluded(a_end) {
            return Err(Refusal::Endpoint.into());
        }
        let derived_key = derived(
            row_6_endpoint_model::<L>(a_end),
            "B.7: a curve reached by the walk has six coefficients",
        )?;
        let bytes = L::ext_encode(derived_key);
        if let Some(trace) = trace {
            trace.j_end = j_invariant(a_end).map(element_hex::<L>);
            trace.derived = Some(hex(&bytes));
        }
        row_8_derived_basis::<L>(&bytes)?;
        Ok(bytes)
    }

    /// For `model_is_pinned`: hop 1 from each model of the key's curve in
    /// which the kernel's top is not `(0,0)`, as `(A₁, x(Q₂))` encoded.
    ///
    /// There are six models. The kernel's top is `(0,0)` in two of them,
    /// and this crate's isogeny does not start there (B.9 row 2 is how the
    /// walk avoids it), so four are returned. The Sage reference covers
    /// all six.
    pub fn hop_1_from_models(&self, d: u8, k1: &[bool]) -> Result<Vec<PinnedHop>, Stop> {
        let scale = &mut Scale::none();
        let mut models = Vec::new();
        let negated = |model: &Model<L::Ext>| {
            let flip = |point: Point<L::Ext>| Point {
                x: point.x.negate(),
                z: point.z,
            };
            Model {
                a: model.a.negate(),
                p: flip(model.p),
                q: flip(model.q),
                r: flip(model.r),
            }
        };
        models.push(self.given);
        models.push(negated(&self.given));
        let roots = derived(two_torsion_roots(self.given.a), "B.7: A² − 4 is a square")?;
        for alpha in roots {
            let lambda = derived(
                alpha.square().sub(L::Ext::one()).sqrt(),
                "B.7: λ is in the field",
            )?;
            let inverse = derived(lambda.inv(), "B.2: λ is not zero")?;
            let moved = |point: Point<L::Ext>| Point {
                x: point.x.sub(alpha.mul(point.z)),
                z: lambda.mul(point.z),
            };
            let model = Model {
                a: alpha
                    .mul(L::Ext::from_u64(3))
                    .add(self.given.a)
                    .mul(inverse),
                p: moved(self.given.p),
                q: moved(self.given.q),
                r: moved(self.given.r),
            };
            models.push(model);
            models.push(negated(&model));
        }
        let mut out = Vec::new();
        for model in &models {
            let curve = Curve::from_coefficient(model.a);
            let kernel = row_1_direction(model, d, k1).kernel(curve, scale);
            if double_times(curve, kernel, L::E - 1, scale).is_zero_zero() {
                continue;
            }
            let (a1, q2) = Self::hop_1(model, d, k1, scale, &mut None)?;
            let x_q2 = derived(q2.x_affine(), "B.6: Q₂ is not infinity")?;
            out.push(PinnedHop {
                a1: L::ext_encode(a1),
                x_q2: L::ext_encode(x_q2),
            });
        }
        Ok(out)
    }
}
