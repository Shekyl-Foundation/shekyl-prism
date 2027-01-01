// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The inputs of part 4's tests and structural runs: tweaks from a seed,
//! and the walks at the edges of the drawn values. Variable time; no
//! walk calls this.

use super::xonly::SCALAR_LEN;
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::Shake256;

/// Tweak `index` of the list a seed names: SHAKE256 of a label, the seed
/// and the index.
pub fn tweak(seed: u64, index: u64) -> [u8; 32] {
    let mut hash = Shake256::default();
    hash.update(b"shekyl-prism-rerand-part4-tweaks");
    hash.update(&seed.to_le_bytes());
    hash.update(&index.to_le_bytes());
    let mut out = [0u8; 32];
    hash.finalize_xof().read(&mut out);
    out
}

/// A walk given by its drawn values (`SPEC.md` B.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// `d`.
    pub d: u8,
    /// `k₁`, little-endian.
    pub k1: [u8; SCALAR_LEN],
    /// `k₂`, little-endian.
    pub k2: [u8; SCALAR_LEN],
}

/// The four scalars of `bits` bits at the edges: 0, 1, all ones, and the
/// top bit alone.
fn scalars(bits: u32) -> [[u8; SCALAR_LEN]; 4] {
    let mut out = [[0u8; SCALAR_LEN]; 4];
    out[1][0] = 1;
    for index in 0..bits as usize {
        out[2][index / 8] |= 1 << (index % 8);
    }
    let top = bits as usize - 1;
    out[3][top / 8] = 1 << (top % 8);
    out
}

/// The 48 walks of `fixed_work_edges` at a set of exponent `e`: each `d`
/// with each of four `k₁` and each of four `k₂`.
pub fn edges(e: u32) -> Vec<Edge> {
    let mut out = Vec::with_capacity(48);
    for d in 0..3 {
        for k1 in scalars(e - 1) {
            for k2 in scalars(e) {
                out.push(Edge { d, k1, k2 });
            }
        }
    }
    out
}

/// The low `count` bits of a little-endian integer, least significant
/// first: the variable-time walk's form of a scalar.
pub fn bits(bytes: &[u8], count: u32) -> Vec<bool> {
    (0..count as usize)
        .map(|index| (bytes[index / 8] >> (index % 8)) & 1 == 1)
        .collect()
}
