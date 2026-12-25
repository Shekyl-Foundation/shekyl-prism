// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F3: the probable-prime test, which is the verifier's.

use prism_field::DegreeWidth;
use prism_int::{Int, IntError};
use zeroize::Zeroizing;

use crate::error::Error;

/// Whether `n` passes Baillie–PSW: the test of `prism-prime`, which the
/// verifier uses for the challenge degree, called here and not copied.
///
/// It is deterministic and draws nothing. `W` is the width the test is
/// compiled at. "Prime" is the test's verdict: no composite that passes
/// is known, and none is proved not to exist. A negative integer, zero
/// and one are not prime.
///
/// # Errors
///
/// [`IntError::Overflow`] if `n` is longer than `W`. The test answers
/// "not prime" for bytes that do not fit its width, and that must not be
/// taken for a verdict on `n`.
pub fn is_probable_prime<W: DegreeWidth, const N: usize>(n: &Int<N>) -> Result<bool, Error> {
    if n.is_negative() {
        return Ok(false);
    }
    let bits = usize::try_from(n.bit_length()).map_err(|_| IntError::Count)?;
    if bits > W::BITS {
        return Err(Error::Int(IntError::Overflow));
    }
    let mut limbs = Zeroizing::new([[0u8; 8]; N]);
    let bytes = limbs.as_flattened_mut();
    n.to_le_bytes(bytes)?;
    // The test takes a slice of any length whose value fits its width.
    let used = bits.div_ceil(8);
    let digits = bytes.get(..used).ok_or(IntError::Overflow)?;
    Ok(prism_prime::is_baillie_psw::<W>(digits))
}
