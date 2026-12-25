// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! A recorded byte stream of the oracle's file, as the injected source.

use prism_norm_equation::{RandomSource, SourceRefused};

/// A byte stream of the file: pieces joined by `+`, each hexadecimal or
/// `byte*count`; `-` is the empty stream.
pub fn stream(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    if text == "-" {
        return bytes;
    }
    for piece in text.split('+') {
        if let Some((byte, count)) = piece.split_once('*') {
            let byte = u8::from_str_radix(byte, 16).expect("a byte");
            bytes.resize(bytes.len() + count.parse::<usize>().expect("a count"), byte);
        } else {
            assert!(piece.len() % 2 == 0, "an odd number of digits: {piece}");
            for at in (0..piece.len()).step_by(2) {
                bytes.push(u8::from_str_radix(&piece[at..at + 2], 16).expect("hexadecimal"));
            }
        }
    }
    bytes
}

/// The recorded bytes, in order, then a refusal.
pub struct Recorded {
    pub bytes: Vec<u8>,
    pub used: usize,
}

impl RandomSource for Recorded {
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
        let end = self.used.checked_add(buffer.len()).ok_or(SourceRefused)?;
        let taken = self.bytes.get(self.used..end).ok_or(SourceRefused)?;
        buffer.copy_from_slice(taken);
        self.used = end;
        Ok(())
    }
}
