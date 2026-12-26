// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F8: the equivalent ideal of small prime norm (`docs/SIGNER_SPEC.md`
//! 3.5.2).
//!
//! From the terminal pair `(U, V)` and form of a left ideal `I` of odd
//! prime norm `T`, an element `β = (a·U + b·V)/2` of `I` with Gaussian
//! coefficients from a box, such that `N' = nrd(β)/T` is a prime below
//! `2^B` and the ideal `I·conj(β)/T`, of norm `N'`, is admitted by
//! Stage 2. A class admission refuses whole is refused before a draw.
//! No lattice is multiplied: the pair `(a, b)` is completed to
//! a matrix of determinant 1, and the statement of 2.4.2 on the pair
//! that gives names the image by its norm and root, which is what
//! admission takes.

use prism_field::DegreeWidth;
use prism_ideal::geometry::GUARD_BITS;
use prism_ideal::reduce::{Basis, Bounds, Reduced, ReductionSet};
use prism_ideal::GuardedIdeal;
use prism_int::{Int, SecretInt};
use zeroize::Zeroizing;

use crate::equivalent::{
    exact, generator_and_unit, inner, is_terminal, is_unit, pair_form, turned, FormNames,
};
use crate::error::{invariant, Cap, Error};
use crate::prime::is_probable_prime;
use crate::source::RandomSource;
use crate::uniform::uniform_symmetric;
use crate::width;

/// The box: each of the four coefficients is drawn from
/// `[−BOX_RADIUS, BOX_RADIUS]` (R2's 64).
pub const BOX_RADIUS: u64 = 64;

/// The cap `box`: the candidates one call draws before it is exhausted.
pub const BOX_CANDIDATES: u32 = 65_536;

/// The cap `gauss`: the division steps of Euclid's algorithm in `Z[i]`
/// on two coefficients of the box.
pub const GAUSS_STEPS: u32 = 32;

/// Q4: an admitted norm is below `2^B` with `B = ⌈L/2⌉ + 32`, `L` the bit
/// length of the field prime. This is the 32.
const NORM_BOUND_SLACK_BITS: u32 = 32;

/// A Gaussian integer, as its real and imaginary components.
type Gaussian<const G: usize> = [Int<G>; 2];

fn times<const G: usize>(left: &Gaussian<G>, right: &Gaussian<G>) -> Result<Gaussian<G>, Error> {
    Ok([
        left[0].mul(&right[0])?.sub(&left[1].mul(&right[1])?)?,
        left[0].mul(&right[1])?.add(&left[1].mul(&right[0])?)?,
    ])
}

fn minus<const G: usize>(left: &Gaussian<G>, right: &Gaussian<G>) -> Result<Gaussian<G>, Error> {
    Ok([left[0].sub(&right[0])?, left[1].sub(&right[1])?])
}

fn is_zero<const G: usize>(value: &Gaussian<G>) -> bool {
    value[0].is_zero() && value[1].is_zero()
}

/// The Gaussian integer nearest `numerator/denominator`: each component
/// rounded to the nearest integer, and a half up. `denominator` is not
/// zero.
fn nearest<const G: usize>(
    numerator: &Gaussian<G>,
    denominator: &Gaussian<G>,
) -> Result<Gaussian<G>, Error> {
    let [c, d] = denominator;
    let size = c.mul(c)?.add(&d.mul(d)?)?;
    let scaled = times(numerator, &[c.clone(), d.neg()])?;
    let twice = size.shl(1)?;
    let round = |part: &Int<G>| -> Result<Int<G>, Error> {
        Ok(part.shl(1)?.add(&size)?.div_rem_floor(&twice)?.0)
    };
    Ok([round(&scaled[0])?, round(&scaled[1])?])
}

/// `(c, d)` with `a·d − b·c = 1`, or `None` when `gcd(a, b)` is not a
/// unit of `Z[i]`: step 3 of 3.5.2.
///
/// Euclid's algorithm with the nearest quotient, carrying both
/// cofactors. The determinant is checked before the pair is returned.
///
/// # Errors
///
/// [`Error::Exhausted`] with [`Cap::Gauss`] after [`GAUSS_STEPS`]
/// divisions, which coefficients of the box do not reach.
pub(crate) fn complete<const G: usize>(
    a: &Gaussian<G>,
    b: &Gaussian<G>,
) -> Result<Option<[Gaussian<G>; 2]>, Error> {
    complete_within(a, b, GAUSS_STEPS)
}

fn complete_within<const G: usize>(
    a: &Gaussian<G>,
    b: &Gaussian<G>,
    steps: u32,
) -> Result<Option<[Gaussian<G>; 2]>, Error> {
    let zero = || [Int::zero(), Int::zero()];
    let one = || [Int::one(), Int::zero()];
    // At every step r = s·a + t·b, for both rows.
    let mut row = (a.clone(), one(), zero());
    let mut next = (b.clone(), zero(), one());
    let mut taken = 0;
    while !is_zero(&next.0) {
        if taken == steps {
            return Err(Error::Exhausted(Cap::Gauss));
        }
        taken += 1;
        let quotient = nearest(&row.0, &next.0)?;
        let after = (
            minus(&row.0, &times(&quotient, &next.0)?)?,
            minus(&row.1, &times(&quotient, &next.1)?)?,
            minus(&row.2, &times(&quotient, &next.2)?)?,
        );
        row = core::mem::replace(&mut next, after);
    }
    let (gcd, s, t) = row;
    if !is_unit(&gcd) {
        return Ok(None);
    }
    // The inverse of a unit is its conjugate. (s/gcd)·a + (t/gcd)·b = 1,
    // so d = s/gcd and c = −t/gcd.
    let inverse = [gcd[0].clone(), gcd[1].neg()];
    let d = times(&s, &inverse)?;
    let c = times(&[t[0].neg(), t[1].neg()], &inverse)?;
    completed(a, b, c, d).map(Some)
}

/// The completion `(c, d)` of `(a, b)`, once `a·d − b·c` is seen to be 1.
fn completed<const G: usize>(
    a: &Gaussian<G>,
    b: &Gaussian<G>,
    c: Gaussian<G>,
    d: Gaussian<G>,
) -> Result<[Gaussian<G>; 2], Error> {
    let determinant = minus(&times(a, &d)?, &times(b, &c)?)?;
    if determinant[0] != Int::one() || !determinant[1].is_zero() {
        return Err(Error::Invariant(invariant::COMPLETION));
    }
    Ok([c, d])
}

/// `a·X + b·Y` for Gaussian integers `a`, `b`: `a₀·X + a₁·JX + b₀·Y + b₁·JY`.
fn combine<const G: usize>(
    x: &[Int<G>; 4],
    y: &[Int<G>; 4],
    a: &Gaussian<G>,
    b: &Gaussian<G>,
) -> Result<[Int<G>; 4], Error> {
    let (turned_x, turned_y) = (turned(x), turned(y));
    let entry = |at: usize| -> Result<Int<G>, Error> {
        Ok(a[0]
            .mul(&x[at])?
            .add(&a[1].mul(&turned_x[at])?)?
            .add(&b[0].mul(&y[at])?)?
            .add(&b[1].mul(&turned_y[at])?)?)
    };
    Ok([entry(0)?, entry(1)?, entry(2)?, entry(3)?])
}

/// Why a candidate of the box was not returned, in the order the tests
/// are made (3.5.2, steps 2 and 3).
///
/// The counts by kind are a measurement (3.10). Which kind a candidate
/// meets depends on the secret ideal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// `N'` is even.
    Even,
    /// `N'` is `2^B` or more (Q4).
    AboveBound,
    /// `N'` is odd, below the bound, and fails the primality test (F3).
    Composite,
    /// `gcd(a, b)` is not a unit.
    NotCoprime,
}

impl Refusal {
    /// Every kind, in the order of the tests.
    pub const ALL: [Self; 4] = [
        Self::Even,
        Self::AboveBound,
        Self::Composite,
        Self::NotCoprime,
    ];

    /// The kind's name in the measurements.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Even => "even",
            Self::AboveBound => "above",
            Self::Composite => "composite",
            Self::NotCoprime => "coprime",
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Even => 0,
            Self::AboveBound => 1,
            Self::Composite => 2,
            Self::NotCoprime => 3,
        }
    }
}

/// What one candidate came to before admission: a refusal, or a norm and
/// root to offer.
pub(crate) enum Step<const G: usize> {
    /// Refused at step 2 or 3.
    Refused(Refusal),
    /// `N'`, the root of `I·conj(β)/T` in `[0, 2N')²`, and the
    /// numerators `a·U + b·V` of `β`.
    Offer(Int<G>, Gaussian<G>, [Int<G>; 4]),
}

/// Steps 2 to 4 of 3.5.2 for the coefficients `(Re a, Im a, Re b, Im b)`
/// on the pair `(u, v)` with form `F00, F22, F20, F21` of an ideal of
/// norm `norm`, with `bound = 2^B`. `P` is the width of the primality
/// test.
///
/// # Errors
///
/// [`Error::Invariant`] if an identity of the statement of 2.4.2 fails
/// on the completed pair, or the form's value is not the element's norm
/// over `norm`: the pair or the form was not that ideal's.
pub(crate) fn candidate<P: DegreeWidth, const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    form: &[Int<G>; 4],
    bound: &Int<G>,
    coefficients: &[Int<G>; 4],
) -> Result<Step<G>, Error> {
    let [c0, c1, c2, c3] = coefficients;
    let [f00, f22, f20, f21] = form;
    // cᵀ·F·c on the columns U, JU, V, JV (2.4.3).
    let value = f00
        .mul(&c0.mul(c0)?.add(&c1.mul(c1)?)?)?
        .add(&f22.mul(&c2.mul(c2)?.add(&c3.mul(c3)?)?)?)?
        .add(&f20.mul(&c0.mul(c2)?.add(&c1.mul(c3)?)?)?)?
        .add(&f21.mul(&c1.mul(c2)?.sub(&c0.mul(c3)?)?)?)?;
    if !value.is_odd() {
        return Ok(Step::Refused(Refusal::Even));
    }
    if value >= *bound {
        return Ok(Step::Refused(Refusal::AboveBound));
    }
    if !is_probable_prime::<P, G>(&value)? {
        return Ok(Step::Refused(Refusal::Composite));
    }
    let a = [c0.clone(), c1.clone()];
    let b = [c2.clone(), c3.clone()];
    let Some([c, d]) = complete(&a, &b)? else {
        return Ok(Step::Refused(Refusal::NotCoprime));
    };
    let element = combine(u, v, &a, &b)?;
    let second = combine(u, v, &c, &d)?;
    // The statement of 2.4.2 on the pair (Û, W): A' = N4(Û)/(2T) = 2N'.
    let twice = norm.shl(1)?;
    let pivot = exact(
        &inner(prime, &element, &element)?,
        &twice,
        invariant::EQUIVALENT_NORM,
    )?;
    if pivot != value.shl(1)? {
        return Err(Error::Invariant(invariant::EQUIVALENT_FORM));
    }
    let (g, unit) = generator_and_unit(
        prime,
        &twice,
        &element,
        &second,
        invariant::EQUIVALENT_HERMITIAN,
        invariant::EQUIVALENT_UNIT,
    )?;
    // conj(ε)·g, reduced into [0, 2N')².
    let root = [
        unit[0]
            .mul(&g[0])?
            .add(&unit[1].mul(&g[1])?)?
            .rem_euclid(&pivot)?,
        unit[0]
            .mul(&g[1])?
            .sub(&unit[1].mul(&g[0])?)?
            .rem_euclid(&pivot)?,
    ];
    Ok(Step::Offer(value, root, element))
}

/// The candidates one call drew and what became of them.
///
/// **A secret.** The counts depend on the secret ideal and on the stream (3.9, H9),
/// and are wiped when this is dropped.
struct Tally {
    candidates: Zeroizing<u32>,
    refused: Zeroizing<[u32; Refusal::ALL.len()]>,
}

impl Tally {
    fn new() -> Self {
        Self {
            candidates: Zeroizing::new(0),
            refused: Zeroizing::new([0; Refusal::ALL.len()]),
        }
    }
}

/// An admitted ideal of small prime norm equivalent to an input ideal,
/// and what links the two.
///
/// **A secret.** In key generation the ideal is the secret key. The type
/// has no `Debug` and no `Display`, compares with nothing, and its
/// integers and counts are wiped when it is dropped.
///
/// ```
/// fn named<T>() {}
/// named::<prism_norm_equation::equivalent::Equivalent<prism_field::P248, 11, 22, 26>>();
/// ```
///
/// ```compile_fail
/// fn prints<T: core::fmt::Debug>() {}
/// prints::<prism_norm_equation::equivalent::Equivalent<prism_field::P248, 11, 22, 26>>();
/// ```
///
/// ```compile_fail
/// fn compares<T: PartialEq>() {}
/// compares::<prism_norm_equation::equivalent::Equivalent<prism_field::P248, 11, 22, 26>>();
/// ```
pub struct Equivalent<S: ReductionSet<W, D>, const W: usize, const D: usize, const G: usize> {
    ideal: GuardedIdeal<S, W, D>,
    reduced: Reduced<W>,
    norm: Int<G>,
    coefficients: [Int<G>; 4],
    element: [Int<G>; 4],
    tally: Tally,
}

impl<S: ReductionSet<W, D>, const W: usize, const D: usize, const G: usize> Equivalent<S, W, D, G> {
    /// The admitted ideal, of norm `N'`.
    #[must_use]
    pub fn ideal(&self) -> &GuardedIdeal<S, W, D> {
        &self.ideal
    }

    /// The terminal pair and form of the admitted ideal, as Stage 2's
    /// reducer returned them with the admission.
    #[must_use]
    pub fn reduced(&self) -> &Reduced<W> {
        &self.reduced
    }

    /// `N'`, the norm of the admitted ideal: an odd prime below `2^B`.
    #[must_use]
    pub fn norm(&self) -> &Int<G> {
        &self.norm
    }

    /// The coefficients `(Re a, Im a, Re b, Im b)` of `β` on the input
    /// pair, each in `[−64, 64]`.
    #[must_use]
    pub fn coefficients(&self) -> &[Int<G>; 4] {
        &self.coefficients
    }

    /// The numerators `a·U + b·V` of `β = (a·U + b·V)/2`, the element of
    /// the input ideal with `nrd(β) = T·N'`. The admitted ideal is
    /// `I·conj(β)/T`.
    #[must_use]
    pub fn element(&self) -> &[Int<G>; 4] {
        &self.element
    }

    /// The candidates this call drew, the returned one included.
    #[must_use]
    pub fn candidates(&self) -> u32 {
        *self.tally.candidates
    }

    /// The candidates this call refused for `kind`.
    #[must_use]
    pub fn refused(&self, kind: Refusal) -> u32 {
        self.tally.refused[kind.index()]
    }

    /// The admitted ideal and its terminal pair and form, for the caller
    /// that keeps them. The rest is wiped.
    #[must_use]
    pub fn into_ideal(self) -> (GuardedIdeal<S, W, D>, Reduced<W>) {
        (self.ideal, self.reduced)
    }
}

/// X1: one integer of Stage 2's out of the secret type, at the general
/// width. A marked value is an error.
fn enter<const W: usize, const G: usize>(value: &SecretInt<W>) -> Result<Int<G>, Error> {
    let public = value
        .declassify()
        .map_err(|_| Error::Invariant(invariant::EQUIVALENT_MARKED))?;
    width::resize(&public)
}

fn enter_each<const W: usize, const G: usize>(
    values: &[SecretInt<W>; 4],
) -> Result<[Int<G>; 4], Error> {
    let [a, b, c, d] = values;
    Ok([enter(a)?, enter(b)?, enter(c)?, enter(d)?])
}

const INPUT: FormNames = FormNames {
    first: invariant::EQUIVALENT_INPUT_FIRST,
    second: invariant::EQUIVALENT_INPUT_SECOND,
    hermitian: invariant::EQUIVALENT_INPUT_HERMITIAN,
    unit: invariant::EQUIVALENT_INPUT_UNIT,
    form: invariant::EQUIVALENT_INPUT_FORM,
};

/// The test of the input, before the class is tested and before any
/// draw: `form` is the form of the pair `(U, V)`, computed from the
/// pair, and the pair is terminal. They are the tests F9 makes of the
/// same input, without F9's bound on the least norm. The test of the
/// class reads the form's second diagonal, which is the class's only
/// for a terminal pair with its own form.
///
/// The pair of a candidate is not reduced and does not come here.
fn input_is_held<const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    form: &[Int<G>; 4],
) -> Result<(), Error> {
    if !is_terminal(&pair_form(prime, norm, u, v, form, &INPUT)?) {
        return Err(Error::Invariant(invariant::EQUIVALENT_INPUT_TERMINAL));
    }
    Ok(())
}

/// Whether admission's guard takes the class whose reduced form has the
/// second diagonal `second`: step 0 of 3.5.2.
///
/// A11 asks `N4(V)² ≤ p·(2^GUARD_BITS·4·N')²` of the terminal pair of
/// the offered ideal, and `N4(V) = 4·N'·F22` with `F22` the class's, so
/// the test is `F22² ≤ 2^(2·GUARD_BITS)·p` whatever the candidate. The
/// guard's bits are Stage 2's constant, read from where admission reads
/// it.
fn class_is_guarded<const G: usize>(prime: &Int<G>, second: &Int<G>) -> Result<bool, Error> {
    Ok(second.mul(second)? <= prime.shl(2 * GUARD_BITS)?)
}

/// `2^B`, the bound of Q4 for the field prime `prime`.
fn norm_bound<const G: usize>(prime: &Int<G>) -> Result<Int<G>, Error> {
    let bits = prime.bit_length().div_ceil(2) + NORM_BOUND_SLACK_BITS;
    Ok(Int::one().shl(bits)?)
}

/// An admitted ideal of small prime norm equivalent to the ideal of odd
/// prime norm `norm` whose terminal pair and form are `reduced`, for the
/// field prime `prime` (3.5.2). In key generation `norm` is the set's
/// first norm `D`.
///
/// `reduced` is what Stage 2's reducer returned for that ideal. Its
/// twelve integers leave the secret type here, through one counted exit
/// (X1 of 3.9, a row of the table of 2.1.3), and are widened to the
/// general width `G`. `S` is the parameter set whose admission is asked,
/// `bounds` its bounds, and `P` the width of the primality test, which
/// must hold `B` bits.
///
/// Before any draw the input is tested: the form is computed again from
/// the pair, and the pair is terminal. Then the form is held to
/// admission's guard, which is a property of the ideal's class. Each
/// candidate then takes four draws
/// of F1 from `source`, with bound 129, in the order
/// `Re a, Im a, Re b, Im b`. The output satisfies, on every
/// call that returns: its coefficients are in the box; `nrd(β) = T·N'`
/// and `N'` passed the primality test; the ideal passed
/// `GuardedIdeal::admit`; and its root is the one the statement of 2.4.2
/// gives for `I·conj(β)/T`.
///
/// # Errors
///
/// [`Error::RefusedClass`] if admission refuses the ideal's class, with
/// nothing drawn: the caller draws another ideal, and this function does
/// not. [`Error::Exhausted`] with [`Cap::Box`] after [`BOX_CANDIDATES`]
/// candidates, none returned. [`Error::Invariant`] if a value is marked,
/// the form is not the pair's, the pair is not terminal, an identity
/// fails, or admission refuses a candidate of a class the guard takes,
/// which is the input not being a pair and form of an ideal of that
/// norm for the set's prime. [`Error::Source`] and the errors of F1
/// from the draws. [`prism_int::IntError::Overflow`] if a value does not
/// fit its width.
pub fn small_prime_equivalent<S, P, const W: usize, const D: usize, const G: usize>(
    prime: &Int<G>,
    norm: &Int<W>,
    reduced: &Reduced<W>,
    bounds: &Bounds<W, D>,
    source: &mut impl RandomSource,
) -> Result<Equivalent<S, W, D, G>, Error>
where
    S: ReductionSet<W, D>,
    P: DegreeWidth,
{
    let mut tally = Tally::new();
    let (ideal, reduced, norm, coefficients, element) =
        search::<S, P, W, D, G>(prime, norm, reduced, bounds, source, &mut tally)?;
    Ok(Equivalent {
        ideal,
        reduced,
        norm,
        coefficients,
        element,
        tally,
    })
}

/// What the search returns: the admitted ideal, its pair and form, `N'`,
/// the coefficients and the numerators of `β`.
type Found<S, const W: usize, const D: usize, const G: usize> = (
    GuardedIdeal<S, W, D>,
    Reduced<W>,
    Int<G>,
    [Int<G>; 4],
    [Int<G>; 4],
);

fn search<S, P, const W: usize, const D: usize, const G: usize>(
    prime: &Int<G>,
    norm: &Int<W>,
    reduced: &Reduced<W>,
    bounds: &Bounds<W, D>,
    source: &mut impl RandomSource,
    tally: &mut Tally,
) -> Result<Found<S, W, D, G>, Error>
where
    S: ReductionSet<W, D>,
    P: DegreeWidth,
{
    let norm = width::resize::<W, G>(norm)?;
    if norm.is_negative() || norm.is_zero() {
        return Err(Error::Invariant(invariant::EQUIVALENT_NORM));
    }
    let u = enter_each(&reduced.u)?;
    let v = enter_each(&reduced.v)?;
    let form = enter_each(&reduced.form)?;
    input_is_held(prime, &norm, &u, &v, &form)?;
    if !class_is_guarded(prime, &form[1])? {
        return Err(Error::RefusedClass);
    }
    let bound = norm_bound(prime)?;
    let radius = Int::<G>::from_u64(BOX_RADIUS);
    for _ in 0..BOX_CANDIDATES {
        let coefficients = [
            uniform_symmetric(&radius, source)?,
            uniform_symmetric(&radius, source)?,
            uniform_symmetric(&radius, source)?,
            uniform_symmetric(&radius, source)?,
        ];
        *tally.candidates += 1;
        let refusal = match candidate::<P, G>(prime, &norm, &u, &v, &form, &bound, &coefficients)? {
            Step::Refused(refusal) => refusal,
            Step::Offer(value, root, element) => {
                let offered = Basis::secret_candidate::<S>(
                    &width::to_secret(&value)?,
                    &[width::to_secret(&root[0])?, width::to_secret(&root[1])?],
                    bounds,
                );
                // The guard was tested on the class before the first
                // draw, and the candidate's tests are the rest of what
                // admission asks of a true ideal.
                let (ideal, reduced) =
                    offered.ok_or(Error::Invariant(invariant::EQUIVALENT_ADMISSION))?;
                return Ok((ideal, reduced, value, coefficients, element));
            }
        };
        tally.refused[refusal.index()] += 1;
    }
    Err(Error::Exhausted(Cap::Box))
}

#[cfg(test)]
mod tests {
    //! Steps 2 to 4 of 3.5.2 against `scripts/stage3c_oracle.py`, on the
    //! lines `complete` and `candidate` of `tests/data/ideal.tsv`; the
    //! completion on every pair of a small box, against a search for a
    //! common divisor that does not use Euclid; each refusal, each
    //! invariant and the cap `gauss`.
    //!
    //! Every value here is a public fixture, so a failing line is named.

    use super::{
        candidate, class_is_guarded, complete, complete_within, completed, input_is_held,
        norm_bound, small_prime_equivalent, Gaussian, Refusal, Step, GAUSS_STEPS,
    };
    use crate::error::{invariant, Cap, Error};
    use prism_field::DegreeLimbs;
    use prism_int::Int;

    /// The toy width, and the primality test's.
    type Toy = Int<4>;
    type Test = DegreeLimbs<1>;

    const IDEAL: &str = include_str!("../tests/data/ideal.tsv");

    fn int(text: &str) -> Toy {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let value = u64::from_str_radix(digits.strip_prefix("0x").unwrap(), 16).unwrap();
        let value = Toy::from_u64(value);
        if negative {
            value.neg()
        } else {
            value
        }
    }

    /// The toy lines with this name: the operands, and the results.
    fn lines(name: &str) -> Vec<(Vec<&'static str>, Vec<&'static str>)> {
        lines_of(name, "toy")
    }

    /// The lines with this name for this set, or for `toy`.
    fn lines_of(name: &str, set: &str) -> Vec<(Vec<&'static str>, Vec<&'static str>)> {
        let mut found = Vec::new();
        for line in IDEAL.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields[0] != name || fields[1] != set {
                continue;
            }
            let equals = fields.iter().position(|field| *field == "=").unwrap();
            found.push((fields[2..equals].to_vec(), fields[equals + 1..].to_vec()));
        }
        found
    }

    fn pair(a: i64, b: i64) -> Gaussian<4> {
        [Toy::from_i64(a), Toy::from_i64(b)]
    }

    #[test]
    fn the_completion_agrees_with_the_oracle() {
        let found = lines("complete");
        assert_eq!(found.len(), 37);
        let mut none = 0;
        for (index, (operands, results)) in found.iter().enumerate() {
            let a = [int(operands[0]), int(operands[1])];
            let b = [int(operands[2]), int(operands[3])];
            match complete(&a, &b).unwrap() {
                None => {
                    assert_eq!(results, &["none"], "line {index}");
                    none += 1;
                }
                Some([c, d]) => {
                    let got = [&c[0], &c[1], &d[0], &d[1]];
                    assert_eq!(results.len(), 4, "line {index}");
                    for (value, want) in got.iter().zip(results) {
                        assert!(**value == int(want), "line {index}");
                    }
                }
            }
        }
        assert!(none >= 5 && none < found.len());
    }

    /// Whether a Gaussian integer of norm above 1 divides both, by trying
    /// every one that could: no Euclid.
    fn share_a_divisor(a: (i64, i64), b: (i64, i64)) -> bool {
        if a == (0, 0) && b == (0, 0) {
            return true;
        }
        let divides = |divisor: (i64, i64), value: (i64, i64)| {
            let size = divisor.0 * divisor.0 + divisor.1 * divisor.1;
            let real = value.0 * divisor.0 + value.1 * divisor.1;
            let imaginary = value.1 * divisor.0 - value.0 * divisor.1;
            real % size == 0 && imaginary % size == 0
        };
        let reach = a.0.abs().max(a.1.abs()).max(b.0.abs()).max(b.1.abs()) * 2;
        (-reach..=reach).any(|x| {
            (-reach..=reach).any(|y| x * x + y * y > 1 && divides((x, y), a) && divides((x, y), b))
        })
    }

    #[test]
    fn the_completion_is_exact_on_every_pair_of_a_small_box() {
        const REACH: i64 = 4;
        let (mut pairs, mut completed) = (0, 0);
        for a0 in -REACH..=REACH {
            for a1 in -REACH..=REACH {
                for b0 in -REACH..=REACH {
                    for b1 in -REACH..=REACH {
                        pairs += 1;
                        let found = complete(&pair(a0, a1), &pair(b0, b1)).unwrap();
                        let shared = share_a_divisor((a0, a1), (b0, b1));
                        assert!(found.is_some() != shared, "{a0} {a1} {b0} {b1}");
                        let Some([c, d]) = found else { continue };
                        completed += 1;
                        // a·d − b·c, in the machine's integers.
                        let small = |value: &Toy| {
                            let low = i64::try_from(value.low_bits(32).unwrap()).unwrap();
                            assert!(value.bit_length() < 32);
                            if value.is_negative() {
                                -low
                            } else {
                                low
                            }
                        };
                        let (c0, c1, d0, d1) =
                            (small(&c[0]), small(&c[1]), small(&d[0]), small(&d[1]));
                        let real = (a0 * d0 - a1 * d1) - (b0 * c0 - b1 * c1);
                        let imaginary = (a0 * d1 + a1 * d0) - (b0 * c1 + b1 * c0);
                        assert!((real, imaginary) == (1, 0), "{a0} {a1} {b0} {b1}");
                    }
                }
            }
        }
        assert_eq!(pairs, 6561);
        assert!(completed > pairs / 2 && completed < pairs);
    }

    #[test]
    fn the_cap_gauss_is_reached_and_not_before() {
        // The least count each of the oracle's pairs needs: with it the
        // call returns, and with one fewer it is the cap.
        let exhausted = Some(Error::Exhausted(Cap::Gauss));
        let mut most = 0;
        for (operands, _) in lines("complete") {
            let a = [int(operands[0]), int(operands[1])];
            let b = [int(operands[2]), int(operands[3])];
            let least = (0..=GAUSS_STEPS)
                .find(|steps| complete_within(&a, &b, *steps).is_ok())
                .expect("a pair of the box ends within the cap");
            if least > 0 {
                assert!(complete_within(&a, &b, least - 1).err() == exhausted);
            }
            most = most.max(least);
        }
        // The specification's count: 14 steps suffice in the box.
        assert!((3..=14).contains(&most), "{most}");
        assert!(complete(&pair(64, 63), &pair(-63, 64)).is_ok());
    }

    #[test]
    fn a_completion_whose_determinant_is_not_one_is_an_invariant() {
        // (a, b) = (2 + i, 1): with d = 1 the determinant is 2 + i − c.
        let (a, b) = (pair(2, 1), pair(1, 0));
        assert!(completed(&a, &b, pair(1, 1), pair(1, 0)).is_ok());
        // Each part wrong alone, and both: 1 + i, 2, i, 0, −1.
        for c in [pair(1, 0), pair(0, 1), pair(2, 0), pair(2, 1), pair(3, 1)] {
            let refused = completed(&a, &b, c, pair(1, 0)).err();
            assert!(refused == Some(Error::Invariant(invariant::COMPLETION)));
        }
    }

    /// One line `candidate`: the operands as integers.
    struct Case {
        prime: Toy,
        norm: Toy,
        u: [Toy; 4],
        v: [Toy; 4],
        form: [Toy; 4],
        bound: Toy,
        coefficients: [Toy; 4],
    }

    fn case(operands: &[&str]) -> Case {
        let four = |at: usize| [0, 1, 2, 3].map(|offset| int(operands[at + offset]));
        let bits = u32::from_str_radix(operands[14].strip_prefix("0x").unwrap(), 16).unwrap();
        Case {
            prime: int(operands[0]),
            norm: int(operands[1]),
            u: four(2),
            v: four(6),
            form: four(10),
            bound: Toy::one().shl(bits).unwrap(),
            coefficients: four(15),
        }
    }

    fn step(case: &Case) -> Result<Step<4>, Error> {
        candidate::<Test, 4>(
            &case.prime,
            &case.norm,
            &case.u,
            &case.v,
            &case.form,
            &case.bound,
            &case.coefficients,
        )
    }

    /// Each line against the Rust: the refusals by kind, and the offers.
    fn agreement(found: &[(Vec<&'static str>, Vec<&'static str>)]) -> ([usize; 4], usize) {
        let mut refused = [0usize; 4];
        let mut offered = 0;
        for (index, (operands, results)) in found.iter().enumerate() {
            match step(&case(operands)).unwrap() {
                Step::Refused(kind) => {
                    assert_eq!(results, &[kind.name()], "line {index}");
                    refused[kind.index()] += 1;
                }
                Step::Offer(value, root, element) => {
                    let got = [
                        &value,
                        &root[0],
                        &root[1],
                        &element[0],
                        &element[1],
                        &element[2],
                        &element[3],
                    ];
                    assert_eq!(results.len(), got.len(), "line {index}");
                    for (value, want) in got.iter().zip(results) {
                        assert!(**value == int(want), "line {index}");
                    }
                    offered += 1;
                }
            }
        }
        (refused, offered)
    }

    #[test]
    fn candidates_agree_with_the_oracle() {
        let found = lines("candidate");
        assert_eq!(found.len(), 1008);
        // Each refusal of steps 2 and 3 is reached, and so is an offer.
        assert_eq!(agreement(&found), ([634, 90, 151, 2], 131));
        assert_eq!(Refusal::ALL.map(Refusal::index), [0, 1, 2, 3]);
    }

    #[test]
    fn candidates_on_a_turned_pair_agree_with_the_oracle() {
        // The pair (Jᵏ·U, V), k = 1, 2, 3: the unit of step 4 is each of
        // the four across these lines, so the root uses both of its parts.
        let found = lines("turned");
        assert_eq!(found.len(), 792);
        assert_eq!(agreement(&found), ([519, 0, 171, 4], 98));
    }

    #[test]
    fn a_pair_or_form_that_is_not_the_ideals_is_an_invariant() {
        // An ideal whose least norm is an odd prime: the candidate
        // (1, 0, 0, 0) is U itself, with N' = F00, whatever V is.
        let found = lines("candidate");
        let clean = || {
            let (operands, _) = found
                .iter()
                .find(|(operands, _)| {
                    ["0x3", "0x5", "0x7"].contains(&operands[10]) && operands[14] == "0x40"
                })
                .expect("a toy ideal of prime least norm");
            let mut case = case(operands);
            case.coefficients = [Toy::one(), Toy::zero(), Toy::zero(), Toy::zero()];
            case
        };
        let refusal = |case: &Case| match step(case) {
            Err(Error::Invariant(name)) => name,
            _ => "",
        };
        assert!(matches!(step(&clean()), Ok(Step::Offer(..))));
        let two = Toy::from_u64(2);
        // Another norm: it does not divide the element's.
        let mut wrong = clean();
        wrong.norm = wrong.norm.add(&two).unwrap();
        assert_eq!(refusal(&wrong), invariant::EQUIVALENT_NORM);
        // A form whose first entry is another odd prime: its value is
        // not the element's norm over the ideal's.
        let mut wrong = clean();
        let other = if wrong.form[0] == Toy::from_u64(3) {
            5
        } else {
            3
        };
        wrong.form[0] = Toy::from_u64(other);
        assert_eq!(refusal(&wrong), invariant::EQUIVALENT_FORM);
        // A second vector moved off the ideal: the Hermitian product is
        // no multiple of 2T.
        let mut wrong = clean();
        wrong.v[0] = wrong.v[0].add(&Toy::one()).unwrap();
        assert_eq!(refusal(&wrong), invariant::EQUIVALENT_HERMITIAN);
        // A second vector doubled: every division is exact and the
        // determinant over 2T is twice a unit.
        let mut wrong = clean();
        wrong.v = wrong.v.map(|entry| entry.shl(1).unwrap());
        assert_eq!(refusal(&wrong), invariant::EQUIVALENT_UNIT);
    }

    /// An integer of the file at any width.
    fn wide<const N: usize>(text: &str) -> Int<N> {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let digits = digits.strip_prefix("0x").unwrap().as_bytes();
        let limbs: Vec<u64> = digits
            .rchunks(16)
            .map(|limb| u64::from_str_radix(core::str::from_utf8(limb).unwrap(), 16).unwrap())
            .collect();
        Int::from_le_limbs(&limbs, negative).unwrap()
    }

    /// The recorded bytes, in order, then a refusal.
    struct Recorded {
        bytes: Vec<u8>,
        used: usize,
    }

    impl crate::source::RandomSource for Recorded {
        fn fill(&mut self, buffer: &mut [u8]) -> Result<(), crate::source::SourceRefused> {
            let end = self.used + buffer.len();
            let taken = self
                .bytes
                .get(self.used..end)
                .ok_or(crate::source::SourceRefused)?;
            buffer.copy_from_slice(taken);
            self.used = end;
            Ok(())
        }
    }

    use prism_field::{P248, P324, P376, P500, P664};
    use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, ReductionSet, Schedule};
    use prism_ideal::GenericHnf;
    use prism_int::SecretInt;

    /// The ideal of a class outside admission's guard, reduced, with the
    /// set's prime and bounds; and the fields of its line after the root.
    #[allow(clippy::type_complexity)]
    fn outside<S, const W: usize, const D: usize, const G: usize>(
        name: &str,
        set: &'static str,
    ) -> (
        Int<G>,
        Int<W>,
        Reduced<W>,
        Bounds<W, D>,
        Vec<&'static str>,
        Vec<&'static str>,
    )
    where
        S: ReductionSet<W, D>,
    {
        let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
        let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
        let prime = wide::<G>(&narrow.public_hex());
        let found = lines_of(name, set);
        assert_eq!(found.len(), 1, "{set}");
        let (operands, results) = &found[0];
        let public = wide::<W>(operands[0]);
        let norm = SecretInt::from_public(&public);
        let root = [operands[1], operands[2]].map(|text| SecretInt::from_public(&wide::<W>(text)));
        let (u, v) = GenericHnf::from_norm_and_root(&norm, &root).generators();
        let input = Basis::from_intersection(&norm, u, v, Class::Generic, &bounds)
            .reduce(Schedule::StepTable);
        (
            prime,
            public,
            input,
            bounds,
            operands[3..].to_vec(),
            results.clone(),
        )
    }

    fn octets(digits: &str) -> Vec<u8> {
        digits
            .as_bytes()
            .chunks(2)
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    /// A class outside admission's guard is refused before the first
    /// draw: the source holds bytes and none is taken. Returns the bits
    /// of `2^B`.
    fn refused_class<S, const W: usize, const D: usize, const G: usize>(set: &'static str) -> u32
    where
        S: ReductionSet<W, D>,
    {
        let (prime, norm, input, bounds, rest, results) =
            outside::<S, W, D, G>("equivalent-refused", set);
        assert!(rest.is_empty(), "{set}");
        assert_eq!(results, ["class"], "{set}");
        let mut source = Recorded {
            bytes: vec![0x40; 64],
            used: 0,
        };
        let outcome = small_prime_equivalent::<S, DegreeLimbs<16>, W, D, G>(
            &prime,
            &norm,
            &input,
            &bounds,
            &mut source,
        );
        assert!(outcome.err() == Some(Error::RefusedClass), "{set}");
        assert_eq!(source.used, 0, "{set}: a byte was drawn");
        norm_bound(&prime).unwrap().bit_length() - 1
    }

    #[test]
    fn a_class_outside_the_guard_is_refused_before_a_draw() {
        // B = ⌈L/2⌉ + 32 at each set (2.2.3, A2).
        assert_eq!(refused_class::<P248, 11, 22, 26>("p248"), 158);
        assert_eq!(refused_class::<P324, 14, 28, 33>("p324"), 195);
        assert_eq!(refused_class::<P376, 16, 32, 38>("p376"), 224);
        assert_eq!(refused_class::<P500, 21, 42, 49>("p500"), 285);
        assert_eq!(refused_class::<P664, 27, 54, 65>("p664"), 367);
    }

    /// A pair and form given whole on a line: twelve integers.
    fn whole<const W: usize>(fields: &[&str]) -> Reduced<W> {
        let four = |at: usize| -> [SecretInt<W>; 4] {
            core::array::from_fn(|index| SecretInt::from_public(&wide::<W>(fields[at + index])))
        };
        Reduced {
            u: four(0),
            v: four(4),
            form: four(8),
        }
    }

    /// The inputs the test of the input refuses, each by its name and
    /// with no byte drawn. The first is a true pair of an ideal outside
    /// the guard with its true form, not terminal: it is refused as not
    /// terminal and not as the class, so the input is tested first. The
    /// second is that ideal's terminal pair with a second diagonal that
    /// is not its own and would pass the guard.
    fn refused_input<S, const W: usize, const D: usize, const G: usize>(set: &'static str)
    where
        S: ReductionSet<W, D>,
    {
        let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
        let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
        let prime = wide::<G>(&narrow.public_hex());
        let found = lines_of("equivalent-input", set);
        let wanted = [
            (
                "invariant:input-terminal",
                invariant::EQUIVALENT_INPUT_TERMINAL,
            ),
            ("invariant:input-form", invariant::EQUIVALENT_INPUT_FORM),
        ];
        assert_eq!(found.len(), wanted.len(), "{set}");
        for ((operands, results), (outcome, name)) in found.iter().zip(wanted) {
            assert_eq!(results, &[outcome], "{set}");
            let input = whole::<W>(&operands[1..]);
            if name == invariant::EQUIVALENT_INPUT_TERMINAL {
                // Its second diagonal is outside the guard.
                let second = wide::<G>(operands[10]);
                assert!(!class_is_guarded(&prime, &second).unwrap(), "{set}");
            }
            let mut source = Recorded {
                bytes: vec![0x40; 64],
                used: 0,
            };
            let outcome = small_prime_equivalent::<S, DegreeLimbs<16>, W, D, G>(
                &prime,
                &wide::<W>(operands[0]),
                &input,
                &bounds,
                &mut source,
            );
            assert!(
                outcome.err() == Some(Error::Invariant(name)),
                "{set}: {name}"
            );
            assert_eq!(source.used, 0, "{set}: a byte was drawn");
        }
    }

    #[test]
    fn an_input_that_is_not_terminal_or_not_its_form_is_refused_before_a_draw() {
        refused_input::<P248, 11, 22, 26>("p248");
        refused_input::<P324, 14, 28, 33>("p324");
        refused_input::<P376, 16, 32, 38>("p376");
        refused_input::<P500, 21, 42, 49>("p500");
        refused_input::<P664, 27, 54, 65>("p664");
    }

    /// An input every test of F8 takes and admission refuses: the
    /// terminal pair and form of an ideal for another prime, given with
    /// that prime, where admission holds the set's. The first candidate
    /// offered is no ideal for the set's prime: the invariant, and the
    /// call ends there, with the bytes of the candidates up to it.
    fn other_prime<S, const W: usize, const D: usize, const G: usize>(set: &'static str)
    where
        S: ReductionSet<W, D>,
    {
        let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
        let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set has a prime");
        let found = lines_of("equivalent-moved", set);
        assert_eq!(found.len(), 1, "{set}");
        let (operands, results) = &found[0];
        assert_eq!(results, &["invariant:admission"], "{set}");
        let prime = wide::<G>(operands[0]);
        assert!(prime != wide::<G>(&narrow.public_hex()), "{set}");
        let input = whole::<W>(&operands[2..]);
        let taken = octets(operands[14]);
        let used = taken.len();
        let mut source = Recorded {
            bytes: taken,
            used: 0,
        };
        // More bytes than those candidates take: the call ends there.
        source.bytes.extend([0x40; 64]);
        let outcome = small_prime_equivalent::<S, DegreeLimbs<16>, W, D, G>(
            &prime,
            &wide::<W>(operands[1]),
            &input,
            &bounds,
            &mut source,
        );
        assert!(
            outcome.err() == Some(Error::Invariant(invariant::EQUIVALENT_ADMISSION)),
            "{set}"
        );
        assert_eq!(
            source.used, used,
            "{set}: the candidates up to the first offered"
        );
    }

    #[test]
    fn a_candidate_admission_refuses_inside_the_guard_is_an_invariant() {
        other_prime::<P248, 11, 22, 26>("p248");
        other_prime::<P324, 14, 28, 33>("p324");
        other_prime::<P376, 16, 32, 38>("p376");
        other_prime::<P500, 21, 42, 49>("p500");
        other_prime::<P664, 27, 54, 65>("p664");
    }

    type Vector = [i64; 4];

    /// The test of the input on a pair given whole at toy size, with the
    /// form it would have if every division were exact (floored where it
    /// is not), then moved by `moved`. The cases below are those of F9's
    /// own tests in `equivalent.rs`, which the oracle's lines
    /// (`not_terminal_lines`) and a search of small pairs gave.
    fn held(prime: i64, norm: i64, u: Vector, v: Vector, moved: Vector) -> Result<(), Error> {
        let dot =
            |x: Vector, y: Vector| x[0] * y[0] + x[1] * y[1] + prime * (x[2] * y[2] + x[3] * y[3]);
        let turned = [-u[1], u[0], -u[3], u[2]];
        let form = [
            dot(u, u).div_euclid(4 * norm) + moved[0],
            dot(v, v).div_euclid(4 * norm) + moved[1],
            dot(v, u).div_euclid(2 * norm) + moved[2],
            dot(v, turned).div_euclid(2 * norm) + moved[3],
        ];
        let int = |values: Vector| values.map(Int::<2>::from_i64);
        input_is_held(
            &Int::from_i64(prime),
            &Int::from_i64(norm),
            &int(u),
            &int(v),
            &int(form),
        )
    }

    const SAME: Vector = [0; 4];

    fn named(name: &'static str) -> Result<(), Error> {
        Err(Error::Invariant(name))
    }

    /// The terminal state of the input, each comparison alone and at its
    /// edge; every identity holds on each pair.
    #[test]
    fn an_input_pair_that_is_not_terminal_is_refused() {
        let terminal = named(invariant::EQUIVALENT_INPUT_TERMINAL);
        // p = 7, the order: of the four turns of the second vector two
        // are terminal.
        assert!(held(7, 1, [2, 0, 0, 0], [0, -1, 1, 0], SAME) == Ok(()));
        assert!(held(7, 1, [2, 0, 0, 0], [-1, 0, 0, -1], SAME) == Ok(()));
        assert!(held(7, 1, [2, 0, 0, 0], [1, 0, 0, 1], SAME) == terminal);
        assert!(held(7, 1, [2, 0, 0, 0], [0, 1, -1, 0], SAME) == terminal);
        // p = 3, norm 3: F22 = n = 1 and F21 = −n, terminal.
        assert!(held(3, 3, [0, 3, 1, 0], [3, 0, 0, 1], SAME) == Ok(()));
        // V moved by JU: F21 = n. By −U: F20 = −n − 1.
        assert!(held(3, 3, [0, 3, 1, 0], [0, 0, 0, 2], SAME) == terminal);
        assert!(held(3, 3, [0, 3, 1, 0], [3, -3, -1, 1], SAME) == terminal);
        // p = 11, norm 3: F22 = n = 2 and F20 = −n, terminal.
        assert!(held(11, 3, [2, 3, 1, 0], [1, -1, -1, 1], SAME) == Ok(()));
        // V moved by U: F20 = n. By −JU: F21 = −n − 1.
        assert!(held(11, 3, [2, 3, 1, 0], [3, 2, 0, 1], SAME) == terminal);
        assert!(held(11, 3, [2, 3, 1, 0], [4, -3, -1, 0], SAME) == terminal);
        // A terminal pair exchanged: F22 = n − 1.
        assert!(held(19, 3, [4, -1, -1, 0], [2, 1, 1, 0], SAME) == terminal);
        // Exchanged at p = 7 and p = 19, where F9's bound on the least
        // norm refuses first. F8 has no such bound: not terminal.
        assert!(held(7, 1, [0, -1, 1, 0], [2, 0, 0, 0], SAME) == terminal);
        assert!(held(19, 1, [0, -1, 1, 0], [2, 0, 0, 0], SAME) == terminal);
    }

    /// Each identity of the input pair, failed alone, by its name, and
    /// the form entry by entry.
    #[test]
    fn each_identity_of_the_input_has_its_refusal() {
        let all = [-3, -3, -3, -3];
        assert!(
            held(7, 1, [-3, -3, -3, -2], [-2, -2, -2, -2], SAME)
                == named(invariant::EQUIVALENT_INPUT_FIRST)
        );
        assert!(
            held(7, 1, all, [-2, -2, -2, -1], SAME) == named(invariant::EQUIVALENT_INPUT_SECOND)
        );
        assert!(
            held(7, 1, [-3, -2, -3, -2], [-2, -1, -1, -2], SAME)
                == named(invariant::EQUIVALENT_INPUT_HERMITIAN)
        );
        assert!(
            held(7, 5, [-3, -1, -3, -1], [-2, 1, -1, -2], SAME)
                == named(invariant::EQUIVALENT_INPUT_UNIT)
        );
        assert!(held(7, 1, all, [-2, -2, -2, -2], SAME) == named(invariant::EQUIVALENT_INPUT_UNIT));
        for index in 0..4 {
            for step in [-1, 1] {
                let mut moved = SAME;
                moved[index] = step;
                assert!(
                    held(7, 1, [2, 0, 0, 0], [0, -1, 1, 0], moved)
                        == named(invariant::EQUIVALENT_INPUT_FORM),
                    "{index}, {step}"
                );
            }
        }
    }

    /// The guard's test at its edge: the largest second diagonal taken
    /// and the one above it at each set, and equality, which is taken,
    /// at two squares in the prime's place.
    #[test]
    fn the_guard_takes_its_bound_and_refuses_one_above() {
        let mut seen = [0, 0];
        for set in ["toy", "p248", "p324", "p376", "p500", "p664"] {
            let found = lines_of("guard", set);
            assert_eq!(found.len(), if set == "toy" { 4 } else { 2 }, "{set}");
            for (index, (operands, results)) in found.iter().enumerate() {
                let prime = wide::<65>(operands[0]);
                let second = wide::<65>(operands[1]);
                let taken = class_is_guarded(&prime, &second).unwrap();
                assert_eq!(
                    results,
                    &[if taken { "taken" } else { "refused" }],
                    "{set} {index}"
                );
                seen[usize::from(taken)] += 1;
                if set == "toy" && taken {
                    // Equality: F22² is the bound itself.
                    let bound = prime.shl(16).unwrap();
                    assert!(second.mul(&second).unwrap() == bound, "{set} {index}");
                }
            }
        }
        assert_eq!(seen, [7, 7]);
    }

    /// The largest candidate the width table of 3.7 allows at a set: a
    /// prime of the set's length, an ideal whose norm has the length of
    /// `D` and whose `N4(V)` is `(p + 1)·T`, and coefficients at the
    /// corner of the box, with no bound on `N'`. It crosses at the
    /// general width `G`, with the oracle's values, and at `SMALL` limbs,
    /// which hold every input and not the element's norm, it is an
    /// overflow and not a wrong value.
    fn largest<const G: usize, const SMALL: usize>(set: &'static str, length: u32, norm_bits: u32) {
        let found = lines_of("largest", set);
        let (operands, results) = &found[0];
        assert_eq!(
            [operands[0], operands[1]],
            [length.to_string(), norm_bits.to_string()]
        );
        fn inputs<const N: usize>(length: u32, norm_bits: u32) -> [Int<N>; 4] {
            let prime = Int::<N>::one()
                .shl(length)
                .unwrap()
                .sub(&Int::one())
                .unwrap();
            let scale = Int::<N>::one().shl((norm_bits - 1) / 2).unwrap();
            let bound = Int::<N>::one().shl(length + 14).unwrap();
            [prime, scale.mul(&scale).unwrap(), scale, bound]
        }
        fn step<const N: usize>(
            [prime, norm, scale, bound]: &[Int<N>; 4],
            coefficients: &[&str],
        ) -> Result<Step<N>, Error> {
            let zero = Int::<N>::zero;
            let u = [scale.shl(1).unwrap(), zero(), zero(), zero()];
            let v = [zero(), scale.neg(), scale.clone(), zero()];
            let quarter = prime.add(&Int::one()).unwrap().shr(2);
            let form = [Int::one(), quarter, zero(), Int::one().neg()];
            let coefficients = [0, 1, 2, 3].map(|at| wide::<N>(coefficients[at]));
            candidate::<DegreeLimbs<16>, N>(prime, norm, &u, &v, &form, bound, &coefficients)
        }
        let given = inputs::<G>(length, norm_bits);
        assert_eq!(given[1].bit_length(), norm_bits, "{set}");
        let Ok(Step::Offer(value, root, element)) = step(&given, &operands[2..6]) else {
            panic!("{set}: the largest candidate is not offered");
        };
        let got = [
            &value,
            &root[0],
            &root[1],
            &element[0],
            &element[1],
            &element[2],
            &element[3],
        ];
        assert_eq!(results.len(), got.len(), "{set}");
        for (value, want) in got.iter().zip(results) {
            assert!(**value == wide::<G>(want), "{set}");
        }
        // The element's norm, the longest value formed: 4·T·N'.
        let longest = given[1].mul(&value).unwrap().shl(2).unwrap().bit_length();
        assert!(longest >= length + norm_bits + 11, "{set}: {longest}");
        assert!(u32::try_from(64 * SMALL).unwrap() < longest, "{set}");
        let small = inputs::<SMALL>(length, norm_bits);
        let refused = step(&small, &operands[2..6]);
        assert!(
            matches!(refused, Err(Error::Int(prism_int::IntError::Overflow))),
            "{set}"
        );
    }

    #[test]
    fn the_largest_candidate_crosses_and_a_width_too_small_is_an_overflow() {
        largest::<26, 9>("p248", 251, 513);
        largest::<33, 13>("p324", 326, 769);
        largest::<38, 13>("p376", 383, 769);
        largest::<49, 17>("p500", 505, 1025);
        largest::<65, 25>("p664", 669, 1537);
    }
}
