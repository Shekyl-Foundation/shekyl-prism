// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The fp2 order and the least-coefficient rule (`SPEC.md`, notation and B.2).

use core::cmp::Ordering;
use prism_field::{Field, ParameterSet};

/// The fp2 order: the real components as integers in `[0, p)` first,
/// then the imaginary ones.
///
/// The encoding is little-endian, so each component is compared from its
/// most significant byte. Comparing the encodings as byte strings is a
/// different order.
pub fn compare<L: ParameterSet>(left: L::Ext, right: L::Ext) -> Ordering {
    let (left, right) = (L::ext_encode(left), L::ext_encode(right));
    let width = L::FP_LEN;
    for component in 0..2 {
        let (start, end) = (component * width, (component + 1) * width);
        for index in (start..end).rev() {
            match left[index].cmp(&right[index]) {
                Ordering::Equal => {}
                other => return other,
            }
        }
    }
    Ordering::Equal
}

/// `left < right` in the fp2 order.
pub fn less<L: ParameterSet>(left: L::Ext, right: L::Ext) -> bool {
    compare::<L>(left, right) == Ordering::Less
}

/// The lesser of two elements.
pub fn lesser<L: ParameterSet>(left: L::Ext, right: L::Ext) -> L::Ext {
    if less::<L>(right, left) {
        right
    } else {
        left
    }
}

/// `j` is 0 or 1728: `A = 0`, `A² = 3` or `2·A² = 9`.
pub fn excluded_class<F: Field>(a: F) -> bool {
    let square = a.square();
    a.is_zero() || square.same(F::from_u64(3)) || square.add(square).same(F::from_u64(9))
}

/// The two roots of `x² + A·x + 1`, or `None` when `A² − 4` is not a square.
pub fn two_torsion_roots<F: Field>(a: F) -> Option<[F; 2]> {
    let root = a.square().sub(F::from_u64(4)).sqrt()?;
    let half = F::from_u64(2).inv()?;
    Some([root.sub(a).mul(half), root.negate().sub(a).mul(half)])
}

/// The Montgomery coefficients of the class of `A` (B.2): `±A`, and
/// `±(3α + A)/λ` for each root `α` of `x² + A·x + 1` whose
/// `λ = √(α² − 1)` is in the field. `None` when `A² − 4` is not a square.
pub fn class_coefficients<F: Field>(a: F) -> Option<Vec<F>> {
    let mut found = vec![a, a.negate()];
    for alpha in two_torsion_roots(a)? {
        let Some(lambda) = alpha.square().sub(F::one()).sqrt() else {
            continue;
        };
        let Some(inverse) = lambda.inv() else {
            continue;
        };
        let moved = alpha.mul(F::from_u64(3)).add(a).mul(inverse);
        found.push(moved);
        found.push(moved.negate());
    }
    Some(found)
}

/// The least element of a non-empty list, in the fp2 order.
pub fn least<L: ParameterSet>(values: &[L::Ext]) -> Option<L::Ext> {
    let mut values = values.iter().copied();
    let first = values.next()?;
    Some(values.fold(first, |best, value| lesser::<L>(best, value)))
}
