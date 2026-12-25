// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! What the tests of part 3c share: the oracle's file, its integers, and
//! the one place a test takes a public fixture out of the secret type.

use prism_int::{Int, SecretInt};

/// `tests/data/ideal.tsv`, which `scripts/stage3c_oracle.py` writes.
pub const IDEAL: &str = include_str!("../data/ideal.tsv");

/// An integer of the file: `0x…` after an optional `-`.
pub fn int<const N: usize>(text: &str) -> Int<N> {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let digits = digits
        .strip_prefix("0x")
        .unwrap_or_else(|| panic!("not an integer: {text}"));
    let mut limbs = Vec::new();
    let mut end = digits.len();
    while end > 0 {
        let start = end.saturating_sub(16);
        limbs.push(u64::from_str_radix(&digits[start..end], 16).expect("hexadecimal"));
        end = start;
    }
    Int::from_le_limbs(&limbs, negative)
        .unwrap_or_else(|_| panic!("an operand of the file does not fit {N} limbs"))
}

/// The lines of the file with this name for this set: the operands, and
/// the results after `=`.
pub fn lines(name: &'static str, set: &'static str) -> Vec<(Vec<&'static str>, Vec<&'static str>)> {
    let mut found = Vec::new();
    for line in IDEAL.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields[0] != name || fields[1] != set {
            continue;
        }
        let equals = fields
            .iter()
            .position(|field| *field == "=")
            .expect("a line has an equals sign");
        found.push((fields[2..equals].to_vec(), fields[equals + 1..].to_vec()));
    }
    found
}

/// A value Stage 2 computed from a public fixture, as a public integer.
/// `None` is a value Stage 2 marked: a check or its arithmetic failed.
///
/// The fixtures are the oracle's, made from a fixed stream, and hold no
/// key. This is a row of the table of `docs/SIGNER_SPEC.md` 2.1.3.
pub fn public_fixture<const W: usize>(value: &SecretInt<W>) -> Option<Int<W>> {
    value.declassify().ok()
}
