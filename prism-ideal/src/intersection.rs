// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Stage 2d: the guarded intersection with a challenge ideal.
use crate::admission::{rotate, GuardedIdeal};
use crate::geometry::degree_bits;
use crate::modulus::Modulus;
use crate::{Gaussian, IdealSet, Vector};
use prism_int::{Int, SecretBit, SecretInt as Scalar};
use prism_prime::{challenge_degree, degree_is_prime};

/// A spanning intersection in O0 numerators ready for guarded Stage 2c reduction.
pub struct Intersection<const W: usize> {
    /// Carried norm Nq, marked if an invariant failed during signing.
    pub norm: Scalar<W>,
    /// First Gaussian generator.
    pub u: Vector<W>,
    /// Second Gaussian generator.
    pub v: Vector<W>,
}

/// Both equations in the challenge ring must hold before the intersection is usable.
fn challenge_checks<const W: usize, const D: usize>(
    ring: &Modulus<W, D>,
    p: &Scalar<W>,
    root: &Gaussian<W>,
    norm: &Scalar<W>,
    inverse: &Scalar<W>,
) -> SecretBit {
    let root_equation = ring.add(
        p,
        &ring.add(&ring.mul(&root[0], &root[0]), &ring.mul(&root[1], &root[1])),
    );
    root_equation
        .ct_eq(&Scalar::zero())
        .and(&ring.mul(inverse, norm).ct_eq(&ring.one))
}

impl<S: IdealSet<W, D>, const W: usize, const D: usize> GuardedIdeal<S, W, D> {
    /// The public challenge scalar is little endian as in the verifier. The ideal root
    /// is secret. Invalid roots or a failed inverse mark the reduction outputs.
    pub fn intersection(&self, scalar: &[u8], root: &Gaussian<W>) -> Option<Intersection<W>> {
        if scalar.len() != (S::CHALLENGE_BITS as usize).div_ceil(8)
            || !degree_is_prime::<S::Degree>(S::CHAIN_STEPS, scalar)
        {
            return None;
        }
        let degree =
            Int::from_le_bytes(&challenge_degree::<S::Degree>(S::CHAIN_STEPS, scalar)?).ok()?;
        if degree.bit_length() != degree_bits(S::E)? {
            return None;
        }
        let ring = Modulus::<W, D>::new(&degree)?;
        let root = root.each_ref().map(|x| ring.encode(x));
        let p = ring.encode(&self.p.resize());
        // The guard bounds nrd(v) below q at each set, so nonzero v cannot
        // belong to the challenge ideal. For prime q = 3 mod 4, its nonzero
        // Gaussian residue has invertible norm. Verify the inverse product
        // even though the public degree passed the probable-prime predicate.
        let u = &self.u;
        let v = &self.v;
        let ru = ring.residue(u, &root);
        let rv = ring.residue(v, &root);
        let norm = ring.add(&ring.mul(&rv[0], &rv[0]), &ring.mul(&rv[1], &rv[1]));
        let exponent = degree.sub(&Int::from_u64(2)).ok()?;
        let mut inv = ring.one.clone();
        for bit in (0..exponent.bit_length()).rev() {
            inv = ring.mul(&inv, &inv);
            if exponent.shr(bit).is_odd() {
                inv = ring.mul(&inv, &norm);
            }
        }
        let ok = challenge_checks(&ring, &p, &root, &norm, &inv);
        let re = ring.add(&ring.mul(&ru[0], &rv[0]), &ring.mul(&ru[1], &rv[1]));
        let im = ring.sub(&ring.mul(&ru[1], &rv[0]), &ring.mul(&ru[0], &rv[1]));
        let gamma = [re, im].map(|x| ring.centered(&ring.mul(&x, &inv)).neg());
        let jv = rotate(v);
        let mut second: Vector<W> =
            std::array::from_fn(|k| u[k].add(&gamma[0].mul(&v[k])).add(&gamma[1].mul(&jv[k])));
        let mut first = v.each_ref().map(|x| x.mul(&ring.q));
        let mut t = self.norm.mul(&ring.q);
        let invalid = ok.not();
        for entry in first.iter_mut().chain(&mut second).chain([&mut t]) {
            entry.mark_if(&invalid);
        }
        Some(Intersection {
            norm: t,
            u: first,
            v: second,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signer_fixtures::check_bit;

    #[test]
    fn challenge_requires_both_ring_equations() {
        let ring = Modulus::<1, 2>::new(&Int::from_u64(7)).unwrap();
        let encode = |n| ring.encode(&Scalar::from_u64(n));
        // In Z/7, 2 + 1² + 2² = 0, and 2·4 = 1. Vary the two
        // equations independently at the arithmetic boundary.
        for y in [1, 2] {
            for inverse in [3, 4] {
                check_bit(
                    challenge_checks(
                        &ring,
                        &encode(2),
                        &[encode(1), encode(y)],
                        &encode(2),
                        &encode(inverse),
                    ),
                    y == 2 && inverse == 4,
                );
            }
        }
    }
}
