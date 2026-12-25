// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Abscissa-only arithmetic on Montgomery curves: this crate's own.
//!
//! Doubling, differential addition, the ladder by a small integer, the
//! three-point ladder, the isogeny of degree 2 and the chain of degree
//! `2^n`. Variable time.
//!
//! A point is `(X : Z)` and a curve is `((A + 2)·C : 4·C)`. Every
//! function here that returns either one passes it through the caller's
//! [`Scale`]. With [`Scale::none`] that is the identity. With a source of
//! factors it multiplies both coordinates by a nonzero factor, which
//! changes no point and no curve; the walk's bytes must not change
//! either.

use prism_field::Field;

/// A point by its abscissa, `(X : Z)`. `Z = 0` is the point at infinity.
#[derive(Clone, Copy, Debug)]
pub struct Point<F> {
    /// `X`.
    pub x: F,
    /// `Z`.
    pub z: F,
}

impl<F: Field> Point<F> {
    /// `(x : 1)`.
    pub fn affine(x: F) -> Self {
        Self { x, z: F::one() }
    }

    /// `Z = 0`.
    pub fn is_infinity(self) -> bool {
        self.z.is_zero()
    }

    /// The same abscissa, in any scaling. Infinity equals only infinity.
    pub fn same(self, other: Self) -> bool {
        if self.is_infinity() || other.is_infinity() {
            return self.is_infinity() && other.is_infinity();
        }
        self.x.mul(other.z).same(other.x.mul(self.z))
    }

    /// `X/Z`, or `None` at infinity.
    pub fn x_affine(self) -> Option<F> {
        Some(self.x.mul(self.z.inv()?))
    }

    /// The point `(0, 0)`: `X = 0` and `Z ≠ 0`.
    pub fn is_zero_zero(self) -> bool {
        self.x.is_zero() && !self.z.is_zero()
    }
}

/// A Montgomery curve by `(a24 : c24) = (A + 2 : 4)`, in any scaling.
#[derive(Clone, Copy, Debug)]
pub struct Curve<F> {
    /// `(A + 2)·C`.
    pub a24: F,
    /// `4·C`.
    pub c24: F,
}

impl<F: Field> Curve<F> {
    /// The curve `y² = x³ + A·x² + x`.
    pub fn from_coefficient(a: F) -> Self {
        Self {
            a24: a.add(F::from_u64(2)),
            c24: F::from_u64(4),
        }
    }

    /// `A = 4·a24/c24 − 2`, or `None` when `c24 = 0`.
    pub fn coefficient(self) -> Option<F> {
        let quotient = self.a24.mul(self.c24.inv()?);
        Some(quotient.mul(F::from_u64(4)).sub(F::from_u64(2)))
    }
}

/// Where projective values are rescaled.
///
/// The walk is a function of points and curves. This is how a test shows
/// that the implementation is too: it supplies factors, and every
/// projective value the arithmetic returns is multiplied by one.
pub struct Scale<'a, F> {
    draw: Option<&'a mut dyn FnMut() -> F>,
}

impl<'a, F: Field> Scale<'a, F> {
    /// No rescaling.
    pub fn none() -> Self {
        Self { draw: None }
    }

    /// Rescale by the factors `draw` returns. A zero factor is replaced by one.
    pub fn with(draw: &'a mut dyn FnMut() -> F) -> Self {
        Self { draw: Some(draw) }
    }

    fn factor(&mut self) -> Option<F> {
        let draw = self.draw.as_mut()?;
        let factor = draw();
        Some(if factor.is_zero() { F::one() } else { factor })
    }

    /// The same point, in another scaling when factors are supplied.
    pub fn point(&mut self, point: Point<F>) -> Point<F> {
        match self.factor() {
            None => point,
            Some(factor) => Point {
                x: point.x.mul(factor),
                z: point.z.mul(factor),
            },
        }
    }

    /// The same curve, in another scaling when factors are supplied.
    pub fn curve(&mut self, curve: Curve<F>) -> Curve<F> {
        match self.factor() {
            None => curve,
            Some(factor) => Curve {
                a24: curve.a24.mul(factor),
                c24: curve.c24.mul(factor),
            },
        }
    }
}

/// `[2]P`.
pub fn double<F: Field>(curve: Curve<F>, point: Point<F>, scale: &mut Scale<'_, F>) -> Point<F> {
    let minus = point.x.sub(point.z).square();
    let plus = point.x.add(point.z).square();
    // 4·X·Z
    let cross = plus.sub(minus);
    let scaled = curve.c24.mul(minus);
    scale.point(Point {
        x: scaled.mul(plus),
        z: cross.mul(scaled.add(curve.a24.mul(cross))),
    })
}

/// `[2^count]P`.
pub fn double_times<F: Field>(
    curve: Curve<F>,
    mut point: Point<F>,
    count: u32,
    scale: &mut Scale<'_, F>,
) -> Point<F> {
    for _ in 0..count {
        point = double(curve, point, scale);
    }
    point
}

/// `P + Q`, given the abscissa of `P − Q`.
pub fn add<F: Field>(
    left: Point<F>,
    right: Point<F>,
    difference: Point<F>,
    scale: &mut Scale<'_, F>,
) -> Point<F> {
    let first = left.x.add(left.z).mul(right.x.sub(right.z));
    let second = left.x.sub(left.z).mul(right.x.add(right.z));
    scale.point(Point {
        x: difference.z.mul(first.add(second).square()),
        z: difference.x.mul(first.sub(second).square()),
    })
}

/// `[k]P` for a small positive integer, by the Montgomery ladder.
/// `k = 0` gives infinity.
pub fn multiply_small<F: Field>(
    curve: Curve<F>,
    point: Point<F>,
    k: u64,
    scale: &mut Scale<'_, F>,
) -> Point<F> {
    if k == 0 {
        return Point {
            x: F::one(),
            z: F::zero(),
        };
    }
    let top = 63 - k.leading_zeros();
    // (r0, r1) = ([m]P, [m+1]P)
    let mut r0 = point;
    let mut r1 = double(curve, point, scale);
    for shift in (0..top).rev() {
        if (k >> shift) & 1 == 1 {
            r0 = add(r0, r1, point, scale);
            r1 = double(curve, r1, scale);
        } else {
            r1 = add(r0, r1, point, scale);
            r0 = double(curve, r0, scale);
        }
    }
    r0
}

/// `P + [k]Q`, given the abscissas of `P`, `Q` and `P − Q`; `k` as bits,
/// least significant first.
pub fn three_point_ladder<F: Field>(
    curve: Curve<F>,
    bits: &[bool],
    base: Point<F>,
    step: Point<F>,
    difference: Point<F>,
    scale: &mut Scale<'_, F>,
) -> Point<F> {
    // Before bit j: r0 = [2^j]Q, r1 = P + [k mod 2^j]Q, r2 = r1 − r0.
    let mut r0 = step;
    let mut r1 = base;
    let mut r2 = difference;
    for bit in bits {
        if *bit {
            r1 = add(r0, r1, r2, scale);
        } else {
            r2 = add(r0, r2, r1, scale);
        }
        r0 = double(curve, r0, scale);
    }
    r1
}

/// The codomain of the isogeny of degree 2 with kernel `⟨(α, 0)⟩`,
/// `α ≠ 0`: the coefficient `2·(1 − 2α²)` (B.5).
///
/// `None` when the kernel point is `(0, 0)` or infinity. The map sends
/// both other points of order 2 to `(0, 0)`, so the codomain's `(0, 0)`
/// is the kernel of the dual.
pub fn two_isogeny_codomain<F: Field>(
    kernel: Point<F>,
    scale: &mut Scale<'_, F>,
) -> Option<Curve<F>> {
    if kernel.x.is_zero() || kernel.z.is_zero() {
        return None;
    }
    // (A′ + 2)/4 = 1 − α² = (Z² − X²)/Z²
    let z2 = kernel.z.square();
    Some(scale.curve(Curve {
        a24: z2.sub(kernel.x.square()),
        c24: z2,
    }))
}

/// The image of a point under `x → x·(α·x − 1)/(x − α)`.
pub fn two_isogeny_point<F: Field>(
    kernel: Point<F>,
    point: Point<F>,
    scale: &mut Scale<'_, F>,
) -> Point<F> {
    // X′ = X·(X·Xk − Z·Zk), Z′ = Z·(X·Zk − Z·Xk)
    scale.point(Point {
        x: point
            .x
            .mul(point.x.mul(kernel.x).sub(point.z.mul(kernel.z))),
        z: point
            .z
            .mul(point.x.mul(kernel.z).sub(point.z.mul(kernel.x))),
    })
}

/// The isogeny with kernel `⟨K⟩`, `K` of order `2^n`, as `n` steps of
/// degree 2 by a balanced strategy: the codomain and the images of
/// `points`.
///
/// `None` when a step's kernel is `(0, 0)` or infinity. The caller sees
/// that the first step's is not; after any step `(0, 0)` is the dual's
/// kernel, which a cyclic chain never takes.
pub fn chain<F: Field>(
    curve: Curve<F>,
    kernel: Point<F>,
    n: u32,
    points: &[Point<F>],
    scale: &mut Scale<'_, F>,
) -> Option<(Curve<F>, Vec<Point<F>>)> {
    if n == 0 {
        return Some((curve, points.to_vec()));
    }
    if n == 1 {
        let codomain = two_isogeny_codomain(kernel, scale)?;
        let images = points
            .iter()
            .map(|point| two_isogeny_point(kernel, *point, scale))
            .collect();
        return Some((codomain, images));
    }
    let low = n / 2;
    let first_kernel = double_times(curve, kernel, n - low, scale);
    let mut carried = Vec::with_capacity(points.len() + 1);
    carried.push(kernel);
    carried.extend_from_slice(points);
    let (middle, images) = chain(curve, first_kernel, low, &carried, scale)?;
    let (pushed_kernel, rest) = images.split_first()?;
    chain(middle, *pushed_kernel, n - low, rest, scale)
}

/// The biquadratic forms `(Bxx, Bxz, Bzz)` of the curve `A` at two
/// points: the abscissas of `P ± Q` are the roots in `X/Z` of
/// `Bzz·X² − 2·Bxz·X·Z + Bxx·Z² = 0`.
pub fn biquadratic<F: Field>(a: F, left: Point<F>, right: Point<F>) -> (F, F, F) {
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

/// The two abscissas of `P ± Q`, each as one field element, or `None`
/// when they are not both finite field elements (`P = ±Q`) or the
/// discriminant has no root.
pub fn sum_and_difference<F: Field>(a: F, left: Point<F>, right: Point<F>) -> Option<[F; 2]> {
    let (bxx, bxz, bzz) = biquadratic(a, left, right);
    let root = bxz.square().sub(bxx.mul(bzz)).sqrt()?;
    let inverse = bzz.inv()?;
    Some([bxz.add(root).mul(inverse), bxz.sub(root).mul(inverse)])
}
