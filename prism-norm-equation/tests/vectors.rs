// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The committed vectors, `tests/data/number.tsv`, which
//! `scripts/stage3_oracle.py` writes from `docs/SIGNER_SPEC.md` section 3
//! in Python's integers: every function of part 3b at one and two limbs
//! and at the general width of the five parameter sets.
//!
//! The values here are test operands, so they are printed when a line
//! fails.

use std::collections::BTreeMap;

use prism_field::{DegreeLimbs, DegreeWidth};
use prism_int::{Int, IntError};
use prism_norm_equation::number::{
    close_vector, cornacchia_extended, cornacchia_prime, is_probable_prime, reduce_lattice,
    sqrt_mod, uniform, uniform_symmetric,
};
use prism_norm_equation::{Cap, Error, RandomSource, SourceRefused};

const VECTORS: &str = include_str!("data/number.tsv");
/// The widths the file has, and each function must have lines at each.
const WIDTHS: [usize; 7] = [1, 2, 26, 33, 38, 49, 65];
/// The functions the file must have lines for.
const FUNCTIONS: [&str; 8] = [
    "uniform",
    "symmetric",
    "sqrt",
    "prime",
    "cornacchia",
    "extended",
    "lattice",
    "close",
];

/// An integer of the file: `0x…` after an optional `-`.
fn int<const N: usize>(text: &str) -> Int<N> {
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

/// A byte stream of the file: pieces joined by `+`, each hexadecimal or
/// `byte*count`; `-` is the empty stream.
fn stream(text: &str) -> Vec<u8> {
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
struct Recorded {
    bytes: Vec<u8>,
    used: usize,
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

/// What an error's name in the file is as an error.
fn refusal(name: &str) -> Option<Error> {
    Some(match name {
        "exhausted:uniform" => Error::Exhausted(Cap::Uniform),
        "exhausted:euclid" => Error::Exhausted(Cap::Euclid),
        "exhausted:nonresidue" => Error::Exhausted(Cap::Nonresidue),
        "exhausted:valuation" => Error::Exhausted(Cap::Valuation),
        "source" => Error::Source,
        "modulus" => Error::Int(IntError::Modulus),
        "overflow" => Error::Int(IntError::Overflow),
        _ => return None,
    })
}

/// `got` is what the file says: the error it names, or the fields `shown`
/// gives for a value. An `invariant` of the file matches any
/// [`Error::Invariant`]: the name is the crate's own.
fn same<T>(got: Result<T, Error>, want: &[&str], line: &str, shown: impl Fn(&T) -> Vec<String>) {
    match got {
        Ok(value) => {
            let fields = shown(&value);
            assert!(
                fields.iter().map(String::as_str).eq(want.iter().copied()),
                "got {fields:?} on line: {line}"
            );
        }
        Err(Error::Invariant(name)) => {
            assert!(
                want == ["invariant"],
                "got the invariant {name} on line: {line}"
            );
        }
        Err(error) => {
            assert!(
                want.len() == 1 && refusal(want[0]) == Some(error),
                "got {error:?} on line: {line}"
            );
        }
    }
}

/// An integer as the file writes it.
fn show<const N: usize>(value: &Int<N>) -> String {
    value.public_hex()
}

/// An optional integer as the file writes it: `none` when there is none.
fn optional<const N: usize>(value: &Option<Int<N>>) -> String {
    value.as_ref().map_or_else(|| "none".to_owned(), show)
}

/// F3 at the width `W`.
fn prime_at<W: DegreeWidth, const N: usize>(n: &Int<N>) -> Result<bool, Error> {
    is_probable_prime::<W, N>(n)
}

/// An optional pair as the file writes it: two fields, or `none`.
fn pair<const N: usize>(value: &Option<(Int<N>, Int<N>)>) -> Vec<String> {
    match value {
        Some((x, y)) => vec![show(x), show(y)],
        None => vec!["none".to_owned()],
    }
}

/// One line at `N` limbs.
fn run<const N: usize>(fields: &[&str], line: &str) {
    let split = fields
        .iter()
        .position(|field| *field == "=")
        .unwrap_or_else(|| panic!("no `=` on line: {line}"));
    let (operands, want) = (&fields[2..split], &fields[split + 1..]);
    match fields[0] {
        "uniform" | "symmetric" => {
            let mut source = Recorded {
                bytes: stream(operands[1]),
                used: 0,
            };
            let operand = int::<N>(operands[0]);
            let got = if fields[0] == "uniform" {
                uniform(&operand, &mut source)
            } else {
                uniform_symmetric(&operand, &mut source)
            };
            let used = source.used;
            same(got, want, line, |value| vec![show(value), used.to_string()]);
        }
        "sqrt" => {
            let got = sqrt_mod(&int::<N>(operands[0]), &int::<N>(operands[1]));
            same(got, want, line, |root| vec![optional(root)]);
        }
        "prime" => {
            let n = int::<N>(operands[1]);
            let got = match operands[0] {
                "64" => prime_at::<DegreeLimbs<1>, N>(&n),
                "128" => prime_at::<DegreeLimbs<2>, N>(&n),
                "1024" => prime_at::<DegreeLimbs<16>, N>(&n),
                "1344" => prime_at::<DegreeLimbs<21>, N>(&n),
                other => panic!("a width the test is not compiled at: {other}"),
            };
            same(got, want, line, |verdict| {
                vec![format!("0x{}", u8::from(*verdict))]
            });
        }
        "cornacchia" => {
            let got = cornacchia_prime(&int::<N>(operands[0]));
            same(got, want, line, pair);
        }
        "extended" => {
            let target = int::<N>(operands[1]);
            let got = match operands[0] {
                "64" => cornacchia_extended::<DegreeLimbs<1>, N>(&target),
                "128" => cornacchia_extended::<DegreeLimbs<2>, N>(&target),
                "1344" => cornacchia_extended::<DegreeLimbs<21>, N>(&target),
                other => panic!("a width the test is not compiled at: {other}"),
            };
            same(got, want, line, pair);
        }
        "lattice" => {
            let got = reduce_lattice(&int::<N>(operands[0]), &int::<N>(operands[1]));
            same(got, want, line, |basis| {
                basis.iter().flatten().map(show).collect()
            });
        }
        "close" => {
            let part = |at: usize| int::<N>(operands[at]);
            let basis = [[part(2), part(3)], [part(4), part(5)]];
            let got = close_vector(&part(0), &part(1), &basis, &part(6));
            same(got, want, line, |vector| vector.iter().map(show).collect());
        }
        other => panic!("an unknown function `{other}` on line: {line}"),
    }
}

#[test]
fn the_crate_agrees_with_the_oracle() {
    let mut seen: BTreeMap<(&str, usize), usize> = BTreeMap::new();
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let limbs: usize = fields[1].parse().expect("a limb count");
        match limbs {
            1 => run::<1>(&fields, line),
            2 => run::<2>(&fields, line),
            26 => run::<26>(&fields, line),
            33 => run::<33>(&fields, line),
            38 => run::<38>(&fields, line),
            49 => run::<49>(&fields, line),
            65 => run::<65>(&fields, line),
            other => panic!("a width the file should not have: {other}"),
        }
        *seen.entry((fields[0], limbs)).or_default() += 1;
    }
    // The subject exists: every function has lines at every width.
    for function in FUNCTIONS {
        for width in WIDTHS {
            assert!(
                seen.get(&(function, width)).is_some_and(|&lines| lines > 0),
                "no line of `{function}` at {width} limbs"
            );
        }
    }
}
