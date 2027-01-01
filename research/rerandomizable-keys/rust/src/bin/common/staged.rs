// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The variable-time walk from a checked key, stage by stage, for the
//! binaries that time it and count its operations.
//!
//! It is `CheckedKey::rerandomize` with nothing traced, written out from
//! the same public functions in the same order, and it tells `lap` when
//! each stage ends. The stages are the fixed-work walk's
//! (`fixed::Stage`). A caller compares the bytes with the walk's own.

use prism_field::ParameterSet;
use rerandomizable_keys_walk::fixed::{Stage, SECOND_POINT_BOUND};
use rerandomizable_keys_walk::stream::{fields, stream};
use rerandomizable_keys_walk::walk::{
    row_1_direction, row_2_start, row_3_sign, row_4_second_point, row_5_difference,
    row_6_endpoint_model, row_7_excluded, row_8_derived_basis,
};
use rerandomizable_keys_walk::xonly::{
    chain, multiply_small, three_point_ladder, Curve, Point, Scale,
};
use rerandomizable_keys_walk::CheckedKey;

/// The derived key's bytes and row 4's `n`. Panics on a refusal: the
/// callers walk from test keys with tweaks that do not refuse.
pub fn walk<L: ParameterSet>(
    key: &CheckedKey<L>,
    tweak: &[u8],
    lap: &mut dyn FnMut(Stage),
) -> (Vec<u8>, u16) {
    let scale = &mut Scale::none();
    let bytes = stream::<L>(key.as_bytes(), tweak).expect("a stream");
    let drawn = fields::<L>(&bytes).expect("three fields");
    lap(Stage::Stream);

    let start = row_2_start(key, drawn.d);
    let curve = Curve::from_coefficient(start.a);
    let direction = row_1_direction(start, drawn.d, &drawn.k1);
    lap(Stage::Rows1And2);
    let kernel = direction.kernel(curve, scale);
    lap(Stage::Hop1Ladder);
    let (codomain, images) =
        chain(curve, kernel, L::E, &[direction.complement], scale).expect("hop 1");
    lap(Stage::Hop1Chain);
    let raw = codomain.coefficient().expect("a curve");
    let (a1, q2) = row_3_sign::<L>(raw, images[0], scale);
    lap(Stage::Row3);
    assert!(!row_7_excluded(a1), "a walk that does not refuse");
    lap(Stage::Row7);

    let curve_1 = Curve::from_coefficient(a1);
    let (n, x_n) = row_4_second_point::<L>(a1, SECOND_POINT_BOUND).expect("a second point");
    lap(Stage::Row4);
    let p2 = multiply_small(curve_1, Point::affine(x_n), L::COFACTOR.value(), scale);
    lap(Stage::Cofactor);
    let d2 = row_5_difference::<L>(a1, p2, q2).expect("two abscissas");
    lap(Stage::Row5);
    let kernel_2 = three_point_ladder(curve_1, &drawn.k2, p2, q2, Point::affine(d2), scale);
    lap(Stage::Hop2Ladder);
    let (codomain, _) = chain(curve_1, kernel_2, L::E, &[], scale).expect("hop 2");
    let a_end = codomain.coefficient().expect("a curve");
    lap(Stage::Hop2Chain);
    assert!(!row_7_excluded(a_end), "a walk that does not refuse");
    lap(Stage::Row7);
    let derived = row_6_endpoint_model::<L>(a_end).expect("six coefficients");
    lap(Stage::Row6);
    let bytes = L::ext_encode(derived);
    lap(Stage::Verdict);
    row_8_derived_basis::<L>(&bytes).expect("a basis");
    lap(Stage::Row8);
    (bytes, n)
}
