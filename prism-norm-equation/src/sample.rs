// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F7: a random left ideal of a given prime norm, as its root
//! (`docs/SIGNER_SPEC.md` 3.4).

use prism_ideal::Gaussian;
use prism_int::{Int, IntError};
use zeroize::Zeroizing;

use crate::error::{invariant, Cap, Error};
use crate::source::RandomSource;
use crate::square_root::sqrt_mod;
use crate::width;

/// The attempts F7 is allowed: the cap `root`.
///
/// An attempt succeeds with probability above one quarter, so all of them
/// fail with probability below `(3/4)²⁵⁶ < 2⁻¹⁰⁶`.
pub const ROOT_ATTEMPTS: u32 = 256;

/// The bits of one byte.
const BYTE_BITS: u32 = 8;

/// The least modulus F7 takes: the least prime that is 3 modulo 4.
const LEAST_MODULUS: u64 = 3;

/// The root `(r₀, r₁)` of a left ideal of `O0` of prime norm `ℓ`, with
/// `r₀` and `r₁` in `[0, ℓ)` and `r₀² + r₁² + p ≡ 0` modulo `ℓ`.
///
/// It names the ideal whose numerators `(z₁, z₂)` satisfy
/// `z₁ ≡ z₂·(r₀ + r₁·i)` modulo `ℓ`.
///
/// **A secret.** In signing it is the response, and in key generation it
/// is the first ideal of the key. The type has no `Debug` and no
/// `Display`, compares with nothing, and its integers are wiped when it
/// is dropped. What it holds is read through the functions below, each
/// of which says who takes the value.
///
/// The type is named as the two examples after this one name it, so
/// that they fail for the reason they give and for no other:
///
/// ```
/// fn named<T>() {}
/// named::<prism_norm_equation::sample::Root<4>>();
/// ```
///
/// ```compile_fail
/// fn prints<T: core::fmt::Debug>() {}
/// prints::<prism_norm_equation::sample::Root<4>>();
/// ```
///
/// ```compile_fail
/// fn compares<T: PartialEq>() {}
/// compares::<prism_norm_equation::sample::Root<4>>();
/// ```
pub struct Root<const N: usize> {
    modulus: Int<N>,
    residues: [Int<N>; 2],
}

impl<const N: usize> Root<N> {
    /// The norm `ℓ` of the ideal.
    #[must_use]
    pub fn modulus(&self) -> &Int<N> {
        &self.modulus
    }

    /// `(r₀, r₁)`, each in `[0, ℓ)`.
    #[must_use]
    pub fn residues(&self) -> &[Int<N>; 2] {
        &self.residues
    }

    /// `(r₀, r₁)` in Stage 2's secret type at the coordinate width `W`:
    /// the root `GuardedIdeal::intersection` takes, which is a Gaussian
    /// residue modulo the challenge degree.
    ///
    /// # Errors
    ///
    /// [`IntError::Overflow`] if a residue does not fit `W` limbs.
    pub fn gaussian<const W: usize>(&self) -> Result<Gaussian<W>, Error> {
        Ok([
            width::to_secret(&self.residues[0])?,
            width::to_secret(&self.residues[1])?,
        ])
    }

    /// The root `(x, y)` of the generic normal form of the same ideal:
    /// `x` even and `y` odd, each in `[0, 2ℓ)`, with
    /// `x² + y² + p ≡ 0` modulo `4ℓ`. `x` is `r₀` or `r₀ + ℓ` and `y` is
    /// `r₁` or `r₁ + ℓ`, by parity.
    ///
    /// # Errors
    ///
    /// [`IntError::Overflow`] if `2ℓ` does not fit the width.
    pub fn lift(&self) -> Result<[Int<N>; 2], Error> {
        let [r0, r1] = &self.residues;
        let x = if r0.is_odd() {
            r0.add(&self.modulus)?
        } else {
            r0.clone()
        };
        let y = if r1.is_odd() {
            r1.clone()
        } else {
            r1.add(&self.modulus)?
        };
        Ok([x, y])
    }

    /// [`Self::lift`] in Stage 2's secret type at the coordinate width
    /// `W`: the root `GenericHnf::from_norm_and_root` takes.
    ///
    /// # Errors
    ///
    /// [`IntError::Overflow`] if a component does not fit `W` limbs.
    pub fn generic<const W: usize>(&self) -> Result<Gaussian<W>, Error> {
        let [x, y] = self.lift()?;
        Ok([width::to_secret(&x)?, width::to_secret(&y)?])
    }
}

/// A root of a uniformly random left ideal of `O0` of norm `modulus`,
/// for the field prime `prime`.
///
/// `modulus` is a prime `ℓ` that is 3 modulo 4 and is not `prime`. One
/// attempt draws `⌈b(ℓ − 1)/8⌉` bytes for `y`, masked to `b(ℓ − 1)` bits,
/// and one more byte whose low bit is the coin `σ`; both draws are made
/// whatever follows. The attempt fails if `y ≥ ℓ`. Otherwise
/// `a = −p − y²` modulo `ℓ`: if `a` is zero the root is `(0, y)` when
/// `σ = 0` and the attempt fails when `σ = 1`; if `a` has no square root
/// the attempt fails; else the root is `(x₀, y)` or `(ℓ − x₀, y)` by `σ`,
/// with `x₀` the root [`sqrt_mod`] returns.
///
/// Over a uniform source the ideal is exactly uniform over the `ℓ + 1`
/// left ideals of norm `ℓ`. The coin on `x = 0` is what makes it so: the
/// root `(0, y)` has one pair `(y, σ)` like every other root.
///
/// `modulus` is not tested for primality. A composite one gives an
/// error, or a pair that satisfies the congruence and names no ideal of
/// that norm.
///
/// # Errors
///
/// [`IntError::Modulus`] if `modulus` is not 3 modulo 4, is below 3 or
/// is `prime`, or is longer than half the width, which is the limit of
/// the modular product. [`Error::Source`] if the source refuses. [`Error::Exhausted`] with [`Cap::Root`] if
/// [`ROOT_ATTEMPTS`] attempts all failed. What [`sqrt_mod`] returns for
/// a composite modulus.
pub fn sample_root<const N: usize>(
    modulus: &Int<N>,
    prime: &Int<N>,
    source: &mut impl RandomSource,
) -> Result<Root<N>, Error> {
    sample_root_within(modulus, prime, source, ROOT_ATTEMPTS)
}

/// [`sample_root`], allowed `attempts` attempts.
fn sample_root_within<const N: usize>(
    modulus: &Int<N>,
    prime: &Int<N>,
    source: &mut impl RandomSource,
    attempts: u32,
) -> Result<Root<N>, Error> {
    if *modulus < Int::from_u64(LEAST_MODULUS)
        || modulus.low_bits(2)? != 3
        || modulus == prime
        || modulus.bit_length() > Int::<N>::BITS / 2
    {
        return Err(Error::Int(IntError::Modulus));
    }
    let bits = modulus.sub(&Int::one())?.bit_length();
    let count = usize::try_from(bits.div_ceil(BYTE_BITS)).map_err(|_| IntError::Count)?;
    // The bits of the last byte that are kept. A whole byte when `bits`
    // is a multiple of eight.
    let kept = bits - (bits - 1) / BYTE_BITS * BYTE_BITS;
    let mask = u8::MAX >> (BYTE_BITS - kept);
    let mut limbs = Zeroizing::new([[0u8; 8]; N]);
    let buffer = limbs
        .as_flattened_mut()
        .get_mut(..count)
        .ok_or(IntError::Overflow)?;
    let mut coin = Zeroizing::new([0u8; 1]);
    for _ in 0..attempts {
        source.fill(buffer)?;
        source.fill(coin.as_mut_slice())?;
        if let Some(last) = buffer.last_mut() {
            *last &= mask;
        }
        let flipped = coin[0] & 1 == 1;
        let y = Int::<N>::from_le_bytes(buffer)?;
        if y >= *modulus {
            continue;
        }
        let a = prime
            .rem_euclid(modulus)?
            .add(&y.mul_mod(&y, modulus)?)?
            .neg()
            .rem_euclid(modulus)?;
        let x = if a.is_zero() {
            if flipped {
                continue;
            }
            a
        } else {
            let Some(root) = sqrt_mod(&a, modulus)? else {
                continue;
            };
            if flipped {
                modulus.sub(&root)?
            } else {
                root
            }
        };
        let root = Root {
            modulus: modulus.clone(),
            residues: [x, y],
        };
        require_root(&root, prime)?;
        return Ok(root);
    }
    Err(Error::Exhausted(Cap::Root))
}

/// The postcondition of [`sample_root`]: both residues are in `[0, ℓ)`
/// and `r₀² + r₁² + p ≡ 0` modulo `ℓ`. A right sampler never fails it.
fn require_root<const N: usize>(root: &Root<N>, prime: &Int<N>) -> Result<(), Error> {
    let [r0, r1] = &root.residues;
    let modulus = &root.modulus;
    let in_range = |value: &Int<N>| !value.is_negative() && value < modulus;
    if !(in_range(r0) && in_range(r1)) {
        return Err(Error::Invariant(invariant::ROOT));
    }
    let sum = r0
        .mul_mod(r0, modulus)?
        .add(&r1.mul_mod(r1, modulus)?)?
        .add(&prime.rem_euclid(modulus)?)?;
    if !sum.rem_euclid(modulus)?.is_zero() {
        return Err(Error::Invariant(invariant::ROOT));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! The cap through the private function; the check a right sampler
    //! never fails; and O-3.9's sampler half, on every pair `(y, σ)`.

    use super::{require_root, sample_root, sample_root_within, Root, ROOT_ATTEMPTS};
    use crate::error::{invariant, Cap, Error};
    use crate::source::{RandomSource, SourceRefused};
    use prism_int::{Int, IntError};

    /// The bytes of a slice, then a refusal.
    struct Recorded<'a>(&'a [u8]);

    impl RandomSource for Recorded<'_> {
        fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
            let (head, rest) = self.0.split_at_checked(buffer.len()).ok_or(SourceRefused)?;
            buffer.copy_from_slice(head);
            self.0 = rest;
            Ok(())
        }
    }

    fn one(y: u8, coin: u8, modulus: u64, prime: u64) -> Result<(u64, u64), Error> {
        let root = sample_root_within(
            &Int::<2>::from_u64(modulus),
            &Int::from_u64(prime),
            &mut Recorded(&[y, coin]),
            1,
        )?;
        let [r0, r1] = root.residues();
        Ok((r0.low_bits(64).unwrap(), r1.low_bits(64).unwrap()))
    }

    /// At the toy primes and every prime `ℓ` that is 3 modulo 4 below 20,
    /// steps 3 and 4 on every pair `(y, σ)`: `ℓ + 1` distinct roots, each
    /// from exactly one pair, each satisfying the congruence, and
    /// `ℓ − 1` pairs that fail. Every `y` from `ℓ` up to the mask fails
    /// under both coins. `tests/sample.rs` compares the roots with the
    /// ideals the oracle enumerates as lattices.
    #[test]
    fn every_pair_gives_each_root_once() {
        for prime in [7u64, 11, 19, 23, 31] {
            for modulus in [3u64, 7, 11, 19] {
                if modulus == prime {
                    continue;
                }
                let mut roots = Vec::new();
                let mut failed = 0;
                // Every value the masked draw can take: b(l - 1) bits.
                let masked = 1u64 << (u64::BITS - (modulus - 1).leading_zeros());
                for y in 0..masked {
                    for coin in [0u8, 1] {
                        let y = u8::try_from(y).unwrap();
                        match one(y, coin, modulus, prime) {
                            Ok((r0, r1)) => {
                                assert!(u64::from(y) < modulus && r1 == u64::from(y));
                                assert!((r0 * r0 + r1 * r1 + prime) % modulus == 0);
                                roots.push((r0, r1));
                            }
                            Err(error) => {
                                assert!(error == Error::Exhausted(Cap::Root));
                                failed += u64::from(u64::from(y) < modulus);
                            }
                        }
                    }
                }
                let produced = roots.len();
                roots.sort_unstable();
                roots.dedup();
                assert_eq!(
                    roots.len(),
                    produced,
                    "a root twice: p {prime}, l {modulus}"
                );
                assert!(produced as u64 == modulus + 1, "p {prime}, l {modulus}");
                assert!(failed == modulus - 1, "p {prime}, l {modulus}");
            }
        }
    }

    /// The coin's high bits are not read.
    #[test]
    fn the_coin_is_the_low_bit() {
        for coin in 0..=u8::MAX {
            assert!(one(5, coin, 19, 7) == one(5, coin & 1, 19, 7), "{coin}");
        }
    }

    /// `y = 0xff` masked to five bits is 31, at or above 19: every
    /// attempt fails, and the count of attempts is the loop's.
    #[test]
    fn the_cap_counts_attempts() {
        let modulus = Int::<2>::from_u64(19);
        let prime = Int::from_u64(7);
        let high = [0xffu8; 2 * ROOT_ATTEMPTS as usize];
        for allowed in [0, 1, 17, ROOT_ATTEMPTS] {
            let mut source = Recorded(&high);
            assert!(
                sample_root_within(&modulus, &prime, &mut source, allowed).err()
                    == Some(Error::Exhausted(Cap::Root)),
                "{allowed}"
            );
            assert_eq!(source.0.len(), high.len() - 2 * allowed as usize);
        }
        // The last attempt allowed succeeds: y = 5, σ = 0.
        let mut bytes = vec![0xffu8; 2 * (ROOT_ATTEMPTS as usize - 1)];
        bytes.extend([5, 0]);
        assert!(sample_root(&modulus, &prime, &mut Recorded(&bytes)).is_ok());
        assert!(
            sample_root_within(&modulus, &prime, &mut Recorded(&bytes), ROOT_ATTEMPTS - 1).err()
                == Some(Error::Exhausted(Cap::Root))
        );
        assert_eq!(ROOT_ATTEMPTS, 256);
    }

    /// The check a right sampler never fails: a residue outside
    /// `[0, ℓ)`, and a pair that does not satisfy the congruence.
    #[test]
    fn the_check_refuses_what_the_sampler_never_gives_it() {
        let int = Int::<2>::from_i64;
        let check = |modulus: i64, r0: i64, r1: i64| {
            require_root(
                &Root {
                    modulus: int(modulus),
                    residues: [int(r0), int(r1)],
                },
                &int(7),
            )
        };
        // 1 + 49 + 7 = 57 = 3·19, and 4 + 0 + 7 = 11.
        assert!(check(19, 1, 7) == Ok(()));
        assert!(check(19, 18, 7) == Ok(()));
        assert!(check(11, 2, 0) == Ok(()) && check(11, 0, 2) == Ok(()));
        let refused = Err(Error::Invariant(invariant::ROOT));
        // No root; a root with a residue one modulus too high or too
        // low; and the modulus itself in place of a zero residue, which
        // satisfies the congruence and is out of range.
        for (modulus, r0, r1) in [
            (19, 1, 8),
            (19, 2, 7),
            (19, 20, 7),
            (19, 1, 26),
            (19, -1, 7),
            (19, 1, -7),
            (19, 0, 0),
            (11, 2, 11),
            (11, 11, 2),
            (11, -9, 0),
            (11, 0, -9),
        ] {
            assert!(check(modulus, r0, r1) == refused, "{modulus}, {r0}, {r1}");
        }
    }

    /// The largest values the widths of 3.7 allow, through each change
    /// of limb count, at every set's general width `G` and coordinate
    /// width `W`. The largest modulus F7 is given is `D`, of `b(D)` bits
    /// (the row "F7: the modulus `D`"; a challenge degree is shorter).
    /// The largest root of the largest integer of that length crosses in
    /// both forms: its lift is `2^(b(D) + 1) − 3`.
    /// `scripts/ideal_widths.py` reads the three numbers of each line
    /// below and holds them to the table.
    ///
    /// The refusal is at the type's limit: a residue or a lift of
    /// `64·W + 1` bits does not cross.
    #[test]
    fn the_largest_root_crosses_and_one_bit_more_is_refused() {
        fn at<const G: usize, const W: usize>(norm_bits: u32) {
            let overflow = Some(Error::Int(IntError::Overflow));
            let one = Int::<G>::one();
            // ℓ = 2^b(D) − 1 and both residues ℓ − 1, which is even: the
            // lift is (ℓ − 1, 2ℓ − 1).
            let modulus = one.shl(norm_bits).unwrap().sub(&one).unwrap();
            let residue = modulus.sub(&one).unwrap();
            let largest = Root {
                modulus,
                residues: [residue.clone(), residue],
            };
            assert!(largest.lift().unwrap()[1].bit_length() == norm_bits + 1);
            assert!(largest.gaussian::<W>().is_ok() && largest.generic::<W>().is_ok());
            // ℓ = 2^(64·W − 1) − 1: the lift 2ℓ − 1 fills the coordinate
            // width and crosses.
            let bits = u32::try_from(64 * W).unwrap();
            let modulus = one.shl(bits - 1).unwrap().sub(&one).unwrap();
            let residue = modulus.sub(&one).unwrap();
            let full = Root {
                modulus,
                residues: [residue.clone(), residue],
            };
            assert!(full.gaussian::<W>().is_ok() && full.generic::<W>().is_ok());
            // ℓ = 2^(64·W) + 3: the residue ℓ − 1 has one bit too many,
            // and so has the lift of a residue that fits.
            let modulus = one.shl(bits).unwrap().add(&Int::from_u64(3)).unwrap();
            let wide = Root {
                modulus: modulus.clone(),
                residues: [modulus.sub(&one).unwrap(), Int::one()],
            };
            assert!(wide.gaussian::<W>().err() == overflow);
            assert!(wide.generic::<W>().err() == overflow);
            let lifted = Root {
                modulus,
                residues: [Int::one(), Int::from_u64(2)],
            };
            assert!(lifted.gaussian::<W>().is_ok());
            assert!(lifted.generic::<W>().err() == overflow);
        }
        at::<26, 11>(513);
        at::<33, 14>(769);
        at::<38, 16>(769);
        at::<49, 21>(1025);
        at::<65, 27>(1537);
        // The lift itself is checked at its own width: 2ℓ − 2 must fit.
        let top = Root {
            modulus: Int::<1>::from_u64(u64::MAX - 4),
            residues: [Int::from_u64(u64::MAX - 6), Int::one()],
        };
        assert!(top.lift().err() == Some(Error::Int(IntError::Overflow)));
    }

    /// The lift is even then odd, in `[0, 2ℓ)`, and satisfies the
    /// congruence modulo `4ℓ`, for every root at a toy size.
    #[test]
    fn the_lift_is_the_generic_root() {
        for (modulus, prime) in [(19u64, 7u64), (11, 23), (3, 31), (7, 11)] {
            for y in 0..modulus {
                for coin in [0u8, 1] {
                    let Ok(root) = sample_root_within(
                        &Int::<2>::from_u64(modulus),
                        &Int::from_u64(prime),
                        &mut Recorded(&[u8::try_from(y).unwrap(), coin]),
                        1,
                    ) else {
                        continue;
                    };
                    let [x, y] = root.lift().unwrap().map(|v| v.low_bits(64).unwrap());
                    let [r0, r1] = root.residues().clone().map(|v| v.low_bits(64).unwrap());
                    assert!(x % 2 == 0 && y % 2 == 1 && x < 2 * modulus && y < 2 * modulus);
                    assert!(x % modulus == r0 && y % modulus == r1);
                    assert!((x * x + y * y + prime) % (4 * modulus) == 0);
                }
            }
        }
    }

    /// The prime is reduced before it is added: at one limb, with a prime
    /// that fills the limb, the sum would not fit otherwise.
    #[test]
    fn a_prime_that_fills_the_width_is_reduced_before_it_is_added() {
        // 2^64 − 1 is 1 modulo 7, and 3² + 2² + 1 = 14.
        let prime = Int::<1>::from_u64(u64::MAX);
        let modulus = Int::<1>::from_u64(7);
        let root = Root {
            modulus: modulus.clone(),
            residues: [Int::from_u64(3), Int::from_u64(2)],
        };
        assert!(require_root(&root, &prime) == Ok(()));
        // y = 2 and the coin 0: x² = −(1 + 4) = 2 modulo 7, so x is 3 or 4.
        let Ok(root) = sample_root(&modulus, &prime, &mut Recorded(&[2, 0])) else {
            panic!("the sampler refused a prime that fills the width");
        };
        let [x, y] = &root.residues;
        assert!(*y == Int::from_u64(2));
        assert!(*x == Int::from_u64(3) || *x == Int::from_u64(4));
    }
}
