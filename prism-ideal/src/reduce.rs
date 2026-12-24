// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Native Stage 2c reduction. Its caller supplies a spanning intersection from
//! an admitted key (or a generic HNF). This prototype has no key decoder.
use crate::{field_prime, geometry, Gaussian, GenericHnf, GuardedIdeal, IdealSet, Vector};
use prism_field::{P248, P324, P376, P500, P664};
use prism_int::{Int, SecretBit, SecretInt};

/// A secret integer of the set's coordinate width.
type Scalar<const W: usize> = SecretInt<W>;
type Word = SecretInt<1>;

/// exp64, as section 2.3 states it. The divisor keeps the top
/// [`QUOTIENT_TOP_BITS`]. An exponent at or below [`QUOTIENT_WINDOW`] is one
/// half-up step; a larger exponent is the undershooting big step.
const QUOTIENT_TOP_BITS: u64 = 64;
const QUOTIENT_WINDOW: u64 = 60;

/// The reducer's diagonal stores `A' = 2 · nrd(U) / T` until the form is halved.
const DOUBLED_DIAGONAL_BITS: u32 = 1;

/// The guarded diagonal bound is `2^(DOUBLED_DIAGONAL_BITS + GUARD_BITS)`
/// times `√p·q`.
const GUARDED_DIAGONAL_SHIFT: u32 = DOUBLED_DIAGONAL_BITS + geometry::GUARD_BITS;

/// Slack on `q` in the guarded diagonal bound. The schedule's `C0` uses `q + 1`.
const GUARDED_DIAGONAL_SLACK: u64 = 3;

/// The generic starting bound is `M₀ = 4·Tmax + ⌊p/2⌋ + 1`: the shift that
/// multiplies `Tmax` by four.
const GENERIC_DIAGONAL_SHIFT: u32 = 2;

/// The public input class. It selects the starting bounds and the schedule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// A guarded intersection from an admitted key.
    Guarded,
    /// The generators of a generic normal form.
    Generic,
}

impl Class {
    /// Corpus spelling. Fixture files and measurement rows use this token.
    /// `Debug` is not a wire format.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Guarded => "prered-guard256",
            Self::Generic => "sign-generic",
        }
    }

    /// Inverse of [`Self::token`]. `None` is an unknown token, not a class.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "prered-guard256" => Some(Self::Guarded),
            "sign-generic" => Some(Self::Generic),
            _ => None,
        }
    }
}

/// Which public step count the reducer runs.
#[derive(Clone, Copy, Debug)]
pub enum Schedule {
    /// The step table of `docs/SIGNER_SPEC.md` 2.3. The name is the
    /// table's and states nothing of its certificate, which 2.3 does.
    StepTable,
    /// The earlier, longer counts, kept for differential runs.
    Pr45Baseline,
}

impl Schedule {
    /// Measurement-row spelling of the schedule the reducer actually ran.
    pub const fn token(self) -> &'static str {
        match self {
            Self::StepTable => "step-table",
            Self::Pr45Baseline => "pr45-baseline",
        }
    }
}

/// The step counts of one class at one set, one for each [`Schedule`].
#[derive(Clone, Copy)]
pub struct Steps {
    step_table: usize,
    baseline: usize,
}

impl Steps {
    /// The count for `schedule`.
    pub fn count(self, schedule: Schedule) -> usize {
        match schedule {
            Schedule::StepTable => self.step_table,
            Schedule::Pr45Baseline => self.baseline,
        }
    }
}

/// Bind each public set to its [`IdealSet`] widths and its reduction schedules.
pub trait ReductionSet<const W: usize, const D: usize>: IdealSet<W, D> {
    /// The coordinate width in limbs.
    const LIMBS: usize = W;
    /// Step counts of the guarded class.
    const GUARDED: Steps;
    /// Step counts of the generic class.
    const GENERIC: Steps;
    /// Steps that pre-reduce a key-generation candidate.
    const SECRET_IDEAL_STEPS: usize;
}

macro_rules! reduction_set {
    ($set:ty, $width:literal, guarded: $g:literal / $gb:literal, generic: $h:literal / $hb:literal, secret_ideal: $k:literal) => {
        impl ReductionSet<$width, { 2 * $width }> for $set {
            const SECRET_IDEAL_STEPS: usize = $k;
            const GUARDED: Steps = Steps {
                step_table: $g,
                baseline: $gb,
            };
            const GENERIC: Steps = Steps {
                step_table: $h,
                baseline: $hb,
            };
        }
    };
}

reduction_set!(P248, 11, guarded: 267 / 297, generic: 280 / 312, secret_ideal: 22);
reduction_set!(P324, 14, guarded: 347 / 387, generic: 360 / 401, secret_ideal: 22);
reduction_set!(P376, 16, guarded: 402 / 448, generic: 415 / 463, secret_ideal: 23);
reduction_set!(P500, 21, guarded: 533 / 594, generic: 546 / 609, secret_ideal: 22);
reduction_set!(P664, 27, guarded: 706 / 787, generic: 719 / 803, secret_ideal: 24);

/// The integers [`Bounds`] is made of, as public values: the prime, the
/// exclusive bound `q` on a challenge degree, and the largest norm and
/// starting diagonal of each class.
struct Limits<const W: usize> {
    p: Int<W>,
    q: Int<W>,
    max_norm: Int<W>,
    guarded_diagonal: Int<W>,
    generic_diagonal: Int<W>,
}

impl<const W: usize> Limits<W> {
    fn new<S: ReductionSet<W, D>, const D: usize>() -> Option<Self> {
        let one = Int::<W>::one();
        let p = field_prime::<S, W, D>()?;
        let q = one.shl(geometry::degree_bits(S::E)?).ok()?;
        let secret_norm_bits = geometry::secret_norm_bits(p.bit_length());
        let max_norm = q.shl(secret_norm_bits).ok()?;
        let root = p.sqrt_floor().ok()?.add(&one).ok()?;
        // A' ≤ 2^GUARDED_DIAGONAL_SHIFT · √p · (q + slack).
        let slack = Int::from_u64(GUARDED_DIAGONAL_SLACK);
        let guarded_diagonal = root
            .shl(GUARDED_DIAGONAL_SHIFT)
            .ok()?
            .mul(&q.add(&slack).ok()?)
            .ok()?;
        let generic_diagonal = max_norm
            .shl(GENERIC_DIAGONAL_SHIFT)
            .ok()?
            .add(&p.shr(1))
            .ok()?
            .add(&one)
            .ok()?;
        Some(Self {
            p,
            q,
            max_norm,
            guarded_diagonal,
            generic_diagonal,
        })
    }
}

/// The public bounds of a set: step counts, the prime, and the largest
/// norm and starting diagonal of each class.
pub struct Bounds<const W: usize, const D: usize> {
    guarded_steps: Steps,
    generic_steps: Steps,
    p: SecretInt<D>,
    max_norm: Scalar<W>,
    guarded_diagonal: Scalar<W>,
    guarded_first_squared: SecretInt<D>,
    generic_diagonal: Scalar<W>,
}

impl<const W: usize, const D: usize> Bounds<W, D> {
    /// The step counts of `class`.
    pub fn steps(&self, class: Class) -> Steps {
        match class {
            Class::Guarded => self.guarded_steps,
            Class::Generic => self.generic_steps,
        }
    }

    /// The bounds of the set `S`. `None` when a bound does not fit the
    /// set's coordinate width, which is a fault of the set's constants and
    /// not of any input: the five sets bound here all give a value
    /// (`docs/SIGNER_SPEC.md` 2.3, "Widths of the reduction").
    pub fn new<S: ReductionSet<W, D>>() -> Option<Self> {
        let Limits {
            p,
            q,
            max_norm,
            guarded_diagonal,
            generic_diagonal,
        } = Limits::new::<S, D>()?;
        let q = Scalar::<W>::from_public(&q)
            .resize::<D>()
            .shl(GUARDED_DIAGONAL_SHIFT);
        Some(Self {
            guarded_steps: S::GUARDED,
            generic_steps: S::GENERIC,
            p: Scalar::<W>::from_public(&p).resize(),
            max_norm: Scalar::<W>::from_public(&max_norm),
            guarded_diagonal: Scalar::<W>::from_public(&guarded_diagonal),
            // A' = 2 nrd(U)/T ≤ 2^GUARDED_DIAGONAL_SHIFT · √p · q.
            guarded_first_squared: q.mul(&q).mul(&Scalar::<W>::from_public(&p).resize()),
            generic_diagonal: Scalar::<W>::from_public(&generic_diagonal),
        })
    }
}

/// A guarded column has equal parity in each paired coordinate.
fn in_order<const W: usize>(x: &Vector<W>) -> SecretBit {
    x[0].sub(&x[3])
        .low_bits_zero(geometry::ORDER_DENOMINATOR_BITS)
        .and(
            &x[1]
                .sub(&x[2])
                .low_bits_zero(geometry::ORDER_DENOMINATOR_BITS),
        )
}

/// Shape and canonical residues of the two generic generators.
fn generic_columns<const W: usize>(u: &Vector<W>, v: &Vector<W>, two_t: &Scalar<W>) -> SecretBit {
    let mut ok = u[0]
        .ct_eq(two_t)
        .and(&v[0].low_bits_zero(geometry::ORDER_DENOMINATOR_BITS))
        .and(&v[1].is_odd());
    for x in &u[1..] {
        ok = ok.and(&x.ct_eq(&Scalar::zero()));
    }
    for x in &v[..2] {
        ok = ok.and(&x.is_negative().not()).and(&x.ct_lt(two_t));
    }
    ok = ok
        .and(&v[2].ct_eq(&Scalar::one()))
        .and(&v[3].ct_eq(&Scalar::zero()));
    ok
}

/// Reduction accepts positive odd norms strictly below the public limit.
fn norm_in_range<const W: usize>(t: &Scalar<W>, limit: &Scalar<W>) -> SecretBit {
    t.is_odd().and(&t.is_negative().not()).and(&t.ct_lt(limit))
}

/// The initial diagonal is positive and may attain the class limit.
fn diagonal_in_range<const W: usize>(value: &Scalar<W>, limit: &Scalar<W>) -> SecretBit {
    Scalar::zero().ct_lt(value).and(&limit.ct_lt(value).not())
}

fn divide_form_entry<const W: usize, const D: usize>(
    n: &SecretInt<D>,
    t: &Scalar<W>,
    inv: &Scalar<W>,
    diagonal: bool,
) -> (Scalar<W>, SecretBit) {
    let bits = if diagonal {
        geometry::DENOMINATOR_SQUARE_BITS
    } else {
        geometry::ORDER_DENOMINATOR_BITS
    };
    let (half, aligned) = geometry::divide_power_of_two(n, bits);
    let mag = half.truncate::<W>().mul_low(inv);
    let quotient = Scalar::select(&mag, &mag.neg(), &half.is_negative());
    let exact = quotient.resize::<D>().mul(&t.resize()).ct_eq(&half);
    let result = if diagonal {
        quotient.shl(DOUBLED_DIAGONAL_BITS)
    } else {
        quotient
    };
    (result, exact.and(&aligned))
}

/// How many checks the terminal test makes.
const TERMINAL_CHECKS: usize = 7;

/// The checks of the terminal test, in the order of
/// `docs/SIGNER_SPEC.md` 2.3. Each is secret. Only their conjunction is
/// used, folded into the mark of every output.
struct TerminalChecks {
    /// T1. `A ≤ C` and `0 ≤ 2·hⱼ + A < 2·A` for both `j`.
    fixed_point: SecretBit,
    /// T2. `A` is even.
    first_diagonal_even: SecretBit,
    /// T3. `C` is even.
    second_diagonal_even: SecretBit,
    /// T4. `2T·A = N4(U)`.
    first_norm: SecretBit,
    /// T5. `2T·C = N4(V)`.
    second_norm: SecretBit,
    /// T6. `2T·h₀` is the real part of the product of `V` with `U`.
    cross_real: SecretBit,
    /// T7. `2T·h₁` is its imaginary part.
    cross_imaginary: SecretBit,
}

impl TerminalChecks {
    fn each(&self) -> [&SecretBit; TERMINAL_CHECKS] {
        [
            &self.fixed_point,
            &self.first_diagonal_even,
            &self.second_diagonal_even,
            &self.first_norm,
            &self.second_norm,
            &self.cross_real,
            &self.cross_imaginary,
        ]
    }

    /// All seven hold.
    fn verdict(&self) -> SecretBit {
        let [first, rest @ ..] = self.each();
        rest.into_iter()
            .fold(first.and(first), |all, check| all.and(check))
    }
}

struct Gram<const W: usize> {
    a: Scalar<W>,
    c: Scalar<W>,
    h: [Scalar<W>; 2],
}

fn determinant<const W: usize, const D: usize>(g: &Gram<W>) -> Scalar<D> {
    g.a.resize::<D>()
        .mul(&g.c.resize())
        .sub(&g.h[0].resize::<D>().mul(&g.h[0].resize()))
        .sub(&g.h[1].resize::<D>().mul(&g.h[1].resize()))
}

/// Normalize the input Gram form. Report column shape and exactness of all
/// divisions separately; a well-shaped pair can still have inexact entries.
fn starting_form<const W: usize, const D: usize>(
    t: &Scalar<W>,
    u: &Vector<W>,
    v: &Vector<W>,
    class: Class,
    p: &Scalar<D>,
) -> (Gram<W>, SecretBit, SecretBit) {
    let wide_v = v.each_ref().map(Scalar::resize);
    let inv = geometry::inverse_odd(t);
    match class {
        Class::Guarded => {
            let wide_u = u.each_ref().map(Scalar::resize);
            let [(a, exact_a), (c, exact_c)] = [&wide_u, &wide_v]
                .map(|w| divide_form_entry(&geometry::hermitian(w, w, p).0, t, &inv, true));
            let (real, imag) = geometry::hermitian(&wide_v, &wide_u, p);
            let [(h0, exact_re), (h1, exact_im)] =
                [real, imag].map(|n| divide_form_entry(&n, t, &inv, false));
            let exact = [exact_c, exact_re, exact_im]
                .into_iter()
                .fold(exact_a, |all, bit| all.and(&bit));
            (
                Gram { a, c, h: [h0, h1] },
                in_order(u).and(&in_order(v)),
                exact,
            )
        }
        Class::Generic => {
            let a = t.shl(geometry::ORDER_DENOMINATOR_BITS);
            let n = wide_v[0]
                .mul(&wide_v[0])
                .add(&wide_v[1].mul(&wide_v[1]))
                .add(p);
            let (c, exact) = divide_form_entry(&n, t, &inv, true);
            let shape = generic_columns(u, v, &a);
            (
                Gram {
                    a,
                    c,
                    h: [v[0].clone(), v[1].clone()],
                },
                shape,
                exact,
            )
        }
    }
}

/// A Gaussian pair with its normalized Gram form, before or during
/// reduction, and the validity bit its constructor computed.
pub struct Basis<const W: usize, const D: usize> {
    steps: Steps,
    u: Vector<W>,
    v: Vector<W>,
    gram: Gram<W>,
    ok: SecretBit,
    norm: Scalar<W>,
    prime: Scalar<D>,
}

impl<const W: usize, const D: usize> Basis<W, D> {
    /// The four Gram entries after the initial ordering.
    ///
    /// The oracle records the input order. The constructor orders the
    /// diagonals, so a fixture comparison reads them here.
    #[cfg(test)]
    pub(crate) fn ordered_gram(&self) -> [&Scalar<W>; 4] {
        [&self.gram.a, &self.gram.c, &self.gram.h[0], &self.gram.h[1]]
    }

    /// Build the normalized form of the pair `(u, v)` of an ideal of norm
    /// `t`, checking the class's shape, the exact divisions, the
    /// determinant and the starting bounds. A failed check is carried in
    /// the validity bit and marks every output of the reduction.
    pub fn from_intersection(
        t: &Scalar<W>,
        u: Vector<W>,
        v: Vector<W>,
        class: Class,
        bounds: &Bounds<W, D>,
    ) -> Self {
        let norm_ok = norm_in_range(t, &bounds.max_norm);
        let (gram, shape, exact) = starting_form(t, &u, &v, class, &bounds.p);
        let det = determinant::<W, D>(&gram);
        let limit = match class {
            Class::Guarded => &bounds.guarded_diagonal,
            Class::Generic => &bounds.generic_diagonal,
        };
        let ok = [
            shape,
            exact,
            det.ct_eq(&bounds.p),
            diagonal_in_range(&gram.a, limit),
            diagonal_in_range(&gram.c, limit),
        ]
        .into_iter()
        .fold(norm_ok, |all, check| all.and(&check));
        let mut result = Self {
            steps: bounds.steps(class),
            u,
            v,
            gram,
            ok,
            norm: t.clone(),
            prime: bounds.p.clone(),
        };
        result.order();
        if matches!(class, Class::Guarded) {
            let first = result.gram.a.resize::<D>();
            result.ok = result
                .ok
                .and(&bounds.guarded_first_squared.ct_lt(&first.mul(&first)).not());
        }
        result
    }

    fn order(&mut self) {
        let g = &mut self.gram;
        let swap = g.c.ct_lt(&g.a);
        Scalar::swap(&mut g.a, &mut g.c, &swap);
        g.h[1] = Scalar::select(&g.h[1], &g.h[1].neg(), &swap);
        for (a, b) in self.u.iter_mut().zip(&mut self.v) {
            Scalar::swap(a, b, &swap);
        }
    }

    /// One exp64 step and the ordering after it. A test that reads the
    /// state between steps calls this and does not go through
    /// [`Self::finish`].
    pub(crate) fn step(&mut self) {
        let (m, s) = quotient(&self.gram);
        for i in [0, 2] {
            let a = self.u[i]
                .mul_word(&m[0])
                .sub(&self.u[i + 1].mul_word(&m[1]));
            let b = self.u[i + 1]
                .mul_word(&m[0])
                .add(&self.u[i].mul_word(&m[1]));
            self.v[i] = self.v[i].sub(&a.shl_secret(&s));
            self.v[i + 1] = self.v[i + 1].sub(&b.shl_secret(&s));
        }
        for (h, digit) in self.gram.h.iter_mut().zip(&m) {
            let r = h.sub(&self.gram.a.mul_word(digit).shl_secret(&s));
            self.gram.c = self.gram.c.sub(&h.add(&r).mul_word(digit).shl_secret(&s));
            *h = r;
        }
        self.order();
    }

    /// Pre-reduce the generic HNF of a key-generation candidate and admit it.
    ///
    /// The column-HNF is [`GenericHnf::from_norm_and_root`]. The reduced basis
    /// is returned only together with the [`GuardedIdeal`] that
    /// [`GuardedIdeal::admit`] produced from that same HNF. Q4, the guard,
    /// and every other admission predicate are that one verdict.
    pub fn secret_candidate<S: ReductionSet<W, D>>(
        norm: &Scalar<W>,
        root: &Gaussian<W>,
        bounds: &Bounds<W, D>,
    ) -> Option<(GuardedIdeal<S, W, D>, Reduced<W>)> {
        Self::candidate::<S>(norm, root, bounds, S::SECRET_IDEAL_STEPS)
    }

    /// [`Self::secret_candidate`] at a given count. A count that leaves the
    /// basis short of its terminal state marks the pair, and admission
    /// refuses a marked pair.
    pub(crate) fn candidate<S: ReductionSet<W, D>>(
        norm: &Scalar<W>,
        root: &Gaussian<W>,
        bounds: &Bounds<W, D>,
        steps: usize,
    ) -> Option<(GuardedIdeal<S, W, D>, Reduced<W>)> {
        let hnf = GenericHnf::from_norm_and_root(norm, root);
        let (u, v) = hnf.generators();
        let reduced =
            Self::from_intersection(norm, u, v, Class::Generic, bounds).reduce_steps(steps);
        let admitted = GuardedIdeal::<S, W, D>::admit(
            norm.clone(),
            hnf.columns(),
            reduced.u.clone(),
            reduced.v.clone(),
        )?;
        Some((admitted, reduced))
    }

    /// Run the class's step count for `schedule`.
    pub fn reduce(self, schedule: Schedule) -> Reduced<W> {
        let steps = self.steps.count(schedule);
        self.reduce_steps(steps)
    }

    pub(crate) fn reduce_steps(mut self, steps: usize) -> Reduced<W> {
        for _ in 0..steps {
            self.step();
        }
        self.finish()
    }

    /// The seven checks of the terminal test on the state as it stands
    /// (`docs/SIGNER_SPEC.md` 2.3, "The terminal test").
    fn terminal_checks(&self) -> TerminalChecks {
        let Gram { a, c, h: [h0, h1] } = &self.gram;
        let u = self.u.each_ref().map(Scalar::resize::<D>);
        let v = self.v.each_ref().map(Scalar::resize::<D>);
        let two_t = self
            .norm
            .resize::<D>()
            .shl(geometry::ORDER_DENOMINATOR_BITS);
        let carried = |entry: &Scalar<W>| entry.resize::<D>().mul(&two_t);
        let (real, imaginary) = geometry::hermitian(&v, &u, &self.prime);
        TerminalChecks {
            fixed_point: terminal(&self.gram),
            first_diagonal_even: a.low_bits_zero(DOUBLED_DIAGONAL_BITS),
            second_diagonal_even: c.low_bits_zero(DOUBLED_DIAGONAL_BITS),
            first_norm: carried(a).ct_eq(&geometry::hermitian(&u, &u, &self.prime).0),
            second_norm: carried(c).ct_eq(&geometry::hermitian(&v, &v, &self.prime).0),
            cross_real: carried(h0).ct_eq(&real),
            cross_imaginary: carried(h1).ct_eq(&imaginary),
        }
    }

    /// Whether the stored form is the exact step's fixed point and is the
    /// form of the vectors beside it.
    pub(crate) fn is_terminal(&self) -> SecretBit {
        self.terminal_checks().verdict()
    }

    /// Test the terminal state, halve the diagonal and mark the outputs.
    /// Every path to a [`Reduced`] goes through here.
    fn finish(mut self) -> Reduced<W> {
        let terminal = self.is_terminal();
        let Gram { a, c, h: [h0, h1] } = self.gram;
        let mut form = [
            a.shr(DOUBLED_DIAGONAL_BITS),
            c.shr(DOUBLED_DIAGONAL_BITS),
            h0,
            h1,
        ];
        // All consumers inherit admission and arithmetic failures and a state
        // that is not terminal, even if only one coefficient or column will
        // subsequently leave the secret domain.
        // The terminal norm and cross-product checks read both columns and
        // all four form entries, carrying every input mark. The fixed
        // right shifts above cannot introduce a further overflow.
        let invalid = self.ok.and(&terminal).not();
        for x in self.u.iter_mut().chain(&mut self.v).chain(&mut form) {
            x.mark_if(&invalid);
        }
        Reduced {
            u: self.u,
            v: self.v,
            form,
        }
    }
}

/// A reduced pair and its norm form. Every value is marked if any
/// check or any arithmetic failed.
pub struct Reduced<const W: usize> {
    /// First vector of the reduced pair.
    pub u: Vector<W>,
    /// Second vector of the reduced pair.
    pub v: Vector<W>,
    /// F00, F22, F20, F21. The second column of each Gaussian pair is its i-rotation.
    pub form: [Scalar<W>; 4],
}

/// `A ≤ C` and `0 ≤ 2·hⱼ + A < 2·A` on the stored form: another exact step
/// would change nothing. `2·hⱼ + A` is [`quotient`]'s `X` at an estimate of
/// zero. The shape is fixed, and an overflow here marks the bit.
fn terminal<const W: usize>(g: &Gram<W>) -> SecretBit {
    let twice = g.a.shl(1);
    let mut ok = g.c.ct_lt(&g.a).not();
    for h in &g.h {
        let x = h.shl(1).add(&g.a);
        ok = ok.and(&x.is_negative().not()).and(&x.ct_lt(&twice));
    }
    ok
}

fn positive_part(x: &Word) -> Word {
    Word::select(x, &Word::zero(), &x.is_negative())
}

fn quotient<const W: usize>(g: &Gram<W>) -> ([Word; 2], Word) {
    let bits = g.a.bit_length();
    let k = positive_part(&bits.sub(&Word::from_u64(QUOTIENT_TOP_BITS)));
    let [b0, b1] = g.h.each_ref().map(Scalar::bit_length);
    let largest = Word::select(&b0, &b1, &b0.ct_lt(&b1));
    let shift = positive_part(&largest.sub(&bits).sub(&Word::from_u64(QUOTIENT_WINDOW)));
    let big = Word::zero().ct_lt(&shift);
    let divisor = g.a.shr_secret(&k).resize::<1>();
    let align = k.add(&shift);
    let m = g.h.each_ref().map(|h| {
        let top = h.abs().shr_secret(&align).resize::<2>().div_word(&divisor);
        let signed = |x: &Word| Word::select(x, &x.neg(), &h.is_negative());
        let estimate = signed(&top);
        // X = 2h + A - 2mA. Decrement when X < 0, increment when X >= 2A.
        let x = h.sub(&g.a.mul_word(&estimate)).shl(1).add(&g.a);
        let lower = x.is_negative();
        let upper = x.ct_lt(&g.a.shl(1)).not();
        let corrected = estimate
            .sub(&Word::select(&Word::zero(), &Word::one(), &lower))
            .add(&Word::select(&Word::zero(), &Word::one(), &upper));
        let undershoot = signed(&positive_part(&top.sub(&Word::one())));
        Word::select(&corrected, &undershoot, &big)
    });
    (m, shift)
}

#[cfg(test)]
mod arithmetic_tests {
    use super::*;
    use crate::signer_fixtures::{check_bit, fixture_bit};
    use prism_int::SecretError;

    #[test]
    fn starting_bounds_match_the_integer_formulas() {
        use num_bigint::BigUint;
        fn one_set<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
            let mut bytes = vec![0; 8 * W];
            field_prime::<S, W, D>()
                .unwrap()
                .to_le_bytes(&mut bytes)
                .unwrap();
            let p = BigUint::from_bytes_le(&bytes);
            let q = BigUint::from(1u8) << (2 * S::E - 5);
            let max_norm = &q << (p.bits().div_ceil(2) + 32);
            let guard = (&q + 3u8) * (p.sqrt() + 1u8) * 512u16;
            let generic = (&max_norm << 2usize) + (&p >> 1usize) + 1u8;
            let first = (&q * 512u16).pow(2) * &p;
            let b = Bounds::new::<S>().unwrap();
            for (actual, expected) in [
                (&b.max_norm, max_norm),
                (&b.guarded_diagonal, guard),
                (&b.generic_diagonal, generic),
            ] {
                check_bit(
                    actual.ct_eq(&Scalar::from_le_bytes(&expected.to_bytes_le())),
                    true,
                );
            }
            check_bit(
                b.guarded_first_squared
                    .ct_eq(&Scalar::from_le_bytes(&first.to_bytes_le())),
                true,
            );
            check_bit(b.p.ct_eq(&Scalar::from_le_bytes(&p.to_bytes_le())), true);
        }
        one_set::<P248, 11, 22>();
        one_set::<P324, 14, 28>();
        one_set::<P376, 16, 32>();
        one_set::<P500, 21, 42>();
        one_set::<P664, 27, 54>();
    }

    #[test]
    fn generic_columns_require_each_pivot_and_canonical_residue() {
        let pivot = Scalar::<1>::from_u64(10);
        let basic = [[10, 0, 0, 0], [4, 9, 1, 0]];
        // With all other coordinates fixed, each input has its own
        // defining equation, parity, or interval [0, 2T).
        for column in 0..2 {
            for index in 0..4 {
                for replacement in [-2, -1, 0, 1, 2, 3, 4, 8, 9, 10, 11] {
                    let mut columns = basic;
                    columns[column][index] = replacement;
                    let expected = match (column, index) {
                        (1, 0) => (0..10).contains(&replacement) && replacement % 2 == 0,
                        (1, 1) => (0..10).contains(&replacement) && replacement % 2 == 1,
                        _ => replacement == basic[column][index],
                    };
                    let [u, v] = columns.map(|c| c.map(Scalar::from_i64));
                    check_bit(generic_columns(&u, &v, &pivot), expected);
                }
            }
        }
    }

    #[test]
    fn order_membership_checks_both_parities_and_marks_arithmetic_overflow() {
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    for d in 0..4 {
                        check_bit(
                            in_order(&[a, b, c, d].map(Scalar::<1>::from_i64)),
                            a % 2 == d % 2 && b % 2 == c % 2,
                        );
                    }
                }
            }
        }
        // MAX - (-1) leaves a one-word magnitude. Each of the two
        // coordinate differences must preserve its own overflow.
        for (left, right) in [(0, 3), (1, 2)] {
            let mut x = std::array::from_fn(|_| Scalar::<1>::zero());
            x[left] = Scalar::from_u64(u64::MAX);
            x[right] = Scalar::from_i64(-1);
            assert_eq!(fixture_bit(in_order(&x)), Err(SecretError::Overflowed));
        }
    }

    #[test]
    fn norm_predicate_is_positive_odd_and_strictly_bounded() {
        for limit in [5i64, 6] {
            for t in -7..=7 {
                check_bit(
                    norm_in_range(&Scalar::<1>::from_i64(t), &Scalar::from_i64(limit)),
                    t > 0 && t % 2 == 1 && t < limit,
                );
            }
        }
    }

    #[test]
    fn generic_constructor_keeps_earlier_refusals_after_an_exact_division() {
        let mut bounds = Bounds::<11, 22>::new::<P248>().unwrap();
        bounds.p = Scalar::from_u64(3);
        // The p=3, T=5 tie fixture gives exact Gram entries. The generic
        // formulas use v directly; a wrong u or a bad norm limit must
        // still reach the final result even with those exact entries.
        let accepts = |pivot, bounds: &Bounds<11, 22>| {
            Basis::from_intersection(
                &Scalar::from_u64(5),
                [pivot, 0, 0, 0].map(Scalar::from_u64),
                [4, 9, 1, 0].map(Scalar::from_u64),
                Class::Generic,
                bounds,
            )
            .ok
        };
        check_bit(accepts(10, &bounds), true);
        check_bit(accepts(8, &bounds), false);
        bounds.max_norm = Scalar::from_u64(5);
        check_bit(accepts(10, &bounds), false);
    }

    #[test]
    fn constructor_enforces_the_supplied_norm_and_first_diagonal_limits() {
        let mut bounds = Bounds::<11, 22>::new::<P248>().unwrap();
        let fixture = crate::corpus::fixtures::<P248, 11, 22>()
            .into_iter()
            .find(|f| matches!(f.class, Class::Guarded))
            .unwrap();
        let basis = fixture.input(&bounds);
        check_bit(basis.ok, true);
        let a = basis.gram.a.resize::<22>();
        bounds.guarded_first_squared = a.mul(&a);
        check_bit(fixture.input(&bounds).ok, true);
        bounds.guarded_first_squared = bounds.guarded_first_squared.sub(&Scalar::one());
        check_bit(fixture.input(&bounds).ok, false);
        bounds.guarded_first_squared = a.mul(&a);
        bounds.max_norm = fixture.row.norm.clone();
        check_bit(fixture.input(&bounds).ok, false);
        bounds.max_norm = bounds.max_norm.add(&Scalar::one());
        check_bit(fixture.input(&bounds).ok, true);
    }

    #[test]
    fn positive_diagonals_may_equal_the_limit() {
        for x in [-1, 0, 1, 4, 5, 6] {
            check_bit(
                diagonal_in_range(&Scalar::<1>::from_i64(x), &Scalar::from_i64(5)),
                (1..=5).contains(&x),
            );
        }
    }

    #[test]
    fn form_division_requires_exact_divisibility_by_the_whole_denominator() {
        let t = Scalar::<1>::from_u64(3);
        let inv = geometry::inverse_odd(&t);
        for diagonal in [false, true] {
            let denominator = if diagonal { 12 } else { 6 };
            for n in -24..=24 {
                let (q, ok) = divide_form_entry(&Scalar::<2>::from_i64(n), &t, &inv, diagonal);
                // A failed multiply-back may overflow. Only a true,
                // unmarked predicate represents an exact quotient.
                assert_eq!(fixture_bit(ok) == Ok(true), n % denominator == 0);
                if n % denominator == 0 {
                    check_bit(
                        q.ct_eq(&Scalar::from_i64(if diagonal {
                            2 * (n / denominator)
                        } else {
                            n / denominator
                        })),
                        true,
                    );
                }
            }
        }
    }

    #[test]
    fn normalized_form_reports_the_shape_and_integrality_of_both_columns() {
        // The corpus has integral normalized forms. Here the independent
        // numerators are ordinary two-dimensional dot and cross products.
        for t in [1i64, 3] {
            for a in -3i64..=3 {
                for b in -3i64..=3 {
                    for [c, d] in [[0i64, 0], [1, 0], [2, 0], [-1, 3], [2, 2]] {
                        let u = [a, b, 0, 0].map(Scalar::<1>::from_i64);
                        let v = [c, d, 0, 0].map(Scalar::<1>::from_i64);
                        let (_, shape, exact) = starting_form(
                            &Scalar::from_i64(t),
                            &u,
                            &v,
                            Class::Guarded,
                            &Scalar::<2>::from_u64(3),
                        );
                        check_bit(shape, [a, b, c, d].into_iter().all(|n| n % 2 == 0));
                        let divides = (a * a + b * b) % (4 * t) == 0
                            && (c * c + d * d) % (4 * t) == 0
                            && (a * c + b * d) % (2 * t) == 0
                            && (a * d - b * c) % (2 * t) == 0;
                        assert_eq!(fixture_bit(exact) == Ok(true), divides);
                    }
                }
            }
        }
    }

    #[test]
    fn determinant_is_the_signed_diagonal_product_minus_both_squares() {
        for a in [-5i64, 0, 5] {
            for c in [-7i64, 0, 7] {
                for [r, i] in [[3i64, -2], [-3, 2], [0, 1]] {
                    let gram = Gram {
                        a: Scalar::<1>::from_i64(a),
                        c: Scalar::from_i64(c),
                        h: [r, i].map(Scalar::from_i64),
                    };
                    check_bit(
                        determinant::<1, 2>(&gram).ct_eq(&Scalar::from_i64(a * c - r * r - i * i)),
                        true,
                    );
                }
            }
        }
    }

    #[test]
    fn multiply_back_uses_the_original_signed_divisor() {
        let t = Scalar::<1>::from_i64(-3);
        let inv = geometry::inverse_odd(&t);
        // The proposed magnitude is 1. With the offered divisor it
        // reconstructs -3, whereas the divided numerator is +3.
        let (_, exact) = divide_form_entry(&Scalar::<2>::from_i64(12), &t, &inv, true);
        check_bit(exact, false);
    }

    #[test]
    fn terminal_form_uses_a_half_open_half_diagonal_interval() {
        for a in [2, 4, 6] {
            for c in [a - 1, a, a + 1] {
                for h0 in -a..=a {
                    for h1 in -a..=a {
                        let gram = Gram {
                            a: Scalar::<1>::from_i64(a),
                            c: Scalar::from_i64(c),
                            h: [h0, h1].map(Scalar::from_i64),
                        };
                        let range = -(a / 2)..a / 2;
                        check_bit(
                            terminal(&gram),
                            a <= c && range.contains(&h0) && range.contains(&h1),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn small_quotients_round_at_both_ties_before_and_after_normalization() {
        // Scale the same fractions through and above one word. Direct
        // Euclidean division rounds h/A into the half-open interval.
        for bits in [0, 85] {
            for h in -11i64..=11 {
                let gram = Gram {
                    a: Scalar::<2>::from_u64(4).shl(bits),
                    c: Scalar::zero(),
                    h: [h, -h].map(|x| Scalar::from_i64(x).shl(bits)),
                };
                let (digits, shift) = quotient(&gram);
                check_bit(shift.ct_eq(&Word::zero()), true);
                for (digit, n) in digits.into_iter().zip([h, -h]) {
                    check_bit(
                        digit.ct_eq(&Word::from_i64((2 * n + 4).div_euclid(8))),
                        true,
                    );
                }
            }
        }
    }

    #[test]
    fn a_negative_diagonal_marks_each_quotient_digit() {
        // An invalid offered basis still runs its fixed schedule. Unsigned
        // division must see the sign of its divisor when forming each digit.
        let gram = Gram {
            a: Scalar::<2>::from_i64(-2),
            c: Scalar::from_u64(4),
            h: [Scalar::one(), Scalar::from_i64(-1)],
        };
        let (digits, _) = quotient(&gram);
        for digit in digits {
            crate::signer_fixtures::check_invalid(&digit);
        }
    }

    #[test]
    fn a_large_quotient_undershoots_in_both_signs() {
        // A=2 and |h|=2^67: lengths 2 and 68 give s=6, and
        // floor((|h| >> 6)/2)-1 = 2^60-1.
        let h = Scalar::<2>::one().shl(67);
        let gram = Gram {
            a: Scalar::from_u64(2),
            c: Scalar::zero(),
            h: [h.clone(), h.neg()],
        };
        let ([real, imag], s) = quotient(&gram);
        let expected = Word::from_u64((1 << 60) - 1);
        check_bit(s.ct_eq(&Word::from_u64(6)), true);
        check_bit(real.ct_eq(&expected), true);
        check_bit(imag.ct_eq(&expected.neg()), true);
    }
}

#[cfg(test)]
mod tokens {
    use super::{Class, Schedule};

    #[test]
    fn classes_read_and_write_the_corpus_tokens() {
        for (class, token) in [
            (Class::Guarded, "prered-guard256"),
            (Class::Generic, "sign-generic"),
        ] {
            assert_eq!(class.token(), token);
            assert_eq!(Class::from_token(token), Some(class));
        }
        assert_eq!(Class::from_token("unknown"), None);
    }

    #[test]
    fn schedules_write_the_measurement_row_tokens() {
        assert_eq!(Schedule::StepTable.token(), "step-table");
        assert_eq!(Schedule::Pr45Baseline.token(), "pr45-baseline");
    }
}

#[cfg(test)]
mod half_tie {
    use super::{Basis, Bounds, Class, Gram, ReductionSet, TERMINAL_CHECKS};
    use prism_field::{P248, P324, P376, P500, P664};
    use prism_int::SecretInt;

    use crate::signer_fixtures::{check_bit, check_invalid, fixture_bit};

    type Scalar<const W: usize> = SecretInt<W>;

    /// The toy ideal of norm 5 at `p = 3` of the specification's
    /// "Executable acceptance cases". The field prime is replaced by 3 so
    /// the toy determinant matches.
    fn tie_fixture<S: ReductionSet<W, D>, const W: usize, const D: usize>() -> Basis<W, D> {
        let mut bounds = Bounds::new::<S>().expect("the set's bounds");
        bounds.p = SecretInt::<D>::from_u64(3);
        Basis::from_intersection(
            &Scalar::from_u64(5),
            [10, 0, 0, 0].map(Scalar::from_u64),
            [4, 9, 1, 0].map(Scalar::from_u64),
            Class::Generic,
            &bounds,
        )
    }

    fn equal<'a, const W: usize>(
        got: impl IntoIterator<Item = &'a Scalar<W>>,
        expected: impl IntoIterator<Item = i64>,
    ) {
        for (got, expected) in got.into_iter().zip(expected) {
            check_bit(got.ct_eq(&Scalar::from_i64(expected)), true);
        }
    }

    const FIRST: [i64; 4] = [4, -1, 1, 0];
    const SECOND: [i64; 4] = [1, -2, -2, -1];

    fn one_set<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
        // The state between steps, read without the terminal test. After
        // one step the second vector still projects 2 and +1/2 on the first.
        let mut basis = tie_fixture::<S, W, D>();
        check_bit(basis.is_terminal(), false);
        basis.step();
        equal(
            basis.u.iter().chain(&basis.v),
            FIRST.into_iter().chain([10, 0, 0, 0]),
        );
        equal(basis.ordered_gram(), [2, 10, 4, 1]);
        check_bit(basis.is_terminal(), false);
        basis.step();
        equal(
            basis.u.iter().chain(&basis.v),
            FIRST.into_iter().chain(SECOND),
        );
        equal(basis.ordered_gram(), [2, 2, 0, -1]);
        check_bit(basis.is_terminal(), true);

        // One step is short of the terminal state: every output is marked.
        let short = tie_fixture::<S, W, D>().reduce_steps(1);
        for x in short.u.iter().chain(&short.v).chain(&short.form) {
            check_invalid(x);
        }
        // Two steps reach it, and a third changes nothing. The form holds
        // half of each diagonal.
        for steps in [2, 3] {
            let result = tie_fixture::<S, W, D>().reduce_steps(steps);
            equal(
                result.u.iter().chain(&result.v).chain(&result.form),
                FIRST.into_iter().chain(SECOND).chain([1, 1, 0, -1]),
            );
        }
    }

    /// A state set directly, at `p = 3` and norm 5, so `2T = 10`. The
    /// vectors need not be a basis of anything: the terminal test reads
    /// the state and nothing else.
    fn state<S: ReductionSet<W, D>, const W: usize, const D: usize>(
        u: [i64; 4],
        v: [i64; 4],
        [a, c, h0, h1]: [i64; 4],
    ) -> Basis<W, D> {
        let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds");
        let zero = Scalar::<W>::zero();
        Basis {
            steps: bounds.steps(Class::Generic),
            u: u.map(Scalar::from_i64),
            v: v.map(Scalar::from_i64),
            gram: Gram {
                a: Scalar::from_i64(a),
                c: Scalar::from_i64(c),
                h: [h0, h1].map(Scalar::from_i64),
            },
            ok: zero.ct_eq(&zero),
            norm: Scalar::from_u64(5),
            prime: SecretInt::from_u64(3),
        }
    }

    /// `N4(U) = 100`, `N4(V) = 4 + 4 + 3·64 = 200`, and the product of `V`
    /// with `U` is `20 + 20i`: the form `(10, 20, 2, 2)` over `2T = 10`.
    const U: [i64; 4] = [10, 0, 0, 0];
    const V: [i64; 4] = [2, 2, 8, 0];
    const FORM: [i64; 4] = [10, 20, 2, 2];
    // The corpus only has positive norms. A terminal component must still
    // multiply by the signed carried norm when the constructor refused it.
    #[test]
    fn terminal_products_preserve_the_sign_of_the_carried_norm() {
        let mut basis = state::<P248, 11, 22>(U, V, FORM.map(|x| -x));
        basis.norm = Scalar::from_i64(-5);
        let checks = basis.terminal_checks();
        for bit in [
            checks.first_norm,
            checks.second_norm,
            checks.cross_real,
            checks.cross_imaginary,
        ] {
            check_bit(bit, true);
        }
    }

    #[test]
    fn a_clean_terminal_state_carries_each_input_mark_and_prior_refusal() {
        let yes = || Scalar::<11>::one().is_odd();
        for index in 0..13 {
            let mut basis = state::<P248, 11, 22>(U, V, FORM);
            let Gram { a, c, h } = &mut basis.gram;
            // The twelve numeric inputs each participate in the checked
            // terminal products. The thirteenth case is a prior refusal
            // with all terminal equations true and unmarked.
            if let Some(x) = basis
                .u
                .iter_mut()
                .chain(&mut basis.v)
                .chain([a, c])
                .chain(h)
                .nth(index)
            {
                x.mark_if(&yes());
            } else {
                basis.ok = yes().not();
            }
            let result = basis.finish();
            for x in result.u.iter().chain(&result.v).chain(&result.form) {
                check_invalid(x);
            }
        }
    }

    #[test]
    fn large_steps_scale_both_the_vector_and_gram_updates() {
        // With one coordinate 2^67 the proposal is k = 2^66 - 64.
        // The other has length zero. The large second diagonal keeps
        // the output in order, exposing the state after this one step.
        type X = Scalar<11>;
        let k = X::one().shl(66).sub(&X::from_u64(64));
        let h = X::one().shl(67);
        let c = X::one().shl(200);
        for active in 0..2 {
            let mut basis = state::<P248, 11, 22>([1, 0, 0, 0], [0; 4], [2, 0, 0, 0]);
            basis.gram.h[active] = h.clone();
            basis.gram.c = c.clone();
            basis.step();
            let remainder = X::from_u64(128);
            check_bit(basis.gram.h[active].ct_eq(&remainder), true);
            check_bit(basis.gram.h[1 - active].ct_eq(&X::zero()), true);
            check_bit(basis.gram.c.ct_eq(&c.sub(&h.add(&remainder).mul(&k))), true);
            check_bit(basis.v[active].ct_eq(&k.neg()), true);
            check_bit(basis.v[1 - active].ct_eq(&X::zero()), true);
        }
    }

    /// Orthogonal to `U` and to `(1, 3, 0, 0)`, with `N4 = 300`.
    const ACROSS: [i64; 4] = [0, 0, 10, 0];

    /// Each case passes every check but the one at its index, in the order
    /// of `TerminalChecks`.
    const ONE_FALSE: [([i64; 4], [i64; 4], [i64; 4]); TERMINAL_CHECKS] = [
        // The pair in the wrong order, with the form of that order.
        (ACROSS, U, [30, 10, 0, 0]),
        // N4(U) = 1 + 9 = 10, so A = 1.
        ([1, 3, 0, 0], ACROSS, [1, 30, 0, 0]),
        // N4(V) = 3·(1 + 49) = 150, so C = 15.
        (U, [0, 0, 1, 7], [10, 15, 0, 0]),
        // The stored A is not the first vector's.
        (U, V, [8, 20, 2, 2]),
        // The stored C is not the second vector's.
        (U, V, [10, 22, 2, 2]),
        // The second vector with one coordinate negated keeps its norm and
        // the imaginary part, and negates the real part.
        (U, [-2, 2, 8, 0], FORM),
        // And the other coordinate, for the imaginary part.
        (U, [2, -2, 8, 0], FORM),
    ];

    fn checks_at<S: ReductionSet<W, D>, const W: usize, const D: usize>() {
        let passes = |basis: &Basis<W, D>| {
            basis
                .terminal_checks()
                .each()
                .map(|bit| fixture_bit(bit.and(bit)) == Ok(true))
        };
        let clean = state::<S, W, D>(U, V, FORM);
        assert_eq!(passes(&clean), [true; TERMINAL_CHECKS]);
        check_bit(clean.is_terminal(), true);
        for (index, (u, v, form)) in ONE_FALSE.into_iter().enumerate() {
            let basis = state::<S, W, D>(u, v, form);
            let mut expected = [true; TERMINAL_CHECKS];
            expected[index] = false;
            assert_eq!(passes(&basis), expected, "case {index}");
            check_bit(basis.is_terminal(), false);
            let result = basis.finish();
            for value in result.u.iter().chain(&result.v).chain(&result.form) {
                check_invalid(value);
            }
        }
    }

    #[test]
    fn each_terminal_check_fails_alone_at_every_set() {
        checks_at::<P248, 11, 22>();
        checks_at::<P324, 14, 28>();
        checks_at::<P376, 16, 32>();
        checks_at::<P500, 21, 42>();
        checks_at::<P664, 27, 54>();
    }

    /// The second vector times the unit `−1` keeps both norms and negates
    /// the product: the two cross checks fail and nothing else does.
    #[test]
    fn a_unit_multiple_of_one_vector_fails_the_cross_checks_alone() {
        let basis = state::<P248, 11, 22>(U, [-2, -2, -8, 0], FORM);
        let passes = basis
            .terminal_checks()
            .each()
            .map(|bit| fixture_bit(bit.and(bit)) == Ok(true));
        assert_eq!(passes, [true, true, true, true, true, false, false]);
        check_bit(basis.is_terminal(), false);
    }

    /// Bits of the wide width left above `2T·M₀`, the bound on each
    /// product the terminal test recomputes, in the guarded and the
    /// generic class (`docs/SIGNER_SPEC.md` 2.3, "The terminal test").
    fn terminal_margins<S: ReductionSet<W, D>, const W: usize, const D: usize>() -> [u32; 2] {
        let limits = super::Limits::<W>::new::<S, D>().expect("the set's limits");
        let wide = u32::try_from(64 * D).unwrap();
        // 2T is below twice the largest norm, so one bit longer than it.
        let two_t = limits.max_norm.bit_length() + super::geometry::ORDER_DENOMINATOR_BITS;
        [limits.guarded_diagonal, limits.generic_diagonal]
            .map(|diagonal| wide - (two_t + diagonal.bit_length()))
    }

    #[test]
    fn the_wide_width_holds_the_products_of_the_terminal_test() {
        assert_eq!(terminal_margins::<P248, 11, 22>(), [131, 105]);
        assert_eq!(terminal_margins::<P324, 14, 28>(), [137, 111]);
        assert_eq!(terminal_margins::<P376, 16, 32>(), [127, 101]);
        assert_eq!(terminal_margins::<P500, 21, 42>(), [149, 123]);
        assert_eq!(terminal_margins::<P664, 27, 54>(), [97, 71]);
    }

    #[test]
    fn terminal_bookkeeping_cannot_hide_a_changed_output_vector() {
        for change_first in [true, false] {
            let mut basis = tie_fixture::<P248, 11, 22>();
            basis.step();
            basis.step();
            check_bit(basis.is_terminal(), true);
            let vector = if change_first {
                &mut basis.u
            } else {
                &mut basis.v
            };
            vector[0] = vector[0].add(&Scalar::one());
            check_bit(super::terminal(&basis.gram), true);
            check_bit(basis.is_terminal(), false);
            let result = basis.finish();
            for value in result.u.iter().chain(&result.v).chain(&result.form) {
                check_invalid(value);
            }
        }
    }

    #[test]
    fn both_half_ties_at_every_set() {
        one_set::<P248, 11, 22>();
        one_set::<P324, 14, 28>();
        one_set::<P376, 16, 32>();
        one_set::<P500, 21, 42>();
        one_set::<P664, 27, 54>();
    }
}
