// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F2: a square root modulo an odd prime.

use prism_int::{Int, IntError};

use crate::error::{invariant, Cap, Error};

/// The candidates F2 tries for a non-residue, 2 to 1,024: the cap
/// `nonresidue`.
///
/// The search runs only for a modulus that is 1 modulo 8. The primes of
/// that class modulo which every candidate is a residue have density
/// `2⁻¹⁷¹` among them (`docs/SIGNER_SPEC.md` 3.2). That is a density and
/// not a bound: no bound is proved, and reaching the cap is an error.
pub const NONRESIDUE_CANDIDATES: u32 = 1023;

/// The first candidate for a non-residue.
const FIRST_CANDIDATE: u32 = 2;

/// The least modulus F2 takes: the least odd prime.
const LEAST_MODULUS: u64 = 3;

/// A square root of `a` modulo the odd prime `modulus`, in
/// `[0, modulus)`, or `None` when `a` is a non-residue. The root of a
/// multiple of the modulus is zero.
///
/// `a` may be any integer: it is reduced first.
///
/// Which of the two roots is returned is a convention, the reference's
/// (`docs/SIGNER_SPEC.md` 2.1.4), fixed so that values compare:
///
/// - `modulus ≡ 3` modulo 4: `a^((ℓ+1)/4)`;
/// - `modulus ≡ 5` modulo 8: `a^((ℓ+3)/8)` when `a^((ℓ−1)/4)` is 1, and
///   `2a·(4a)^((ℓ−5)/8)` otherwise;
/// - `modulus ≡ 1` modulo 8: write `ℓ − 1 = Q·2^S`, let `z` be the least
///   non-residue from 2 and `c = z^Q`. The root is `a^((Q+1)/2)·c^k` for
///   the one `k` in `[0, 2^(S−1))` with `c^(2k)·a^Q = 1`
///   (Tonelli–Shanks).
///
/// The modulus is not assumed prime. The Jacobi symbol decides `None`
/// before any power is taken, and the root is squared and compared before
/// it is returned, so a composite modulus gives an error, `None`, or a
/// true root, and never a wrong one.
///
/// # Errors
///
/// [`IntError::Modulus`] if `modulus` is even, below three, or longer
/// than half the width, so that a product of two residues would not fit.
/// [`Error::Exhausted`] with [`Cap::Nonresidue`] if no candidate of
/// [`NONRESIDUE_CANDIDATES`] is a non-residue. [`Error::Invariant`] if
/// the modulus is seen to be composite: an operand that shares a factor
/// with it, or a root that does not square to `a`.
pub fn sqrt_mod<const N: usize>(a: &Int<N>, modulus: &Int<N>) -> Result<Option<Int<N>>, Error> {
    sqrt_mod_within(a, modulus, NONRESIDUE_CANDIDATES)
}

/// [`sqrt_mod`], allowed `candidates` candidates for a non-residue.
fn sqrt_mod_within<const N: usize>(
    a: &Int<N>,
    modulus: &Int<N>,
    candidates: u32,
) -> Result<Option<Int<N>>, Error> {
    if *modulus < Int::from_u64(LEAST_MODULUS)
        || !modulus.is_odd()
        || modulus.bit_length() > Int::<N>::BITS / 2
    {
        return Err(Error::Int(IntError::Modulus));
    }
    let a = a.rem_euclid(modulus)?;
    if a.is_zero() {
        return Ok(Some(a));
    }
    match a.jacobi(modulus)? {
        -1 => return Ok(None),
        0 => return Err(Error::Invariant(invariant::SQRT_SHARED_OPERAND)),
        _ => {}
    }
    let one = Int::one();
    let root = match modulus.low_bits(3)? {
        3 | 7 => a.pow_mod(&modulus.add(&one)?.shr(2), modulus)?,
        5 => {
            // (modulus − 1)/4, which for a modulus that is 1 modulo 4 is
            // the modulus less its two low bits.
            if a.pow_mod(&modulus.shr(2), modulus)? == one {
                a.pow_mod(&modulus.add(&Int::from_u64(3))?.shr(3), modulus)?
            } else {
                let power = a
                    .shl(2)?
                    .pow_mod(&modulus.sub(&Int::from_u64(5))?.shr(3), modulus)?;
                a.shl(1)?.mul_mod(&power, modulus)?
            }
        }
        _ => tonelli_shanks(&a, modulus, candidates)?,
    };
    if root.mul_mod(&root, modulus)? != a {
        return Err(Error::Invariant(invariant::SQRT_WRONG_ROOT));
    }
    Ok(Some(root))
}

/// The least candidate `z` with `(z / modulus) = −1`.
fn least_nonresidue<const N: usize>(modulus: &Int<N>, candidates: u32) -> Result<Int<N>, Error> {
    for offset in 0..candidates {
        let candidate = Int::from_u64(u64::from(FIRST_CANDIDATE) + u64::from(offset));
        match candidate.jacobi(modulus)? {
            -1 => return Ok(candidate),
            // The candidate shares a factor with the modulus. A prime
            // modulus that is 1 modulo 8 has a non-residue below itself,
            // so the search returns before it reaches a multiple of it.
            0 => return Err(Error::Invariant(invariant::SQRT_SHARED_CANDIDATE)),
            _ => {}
        }
    }
    Err(Error::Exhausted(Cap::Nonresidue))
}

/// The branch for a modulus that is 1 modulo 8, for a residue `a` in
/// `[1, modulus)`.
///
/// Every loop is counted by `S`, the number of factors of two in
/// `modulus − 1`, read once. The outer loop has no count of its own
/// because `order` is one: it starts at `S`, each turn either returns or
/// sets it to an `i` below it, and a turn that finds no such `i`, as one
/// at order zero cannot, is a composite modulus. So it turns at most
/// `S + 1` times.
fn tonelli_shanks<const N: usize>(
    a: &Int<N>,
    modulus: &Int<N>,
    candidates: u32,
) -> Result<Int<N>, Error> {
    const COMPOSITE: Error = Error::Invariant(invariant::SQRT_ORDER);
    let one = Int::one();
    let even = modulus.sub(&one)?;
    // Zero has no last set bit. The caller's modulus is 1 modulo 8 and at
    // least 9, so this is a caller within the crate that is wrong.
    let twos = even
        .trailing_zeros()
        .ok_or(Error::Invariant(invariant::SQRT_NO_TWOS))?;
    let z = least_nonresidue(modulus, candidates)?;
    let odd = even.shr(twos);
    let mut c = z.pow_mod(&odd, modulus)?;
    let mut t = a.pow_mod(&odd, modulus)?;
    let mut root = a.pow_mod(&odd.add(&one)?.shr(1), modulus)?;
    // `c` has order `2^order`, and `t` an order below it.
    let mut order = twos;
    loop {
        if t == one {
            return Ok(root);
        }
        // The least `i` with `t^(2^i) = 1`, which is below the order of `c`
        // when the modulus is prime. The squarings are counted by that
        // order, whatever the modulus.
        let mut probe = t.clone();
        let mut least = None;
        for i in 1..order {
            probe = probe.mul_mod(&probe, modulus)?;
            if probe == one {
                least = Some(i);
                break;
            }
        }
        let Some(i) = least else {
            return Err(COMPOSITE);
        };
        let mut b = c;
        for _ in 0..order - i - 1 {
            b = b.mul_mod(&b, modulus)?;
        }
        root = root.mul_mod(&b, modulus)?;
        c = b.mul_mod(&b, modulus)?;
        t = t.mul_mod(&c, modulus)?;
        order = i;
    }
}

#[cfg(test)]
mod tests {
    //! The cap, through the private function at a count too small, on a
    //! prime whose least non-residue is known; and the composite moduli
    //! that reach each invariant.

    use super::{sqrt_mod, sqrt_mod_within, tonelli_shanks, NONRESIDUE_CANDIDATES};
    use crate::error::{invariant, Cap, Error};
    use prism_int::Int;

    /// `1 + 12·8·∏(odd primes ≤ 61)` is prime, and 1 modulo 8 and modulo
    /// each odd prime up to 61. So every integer below 67 is a residue
    /// modulo it, and 67 is its least non-residue: the 66th candidate.
    fn high_nonresidue_prime() -> Int<4> {
        let mut product = Int::<4>::from_u64(8);
        for prime in [
            3u64, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61,
        ] {
            product = product.mul(&Int::from_u64(prime)).unwrap();
        }
        let prime = product
            .mul(&Int::from_u64(12))
            .unwrap()
            .add(&Int::one())
            .unwrap();
        assert_eq!(prime.public_hex(), "0x4a82a5ce75b5bfa6fa321");
        prime
    }

    #[test]
    fn the_cap_counts_candidates() {
        let prime = high_nonresidue_prime();
        let a = Int::from_u64(2);
        // 67 is candidate number 66, counted from 2.
        for allowed in [0, 1, 17, 65] {
            assert_eq!(
                sqrt_mod_within(&a, &prime, allowed),
                Err(Error::Exhausted(Cap::Nonresidue)),
                "{allowed} candidates"
            );
        }
        let root = sqrt_mod_within(&a, &prime, 66).unwrap().unwrap();
        assert!(root.mul_mod(&root, &prime).unwrap() == a);
        assert!(sqrt_mod(&a, &prime).unwrap() == Some(root));
        assert_eq!(NONRESIDUE_CANDIDATES, 1023);
    }

    /// Modulo the square of a prime above the last candidate no candidate
    /// is a non-residue, so the public function reaches the cap itself.
    #[test]
    fn the_cap_is_reached_through_the_public_function() {
        let square = Int::<2>::from_u64(1031 * 1031);
        assert_eq!(
            sqrt_mod(&Int::from_u64(4), &square),
            Err(Error::Exhausted(Cap::Nonresidue))
        );
    }

    /// A modulus the function does not take is refused before the
    /// operand is looked at: zero has a root modulo anything.
    #[test]
    fn a_refused_modulus_is_refused_for_zero() {
        let refused = Err(Error::Int(prism_int::IntError::Modulus));
        let zero = Int::<2>::zero();
        for modulus in [-7, 0, 1, 2, 8, 1 << 40] {
            assert_eq!(
                sqrt_mod(&zero, &Int::from_i64(modulus)),
                refused,
                "{modulus}"
            );
        }
        // 2^64 + 13 is odd and one bit longer than half the width.
        let long = Int::<2>::one()
            .shl(64)
            .unwrap()
            .add(&Int::from_u64(13))
            .unwrap();
        assert_eq!(sqrt_mod(&zero, &long), refused);
        // 2^64 − 59 is the longest that is taken.
        let longest = Int::<2>::one()
            .shl(64)
            .unwrap()
            .sub(&Int::from_u64(59))
            .unwrap();
        assert_eq!(sqrt_mod(&zero, &longest), Ok(Some(zero.clone())));
    }

    /// Each invariant, by a composite modulus that reaches it.
    #[test]
    fn a_composite_modulus_reaches_each_invariant() {
        let reached = |a: u64, modulus: u64| match sqrt_mod(
            &Int::<2>::from_u64(a),
            &Int::from_u64(modulus),
        ) {
            Err(Error::Invariant(name)) => name,
            other => panic!("{a} modulo {modulus}: {other:?}"),
        };
        // 3 divides 21.
        assert_eq!(reached(3, 21), invariant::SQRT_SHARED_OPERAND);
        // (5/21) = (5/3)·(5/7) = 1, and 5 is no square modulo 3. 21 is 5 modulo 8.
        assert_eq!(reached(5, 21), invariant::SQRT_WRONG_ROOT);
        // The same modulo 15, which is 3 modulo 4: (2/15) = (2/3)·(2/5) = 1.
        assert_eq!(reached(2, 15), invariant::SQRT_WRONG_ROOT);
        // 9 is 1 modulo 8, and the candidate 3 divides it.
        assert_eq!(reached(7, 9), invariant::SQRT_SHARED_CANDIDATE);
        // 17·41 = 697 is 1 modulo 8 and 3 is a non-residue of both, so (3/697) = 1
        // and 3 is no square.
        // The order of a power does not fall; and neither does it for 4,
        // which is a square: a composite is refused, not served.
        assert_eq!(reached(3, 697), invariant::SQRT_ORDER);
        assert_eq!(reached(4, 697), invariant::SQRT_ORDER);
    }

    /// The branch for 1 modulo 8 read by itself, on primes with three,
    /// four and five factors of two in the prime less one. Through
    /// `sqrt_mod` a wrong root is refused by that function's own check,
    /// which says the root is wrong and not that this branch computed it.
    #[test]
    fn the_branch_for_one_modulo_eight_returns_a_root_of_its_operand() {
        for (operand, prime, roots) in [
            (2u64, 17u64, [6u64, 11]),
            (2, 41, [17, 24]),
            (5, 41, [13, 28]),
            (2, 97, [14, 83]),
        ] {
            let root = tonelli_shanks(
                &Int::<2>::from_u64(operand),
                &Int::from_u64(prime),
                NONRESIDUE_CANDIDATES,
            )
            .unwrap();
            assert!(
                roots.iter().any(|value| root == Int::from_u64(*value)),
                "operand {operand} modulo {prime}"
            );
        }
    }

    /// The branch for 1 modulo 8 given a modulus of one, which its caller
    /// never gives it: the modulus less one has no last set bit.
    #[test]
    fn a_modulus_of_one_has_no_power_of_two() {
        let one = Int::<2>::one();
        assert_eq!(
            tonelli_shanks(&one, &one, NONRESIDUE_CANDIDATES),
            Err(Error::Invariant(invariant::SQRT_NO_TWOS))
        );
    }
}
