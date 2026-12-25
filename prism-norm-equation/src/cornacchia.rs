// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F4 and F5: an integer as a sum of two squares.

use prism_field::DegreeWidth;
use prism_int::Int;

use crate::error::{euclid_steps, invariant, Cap, Error};
use crate::prime::is_probable_prime;
use crate::square_root::sqrt_mod;

/// A pair `(x, y)` with `x² + y² = c`.
pub type TwoSquares<const N: usize> = (Int<N>, Int<N>);

/// Cornacchia's algorithm for a prime `c` and the form `x² + y²`:
/// `(x, y)` with `x² + y² = c` and `x ≥ y ≥ 0`, or `None` when `c` has no
/// such pair.
///
/// Two gives `(1, 1)`. A `c` below two, an even `c` above two and a `c`
/// that is 3 modulo 4 give `None`. Otherwise `r` is a square root of −1
/// modulo `c` ([`sqrt_mod`]), Euclid's algorithm runs on `(c, r)` to the
/// first remainder whose square is below `c`, and the other square must
/// be exact. The algorithm is the special case of the general one for
/// `x² + n·y²`: the order's `i² = −1` makes `n = 1` the only case this
/// signer has.
///
/// `c` is not assumed prime. The equation is checked before a pair is
/// returned, so a composite `c` gives an error, `None`, or a true pair.
///
/// # Errors
///
/// What [`sqrt_mod`] returns for the modulus `c`, as it is: its
/// [`Cap::Nonresidue`] is not turned into `None`. [`Error::Exhausted`]
/// with [`Cap::Euclid`] if the divisions ran out, which they do not
/// within two for each bit of the width.
pub fn cornacchia_prime<const N: usize>(c: &Int<N>) -> Result<Option<TwoSquares<N>>, Error> {
    cornacchia_prime_within(c, euclid_steps::<N>())
}

/// [`cornacchia_prime`], allowed `steps` divisions.
fn cornacchia_prime_within<const N: usize>(
    c: &Int<N>,
    steps: u32,
) -> Result<Option<TwoSquares<N>>, Error> {
    let one = Int::one();
    if *c <= one {
        return Ok(None);
    }
    if *c == Int::from_u64(2) {
        return Ok(Some((one.clone(), one)));
    }
    if c.low_bits(2)? != 1 {
        return Ok(None);
    }
    let Some(root) = sqrt_mod(&c.sub(&one)?, c)? else {
        return Ok(None);
    };
    let mut a = c.clone();
    let mut b = root;
    let mut taken = 0;
    while b.mul(&b)? >= *c {
        if taken == steps {
            return Err(Error::Exhausted(Cap::Euclid));
        }
        let remainder = a.rem_euclid(&b)?;
        a = b;
        b = remainder;
        taken += 1;
    }
    let Some(other) = c.sub(&b.mul(&b)?)?.sqrt_exact()? else {
        return Ok(None);
    };
    let (x, y) = if b >= other { (b, other) } else { (other, b) };
    require_two_squares(c, &x, &y, invariant::PRIME_PAIR)?;
    Ok(Some((x, y)))
}

/// The postcondition of both functions: `x² + y² = sum`, or the invariant
/// of that name. Neither function reaches the refusal when it is right.
fn require_two_squares<const N: usize>(
    sum: &Int<N>,
    x: &Int<N>,
    y: &Int<N>,
    name: &'static str,
) -> Result<(), Error> {
    if x.mul(x)?.add(&y.mul(y)?)? != *sum {
        return Err(Error::Invariant(name));
    }
    Ok(())
}

/// The pair of a listed prime, which every listed prime has: an integer
/// that is not one of them is a list that is wrong.
fn listed_pair<const N: usize>(prime: u16) -> Result<TwoSquares<N>, Error> {
    cornacchia_prime(&Int::<N>::from_u64(u64::from(prime)))?
        .ok_or(Error::Invariant(invariant::LISTED_PRIME))
}

/// The listed primes: 2 and the first 100 primes that are 1 modulo 4,
/// the small primes modulo which −1 is a square. Item 17 of
/// `docs/SIGNER_SPEC.md` 1.3; its length is item 23.
pub const SMALL_PRIMES: [u16; 101] = [
    2, 5, 13, 17, 29, 37, 41, 53, 61, 73, 89, 97, 101, 109, 113, 137, 149, 157, 173, 181, 193, 197,
    229, 233, 241, 257, 269, 277, 281, 293, 313, 317, 337, 349, 353, 373, 389, 397, 401, 409, 421,
    433, 449, 457, 461, 509, 521, 541, 557, 569, 577, 593, 601, 613, 617, 641, 653, 661, 673, 677,
    701, 709, 733, 757, 761, 769, 773, 797, 809, 821, 829, 853, 857, 877, 881, 929, 937, 941, 953,
    977, 997, 1009, 1013, 1021, 1033, 1049, 1061, 1069, 1093, 1097, 1109, 1117, 1129, 1153, 1181,
    1193, 1201, 1213, 1217, 1229, 1237,
];

/// The divisions by one listed prime F5 is allowed at `N` limbs, the cap
/// `valuation`: a value of `64·N` bits has no larger valuation.
#[must_use]
pub const fn valuation_steps<const N: usize>() -> u32 {
    Int::<N>::BITS
}

/// The extended form: `(x, y)` with `x² + y² = target`, or `None` when
/// this method finds no such pair.
///
/// `target` is divided by each of [`SMALL_PRIMES`] as often as it
/// divides. What is left must be one, or pass [`is_probable_prime`] at
/// the width `W` and have a pair by [`cornacchia_prime`]. The result is
/// the product, in the Gaussian integers, of that pair's `x + y·i` with
/// `(1 + i)^a` and with `(x_ℓ + y_ℓ·i)^v` for each listed prime `ℓ` of
/// valuation `v`, in the order of the list, `(x_ℓ, y_ℓ)` being
/// [`cornacchia_prime`]'s pair for `ℓ`. The signs of `x` and `y` are
/// whatever those products give, and either may be negative.
///
/// It always multiplies by the same one of each prime's two conjugate
/// factors, so it finds one pair and not all of them, and it does not
/// find a pair that needs a prime outside the list twice: 9 is `3² + 0²`
/// and gives `None`. A target below one gives `None`.
///
/// # Errors
///
/// [`prism_int::IntError::Overflow`] if what is left is longer than
/// `W`. What [`cornacchia_prime`] returns, as it is.
/// [`Error::Exhausted`] with [`Cap::Valuation`] if one prime divided
/// more often than [`valuation_steps`], which no integer of the width
/// allows. [`Error::Invariant`] if the squares do not sum to the target.
pub fn cornacchia_extended<W: DegreeWidth, const N: usize>(
    target: &Int<N>,
) -> Result<Option<TwoSquares<N>>, Error> {
    cornacchia_extended_within::<W, N>(target, valuation_steps::<N>())
}

/// [`cornacchia_extended`], allowed `steps` divisions by each prime.
fn cornacchia_extended_within<W: DegreeWidth, const N: usize>(
    target: &Int<N>,
    steps: u32,
) -> Result<Option<TwoSquares<N>>, Error> {
    let one = Int::one();
    if *target < one {
        return Ok(None);
    }
    let mut cofactor = target.clone();
    let mut valuations = [0u32; SMALL_PRIMES.len()];
    for (prime, valuation) in SMALL_PRIMES.iter().zip(valuations.iter_mut()) {
        let prime = Int::from_u64(u64::from(*prime));
        loop {
            let (quotient, remainder) = cofactor.div_rem_trunc(&prime)?;
            if !remainder.is_zero() {
                break;
            }
            if *valuation == steps {
                return Err(Error::Exhausted(Cap::Valuation));
            }
            cofactor = quotient;
            *valuation += 1;
        }
    }
    let (mut x, mut y) = if cofactor == one {
        (one, Int::zero())
    } else {
        if !is_probable_prime::<W, N>(&cofactor)? {
            return Ok(None);
        }
        let Some(pair) = cornacchia_prime(&cofactor)? else {
            return Ok(None);
        };
        pair
    };
    for (prime, valuation) in SMALL_PRIMES.iter().zip(valuations) {
        if valuation == 0 {
            continue;
        }
        let (factor_x, factor_y) = listed_pair::<N>(*prime)?;
        for _ in 0..valuation {
            let real = x.mul(&factor_x)?.sub(&y.mul(&factor_y)?)?;
            let imaginary = x.mul(&factor_y)?.add(&y.mul(&factor_x)?)?;
            x = real;
            y = imaginary;
        }
    }
    require_two_squares(target, &x, &y, invariant::EXTENDED_PAIR)?;
    Ok(Some((x, y)))
}

#[cfg(test)]
mod tests {
    //! The cap, through the private function, and the equation on every
    //! outcome for composites, whose outcome the vectors do not fix.

    use super::{
        cornacchia_extended, cornacchia_extended_within, cornacchia_prime, cornacchia_prime_within,
        listed_pair, require_two_squares, valuation_steps, SMALL_PRIMES,
    };
    use crate::error::{euclid_steps, invariant, Cap, Error};
    use prism_field::DegreeLimbs;
    use prism_int::Int;

    /// The two checks a right function never fails: a pair that does not
    /// sum to the integer, under each function's name, and an integer
    /// that is not a listed prime where the list is read.
    #[test]
    fn the_checks_refuse_what_the_functions_never_give_them() {
        let int = Int::<2>::from_i64;
        for name in [invariant::PRIME_PAIR, invariant::EXTENDED_PAIR] {
            assert_eq!(
                require_two_squares(&int(13), &int(3), &int(2), name),
                Ok(())
            );
            assert_eq!(
                require_two_squares(&int(13), &int(-3), &int(2), name),
                Ok(())
            );
            for (x, y) in [(3, 3), (2, 2), (3, 1), (4, 2), (0, 0)] {
                assert_eq!(
                    require_two_squares(&int(13), &int(x), &int(y), name),
                    Err(Error::Invariant(name)),
                    "{x}, {y}"
                );
            }
        }
        for prime in SMALL_PRIMES {
            let (x, y) = listed_pair::<2>(prime).unwrap();
            assert!(
                x.mul(&x).unwrap().add(&y.mul(&y).unwrap()).unwrap()
                    == Int::from_u64(u64::from(prime))
            );
        }
        // Below two, and primes that are 3 modulo 4.
        for wrong in [0, 1, 3, 7, 11, 1239] {
            assert_eq!(
                listed_pair::<2>(wrong),
                Err(Error::Invariant(invariant::LISTED_PRIME)),
                "{wrong}"
            );
        }
    }

    /// The least count at which the divisions are enough is found, and
    /// every count below it is the cap's refusal.
    #[test]
    fn the_cap_counts_divisions() {
        // Three integers that have a pair, of 4, 30 and 62 bits.
        for prime in [13u64, 1_000_000_009, 4_611_686_018_427_387_817] {
            let c = Int::<2>::from_u64(prime);
            let whole = cornacchia_prime(&c)
                .unwrap()
                .expect("an integer with a pair");
            let mut needed = None;
            for steps in 0..euclid_steps::<2>() {
                match cornacchia_prime_within(&c, steps) {
                    Ok(pair) => {
                        assert!(pair == Some(whole.clone()));
                        needed = Some(steps);
                        break;
                    }
                    Err(error) => assert_eq!(error, Error::Exhausted(Cap::Euclid), "{steps} steps"),
                }
            }
            let needed = needed.expect("an answer within the cap");
            // One division is enough for 13 from the root 5. The longer
            // two need several, so a count that does not rise is seen.
            assert!(needed > 0, "{prime} needs a division");
            if prime > 13 {
                assert!(needed > 4, "{prime} took {needed} divisions");
            }
        }
        assert_eq!(euclid_steps::<26>(), 2 * 64 * 26);
    }

    /// For every `c` below 20,000, prime or not: an error, `None`, or a
    /// pair that satisfies the equation, larger first. And for a prime
    /// that is 2 or 1 modulo 4, a pair.
    #[test]
    fn a_pair_is_always_a_true_pair() {
        let mut composite_pairs = 0;
        for c in 0u64..20_000 {
            let prime = c >= 2 && (2..c).take_while(|d| d * d <= c).all(|d| c % d != 0);
            match cornacchia_prime(&Int::<1>::from_u64(c)) {
                Ok(Some((x, y))) => {
                    let (x, y) = (x.low_bits(64).unwrap(), y.low_bits(64).unwrap());
                    assert!(x >= y && x * x + y * y == c, "{c}: ({x}, {y})");
                    composite_pairs += u32::from(!prime);
                }
                Ok(None) => assert!(!prime || c % 4 == 3, "{c} has a pair"),
                Err(Error::Invariant(_) | Error::Exhausted(Cap::Nonresidue)) => {
                    assert!(!prime, "{c} is prime");
                }
                Err(other) => panic!("{c}: {other:?}"),
            }
        }
        // Some composites do get a pair, and it is a true one: 65 = 8² + 1².
        assert!(composite_pairs > 0);
    }

    /// The list is what its definition says: 2, then the first 100 primes
    /// that are 1 modulo 4, in order.
    #[test]
    fn the_listed_primes_are_the_definition() {
        let prime = |n: u16| {
            (2..n)
                .take_while(|d| d * d <= n)
                .all(|d| !n.is_multiple_of(d))
        };
        let mut defined = vec![2u16];
        defined.extend((5u16..).step_by(4).filter(|n| prime(*n)).take(100));
        assert_eq!(SMALL_PRIMES.as_slice(), defined.as_slice());
        assert_eq!(SMALL_PRIMES[100], 1237);
    }

    /// The cap on one prime's divisions, through the private function:
    /// `2^10` and `5^7` are refused at every count below their valuation.
    #[test]
    fn the_cap_counts_divisions_by_one_prime() {
        type W = DegreeLimbs<1>;
        for (target, valuation) in [(1u64 << 10, 10), (78_125, 7)] {
            let target = Int::<1>::from_u64(target);
            for steps in 0..valuation {
                assert_eq!(
                    cornacchia_extended_within::<W, 1>(&target, steps),
                    Err(Error::Exhausted(Cap::Valuation)),
                    "{steps} steps"
                );
            }
            let (x, y) = cornacchia_extended_within::<W, 1>(&target, valuation)
                .unwrap()
                .unwrap();
            assert!(x.mul(&x).unwrap().add(&y.mul(&y).unwrap()).unwrap() == target);
        }
        assert_eq!(valuation_steps::<26>(), 64 * 26);
        // The longest power of two a width holds is within the cap.
        let top = Int::<1>::one().shl(62).unwrap();
        assert!(cornacchia_extended::<W, 1>(&top).unwrap().is_some());
    }

    /// Every refusal of F5, by kind.
    #[test]
    fn each_refusal() {
        type W = DegreeLimbs<1>;
        let run = |target: i64| cornacchia_extended::<W, 2>(&Int::from_i64(target));
        // Below one.
        assert!(run(0) == Ok(None) && run(-25) == Ok(None));
        // A cofactor that is composite, though it has a pair: 1249·1277.
        assert!(run(1249 * 1277) == Ok(None));
        // A cofactor that is a prime 3 modulo 4.
        assert!(run(5 * 7) == Ok(None));
        // A cofactor longer than the width of the test: an error.
        let long = Int::<2>::one()
            .shl(64)
            .unwrap()
            .add(&Int::from_u64(13))
            .unwrap();
        assert_eq!(
            cornacchia_extended::<W, 2>(&long),
            Err(Error::Int(prism_int::IntError::Overflow))
        );
    }
}
