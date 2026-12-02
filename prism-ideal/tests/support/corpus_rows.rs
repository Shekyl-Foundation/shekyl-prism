// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The text of the public corpora, as secret integers.
//!
//! Shared by the crate's corpus tests and the stage 2c example, so the two
//! read a row the same way. A field is a hexadecimal magnitude with an
//! optional leading minus sign.
use prism_int::SecretInt;

/// The magnitude of a field, little endian.
pub(crate) fn magnitude(hex: &str) -> Vec<u8> {
    hex.trim_start_matches('-')
        .as_bytes()
        .rchunks(2)
        .map(|chunk| u8::from_str_radix(std::str::from_utf8(chunk).unwrap(), 16).unwrap())
        .collect()
}

/// A field as a signed integer of `W` limbs.
pub(crate) fn scalar<const W: usize>(hex: &str) -> SecretInt<W> {
    let x = SecretInt::from_le_bytes(&magnitude(hex));
    if hex.starts_with('-') {
        x.neg()
    } else {
        x
    }
}

/// One row of a reduction corpus, `vectors/<set>.txt`: the class token, the
/// carried norm, the starting pair, and the twelve values the oracle
/// recorded (the reduced pair, then the form).
pub(crate) struct ReductionRow<const W: usize> {
    pub(crate) class: String,
    pub(crate) norm: SecretInt<W>,
    pub(crate) u: [SecretInt<W>; 4],
    pub(crate) v: [SecretInt<W>; 4],
    // CLIPPY: dead_code. The example times a row and does not compare its
    // result; the crate's corpus tests do.
    #[allow(dead_code)]
    pub(crate) expected: Vec<SecretInt<W>>,
}

/// Values of a reduction row after its class token.
const REDUCTION_OUTPUTS: usize = 12;

impl<const W: usize> ReductionRow<W> {
    pub(crate) fn parse(line: &str) -> Self {
        let mut fields = line.split_whitespace();
        let class = fields.next().expect("class token").to_owned();
        let mut values = fields.map(scalar);
        let norm = values.next().expect("norm");
        let u = std::array::from_fn(|_| values.next().expect("first vector"));
        let v = std::array::from_fn(|_| values.next().expect("second vector"));
        let expected: Vec<_> = values.collect();
        assert_eq!(expected.len(), REDUCTION_OUTPUTS);
        Self {
            class,
            norm,
            u,
            v,
            expected,
        }
    }
}
