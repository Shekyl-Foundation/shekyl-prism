// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F4 and F5: an integer as a sum of two squares.

use prism_int::Int;

use crate::error::{euclid_steps, Cap, Error};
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
    if x.mul(&x)?.add(&y.mul(&y)?)? != *c {
        return Err(Error::Invariant(
            "cornacchia_prime: the squares do not sum to the operand",
        ));
    }
    Ok(Some((x, y)))
}

#[cfg(test)]
mod tests {
    //! The cap, through the private function, and the equation on every
    //! outcome for composites, whose outcome the vectors do not fix.

    use super::{cornacchia_prime, cornacchia_prime_within};
    use crate::error::{euclid_steps, Cap, Error};
    use prism_int::Int;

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
            assert!(needed > 0, "{prime} needs a division");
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
}
