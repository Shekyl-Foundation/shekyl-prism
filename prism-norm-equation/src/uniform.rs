// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F1: a uniform integer below a bound, by rejection.

use prism_int::{Int, IntError};
use zeroize::Zeroizing;

use crate::error::{Cap, Error};
use crate::source::RandomSource;

/// The draws F1 is allowed: the cap `uniform`.
///
/// A draw is below the bound with probability above one half, so all of
/// them are rejected with probability below `2⁻¹²⁸`.
pub const UNIFORM_DRAWS: u32 = 128;

/// The bits of one byte.
const BYTE_BITS: u32 = 8;

/// A uniform integer of `[0, bound)`.
///
/// One draw asks the source for `⌈b/8⌉` bytes, where `b` is the bit
/// length of `bound − 1`, reads them least significant first, clears the
/// bits from `b` up, and is accepted when the value is below `bound`. A
/// bound of one draws nothing. Over a uniform source the result is
/// exactly uniform: a rejection from a uniform superset.
///
/// # Errors
///
/// [`IntError::Modulus`] if `bound` is below one. [`Error::Source`] if
/// the source refuses. [`Error::Exhausted`] with [`Cap::Uniform`] if
/// [`UNIFORM_DRAWS`] draws were all rejected.
pub fn uniform<const N: usize>(
    bound: &Int<N>,
    source: &mut impl RandomSource,
) -> Result<Int<N>, Error> {
    uniform_within(bound, source, UNIFORM_DRAWS)
}

/// [`uniform`], allowed `draws` draws.
fn uniform_within<const N: usize>(
    bound: &Int<N>,
    source: &mut impl RandomSource,
    draws: u32,
) -> Result<Int<N>, Error> {
    if *bound < Int::one() {
        return Err(Error::Int(IntError::Modulus));
    }
    let bits = bound.sub(&Int::one())?.bit_length();
    if bits == 0 {
        return Ok(Int::zero());
    }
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
    for _ in 0..draws {
        source.fill(buffer)?;
        if let Some(last) = buffer.last_mut() {
            *last &= mask;
        }
        let value = Int::from_le_bytes(buffer)?;
        if value < *bound {
            return Ok(value);
        }
    }
    Err(Error::Exhausted(Cap::Uniform))
}

/// A uniform integer of `[−radius, radius]`: [`uniform`] on
/// `[0, 2·radius + 1)`, less `radius`.
///
/// # Errors
///
/// [`IntError::Modulus`] if `radius` is negative, and what [`uniform`]
/// returns.
pub fn uniform_symmetric<const N: usize>(
    radius: &Int<N>,
    source: &mut impl RandomSource,
) -> Result<Int<N>, Error> {
    if radius.is_negative() {
        return Err(Error::Int(IntError::Modulus));
    }
    let bound = radius.shl(1)?.add(&Int::one())?;
    Ok(uniform(&bound, source)?.sub(radius)?)
}

#[cfg(test)]
mod tests {
    //! The cap, given a count too small through the private function, and
    //! exact uniformity by enumeration.

    use super::{uniform_within, UNIFORM_DRAWS};
    use crate::error::{Cap, Error};
    use crate::source::{RandomSource, SourceRefused};
    use prism_int::Int;

    /// Every byte is the same.
    struct Constant(u8);

    impl RandomSource for Constant {
        fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
            buffer.fill(self.0);
            Ok(())
        }
    }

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

    /// With no draws allowed the cap is reached at once, and with one a
    /// draw below the bound is returned. So the count is the loop's.
    #[test]
    fn the_cap_counts_draws() {
        let bound = Int::<2>::from_u64(129);
        assert_eq!(
            uniform_within(&bound, &mut Constant(0), 0),
            Err(Error::Exhausted(Cap::Uniform))
        );
        assert!(uniform_within(&bound, &mut Constant(0), 1) == Ok(Int::zero()));
        // 0xff masked to eight bits is 255, which is not below 129.
        let mut draws = [0xffu8; 8];
        draws[7] = 5;
        for allowed in 0..8 {
            assert_eq!(
                uniform_within(&bound, &mut Recorded(&draws), allowed),
                Err(Error::Exhausted(Cap::Uniform)),
                "{allowed} draws"
            );
        }
        assert!(uniform_within(&bound, &mut Recorded(&draws), 8) == Ok(Int::from_u64(5)));
        assert_eq!(UNIFORM_DRAWS, 128);
    }

    /// Exact uniformity: over every byte string of the length one draw
    /// asks for, each value of `[0, bound)` is accepted equally often,
    /// and that count is the whole strings per masked value.
    #[test]
    fn every_value_is_accepted_equally_often() {
        let bounds = (1u64..300).chain([511, 512, 513, 1000, 65_535, 65_536]);
        for bound in bounds {
            let bits = u64::BITS - (bound - 1).leading_zeros();
            let count = bits.div_ceil(8);
            let mut seen = vec![0u32; usize::try_from(bound).unwrap()];
            let mut rejected = 0u32;
            for word in 0..1u32 << (8 * count) {
                let bytes = word.to_le_bytes();
                let string = &bytes[..count as usize];
                match uniform_within(&Int::<1>::from_u64(bound), &mut Recorded(string), 1) {
                    Ok(value) => {
                        let value = usize::try_from(value.low_bits(64).unwrap()).unwrap();
                        seen[value] += 1;
                    }
                    Err(error) => {
                        assert_eq!(error, Error::Exhausted(Cap::Uniform));
                        rejected += 1;
                    }
                }
            }
            let each = 1u32 << (8 * count - bits);
            assert!(seen.iter().all(|&times| times == each), "bound {bound}");
            let strings = 1u64 << (8 * count);
            assert_eq!(u64::from(rejected), strings - bound * u64::from(each));
        }
    }
}
