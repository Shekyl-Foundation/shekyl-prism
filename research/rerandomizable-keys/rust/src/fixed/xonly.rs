// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Abscissa-only arithmetic for the fixed-work walk.
//!
//! The formulas are [`crate::xonly`]'s. What differs is that nothing
//! here reads a value to decide what to do: a ladder swaps by a mask, a
//! chain reports a bad kernel as a mask and goes on, and the shape of
//! every loop follows from public numbers alone (the set's `e` and `f`).
//! Nothing here allocates.

use super::field::{Fe, Mask};

/// A point by its abscissa, `(X : Z)`.
#[derive(Clone, Copy)]
pub struct Point<F> {
    /// `X`.
    pub x: F,
    /// `Z`.
    pub z: F,
}

impl<F: Fe> Point<F> {
    /// `(x : 1)`.
    pub fn affine(x: F) -> Self {
        Self { x, z: F::one() }
    }

    /// `set` when the mask is set, and `clear` otherwise.
    pub fn select(clear: Self, set: Self, mask: Mask) -> Self {
        Self {
            x: F::select(clear.x, set.x, mask),
            z: F::select(clear.z, set.z, mask),
        }
    }

    fn cond_swap(left: &mut Self, right: &mut Self, mask: Mask) {
        F::cond_swap(&mut left.x, &mut right.x, mask);
        F::cond_swap(&mut left.z, &mut right.z, mask);
    }
}

/// A Montgomery curve by `(a24 : c24) = (A + 2 : 4)`, in any scaling.
#[derive(Clone, Copy)]
pub struct Curve<F> {
    /// `(A + 2)·C`.
    pub a24: F,
    /// `4·C`.
    pub c24: F,
}

impl<F: Fe> Curve<F> {
    /// The curve `y² = x³ + A·x² + x`.
    pub fn from_coefficient(a: F) -> Self {
        Self {
            a24: a.add(F::from_pair(2, 0)),
            c24: F::from_pair(4, 0),
        }
    }

    /// `A = 4·a24/c24 − 2`, and whether `c24` is zero. With `c24` zero
    /// the value is `−2`.
    pub fn coefficient(self) -> (F, Mask) {
        let quotient = self.a24.mul(self.c24.invert());
        let four = quotient.add(quotient);
        let four = four.add(four);
        (four.sub(F::from_pair(2, 0)), self.c24.is_zero())
    }
}

/// `[2]P`.
pub fn double<F: Fe>(curve: Curve<F>, point: Point<F>) -> Point<F> {
    let minus = point.x.sub(point.z).square();
    let plus = point.x.add(point.z).square();
    // 4·X·Z
    let cross = plus.sub(minus);
    let scaled = curve.c24.mul(minus);
    Point {
        x: scaled.mul(plus),
        z: cross.mul(scaled.add(curve.a24.mul(cross))),
    }
}

/// `[2^count]P`. `count` is public.
pub fn double_times<F: Fe>(curve: Curve<F>, mut point: Point<F>, count: u32) -> Point<F> {
    for _ in 0..count {
        point = double(curve, point);
    }
    point
}

/// `P + Q`, given the abscissa of `P − Q`.
pub fn add<F: Fe>(left: Point<F>, right: Point<F>, difference: Point<F>) -> Point<F> {
    let first = left.x.add(left.z).mul(right.x.sub(right.z));
    let second = left.x.sub(left.z).mul(right.x.add(right.z));
    Point {
        x: difference.z.mul(first.add(second).square()),
        z: difference.x.mul(first.sub(second).square()),
    }
}

/// `[k]P` for a public positive integer, by the Montgomery ladder. The
/// branches are on `k`, which is the set's cofactor.
pub fn multiply_public<F: Fe>(curve: Curve<F>, point: Point<F>, k: u64) -> Point<F> {
    if k == 0 {
        return Point {
            x: F::one(),
            z: F::zero(),
        };
    }
    let top = 63 - k.leading_zeros();
    // (r0, r1) = ([m]P, [m+1]P)
    let mut r0 = point;
    let mut r1 = double(curve, point);
    for shift in (0..top).rev() {
        if (k >> shift) & 1 == 1 {
            r0 = add(r0, r1, point);
            r1 = double(curve, r1);
        } else {
            r1 = add(r0, r1, point);
            r0 = double(curve, r0);
        }
    }
    r0
}

/// The longest scalar of the walk, in bytes: `e` bits at `p664`.
pub const SCALAR_LEN: usize = 84;

/// A secret scalar of a public number of bits, as bytes, least
/// significant first.
#[derive(Clone, Copy)]
pub struct Scalar {
    /// The bytes; those past the last bit are not read.
    pub bytes: [u8; SCALAR_LEN],
    /// How many bits the ladder takes. Public.
    pub bits: u32,
}

impl Scalar {
    /// Bit `index` as a mask.
    fn bit(&self, index: u32) -> Mask {
        let byte = self.bytes[index as usize / 8];
        Mask::from_bit(u64::from(byte >> (index % 8)))
    }
}

/// `P + [k]Q`, given the abscissas of `P`, `Q` and `P − Q`. One
/// differential addition and one doubling a bit, whatever the bit.
pub fn three_point_ladder<F: Fe>(
    curve: Curve<F>,
    scalar: &Scalar,
    base: Point<F>,
    step: Point<F>,
    difference: Point<F>,
) -> Point<F> {
    // Before bit j: r0 = [2^j]Q, r1 = P + [k mod 2^j]Q, r2 = r1 − r0.
    // A set bit replaces r1 by r0 + r1; a clear one replaces r2 by
    // r0 + r2. Both are "add r0 to one of the pair, the other being the
    // difference", so the pair is swapped around one addition.
    let mut r0 = step;
    let mut r1 = base;
    let mut r2 = difference;
    for index in 0..scalar.bits {
        let clear = scalar.bit(index).negated();
        Point::cond_swap(&mut r1, &mut r2, clear);
        r1 = add(r0, r1, r2);
        Point::cond_swap(&mut r1, &mut r2, clear);
        r0 = double(curve, r0);
    }
    r1
}

/// The codomain of the isogeny of degree 2 with kernel `⟨(α, 0)⟩`: the
/// coefficient `2·(1 − 2α²)`; and whether the kernel point is `(0, 0)`
/// or infinity, in which case the value is not a curve of the walk.
fn two_isogeny_codomain<F: Fe>(kernel: Point<F>) -> (Curve<F>, Mask) {
    // (A′ + 2)/4 = 1 − α² = (Z² − X²)/Z²
    let z2 = kernel.z.square();
    let curve = Curve {
        a24: z2.sub(kernel.x.square()),
        c24: z2,
    };
    (curve, kernel.x.is_zero().or(kernel.z.is_zero()))
}

/// The image of a point under `x → x·(α·x − 1)/(x − α)`.
fn two_isogeny_point<F: Fe>(kernel: Point<F>, point: Point<F>) -> Point<F> {
    // X′ = X·(X·Xk − Z·Zk), Z′ = Z·(X·Zk − Z·Xk)
    Point {
        x: point
            .x
            .mul(point.x.mul(kernel.x).sub(point.z.mul(kernel.z))),
        z: point
            .z
            .mul(point.x.mul(kernel.z).sub(point.z.mul(kernel.x))),
    }
}

/// The deepest the strategy's stack gets: `⌈log₂ 664⌉ + 1`, with room.
const STACK: usize = 16;

/// The isogeny with kernel `⟨K⟩`, `K` of order `2^n`, as `n` steps of
/// degree 2 by the balanced strategy of [`crate::xonly::chain`]: the
/// codomain, with `images` replaced by their images, and whether any
/// step's kernel was `(0, 0)` or infinity.
///
/// The strategy is a function of `n` alone. The recursion of the
/// variable-time chain is a stack here: the top entry is a point of
/// order `2^h`; when `h` is above one, the point of order `2^⌊h/2⌋`
/// under it is pushed; when `h` is one, it is the kernel of a step, and
/// every entry below loses one from its `h`.
pub fn chain<F: Fe>(
    mut curve: Curve<F>,
    kernel: Point<F>,
    n: u32,
    images: &mut [Point<F>],
) -> (Curve<F>, Mask) {
    let mut bad = Mask::NONE;
    if n == 0 {
        return (curve, bad);
    }
    let mut points = [kernel; STACK];
    let mut heights = [0u32; STACK];
    heights[0] = n;
    let mut depth = 1usize;
    while depth > 0 {
        let top = depth - 1;
        let height = heights[top];
        if height > 1 {
            // Public: the stack holds ⌈log₂ n⌉ + 1 entries at most.
            if depth == STACK {
                return (curve, Mask::public(true));
            }
            let low = height / 2;
            points[depth] = double_times(curve, points[top], height - low);
            heights[depth] = low;
            depth += 1;
        } else {
            let step = points[top];
            let (codomain, wrong) = two_isogeny_codomain(step);
            bad = bad.or(wrong);
            depth -= 1;
            for index in 0..depth {
                points[index] = two_isogeny_point(step, points[index]);
                heights[index] -= 1;
            }
            for image in images.iter_mut() {
                *image = two_isogeny_point(step, *image);
            }
            curve = codomain;
        }
    }
    (curve, bad)
}

/// The biquadratic forms `(Bxx, Bxz, Bzz)` of the curve `A` at two
/// points: the abscissas of `P ± Q` are the roots in `X/Z` of
/// `Bzz·X² − 2·Bxz·X·Z + Bxx·Z² = 0`.
fn biquadratic<F: Fe>(a: F, left: Point<F>, right: Point<F>) -> (F, F, F) {
    let xx = left.x.mul(right.x);
    let zz = left.z.mul(right.z);
    let xz = left.x.mul(right.z);
    let zx = left.z.mul(right.x);
    let bxx = xx.sub(zz).square();
    let bzz = xz.sub(zx).square();
    let two_a = a.add(a);
    let bxz = xx.add(zz).mul(xz.add(zx)).add(two_a.mul(xx).mul(zz));
    (bxx, bxz, bzz)
}

/// The two abscissas of `P ± Q`, each as one field element, and whether
/// they are not two field elements: the discriminant has no root, or
/// `Bzz` is zero.
pub fn sum_and_difference<F: Fe>(a: F, left: Point<F>, right: Point<F>) -> ([F; 2], Mask) {
    let (bxx, bxz, bzz) = biquadratic(a, left, right);
    let (root, found) = bxz.square().sub(bxx.mul(bzz)).sqrt();
    let inverse = bzz.invert();
    (
        [bxz.add(root).mul(inverse), bxz.sub(root).mul(inverse)],
        found.negated().or(bzz.is_zero()),
    )
}
