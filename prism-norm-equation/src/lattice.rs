// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F6: the lattice of dimension 2 of the norm equation, its reduction and
//! a close vector.
//!
//! The lattice is `Λ = {(A, B) : A + x·B ≡ 0 modulo n}` for `n ≥ 1` and
//! `x` in `[0, n)`. Its determinant is `n`, and `(n, 0)`, `(−x, 1)` is a
//! basis of it.

use prism_int::Int;

use crate::error::{euclid_steps, invariant, Cap, Error};

/// A vector `(A, B)`.
pub type Vector2<const N: usize> = [Int<N>; 2];

/// A basis: its two vectors.
pub type Basis2<const N: usize> = [Vector2<N>; 2];

/// `⟨u, v⟩`.
fn dot<const N: usize>(u: &Vector2<N>, v: &Vector2<N>) -> Result<Int<N>, Error> {
    Ok(u[0].mul(&v[0])?.add(&u[1].mul(&v[1])?)?)
}

/// `u[0]·v[1] − u[1]·v[0]`.
fn determinant<const N: usize>(u: &Vector2<N>, v: &Vector2<N>) -> Result<Int<N>, Error> {
    Ok(u[0].mul(&v[1])?.sub(&u[1].mul(&v[0])?)?)
}

/// Whether `vector` is in `Λ`.
fn in_lattice<const N: usize>(n: &Int<N>, x: &Int<N>, vector: &Vector2<N>) -> Result<bool, Error> {
    Ok(vector[0].add(&x.mul(&vector[1])?)?.rem_euclid(n)?.is_zero())
}

/// The contract of both functions: `n ≥ 1` and `x` in `[0, n)`.
fn check_lattice<const N: usize>(n: &Int<N>, x: &Int<N>) -> Result<(), Error> {
    if *n < Int::one() || x.is_negative() || x >= n {
        return Err(Error::Invariant(invariant::LATTICE_CONTRACT));
    }
    Ok(())
}

/// Whether `basis` is a basis of `Λ`: both vectors in it, and the
/// determinant `±n`.
fn is_basis<const N: usize>(n: &Int<N>, x: &Int<N>, basis: &Basis2<N>) -> Result<bool, Error> {
    let size = magnitude(&determinant(&basis[0], &basis[1])?);
    Ok(in_lattice(n, x, &basis[0])? && in_lattice(n, x, &basis[1])? && size == *n)
}

/// `|value|`, which the integer type has no public function for.
fn magnitude<const N: usize>(value: &Int<N>) -> Int<N> {
    if value.is_negative() {
        value.neg()
    } else {
        value.clone()
    }
}

/// A Lagrange-reduced basis `(b₁, b₂)` of `Λ`: `|b₁| ≤ |b₂|` and
/// `2·|⟨b₁, b₂⟩| ≤ |b₁|²`, in the Euclidean norm. Then `b₁` is a shortest
/// non-zero vector of the lattice.
///
/// From `(n, 0)` and `(−x, 1)`, each step puts the shorter vector first
/// and takes from the second the nearest-integer multiple of the first
/// (a tie toward zero), until that multiple is zero. The steps are
/// counted. The postconditions are checked before the basis is returned:
/// both vectors are in `Λ`, the determinant is `±n`, and the two
/// inequalities hold.
///
/// # Errors
///
/// [`Error::Invariant`] if `n` is below one or `x` is outside `[0, n)`,
/// or if a postcondition fails. [`prism_int::IntError::Overflow`] if `n²`
/// does not fit the width. [`Error::Exhausted`] with [`Cap::Euclid`] if
/// the steps ran out, which they do not within two for each bit of the
/// width.
pub fn reduce_lattice<const N: usize>(n: &Int<N>, x: &Int<N>) -> Result<Basis2<N>, Error> {
    reduce_lattice_within(n, x, euclid_steps::<N>())
}

/// [`reduce_lattice`], allowed `steps` steps.
fn reduce_lattice_within<const N: usize>(
    n: &Int<N>,
    x: &Int<N>,
    steps: u32,
) -> Result<Basis2<N>, Error> {
    check_lattice(n, x)?;
    let mut first = [n.clone(), Int::zero()];
    let mut second = [x.neg(), Int::one()];
    let mut taken = 0;
    loop {
        let mut first_norm = dot(&first, &first)?;
        if dot(&second, &second)? < first_norm {
            core::mem::swap(&mut first, &mut second);
            first_norm = dot(&first, &first)?;
        }
        let quotient = dot(&first, &second)?.div_round(&first_norm)?;
        if quotient.is_zero() {
            break;
        }
        if taken == steps {
            return Err(Error::Exhausted(Cap::Euclid));
        }
        second = [
            second[0].sub(&quotient.mul(&first[0])?)?,
            second[1].sub(&quotient.mul(&first[1])?)?,
        ];
        taken += 1;
    }
    let basis = [first, second];
    require_reduced(n, x, &basis)?;
    Ok(basis)
}

/// The postconditions of [`reduce_lattice`], each of which alone refuses:
/// `|b₁| ≤ |b₂|`, `2·|⟨b₁, b₂⟩| ≤ |b₁|²`, and a basis of `Λ`.
fn require_reduced<const N: usize>(n: &Int<N>, x: &Int<N>, basis: &Basis2<N>) -> Result<(), Error> {
    let first_norm = dot(&basis[0], &basis[0])?;
    let reduced = first_norm <= dot(&basis[1], &basis[1])?
        && magnitude(&dot(&basis[0], &basis[1])?).shl(1)? <= first_norm;
    if !(reduced && is_basis(n, x, basis)?) {
        return Err(Error::Invariant(invariant::NOT_REDUCED));
    }
    Ok(())
}

/// A vector of `Λ` close to the target `(target, 0)`: Babai's rounding in
/// `basis`, which is `c₁·b₁ + c₂·b₂` for the coordinates of the target in
/// the basis, each rounded to the nearest integer.
///
/// The difference from the target has both of its basis coordinates at
/// most one half in magnitude. It is a close vector and is not proved
/// the closest. `basis` must be a basis of `Λ`; [`reduce_lattice`]'s is
/// the one to pass, and a basis that is not reduced gives a vector that
/// is in `Λ` and further away.
///
/// # Errors
///
/// [`Error::Invariant`] if `n` is below one, `x` is outside `[0, n)`, or
/// `basis` is not a basis of `Λ`; or if a postcondition fails: the
/// vector is in `Λ`, and each coordinate of the difference is at most
/// one half. [`prism_int::IntError::Overflow`] if a product does not
/// fit.
pub fn close_vector<const N: usize>(
    n: &Int<N>,
    x: &Int<N>,
    basis: &Basis2<N>,
    target: &Int<N>,
) -> Result<Vector2<N>, Error> {
    check_lattice(n, x)?;
    if !is_basis(n, x, basis)? {
        return Err(Error::Invariant(invariant::NOT_A_BASIS));
    }
    let [first, second] = basis;
    let size = determinant(first, second)?;
    // (τ, 0) = c₁·b₁ + c₂·b₂ with c₁ = τ·b₂[1]/det and c₂ = −τ·b₁[1]/det.
    let numerators = [target.mul(&second[1])?, target.mul(&first[1])?.neg()];
    let coefficients = [
        numerators[0].div_round(&size)?,
        numerators[1].div_round(&size)?,
    ];
    let vector = [
        coefficients[0]
            .mul(&first[0])?
            .add(&coefficients[1].mul(&second[0])?)?,
        coefficients[0]
            .mul(&first[1])?
            .add(&coefficients[1].mul(&second[1])?)?,
    ];
    require_close(n, x, &size, &numerators, &coefficients, &vector)?;
    Ok(vector)
}

/// The postconditions of [`close_vector`]: `vector` is in `Λ`, and each
/// coordinate `numerator / size` of the target differs from its rounded
/// `coefficient` by at most one half. A right rounding never fails them.
fn require_close<const N: usize>(
    n: &Int<N>,
    x: &Int<N>,
    size: &Int<N>,
    numerators: &[Int<N>; 2],
    coefficients: &[Int<N>; 2],
    vector: &Vector2<N>,
) -> Result<(), Error> {
    if !in_lattice(n, x, vector)? {
        return Err(Error::Invariant(invariant::NOT_IN_LATTICE));
    }
    for (numerator, coefficient) in numerators.iter().zip(coefficients) {
        let rest = magnitude(&numerator.sub(&coefficient.mul(size)?)?);
        if rest.shl(1)? > magnitude(size) {
            return Err(Error::Invariant(invariant::NOT_CLOSE));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! The cap, through the private function; and the two functions on
    //! random and adversarial inputs, against a search.

    use super::{
        close_vector, dot, reduce_lattice, reduce_lattice_within, require_close, require_reduced,
        Basis2,
    };
    use crate::error::{euclid_steps, invariant, Cap, Error};
    use prism_int::Int;

    fn value(x: &Int<2>) -> i128 {
        let magnitude = i128::from(x.low_bits(64).unwrap());
        if x.is_negative() {
            -magnitude
        } else {
            magnitude
        }
    }

    /// Two neighbours of the Fibonacci sequence need a step for each
    /// term. Every count below the least that answers is the cap's
    /// refusal.
    #[test]
    fn the_cap_counts_steps() {
        let (mut a, mut b) = (1u64, 1u64);
        while b < 1 << 40 {
            (a, b) = (b, a + b);
        }
        let (n, x) = (Int::<2>::from_u64(b), Int::from_u64(a));
        let whole = reduce_lattice(&n, &x).unwrap();
        let mut needed = None;
        for steps in 0..euclid_steps::<2>() {
            match reduce_lattice_within(&n, &x, steps) {
                Ok(basis) => {
                    assert!(basis == whole);
                    needed = Some(steps);
                    break;
                }
                Err(error) => assert_eq!(error, Error::Exhausted(Cap::Euclid), "{steps} steps"),
            }
        }
        assert!(needed.expect("an answer within the cap") > 10);
    }

    /// The reduced basis has the two successive minima, by search, for
    /// every lattice of determinant up to 80, with the edges `x = 0`,
    /// `x = n − 1` and `n = 1` among them. And the close vector is in the
    /// lattice and no further from the target than half of each basis
    /// vector, for targets around two periods.
    #[test]
    fn the_basis_is_the_minima_and_the_vector_is_close() {
        for n in 1i128..=80 {
            for x in 0..n {
                let (big_n, big_x) = (Int::<2>::from_i64(n as i64), Int::from_i64(x as i64));
                let basis: Basis2<2> = reduce_lattice(&big_n, &big_x).unwrap();
                let [first, second] = basis.clone().map(|v| [value(&v[0]), value(&v[1])]);
                let norm = |v: [i128; 2]| v[0] * v[0] + v[1] * v[1];
                let member = |v: [i128; 2]| (v[0] + x * v[1]).rem_euclid(n) == 0;
                let reach = 1 + (norm(second) as f64).sqrt() as i128;
                let mut shortest = i128::MAX;
                let mut independent = i128::MAX;
                for a in -reach..=reach {
                    for b in -reach..=reach {
                        if (a, b) != (0, 0) && member([a, b]) {
                            shortest = shortest.min(norm([a, b]));
                            if a * first[1] != b * first[0] {
                                independent = independent.min(norm([a, b]));
                            }
                        }
                    }
                }
                assert_eq!(
                    (norm(first), norm(second)),
                    (shortest, independent),
                    "n = {n}, x = {x}"
                );
                assert!(value(&dot(&basis[0], &basis[0]).unwrap()) == shortest);
                for target in -n - 1..=n + 1 {
                    let vector =
                        close_vector(&big_n, &big_x, &basis, &Int::from_i64(target as i64))
                            .unwrap();
                    let vector = [value(&vector[0]), value(&vector[1])];
                    assert!(member(vector), "n = {n}, x = {x}, target {target}");
                    // |difference| ≤ (|b₁| + |b₂|)/2, squared and doubled to stay in integers.
                    let difference = norm([vector[0] - target, vector[1]]);
                    assert!(
                        2 * difference <= norm(first) + norm(second),
                        "n = {n}, x = {x}, target {target}"
                    );
                }
            }
        }
    }

    /// Each invariant, by an input outside the contract.
    #[test]
    fn inputs_outside_the_contract_are_invariants() {
        let int = Int::<2>::from_i64;
        let name = |result: Result<_, Error>| match result {
            Err(Error::Invariant(name)) => name,
            Ok(_) => panic!("accepted"),
            Err(other) => panic!("{other:?}"),
        };
        for (n, x) in [(0, 0), (-5, 1), (7, 7), (7, -1)] {
            assert!(name(reduce_lattice(&int(n), &int(x)).map(|_| ())).contains("outside"));
        }
        let basis = |a: i64, b: i64, c: i64, d: i64| [[int(a), int(b)], [int(c), int(d)]];
        let close = |basis: &Basis2<2>| close_vector(&int(7), &int(3), basis, &int(5)).map(|_| ());
        // (1, 1) is not in the lattice: 1 + 3 is not a multiple of 7.
        assert!(name(close(&basis(7, 0, 1, 1))).contains("not a basis"));
        // Both in the lattice, of determinant 14: a sublattice.
        assert!(name(close(&basis(14, 0, -3, 1))).contains("not a basis"));
        // A basis that is not reduced is taken.
        assert!(close(&basis(7, 0, -3, 1)).is_ok());
    }

    /// The check of the close vector, which a right rounding never fails:
    /// a vector outside the lattice, and each coordinate too far alone.
    /// The lattice is that of `n = 7`, `x = 3`; the determinant is 8 in
    /// the second half so that one half of it is exact.
    #[test]
    fn each_postcondition_of_the_close_vector_refuses_alone() {
        let int = Int::<2>::from_i64;
        let check = |size: i64, numerators: [i64; 2], coefficients: [i64; 2], vector: [i64; 2]| {
            require_close(
                &int(7),
                &int(3),
                &int(size),
                &numerators.map(int),
                &coefficients.map(int),
                &vector.map(int),
            )
        };
        assert_eq!(check(7, [0, 0], [0, 0], [1, 2]), Ok(()));
        assert_eq!(
            check(7, [0, 0], [0, 0], [1, 1]),
            Err(Error::Invariant(invariant::NOT_IN_LATTICE))
        );
        let far = Err(Error::Invariant(invariant::NOT_CLOSE));
        // One half exactly is close; one more eighth is not, in either coordinate
        // and under either sign of the determinant.
        for size in [8, -8] {
            let unit = size / 8;
            assert_eq!(check(size, [4, -4], [0, 0], [1, 2]), Ok(()));
            assert_eq!(
                check(size, [12, -12], [unit, -unit], [1, 2]),
                Ok(()),
                "{size}"
            );
            assert_eq!(check(size, [13, -12], [unit, -unit], [1, 2]), far, "{size}");
            assert_eq!(check(size, [5, 0], [0, 0], [1, 2]), far);
            assert_eq!(check(size, [0, -5], [0, 0], [1, 2]), far);
        }
    }

    /// The check of the reduction, which a right reduction never fails:
    /// each of its three conditions refuses alone. The lattice is that of
    /// `n = 7`, `x = 3`, whose reduced basis is `(1, 2)`, `(−3, 1)`.
    #[test]
    fn each_postcondition_of_the_reduction_refuses_alone() {
        let int = Int::<2>::from_i64;
        let basis = |a: i64, b: i64, c: i64, d: i64| [[int(a), int(b)], [int(c), int(d)]];
        let check = |basis: &Basis2<2>| require_reduced(&int(7), &int(3), basis);
        let refused = Err(Error::Invariant(invariant::NOT_REDUCED));
        assert_eq!(check(&basis(1, 2, -3, 1)), Ok(()));
        assert_eq!(check(&basis(1, 2, 3, -1)), Ok(()));
        // A basis, size-reduced, the longer vector first.
        assert_eq!(check(&basis(-3, 1, 1, 2)), refused);
        // A basis in order that is not size-reduced: (−3, 1) + (1, 2) = (−2, 3).
        assert_eq!(check(&basis(1, 2, -2, 3)), refused);
        // Reduced, and no basis: (1, 2) and (−2, 1) are orthogonal and (−2, 1) is
        // not in the lattice.
        assert_eq!(check(&basis(1, 2, -2, 1)), refused);
        // Reduced, both in the lattice, of determinant 14.
        assert_eq!(check(&basis(1, 2, -6, 2)), refused);
    }
}
