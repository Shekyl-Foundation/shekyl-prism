// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The first norm `D` of key generation at each set.

use prism_int::Int;

/// The norm `D` of the set, from the committed constants.
pub fn secret_norm<const W: usize>(set: &str) -> Int<W> {
    let text = match set {
        "p248" => include_str!("../../../prism-vectors/data/signer/p248.txt"),
        "p324" => include_str!("../../../prism-vectors/data/signer/p324.txt"),
        "p376" => include_str!("../../../prism-vectors/data/signer/p376.txt"),
        "p500" => include_str!("../../../prism-vectors/data/signer/p500.txt"),
        "p664" => include_str!("../../../prism-vectors/data/signer/p664.txt"),
        other => panic!("no set {other}"),
    };
    let hex = text
        .lines()
        .find_map(|line| line.strip_prefix("secret_norm "))
        .expect("the set has a secret norm");
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hexadecimal"))
        .collect();
    Int::from_le_bytes(&bytes).expect("the norm fits the coordinate width")
}
