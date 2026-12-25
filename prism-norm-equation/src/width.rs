// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! A change of limb count, checked.
//!
//! Stage 2 works at a set's coordinate width and this stage at the
//! general width (`docs/SIGNER_SPEC.md` 3.7). A value that crosses keeps
//! its value or is refused: nothing is truncated.

use prism_int::{Int, SecretInt};
use zeroize::Zeroizing;

use crate::error::Error;

/// The bytes of one limb.
const LIMB_BYTES: usize = 8;

/// `value` at `B` limbs.
///
/// # Errors
///
/// [`IntError::Overflow`] if it does not fit.
pub(crate) fn resize<const A: usize, const B: usize>(value: &Int<A>) -> Result<Int<B>, Error> {
    let mut bytes = Zeroizing::new([[0u8; LIMB_BYTES]; A]);
    value.to_le_bytes(bytes.as_flattened_mut())?;
    // The bytes above `B` limbs must be zero: the reader refuses them
    // otherwise, as an overflow.
    let magnitude = Int::<B>::from_le_bytes(bytes.as_flattened())?;
    Ok(if value.is_negative() {
        magnitude.neg()
    } else {
        magnitude
    })
}

/// `value` in Stage 2's secret type at `B` limbs.
///
/// # Errors
///
/// [`IntError::Overflow`] if it does not fit.
pub(crate) fn to_secret<const A: usize, const B: usize>(
    value: &Int<A>,
) -> Result<SecretInt<B>, Error> {
    Ok(SecretInt::from_public(&resize::<A, B>(value)?))
}

#[cfg(test)]
mod tests {
    //! A value that fits keeps its value and sign; one that does not is
    //! refused, at the first bit too many.

    use super::{resize, to_secret};
    use crate::error::Error;
    use prism_int::{Int, IntError};

    #[test]
    fn a_value_that_fits_is_kept_and_one_that_does_not_is_refused() {
        let overflow = Error::Int(IntError::Overflow);
        for negative in [false, true] {
            let signed = |value: Int<3>| if negative { value.neg() } else { value };
            // 2^128 − 1 is the largest magnitude of two limbs.
            let largest = signed(Int::<3>::one().shl(128).unwrap().sub(&Int::one()).unwrap());
            let narrow = resize::<3, 2>(&largest).unwrap();
            assert!(resize::<2, 3>(&narrow).unwrap() == largest);
            assert!(narrow.is_negative() == negative);
            assert!(resize::<3, 5>(&largest).unwrap().bit_length() == 128);
            let one_more = signed(Int::<3>::one().shl(128).unwrap());
            assert!(resize::<3, 2>(&one_more) == Err(overflow));
            assert!(resize::<3, 1>(&largest) == Err(overflow));
            assert!(to_secret::<3, 2>(&one_more).is_err());
            assert!(to_secret::<3, 2>(&largest).is_ok());
        }
        assert!(resize::<3, 1>(&Int::zero()).unwrap().is_zero());
        assert!(!resize::<3, 1>(&Int::zero().neg()).unwrap().is_negative());
    }
}
