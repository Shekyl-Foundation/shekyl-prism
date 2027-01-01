// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The equivalent ideals of `docs/SIGNER_SPEC.md` 3.5: F8, the
//! equivalent ideal of small prime norm, whose code is the private module
//! `candidate` and is named here; and F9, the shortest equivalent ideal
//! (2.4.2 and 3.5.3), which is this file.
//!
//! From the terminal pair `(U, V)` of a left ideal `I` of norm `T`, the
//! ideal `J = I·conj(s)/T` with `s = U/2`. It has the least norm of the
//! class, `n = N4(U)/(4T)`, and the Gaussian pair `(2n, 0, 0, 0)`,
//! `(g, ε)` in numerators, with
//!
//! - `g = (D(V, U) + D(V, JU)·i)/(2T)` and
//! - `ε = det(U, V)/(2T)`, one of `1`, `−1`, `i`, `−i`.
//!
//! No normal form is computed, and that pair is itself terminal, so the
//! next function draws on it with no second reduction (3.5.3).

use prism_ideal::reduce::Reduced;
use prism_int::{Int, SecretInt};

use crate::error::{invariant, Error};
use crate::width;

pub use crate::candidate::{
    small_prime_equivalent, Equivalent, Refusal, BOX_CANDIDATES, BOX_RADIUS, GAUSS_STEPS,
};

/// The shortest ideal `J` equivalent to an input ideal: its norm `n` and
/// the second vector `(g, ε)` of its Gaussian pair. The first vector is
/// `(2n, 0, 0, 0)`.
///
/// **A secret.** In signing it is a function of the key and of the
/// response. The type has no `Debug` and no `Display`, compares with
/// nothing, and its integers are wiped when it is dropped.
///
/// The type is named as the two examples after this one name it, so
/// that they fail for the reason they give and for no other:
///
/// ```
/// fn named<T>() {}
/// named::<prism_norm_equation::equivalent::Shortest<4>>();
/// ```
///
/// ```compile_fail
/// fn prints<T: core::fmt::Debug>() {}
/// prints::<prism_norm_equation::equivalent::Shortest<4>>();
/// ```
///
/// ```compile_fail
/// fn compares<T: PartialEq>() {}
/// compares::<prism_norm_equation::equivalent::Shortest<4>>();
/// ```
pub struct Shortest<const G: usize> {
    norm: Int<G>,
    generator: [Int<G>; 2],
    unit: [Int<G>; 2],
}

impl<const G: usize> Shortest<G> {
    /// `n`, the norm of `J`: the least norm in the class of the input
    /// ideal. At least 1 and at most `⌊√(p/2)⌋`. It can be even.
    #[must_use]
    pub fn norm(&self) -> &Int<G> {
        &self.norm
    }

    /// `g`, as its real and imaginary components.
    #[must_use]
    pub fn generator(&self) -> &[Int<G>; 2] {
        &self.generator
    }

    /// `ε`, as its real and imaginary components: one is `1` or `−1` and
    /// the other is zero.
    #[must_use]
    pub fn unit(&self) -> &[Int<G>; 2] {
        &self.unit
    }
}

/// The shortest ideal equivalent to the ideal of norm `norm` whose
/// terminal pair and form are `reduced`, for the field prime `prime`.
///
/// `reduced` is what Stage 2's reducer returned for that ideal and
/// `norm` the norm it was given. The thirteen integers leave the secret
/// type here, through one counted exit (X2 of 3.9, a row of the table of
/// 2.1.3), and are widened to the general width `G`.
///
/// Every division is exact or the call is an error, the form is held to
/// the pair (`F00 = n`, `F22 = N4(V)/(4T)`, `F20 + F21·i = g`), `n` is
/// held to `n² ≤ ⌊p/2⌋`, and the pair is held to the terminal state of
/// 2.3 on its form: `n ≤ F22`, and `F20` and `F21` in `[−n, n)`. So the
/// output's pair `(2n, 0, 0, 0)`, `(g, ε)` is terminal on every call
/// that returns, and no caller reduces it again.
///
/// The bound is not an independent condition. With the determinant a
/// unit times `2T`, the form satisfies `4·n·F22 − (F20² + F21²) = p`,
/// so a terminal pair has `p ≥ 4n² − 2n²` and is within the bound. It
/// is kept as a cross-check, and tested before the terminal state so
/// that its refusal can still be reached.
///
/// These do not prove the pair spans an ideal: that is Stage 2's
/// construction, which marks what fails its own checks.
///
/// # Errors
///
/// [`Error::Invariant`] if a value is marked, which is Stage 2 saying
/// its own checks failed, or if one of the identities above fails. No
/// retry: the caller's input was wrong. [`prism_int::IntError::Overflow`]
/// if a value does not fit `G` limbs.
pub fn shortest_equivalent<const W: usize, const G: usize>(
    prime: &Int<G>,
    norm: &SecretInt<W>,
    reduced: &Reduced<W>,
) -> Result<Shortest<G>, Error> {
    let norm = leave(norm)?;
    let u = leave_each(&reduced.u)?;
    let v = leave_each(&reduced.v)?;
    let form = leave_each(&reduced.form)?;
    from_pair(prime, &norm, &u, &v, &form)
}

/// X2: one integer of Stage 2's out of the secret type, at the general
/// width. A marked value is an error.
pub(crate) fn leave<const W: usize, const G: usize>(value: &SecretInt<W>) -> Result<Int<G>, Error> {
    let public = value
        .declassify()
        .map_err(|_| Error::Invariant(invariant::SHORTEST_MARKED))?;
    width::resize(&public)
}

pub(crate) fn leave_each<const W: usize, const G: usize>(
    values: &[SecretInt<W>; 4],
) -> Result<[Int<G>; 4], Error> {
    let [a, b, c, d] = values;
    Ok([leave(a)?, leave(b)?, leave(c)?, leave(d)?])
}

/// `D(X, Y) = x₀·y₀ + x₁·y₁ + p·(x₂·y₂ + x₃·y₃)`, the form whose value
/// on `(X, X)` is `N4(X)`.
pub(crate) fn inner<const G: usize>(
    prime: &Int<G>,
    x: &[Int<G>; 4],
    y: &[Int<G>; 4],
) -> Result<Int<G>, Error> {
    let low = x[0].mul(&y[0])?.add(&x[1].mul(&y[1])?)?;
    let high = x[2].mul(&y[2])?.add(&x[3].mul(&y[3])?)?;
    Ok(low.add(&prime.mul(&high)?)?)
}

/// `value / divisor`, exact, or the named invariant.
pub(crate) fn exact<const G: usize>(
    value: &Int<G>,
    divisor: &Int<G>,
    name: &'static str,
) -> Result<Int<G>, Error> {
    value.div_exact(divisor).map_err(|_| Error::Invariant(name))
}

/// `JX`: a vector of numerators multiplied on the left by `i`.
pub(crate) fn turned<const G: usize>(x: &[Int<G>; 4]) -> [Int<G>; 4] {
    let [a, b, c, d] = x;
    [b.neg(), a.clone(), d.neg(), c.clone()]
}

/// Coordinates are stored doubled: `(a, b, c, d)` is
/// `(a + b·i + c·j + d·k)/2` (2.2.1).
pub(crate) const NUMERATOR_DENOMINATOR: u64 = 2;

/// `N4(x) = a² + b² + p·(c² + d²)` is this many times the reduced norm.
pub(crate) const N4_FACTOR: u64 = 4;

/// The conjugate: the sign of each imaginary numerator changes.
pub(crate) fn conjugate<const G: usize>(x: &[Int<G>; 4]) -> [Int<G>; 4] {
    let [a, b, c, d] = x;
    [a.clone(), b.neg(), c.neg(), d.neg()]
}

/// Each numerator times `factor`.
///
/// # Errors
///
/// [`Error::Int`] if a product does not fit.
pub(crate) fn scaled<const G: usize>(
    x: &[Int<G>; 4],
    factor: &Int<G>,
) -> Result<[Int<G>; 4], Error> {
    Ok([
        x[0].mul(factor)?,
        x[1].mul(factor)?,
        x[2].mul(factor)?,
        x[3].mul(factor)?,
    ])
}

/// The sum of two elements given by numerators.
///
/// # Errors
///
/// [`Error::Int`] if a sum does not fit.
pub(crate) fn sum<const G: usize>(x: &[Int<G>; 4], y: &[Int<G>; 4]) -> Result<[Int<G>; 4], Error> {
    Ok([
        x[0].add(&y[0])?,
        x[1].add(&y[1])?,
        x[2].add(&y[2])?,
        x[3].add(&y[3])?,
    ])
}

/// The difference of two elements given by numerators.
///
/// # Errors
///
/// [`Error::Int`] if a difference does not fit.
pub(crate) fn subtract<const G: usize>(
    x: &[Int<G>; 4],
    y: &[Int<G>; 4],
) -> Result<[Int<G>; 4], Error> {
    Ok([
        x[0].sub(&y[0])?,
        x[1].sub(&y[1])?,
        x[2].sub(&y[2])?,
        x[3].sub(&y[3])?,
    ])
}

/// Each numerator divided exactly, or the named invariant.
///
/// # Errors
///
/// [`Error::Invariant`] with `name` if a component is not a multiple of
/// `divisor`. [`Error::Int`] if a quotient does not fit.
pub(crate) fn divided<const G: usize>(
    x: &[Int<G>; 4],
    divisor: &Int<G>,
    name: &'static str,
) -> Result<[Int<G>; 4], Error> {
    Ok([
        exact(&x[0], divisor, name)?,
        exact(&x[1], divisor, name)?,
        exact(&x[2], divisor, name)?,
        exact(&x[3], divisor, name)?,
    ])
}

/// `det(X, Y) = x₁·y₂ − y₁·x₂` with `X = x₁ + x₂·j`, as its two
/// components. `x₁ = a + b·i` and `x₂ = c + d·i`, and `Y` likewise.
///
/// # Errors
///
/// [`Error::Int`] if a product or a sum does not fit.
pub(crate) fn determinant<const G: usize>(
    x: &[Int<G>; 4],
    y: &[Int<G>; 4],
) -> Result<[Int<G>; 2], Error> {
    let [a, b, c, d] = x;
    let [e, f, g, h] = y;
    Ok([
        a.mul(g)?
            .sub(&b.mul(h)?)?
            .sub(&e.mul(c)?)?
            .add(&f.mul(d)?)?,
        a.mul(h)?
            .add(&b.mul(g)?)?
            .sub(&e.mul(d)?)?
            .sub(&f.mul(c)?)?,
    ])
}

/// The numerators of the product of two elements given by numerators.
///
/// The product of the numerators is [`NUMERATOR_DENOMINATOR`] times the
/// numerators of the product, so each component is halved. A component
/// that is odd means the operands were not both in `O0`.
///
/// # Errors
///
/// [`Error::Invariant`] with [`invariant::EQUATION_PRODUCT`] if a halving
/// is not exact. [`Error::Int`] if a product does not fit.
pub(crate) fn multiply<const G: usize>(
    prime: &Int<G>,
    left: &[Int<G>; 4],
    right: &[Int<G>; 4],
) -> Result<[Int<G>; 4], Error> {
    let [a, b, c, d] = left;
    let [e, f, g, h] = right;
    let product = [
        a.mul(e)?
            .sub(&b.mul(f)?)?
            .sub(&prime.mul(&c.mul(g)?.add(&d.mul(h)?)?)?)?,
        a.mul(f)?
            .add(&b.mul(e)?)?
            .add(&prime.mul(&c.mul(h)?.sub(&d.mul(g)?)?)?)?,
        a.mul(g)?
            .add(&c.mul(e)?)?
            .sub(&b.mul(h)?)?
            .add(&d.mul(f)?)?,
        a.mul(h)?
            .add(&d.mul(e)?)?
            .add(&b.mul(g)?)?
            .sub(&c.mul(f)?)?,
    ];
    divided(
        &product,
        &Int::from_u64(NUMERATOR_DENOMINATOR),
        invariant::EQUATION_PRODUCT,
    )
}

/// `N4(x) / (N4_FACTOR · n)`: the reduced norm of an element of an ideal
/// of norm `n`, over `n`.
///
/// The factor is a shift by two because [`N4_FACTOR`] is four. The shift
/// is the operation the width bound was derived for.
///
/// # Errors
///
/// [`Error::Invariant`] with [`invariant::EQUATION_DEGREE`] if `N4(x)` is
/// not a multiple of `4n`. [`Error::Int`] if a product does not fit.
pub(crate) fn norm_four<const G: usize>(
    prime: &Int<G>,
    x: &[Int<G>; 4],
    n: &Int<G>,
) -> Result<Int<G>, Error> {
    const _: () = assert!(N4_FACTOR == 4);
    exact(&inner(prime, x, x)?, &n.shl(2)?, invariant::EQUATION_DEGREE)
}

/// Whether a Gaussian integer is `1`, `−1`, `i` or `−i`.
pub(crate) fn is_unit<const G: usize>(value: &[Int<G>; 2]) -> bool {
    let one = Int::one();
    match (value[0].is_zero(), value[1].is_zero()) {
        (false, true) => value[0] == one || value[0] == one.neg(),
        (true, false) => value[1] == one || value[1] == one.neg(),
        _ => false,
    }
}

/// The two quotients the statement of 2.4.2 takes from a Gaussian pair
/// `(U, V)` of an ideal of norm `T`, with `twice = 2T`:
/// `g = (D(V, U) + D(V, JU)·i)/(2T)` and `ε = det(U, V)/(2T)`.
///
/// The statement holds for any pair of the ideal, reduced or not, and
/// nothing here asks more. F9 and F8 each test their input pair for the
/// terminal state ([`is_terminal`]); F8 also applies this to the pair of
/// each candidate, which is not reduced and is not tested for it.
///
/// # Errors
///
/// [`Error::Invariant`] with `hermitian` if a component of the Hermitian
/// product is not a multiple of `2T`, and with `unit` if a component of
/// the determinant is not, or the quotient is not a unit.
pub(crate) fn generator_and_unit<const G: usize>(
    prime: &Int<G>,
    twice: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    hermitian: &'static str,
    unit: &'static str,
) -> Result<([Int<G>; 2], [Int<G>; 2]), Error> {
    let generator = [
        exact(&inner(prime, v, u)?, twice, hermitian)?,
        exact(&inner(prime, v, &turned(u))?, twice, hermitian)?,
    ];
    let [real, imaginary] = determinant(u, v)?;
    let quotient = [exact(&real, twice, unit)?, exact(&imaginary, twice, unit)?];
    if !is_unit(&quotient) {
        let name = unit;
        return Err(Error::Invariant(name));
    }
    Ok((generator, quotient))
}

/// **Public.** The names of the refusals of [`pair_form`]. F9 and F8
/// each have their own.
pub(crate) struct FormNames {
    /// The norm does not divide the first diagonal.
    pub(crate) first: &'static str,
    /// The norm does not divide the second diagonal.
    pub(crate) second: &'static str,
    /// The norm does not divide the Hermitian product.
    pub(crate) hermitian: &'static str,
    /// The determinant over the norm is not a unit.
    pub(crate) unit: &'static str,
    /// The form given is not the one computed.
    pub(crate) form: &'static str,
}

/// **A secret.** The form of a pair, computed from the pair, and the
/// unit `ε`. It is not printed and not compared whole; its integers are
/// wiped when it is dropped, as every integer of the crate is.
pub(crate) struct PairForm<const G: usize> {
    /// `F00 = N4(U)/(4T)`.
    pub(crate) first: Int<G>,
    /// `F22 = N4(V)/(4T)`.
    pub(crate) second: Int<G>,
    /// `F20 + F21·i`, the Hermitian quotient `g`.
    pub(crate) generator: [Int<G>; 2],
    /// `ε = det(U, V)/(2T)`.
    pub(crate) unit: [Int<G>; 2],
}

/// The form of the pair `(U, V)` of an ideal of the positive norm
/// `norm`, computed from the pair, and held equal to `form`, which is
/// `F00, F22, F20, F21`. F9 and F8 both test their input with this.
///
/// # Errors
///
/// [`Error::Invariant`] by the name in `names` if a division is not
/// exact, the determinant's quotient is no unit, or an entry of `form`
/// is not the entry computed.
pub(crate) fn pair_form<const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    form: &[Int<G>; 4],
    names: &FormNames,
) -> Result<PairForm<G>, Error> {
    let twice = norm.shl(1)?;
    let four = norm.shl(2)?;
    let first = exact(&inner(prime, u, u)?, &four, names.first)?;
    let second = exact(&inner(prime, v, v)?, &four, names.second)?;
    let (generator, unit) = generator_and_unit(prime, &twice, u, v, names.hermitian, names.unit)?;
    if form[0] != first || form[1] != second || form[2] != generator[0] || form[3] != generator[1] {
        return Err(Error::Invariant(names.form));
    }
    Ok(PairForm {
        first,
        second,
        generator,
        unit,
    })
}

/// The terminal state of 2.3 on a form: ordered, and both entries of
/// `g` in `[−F00, F00)`. `J`'s pair is terminal exactly when this one is.
pub(crate) fn is_terminal<const G: usize>(found: &PairForm<G>) -> bool {
    let below = found.first.neg();
    let within = |entry: &Int<G>| *entry >= below && *entry < found.first;
    found.first <= found.second && within(&found.generator[0]) && within(&found.generator[1])
}

const NAMES: FormNames = FormNames {
    first: invariant::SHORTEST_NORM,
    second: invariant::SHORTEST_SECOND,
    hermitian: invariant::SHORTEST_HERMITIAN,
    unit: invariant::SHORTEST_UNIT,
    form: invariant::SHORTEST_FORM,
};

/// F9 on public integers.
pub(crate) fn from_pair<const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    form: &[Int<G>; 4],
) -> Result<Shortest<G>, Error> {
    if norm.is_negative() || norm.is_zero() {
        return Err(Error::Invariant(invariant::SHORTEST_NORM));
    }
    let found = pair_form(prime, norm, u, v, form, &NAMES)?;
    // n ≤ ⌊√(p/2)⌋ is n² ≤ ⌊p/2⌋ (3.5.3). The terminal test below
    // implies it; it is a cross-check, and first so that it is reached.
    if found.first.mul(&found.first)? > prime.shr(1) {
        return Err(Error::Invariant(invariant::SHORTEST_BOUND));
    }
    if !is_terminal(&found) {
        return Err(Error::Invariant(invariant::SHORTEST_TERMINAL));
    }
    Ok(Shortest {
        norm: found.first,
        generator: found.generator,
        unit: found.unit,
    })
}

#[cfg(test)]
mod tests {
    //! Each refusal by its name, on public integers at toy sizes.
    //! `tests/shortest.rs` has the values, against the oracle.

    use super::from_pair;
    use crate::error::{invariant, Error};
    use prism_int::Int;

    type Vector = [i64; 4];

    /// F9 at `p = 7`: see [`run_at`].
    fn run(norm: i64, u: Vector, v: Vector, moved: Vector) -> Result<(i64, Vector), Error> {
        run_at(7, norm, u, v, moved)
    }

    /// F9 on a pair given whole, with the form it would have if every
    /// division were exact (floored where it is not), then moved by
    /// `moved`. Returns `n`, then `g` and `ε`.
    fn run_at(
        prime: i64,
        norm: i64,
        u: Vector,
        v: Vector,
        moved: Vector,
    ) -> Result<(i64, Vector), Error> {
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
        let found = from_pair(
            &Int::from_i64(prime),
            &Int::from_i64(norm),
            &int(u),
            &int(v),
            &int(form),
        )?;
        let small = |value: &Int<2>| {
            let magnitude = i64::try_from(value.low_bits(62).unwrap()).unwrap();
            if value.is_negative() {
                -magnitude
            } else {
                magnitude
            }
        };
        let [g0, g1] = found.generator();
        let [e0, e1] = found.unit();
        Ok((
            small(found.norm()),
            [small(g0), small(g1), small(e0), small(e1)],
        ))
    }

    fn refused(name: &'static str) -> Result<(i64, Vector), Error> {
        Err(Error::Invariant(name))
    }

    const SAME: Vector = [0; 4];

    /// The order itself at `p = 7`: norm 1, the pair `2`, `−i + j`. With
    /// `n = 1` an entry of `g` is −1 or 0, so of the four turns of the
    /// second vector two are terminal. `tests/shortest.rs` has every unit.
    #[test]
    fn the_order_is_its_own_shortest_ideal() {
        assert!(run(1, [2, 0, 0, 0], [0, -1, 1, 0], SAME) == Ok((1, [0, -1, 1, 0])));
        assert!(run(1, [2, 0, 0, 0], [-1, 0, 0, -1], SAME) == Ok((1, [-1, 0, 0, -1])));
        let terminal = refused(invariant::SHORTEST_TERMINAL);
        assert!(run(1, [2, 0, 0, 0], [1, 0, 0, 1], SAME) == terminal);
        assert!(run(1, [2, 0, 0, 0], [0, 1, -1, 0], SAME) == terminal);
        // A pair of the order with every identity true and g = (2, 1).
        assert!(run(1, [-2, 0, 0, 0], [-2, -1, -1, 0], SAME) == terminal);
    }

    /// The terminal state, each comparison alone and at its edge. Every
    /// identity holds on each pair and `n` is within its bound. The
    /// pairs are the oracle's (`not_terminal_lines`).
    #[test]
    fn a_pair_that_is_not_terminal_is_refused() {
        let terminal = refused(invariant::SHORTEST_TERMINAL);
        // p = 3, norm 3: F22 = n = 1 and F21 = −n, terminal.
        assert!(run_at(3, 3, [0, 3, 1, 0], [3, 0, 0, 1], SAME) == Ok((1, [0, -1, -1, 0])));
        // V moved by JU: F21 = n. By −U: F20 = −n − 1.
        assert!(run_at(3, 3, [0, 3, 1, 0], [0, 0, 0, 2], SAME) == terminal);
        assert!(run_at(3, 3, [0, 3, 1, 0], [3, -3, -1, 1], SAME) == terminal);
        // p = 11, norm 3: F22 = n = 2 and F20 = −n, terminal.
        assert!(run_at(11, 3, [2, 3, 1, 0], [1, -1, -1, 1], SAME) == Ok((2, [-2, 1, -1, 0])));
        // V moved by U: F20 = n. By −JU: F21 = −n − 1.
        assert!(run_at(11, 3, [2, 3, 1, 0], [3, 2, 0, 1], SAME) == terminal);
        assert!(run_at(11, 3, [2, 3, 1, 0], [4, -3, -1, 0], SAME) == terminal);
        // p = 19, norm 3, a terminal pair exchanged: n = 3 is at its
        // bound, ⌊19/2⌋ = 9, and F22 = 2 = n − 1.
        assert!(run_at(19, 3, [4, -1, -1, 0], [2, 1, 1, 0], SAME) == terminal);
    }

    /// Each identity, failed alone, by its name. The cases are the first
    /// a search of small pairs finds for each, in the order the function
    /// tests them.
    #[test]
    fn each_identity_has_its_refusal() {
        let all = [-3, -3, -3, -3];
        assert!(
            run(1, [-3, -3, -3, -2], [-2, -2, -2, -2], SAME) == refused(invariant::SHORTEST_NORM)
        );
        assert!(run(1, all, [-2, -2, -2, -1], SAME) == refused(invariant::SHORTEST_SECOND));
        assert!(
            run(1, [-3, -2, -3, -2], [-2, -1, -1, -2], SAME)
                == refused(invariant::SHORTEST_HERMITIAN)
        );
        // The second Hermitian component alone: D(V, U) = 16 and
        // D(V, JU) = 9 at norm 1.
        assert!(run(1, [1, 1, 1, 1], [8, 1, 1, 0], SAME).is_err());
        assert!(
            run(5, [-3, -1, -3, -1], [-2, 1, -1, -2], SAME) == refused(invariant::SHORTEST_UNIT)
        );
        // The determinant divides and is no unit: zero, for a pair that
        // is dependent.
        assert!(run(1, all, [-2, -2, -2, -2], SAME) == refused(invariant::SHORTEST_UNIT));
        assert!(
            run(1, [-3, -3, -3, -1], [-1, 0, -1, 0], SAME) == refused(invariant::SHORTEST_BOUND)
        );
    }

    /// The determinant's quotient with two components, and with one that
    /// is not 1: `1 + i` and `2` are no units.
    #[test]
    fn a_quotient_that_is_no_unit_is_refused() {
        let unit = refused(invariant::SHORTEST_UNIT);
        // U = 2, V = (1 + i)·(i + j): det = 2·(1 + i).
        assert!(run(1, [2, 0, 0, 0], [-1, 1, 1, 1], SAME) == unit);
        // U = 2, V = 2·(i + j): det = 4.
        assert!(run(1, [2, 0, 0, 0], [0, 2, 2, 0], SAME) == unit);
        // U = 2, V = 2·i·(i + j): det = 4·i.
        assert!(run(1, [2, 0, 0, 0], [-2, 0, 0, 2], SAME) == unit);
    }

    /// The form is the pair's, entry by entry.
    #[test]
    fn a_form_that_is_not_the_pairs_is_refused() {
        for index in 0..4 {
            for step in [-1, 1] {
                let mut moved = SAME;
                moved[index] = step;
                assert!(
                    run(1, [2, 0, 0, 0], [0, 1, 1, 0], moved) == refused(invariant::SHORTEST_FORM),
                    "{index}, {step}"
                );
            }
        }
    }

    /// A norm that is not positive.
    #[test]
    fn a_norm_that_is_not_positive_is_refused() {
        let norm = refused(invariant::SHORTEST_NORM);
        assert!(run(-1, [2, 0, 0, 0], [0, 1, 1, 0], SAME) == norm);
        let int = |values: Vector| values.map(Int::<2>::from_i64);
        let zero = from_pair(
            &Int::from_i64(7),
            &Int::zero(),
            &int([2, 0, 0, 0]),
            &int([0, 1, 1, 0]),
            &int([1, 2, 0, 1]),
        );
        assert!(zero.err() == Some(Error::Invariant(invariant::SHORTEST_NORM)));
    }

    /// `n` at its bound and above it. The pairs are the oracle's: a
    /// terminal pair, and a terminal pair exchanged, which is a pair of
    /// the same ideal with a larger first vector.
    #[test]
    fn the_bound_is_held_at_its_edge() {
        // p = 3: ⌊3/2⌋ = 1 = n², at the bound.
        assert!(run_at(3, 1, [2, 0, 0, 0], [0, -1, 1, 0], SAME) == Ok((1, [0, -1, 1, 0])));
        // p = 7, exchanged: n = 2 and ⌊7/2⌋ = 3 < 4.
        let bound = refused(invariant::SHORTEST_BOUND);
        assert!(run_at(7, 1, [0, -1, 1, 0], [2, 0, 0, 0], SAME) == bound);
        // p = 19, norm 1, exchanged: n = 5 and 25 > 9.
        assert!(run_at(19, 1, [0, -1, 1, 0], [2, 0, 0, 0], SAME) == bound);
    }

    /// X2. A marked value in any of the thirteen places is an error, by
    /// its name, and the same input with none marked is taken. A value
    /// that does not fit the general width is the integer layer's error.
    /// The largest input the widths table of 3.7 allows, at each set:
    /// the prime `2^L − 1` and the principal ideal of a Gaussian integer
    /// `α` of norm `T` with `b(T)` at the table's figure, whose terminal
    /// pair is the order's times `α`. Its `n` is 1, so its `N4(V)` is
    /// `T·(p + 1)`, one bit below the bound `2pT` of the table's row.
    /// `scripts/ideal_widths.py` reads the lines below against the table.
    ///
    /// One bit above the general width is refused: a form of `64·G + 1`
    /// bits is `Overflow`.
    #[test]
    fn the_largest_pair_is_taken_and_one_bit_more_is_refused() {
        use super::{inner, shortest_equivalent};
        use crate::width::to_secret;
        use prism_ideal::reduce::Reduced;
        use prism_int::{IntError, SecretInt};

        fn at<const G: usize, const W: usize>(prime_bits: u32, norm_bits: u32) {
            let one = Int::<G>::one();
            let zero = Int::<G>::zero();
            let prime = one.shl(prime_bits).unwrap().sub(&one).unwrap();
            // α = t for an odd length of T = t², α = t·(1 + i) for an
            // even length of T = 2t².
            let odd = norm_bits % 2 == 1;
            let t = one.shl((norm_bits - if odd { 1 } else { 2 }) / 2).unwrap();
            let twice = t.shl(1).unwrap();
            let minus = zero.sub(&t).unwrap();
            let square = t.mul(&t).unwrap();
            let (norm, u, v) = if odd {
                (
                    square,
                    [twice, zero.clone(), zero.clone(), zero.clone()],
                    [zero.clone(), minus.clone(), t.clone(), zero.clone()],
                )
            } else {
                (
                    square.shl(1).unwrap(),
                    [twice.clone(), twice, zero.clone(), zero.clone()],
                    [t.clone(), minus.clone(), t.clone(), minus],
                )
            };
            assert!(norm.bit_length() == norm_bits);
            let second = prime.add(&one).unwrap().shr(2);
            let form = [one.clone(), second, zero.clone(), one.neg()];
            // The longest value F9 forms is N4(V), within a bit of 2pT.
            assert!(inner(&prime, &v, &v).unwrap().bit_length() == norm_bits + prime_bits);
            let secret = |values: &[Int<G>; 4]| -> [SecretInt<W>; 4] {
                core::array::from_fn(|at| to_secret(&values[at]).unwrap())
            };
            let reduced = Reduced {
                u: secret(&u),
                v: secret(&v),
                form: secret(&form),
            };
            let found = shortest_equivalent::<W, G>(&prime, &to_secret(&norm).unwrap(), &reduced);
            assert!(found.is_ok_and(|ideal| *ideal.norm() == one));
            // A term of 64·G + 1 bits does not fit.
            let bits = u32::try_from(64 * G).unwrap();
            let half = one.shl(bits / 2).unwrap();
            let wide = [half.clone(), zero.clone(), zero.clone(), zero.clone()];
            assert!(inner(&prime, &wide, &wide).err() == Some(Error::Int(IntError::Overflow)));
            let full = [
                one.shl(bits / 2 - 1).unwrap(),
                zero.clone(),
                zero.clone(),
                zero,
            ];
            assert!(inner(&prime, &full, &wide).is_ok_and(|value| value.bit_length() == bits));
        }
        at::<26, 11>(251, 649);
        at::<33, 14>(326, 838);
        at::<38, 16>(383, 971);
        at::<49, 21>(505, 1280);
        at::<65, 27>(669, 1690);
    }

    #[test]
    fn a_marked_value_is_an_error_in_each_place() {
        use super::shortest_equivalent;
        use prism_ideal::reduce::Reduced;
        use prism_int::{IntError, SecretInt};

        let secret = |values: Vector| values.map(SecretInt::<1>::from_i64);
        let clean = || {
            (
                SecretInt::<1>::one(),
                Reduced {
                    u: secret([2, 0, 0, 0]),
                    v: secret([0, -1, 1, 0]),
                    form: secret([1, 2, 0, -1]),
                },
            )
        };
        let prime = Int::<2>::from_i64(7);
        let (norm, reduced) = clean();
        let found = shortest_equivalent(&prime, &norm, &reduced);
        assert!(found.is_ok_and(|ideal| *ideal.norm() == Int::one()));
        let set = SecretInt::<1>::zero().ct_eq(&SecretInt::zero());
        for place in 0..13 {
            let (mut norm, mut reduced) = clean();
            let value = match place {
                0 => &mut norm,
                1..=4 => &mut reduced.u[place - 1],
                5..=8 => &mut reduced.v[place - 5],
                _ => &mut reduced.form[place - 9],
            };
            value.mark_if(&set);
            assert!(
                shortest_equivalent(&prime, &norm, &reduced).err()
                    == Some(Error::Invariant(invariant::SHORTEST_MARKED)),
                "{place}"
            );
        }
        // Two limbs into one: 2^64 does not fit.
        let wide = SecretInt::<2>::one().shl(64);
        let reduced = Reduced {
            u: [wide.clone(), wide.clone(), wide.clone(), wide.clone()],
            v: [wide.clone(), wide.clone(), wide.clone(), wide.clone()],
            form: [wide.clone(), wide.clone(), wide.clone(), wide.clone()],
        };
        assert!(
            shortest_equivalent(&Int::<1>::from_i64(7), &SecretInt::one(), &reduced).err()
                == Some(Error::Int(IntError::Overflow))
        );
    }
}
