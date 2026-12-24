// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Montgomery arithmetic modulo the public challenge degree.
use crate::geometry::inverse_odd;
use crate::{Gaussian, Vector};
use prism_int::{Int, SecretInt as Scalar};

/// Bits of headroom the modulus leaves in its width: `q < R/4`.
pub(crate) const HEADROOM_BITS: u32 = 2;

// Montgomery arithmetic for the public odd challenge degree q. R=2^(64W).
// q fits below R/4. Inputs to multiply are in [0,q), so one subtraction
// suffices after the exact division by R. Products use the constructor width.
pub(crate) struct Modulus<const W: usize, const D: usize> {
    pub(crate) q: Scalar<W>,
    inverse: Scalar<W>,
    pub(crate) one: Scalar<W>,
    r2: Scalar<W>,
}
impl<const W: usize, const D: usize> Modulus<W, D> {
    /// The arithmetic modulo `q`. It assumes, and tests, that `q` is odd,
    /// greater than one and below `R/4`: an even `q` has no Montgomery
    /// inverse, and the reductions below rest on the headroom. `None` when
    /// one of these fails. `q` is public, so the answer shows nothing of a
    /// secret. The caller also requires `q` to have the challenge degree's
    /// exact bit length, which this type does not need.
    pub(crate) fn new(q: &Int<W>) -> Option<Self> {
        let one = Int::<W>::one();
        let width = u32::try_from(64 * W).ok()?;
        let fits = q.bit_length() <= width - HEADROOM_BITS;
        if !q.is_odd() || q <= &one || !fits {
            return None;
        }
        // R modulo q, from R/2 doubled: R itself does not fit the width.
        let half = one.shl(width - 1).ok()?.rem_euclid(q).ok()?;
        let r = half.shl(1).ok()?.rem_euclid(q).ok()?;
        let mut r2 = r.clone();
        for _ in 0..width {
            r2 = r2.shl(1).ok()?;
            if &r2 >= q {
                r2 = r2.sub(q).ok()?;
            }
        }
        let q = Scalar::from_public(q);
        let inverse = inverse_odd(&q);
        Some(Self {
            q,
            inverse,
            one: Scalar::from_public(&r),
            r2: Scalar::from_public(&r2),
        })
    }
    pub(crate) fn mul(&self, x: &Scalar<W>, y: &Scalar<W>) -> Scalar<W> {
        let t = x.resize::<D>().mul(&y.resize());
        let lo = t.truncate::<W>().mul_low(&self.inverse);
        // Subtractive REDC avoids materializing -inverse modulo R.
        let d = t.sub(&self.q.resize::<D>().mul(&lo.resize()));
        let z = d.shr((64 * W) as u32).resize::<W>();
        Scalar::select(&z, &z.add(&self.q), &z.is_negative())
    }
    pub(crate) fn add(&self, x: &Scalar<W>, y: &Scalar<W>) -> Scalar<W> {
        let z = x.add(y);
        Scalar::select(&z.sub(&self.q), &z, &z.ct_lt(&self.q))
    }
    pub(crate) fn sub(&self, x: &Scalar<W>, y: &Scalar<W>) -> Scalar<W> {
        let z = x.sub(y);
        Scalar::select(&z, &z.add(&self.q), &z.is_negative())
    }
    pub(crate) fn encode(&self, x: &Scalar<W>) -> Scalar<W> {
        // Encoded coordinates can be wider than q. Fold all W limbs before REDC.
        let mut r = Scalar::zero();
        for bit in (0..W * u64::BITS as usize).rev() {
            r = self.add(&r, &r);
            r = Scalar::select(&r, &self.add(&r, &Scalar::one()), &x.magnitude_bit(bit));
        }
        let r = Scalar::select(&r, &self.sub(&Scalar::zero(), &r), &x.is_negative());
        self.mul(&r, &self.r2)
    }
    pub(crate) fn centered(&self, r: &Scalar<W>) -> Scalar<W> {
        let x = self.mul(r, &Scalar::one());
        Scalar::select(&x, &x.sub(&self.q), &self.q.shr(1).ct_lt(&x))
    }
    pub(crate) fn residue(&self, w: &Vector<W>, root: &Gaussian<W>) -> Gaussian<W> {
        let [a, b, c, d] = w.each_ref().map(|v| self.encode(v));
        [
            self.add(
                &self.sub(&a, &self.mul(&c, &root[0])),
                &self.mul(&d, &root[1]),
            ),
            self.sub(
                &self.sub(&b, &self.mul(&c, &root[1])),
                &self.mul(&d, &root[0]),
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signer_fixtures::check_bit;

    type Ring = Modulus<2, 4>;

    #[test]
    fn a_modulus_is_odd_above_one_and_below_a_quarter_of_the_radix() {
        let power = |bits: u32| Int::<2>::one().shl(bits).unwrap();
        let below = |bits: u32| power(bits).sub(&Int::one()).unwrap();
        // 2^126 − 1 is the largest value with two bits of headroom in
        // 128, and it is odd.
        assert!(Ring::new(&below(126)).is_some());
        assert!(Ring::new(&Int::from_u64(3)).is_some());
        assert!(Ring::new(&below(127)).is_none());
        assert!(Ring::new(&power(125)).is_none());
        assert!(Ring::new(&Int::from_u64(1)).is_none());
        assert!(Ring::new(&Int::from_u64(0)).is_none());
        assert!(Ring::new(&Int::from_i64(-7)).is_none());
    }

    // The large corpus exercises ordinary residues. Exhaust the small
    // ring so that q, floor(q/2) and their neighbors are actual sums
    // and decoded values in the test.
    #[test]
    fn residues_add_subtract_and_center_at_the_boundaries() {
        let ring = Ring::new(&Int::from_u64(7)).unwrap();
        let residue = |x| Scalar::from_u64(x);
        for x in 0..7 {
            for y in 0..7 {
                check_bit(
                    ring.add(&residue(x), &residue(y))
                        .ct_eq(&residue((x + y) % 7)),
                    true,
                );
                check_bit(
                    ring.sub(&residue(x), &residue(y))
                        .ct_eq(&residue((x + 7 - y) % 7)),
                    true,
                );
            }
        }
        for x in -10i64..=10 {
            let r = x.rem_euclid(7);
            let expected = if r > 3 { r - 7 } else { r };
            let got = ring.centered(&ring.encode(&Scalar::from_i64(x)));
            check_bit(got.ct_eq(&Scalar::from_i64(expected)), true);
        }
    }

    #[test]
    fn products_agree_with_small_integers() {
        let q = 1_000_003u64;
        let ring = Ring::new(&Int::from_u64(q)).unwrap();
        let encode = |x: u64| ring.encode(&Scalar::from_u64(x));
        for (x, y) in [(2, 3), (999_999, 1_000_002), (123_456, 654_321), (0, 5)] {
            let product = ring.centered(&ring.mul(&encode(x), &encode(y)));
            let expected = i64::try_from(x * y % q).unwrap();
            let centred = if expected > i64::try_from(q / 2).unwrap() {
                expected - i64::try_from(q).unwrap()
            } else {
                expected
            };
            check_bit(product.ct_eq(&Scalar::from_i64(centred)), true);
        }
    }
}
