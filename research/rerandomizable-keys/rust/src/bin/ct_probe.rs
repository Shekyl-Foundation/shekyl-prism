// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The probe of part 4's structural runs (`../ct/`, `REPORT.md` part 4).
//! It times nothing. It runs one walk, or one field operation, on one
//! input, for two instruments:
//!
//! - Memcheck: the probe prints where its secret values are, the driver
//!   marks them undefined through vgdb and creates `RESUME`, and the
//!   probe goes on. A branch or an address that depends on a marked
//!   value is then an error of Memcheck's.
//! - QEMU `-d nochain,exec`: the blocks executed from the entry of a
//!   `region_…` function to `probe_end`.
//!
//! Each region is a function that is never inlined. Building the key is
//! outside it.
//!
//!     ct_probe MODE SET KEY CASE [RESUME]
//!
//! `MODE`: `fixed-off`, `fixed-variable` (the fixed-work walk with row 8
//! off or variable), `variable` (part 2's walk), `control-branch`,
//! `control-index`, `prim-OP` (one operation of the fixed-work field on
//! secret operands), `check` (the three walks agree; no instrument) and
//! `choices` (which masked choices the walk made; no instrument).
//! `KEY`: 0 to 3, a line of `vectors/keys.tsv`. `CASE`: `tN` for tweak
//! `N` of the seed's list, `eN` for edge walk `N` of 48, `vN` for value
//! pair `N` of a `prim` mode, or a number for a control.
//!
//! What is announced as secret: in the fixed modes, every field element
//! of the fixed-work key and the tweak (or the drawn values); in
//! `variable`, the key's bytes, both models of the checked key (the
//! points the walk computes from) and the tweak (or the drawn values).
//! Memcheck follows values, not decisions: with the points unmarked,
//! what the ladder's branch on a scalar bit chooses between would be
//! two defined values, and nothing after it would be reported.

#![forbid(unsafe_code)]

use prism_field::ParameterSet;
use rerandomizable_keys_walk::fixed::cases::{bits, edges, tweak};
use rerandomizable_keys_walk::fixed::field::{less, Fe, FixedSet, Mask, MAX_LEN};
use rerandomizable_keys_walk::fixed::{Choices, Derived, Drawn, FixedKey, Observer, Row8, Stage};
use rerandomizable_keys_walk::stream::Fields;
use rerandomizable_keys_walk::vectors::{hex, rows, unhex};
use rerandomizable_keys_walk::walk::row_2_start;
use rerandomizable_keys_walk::xonly::Scale;
use rerandomizable_keys_walk::{at_fixed_set, check_public, CheckedKey, Stop};
use std::hint::black_box;
use std::path::Path;
use std::time::Duration;

/// The seed of the tweaks of the structural runs.
const SEED: u64 = 20_261_231;

/// The field operations a `prim` mode runs.
const PRIMS: [&str; 13] = [
    "mul",
    "square",
    "invert",
    "sqrt",
    "is_square",
    "is_zero",
    "equals",
    "select",
    "cond_swap",
    "cond_negate",
    "encode",
    "less",
    "add_sub_negate",
];

fn region_of<T: ?Sized>(value: &T) -> (usize, usize) {
    (
        core::ptr::from_ref(value).cast::<u8>() as usize,
        core::mem::size_of_val(value),
    )
}

/// Say where the secret values are, and wait for the driver.
fn announce(regions: &[(usize, usize)], resume: Option<&Path>) {
    let Some(resume) = resume else { return };
    for (address, length) in regions {
        println!("REGION {address:#x} {length}");
    }
    println!("READY");
    while !resume.exists() {
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// The end of every region.
#[inline(never)]
fn probe_end() {
    black_box(());
}

// --- the regions ---

#[inline(never)]
fn region_fixed_tweak<S: FixedSet>(
    key: &FixedKey<S>,
    tweak: &[u8; 32],
    row_8: Row8,
) -> Result<Derived, Stop> {
    key.rerandomize(tweak, row_8)
}

#[inline(never)]
fn region_fixed_drawn<S: FixedSet>(
    key: &FixedKey<S>,
    drawn: &Drawn,
    row_8: Row8,
) -> Result<Derived, Stop> {
    key.walk(drawn, row_8, &mut ())
}

#[inline(never)]
fn region_variable_tweak<S: FixedSet>(
    key: &CheckedKey<S::Public>,
    tweak: &[u8; 32],
) -> Result<Vec<u8>, Stop> {
    key.rerandomize(tweak, &mut Scale::none(), None)
}

#[inline(never)]
fn region_variable_drawn<S: FixedSet>(
    key: &CheckedKey<S::Public>,
    fields: &Fields,
) -> Result<Vec<u8>, Stop> {
    key.walk(fields, &mut Scale::none(), None)
}

/// One operation of the fixed-work field on two secret operands and a
/// secret bit. What it returns is an encoding and a number, so that
/// nothing of the result is left unused.
#[inline(never)]
fn region_prim<S: FixedSet>(op: usize, values: &[S::Ext; 2], bit: &u8) -> ([u8; MAX_LEN], u64) {
    let [a, b] = *values;
    let mask = Mask::from_bit(u64::from(*bit));
    let mut out = [0u8; MAX_LEN];
    let mut word = 0u64;
    let value = match op {
        0 => a.mul(b),
        1 => a.square(),
        2 => a.invert(),
        3 => {
            let (root, found) = a.sqrt();
            word = found.choose_u64(0, 1);
            root
        }
        4 => {
            word = a.is_square().choose_u64(0, 1);
            a
        }
        5 => {
            word = a.is_zero().choose_u64(0, 1);
            a
        }
        6 => {
            word = a.equals(b).choose_u64(0, 1);
            a
        }
        7 => <S::Ext as Fe>::select(a, b, mask),
        8 => {
            let (mut x, mut y) = (a, b);
            <S::Ext as Fe>::cond_swap(&mut x, &mut y, mask);
            x.add(y.add(y))
        }
        9 => a.cond_negate(mask),
        10 => a,
        11 => {
            word = less(a, b).choose_u64(0, 1);
            a
        }
        _ => a.add(b).sub(b.negate()).negate(),
    };
    value.encode(&mut out);
    (out, word)
}

/// A leaky control: a branch on a secret bit.
#[inline(never)]
fn control_branch(secret: &[u8; 32]) -> u64 {
    let mut sum = 1u64;
    if secret[0] & 1 == 1 {
        for index in 0..64u64 {
            sum = black_box(
                sum.wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(index),
            );
        }
    } else {
        for index in 0..32u64 {
            sum = black_box(sum ^ (sum << 7) ^ index);
        }
    }
    sum
}

/// A leaky control: an address computed from a secret byte.
#[inline(never)]
fn control_index(secret: &[u8; 32], table: &[u64; 256]) -> u64 {
    table[secret[0] as usize]
}

// --- the inputs ---

fn key_bytes(set: &str, key: usize) -> Vec<u8> {
    let text = include_str!("../../../vectors/keys.tsv");
    let keys: Vec<Vec<u8>> = rows(text)
        .iter()
        .filter(|cells| cells[0] == set)
        .map(|cells| unhex(cells[1]).expect("hex"))
        .collect();
    keys[key].clone()
}

enum Case {
    Tweak([u8; 32]),
    Edge(u8, [u8; 84], [u8; 84]),
}

fn case<S: FixedSet>(text: &str) -> Case {
    let number: u64 = text[1..].parse().expect("a case number");
    match &text[..1] {
        "t" => Case::Tweak(tweak(SEED, number)),
        "e" => {
            let edge = edges(<S::Public as ParameterSet>::E)[number as usize];
            Case::Edge(edge.d, edge.k1, edge.k2)
        }
        other => panic!("unknown case kind {other}"),
    }
}

/// Value pair `index` of the `prim` modes: the first five are at 0, 1
/// and `p − 1`; the rest are from the seed.
fn prim_values<S: FixedSet>(index: u64) -> [S::Ext; 2] {
    let (zero, one) = (<S::Ext as Fe>::zero(), <S::Ext as Fe>::one());
    let minus = one.negate();
    match index {
        0 => [zero, zero],
        1 => [zero, one],
        2 => [one, minus],
        3 => [minus, minus],
        4 => [minus.mul(<S::Ext as Fe>::from_pair(0, 1)), zero],
        _ => {
            // Random bytes with the top byte of each component below the
            // top byte of p − 1.
            let mut top = [0u8; MAX_LEN];
            minus.encode(&mut top);
            let width = <S::Ext as Fe>::LEN / 2;
            let mut pair = [zero; 2];
            for (slot, value) in pair.iter_mut().enumerate() {
                let mut bytes = Vec::new();
                for block in 0..(2 * width).div_ceil(32) {
                    bytes.extend(tweak(
                        SEED ^ 0x5eed,
                        1_000 * index + 10 * block as u64 + slot as u64,
                    ));
                }
                bytes.truncate(2 * width);
                bytes[width - 1] %= top[width - 1];
                bytes[2 * width - 1] %= top[width - 1];
                *value = <S::Ext as Fe>::decode(&bytes).expect("canonical");
            }
            // Every fourth pair is a square and its root's square, so that
            // `sqrt` sees squares as well.
            if index.is_multiple_of(4) {
                pair[0] = pair[0].square();
            }
            if index.is_multiple_of(8) {
                pair[1] = pair[0];
            }
            pair
        }
    }
}

struct Seen(Option<Choices>);

impl Observer for Seen {
    fn after(&mut self, _stage: Stage) {}

    fn choices(&mut self, choices: &Choices) {
        self.0 = Some(*choices);
    }
}

// --- the modes ---

fn run<S: FixedSet>(args: &[String]) {
    let (mode, set) = (args[1].as_str(), args[2].as_str());
    let key: usize = args[3].parse().expect("a key index");
    let resume = args.get(5).map(Path::new);

    if let Some(op) = mode.strip_prefix("prim-") {
        let op = PRIMS
            .iter()
            .position(|name| *name == op)
            .expect("an operation");
        let number: u64 = args[4][1..].parse().expect("a value index");
        let values = prim_values::<S>(number);
        let bit = (number & 1) as u8;
        announce(&[region_of(&values), region_of(&bit)], resume);
        let out = region_prim::<S>(op, &values, &bit);
        probe_end();
        black_box(out);
        return;
    }
    if mode.starts_with("control") {
        let mut secret = [0u8; 32];
        secret[0] = args[4].parse().expect("a number");
        let mut table = [0u64; 256];
        for (index, entry) in table.iter_mut().enumerate() {
            *entry = index as u64 * 3;
        }
        announce(&[region_of(&secret)], resume);
        let out = if mode == "control-branch" {
            control_branch(&secret)
        } else {
            control_index(&secret, &table)
        };
        probe_end();
        black_box(out);
        return;
    }

    let bytes = key_bytes(set, key);
    let checked = check_public::<S::Public>(&bytes).expect("a test key");
    let fixed = FixedKey::<S>::from_checked(&checked).expect("a fixed-work key");
    let e = <S::Public as ParameterSet>::E;
    let case = case::<S>(&args[4]);
    match mode {
        "fixed-off" | "fixed-variable" => {
            let row_8 = if mode == "fixed-off" {
                Row8::Off
            } else {
                Row8::Variable
            };
            match case {
                Case::Tweak(tweak) => {
                    announce(&[fixed.watched_region(), region_of(&tweak)], resume);
                    let out = region_fixed_tweak::<S>(&fixed, &tweak, row_8);
                    probe_end();
                    black_box(out.map(|derived| derived.as_bytes()[0]).ok());
                }
                Case::Edge(d, k1, k2) => {
                    let drawn = Drawn::new::<S>(d, &k1, &k2).expect("drawn values");
                    announce(&[fixed.watched_region(), drawn.watched_region()], resume);
                    let out = region_fixed_drawn::<S>(&fixed, &drawn, row_8);
                    probe_end();
                    black_box(out.map(|derived| derived.as_bytes()[0]).ok());
                }
            }
        }
        "variable" => match case {
            Case::Tweak(tweak) => {
                announce(
                    &[
                        region_of(checked.as_bytes()),
                        region_of(row_2_start(&checked, 0)),
                        region_of(row_2_start(&checked, 2)),
                        region_of(&tweak),
                    ],
                    resume,
                );
                let out = region_variable_tweak::<S>(&checked, &tweak);
                probe_end();
                black_box(out.is_ok());
            }
            Case::Edge(d, k1, k2) => {
                let fields = Fields {
                    k1: bits(&k1, e - 1),
                    d,
                    k2: bits(&k2, e),
                };
                announce(
                    &[
                        region_of(checked.as_bytes()),
                        region_of(row_2_start(&checked, 0)),
                        region_of(row_2_start(&checked, 2)),
                        region_of(fields.k1.as_slice()),
                        region_of(fields.k2.as_slice()),
                        region_of(&fields.d),
                    ],
                    resume,
                );
                let out = region_variable_drawn::<S>(&checked, &fields);
                probe_end();
                black_box(out.is_ok());
            }
        },
        "check" | "choices" => {
            let mut seen = Seen(None);
            let (variable, off, with_row_8) = match case {
                Case::Tweak(tweak) => (
                    checked.rerandomize(&tweak, &mut Scale::none(), None),
                    fixed.rerandomize_observed(&tweak, Row8::Off, &mut seen),
                    fixed.rerandomize(&tweak, Row8::Variable),
                ),
                Case::Edge(d, k1, k2) => {
                    let fields = Fields {
                        k1: bits(&k1, e - 1),
                        d,
                        k2: bits(&k2, e),
                    };
                    let drawn = Drawn::new::<S>(d, &k1, &k2).expect("drawn values");
                    (
                        checked.walk(&fields, &mut Scale::none(), None),
                        fixed.walk(&drawn, Row8::Off, &mut seen),
                        fixed.walk(&drawn, Row8::Variable, &mut ()),
                    )
                }
            };
            let variable = variable.expect("a walk");
            assert_eq!(off.expect("a walk").as_bytes(), variable, "row 8 off");
            assert_eq!(
                with_row_8.expect("a walk").as_bytes(),
                variable,
                "row 8 variable"
            );
            let choices = seen.0.expect("the walk's choices");
            println!(
                "{set} {key} {} d={} sign={} n={} difference={} model={} {}",
                args[4],
                choices.d,
                choices.sign,
                choices.n,
                choices.difference,
                choices.model,
                hex(&variable[..8])
            );
        }
        other => panic!("unknown mode {other}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(args.len() >= 5, "ct_probe MODE SET KEY CASE [RESUME]");
    let set = args[2].clone();
    at_fixed_set!(set.as_str(), run(&args));
}
