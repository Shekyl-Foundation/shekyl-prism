// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! What section F's positive control reads: the committed accepted
//! signatures of `prism-vectors/data/verify/accept/`, and the control's
//! own files under `../vectors/`.
//!
//! The mover is `../sage/control.py`; the judge is the program `judge`.
//! Nothing here moves a signature.

use std::path::{Path, PathBuf};

/// One committed accepted signature.
#[derive(Clone, Debug)]
pub struct Committed {
    /// The file's name without its extension.
    pub name: String,
    /// The set: `p248`, `p376` or `p500`.
    pub set: &'static str,
    /// The key's bytes.
    pub key: Vec<u8>,
    /// The message.
    pub message: Vec<u8>,
    /// The signature: `A_sig`, `x(P)`, `y(P)`, `x(Q)`, `y(Q)`, salt.
    pub signature: Vec<u8>,
    /// The challenge scalar `s`, little-endian at the set's challenge
    /// width in whole bytes, as `verify_scalar` takes it.
    pub s: Vec<u8>,
}

/// The directory of the committed accepted signatures, in a checkout.
pub fn accept_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../prism-vectors/data/verify/accept")
}

/// The bits of the rational torsion exponent `e` of a set, by name.
pub fn exponent(set: &str) -> Option<u32> {
    match set {
        "p248" => Some(248),
        "p324" => Some(324),
        "p376" => Some(376),
        "p500" => Some(500),
        "p664" => Some(664),
        _ => None,
    }
}

/// The whole bytes of a challenge scalar: `e − 3` bits.
pub fn scalar_len(set: &str) -> Option<usize> {
    let bits = usize::try_from(exponent(set)?).ok()?.checked_sub(3)?;
    Some(bits.div_ceil(8))
}

/// A decimal integer as `len` little-endian bytes; `None` when it is not
/// decimal or does not fit.
pub fn decimal_le(text: &str, len: usize) -> Option<Vec<u8>> {
    if text.is_empty() {
        return None;
    }
    let mut bytes = vec![0u8; len];
    for character in text.chars() {
        let mut carry = character.to_digit(10)?;
        for byte in &mut bytes {
            let value = u32::from(*byte) * 10 + carry;
            *byte = u8::try_from(value & 0xff).ok()?;
            carry = value >> 8;
        }
        if carry != 0 {
            return None;
        }
    }
    Some(bytes)
}

fn parse(name: &str, text: &str) -> Option<Committed> {
    let field = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
    };
    let bytes = |key: &str| crate::vectors::unhex(field(key)?);
    let set = match field("level")? {
        "NIST-I" => "p248",
        "NIST-III" => "p376",
        "NIST-V" => "p500",
        _ => return None,
    };
    let mut signature = Vec::new();
    for key in ["E", "Px", "Py", "Qx", "Qy", "salt"] {
        signature.extend(bytes(key)?);
    }
    Some(Committed {
        name: name.to_string(),
        set,
        key: bytes("A")?,
        message: field("message")?.as_bytes().to_vec(),
        signature,
        s: decimal_le(field("s")?, scalar_len(set)?)?,
    })
}

/// Every committed accepted signature, in the order of the file names.
///
/// # Panics
///
/// When the directory cannot be read or a file in it is not a vector:
/// the callers are tests and research programs.
pub fn committed() -> Vec<Committed> {
    let mut names: Vec<String> = std::fs::read_dir(accept_dir())
        .expect("the accepted vectors' directory")
        .map(|entry| entry.expect("a directory entry").file_name())
        .filter_map(|name| Some(name.to_str()?.strip_suffix(".txt")?.to_string()))
        .collect();
    names.sort();
    names
        .iter()
        .map(|name| {
            let text = std::fs::read_to_string(accept_dir().join(format!("{name}.txt")))
                .expect("a vector file");
            parse(name, &text).unwrap_or_else(|| panic!("{name} is not a vector"))
        })
        .collect()
}

/// Tweak number `index` of the control: the index as 32 little-endian
/// bytes.
pub fn tweak(index: u64) -> [u8; 32] {
    let mut bytes = [0u8; 32];
    bytes[..8].copy_from_slice(&index.to_le_bytes());
    bytes
}
