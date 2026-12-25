// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The stream and its three fields (`SPEC.md` B.3).

use prism_field::ParameterSet;
use sha3::digest::core_api::CoreWrapper;
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::{CShake256, CShake256Core};

/// The customization string `S` of the stream. The function name `N` is empty.
pub const WALK_DOMAIN: &[u8] = b"shekyl-prism-rerand-walk-v1";

/// A tweak's length in bytes.
pub const TWEAK_LEN: usize = 32;

/// `SetId`: `e` then `f`, each a little-endian 16-bit integer.
///
/// `None` if either does not fit 16 bits, which is no set.
pub fn set_id<L: ParameterSet>() -> Option<[u8; 4]> {
    let e = u16::try_from(L::E).ok()?.to_le_bytes();
    let f = u16::try_from(L::COFACTOR.value()).ok()?.to_le_bytes();
    Some([e[0], e[1], f[0], f[1]])
}

/// `W = ⌈(e + 1)/8⌉`, the width of one field of the stream in bytes.
pub fn field_width<L: ParameterSet>() -> usize {
    (L::E as usize + 1).div_ceil(8)
}

/// `cSHAKE256(X = SetId ‖ A_bytes ‖ tweak, L = 8·3·W, N = "", S = WALK_DOMAIN)`.
pub fn stream<L: ParameterSet>(key_bytes: &[u8], tweak: &[u8]) -> Option<Vec<u8>> {
    let mut hash: CShake256 = CoreWrapper::from_core(CShake256Core::new(WALK_DOMAIN));
    hash.update(&set_id::<L>()?);
    hash.update(key_bytes);
    hash.update(tweak);
    let mut bytes = vec![0; 3 * field_width::<L>()];
    hash.finalize_xof().read(&mut bytes);
    Some(bytes)
}

/// The three values the walk draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields {
    /// `k₁ = F₁ mod 2^(e−1)`, as `e − 1` bits, least significant first.
    pub k1: Vec<bool>,
    /// `d = (F₂ mod 2^(e+1)) mod 3`.
    pub d: u8,
    /// `k₂ = F₃ mod 2^e`, as `e` bits, least significant first.
    pub k2: Vec<bool>,
}

/// Bit `j` of a field: bit `j mod 8` of its byte `⌊j/8⌋`.
fn bit(field: &[u8], index: usize) -> bool {
    (field[index / 8] >> (index % 8)) & 1 == 1
}

fn low_bits(field: &[u8], count: usize) -> Vec<bool> {
    (0..count).map(|index| bit(field, index)).collect()
}

/// The low `count` bits of a field, as an integer, modulo 3.
fn low_bits_mod_3(field: &[u8], count: usize) -> u8 {
    // 2 ≡ −1 (mod 3): Horner's rule from the most significant bit.
    (0..count).rev().fold(0u8, |acc, index| {
        (2 * acc + u8::from(bit(field, index))) % 3
    })
}

/// The three fields of a stream of `3·W` bytes; `None` for another length.
pub fn fields<L: ParameterSet>(stream: &[u8]) -> Option<Fields> {
    let width = field_width::<L>();
    if stream.len() != 3 * width {
        return None;
    }
    let e = L::E as usize;
    let (first, rest) = stream.split_at(width);
    let (second, third) = rest.split_at(width);
    Some(Fields {
        k1: low_bits(first, e - 1),
        d: low_bits_mod_3(second, e + 1),
        k2: low_bits(third, e),
    })
}

/// A scalar given as bits, least significant first, as a lower-case hex
/// integer without leading zeros.
pub fn bits_hex(bits: &[bool]) -> String {
    let mut digits: Vec<char> = bits
        .chunks(4)
        .map(|nibble| {
            let value = nibble
                .iter()
                .enumerate()
                .fold(0u32, |acc, (index, bit)| acc | (u32::from(*bit) << index));
            char::from_digit(value, 16).unwrap_or('0')
        })
        .collect();
    while digits.len() > 1 && digits.last() == Some(&'0') {
        digits.pop();
    }
    if digits.is_empty() {
        digits.push('0');
    }
    digits.iter().rev().collect()
}
