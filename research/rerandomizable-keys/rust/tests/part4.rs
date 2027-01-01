// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The named tests of `SPEC.md` section G for part 4: the fixed-work
//! walk against the variable-time one.
//!
//! Agreement does not show fixed work. That half is `../ct/` and
//! `REPORT.md`, part 4. `fixed_counts_constant` is in `part4_counts.rs`,
//! which needs the feature `fixed-counts`.

use prism_field::{Field, ParameterSet};
use rerandomizable_keys_walk::fixed::cases::{bits, edges, tweak};
use rerandomizable_keys_walk::fixed::field::{less, Fe, FixedSet, Mask};
use rerandomizable_keys_walk::fixed::{
    row_4_second_point, row_7_excluded, Drawn, FixedKey, Flags, Row8,
};
use rerandomizable_keys_walk::stream::Fields;
use rerandomizable_keys_walk::vectors::{rows, unhex, verdict, SETS};
use rerandomizable_keys_walk::xonly::Scale;
use rerandomizable_keys_walk::{at_fixed_set, check_public, order, Refusal, Stop};
use std::path::PathBuf;

/// `F_p²` of the set, as `prism-field` has it.
type PubExt<S> = <<S as FixedSet>::Public as ParameterSet>::Ext;

/// The seed of the fresh tweaks.
const SEED: u64 = 20_261_231;
/// Fresh tweaks a key in `fixed_work_agrees`.
const FRESH: u64 = 1_000;

fn vectors(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../vectors")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn test_keys(set: &str) -> Vec<Vec<u8>> {
    let text = vectors("keys.tsv");
    let keys: Vec<Vec<u8>> = rows(&text)
        .iter()
        .filter(|cells| cells[0] == set)
        .map(|cells| unhex(cells[1]).expect("hex"))
        .collect();
    assert_eq!(keys.len(), 4, "four test keys at {set}");
    keys
}

/// What a walk returned, for comparing two walks: the derived key's
/// bytes, or the refusal's name. `verdict` alone writes `-` for every
/// walk that returns a key, and so does not compare the keys.
fn outcome(result: &Result<Vec<u8>, Stop>) -> Result<Vec<u8>, String> {
    match result {
        Ok(bytes) => Ok(bytes.clone()),
        Err(_) => Err(verdict(result)),
    }
}

fn fixed_outcome(
    result: &Result<rerandomizable_keys_walk::fixed::Derived, Stop>,
) -> Result<Vec<u8>, String> {
    outcome(
        &result
            .as_ref()
            .map(|derived| derived.as_bytes().to_vec())
            .map_err(|stop| *stop),
    )
}

// --- fixed_work_agrees ---

/// One key and one tweak: the three walks. Returns whether the walk was
/// refused.
fn agree_on<S: FixedSet>(set: &str, key: &[u8], tweak: &[u8]) {
    let checked = check_public::<S::Public>(key).expect("a checked key");
    let fixed = FixedKey::<S>::from_checked(&checked).expect("a fixed-work key");
    let variable = checked.rerandomize(tweak, &mut Scale::none(), None);
    let with_row_8 = fixed.rerandomize(tweak, Row8::Variable);
    assert_eq!(
        fixed_outcome(&with_row_8),
        outcome(&variable),
        "{set}: row 8 variable, tweak {tweak:02x?}"
    );
    let off = fixed.rerandomize(tweak, Row8::Off);
    assert_eq!(
        fixed_outcome(&off),
        outcome(&variable),
        "{set}: row 8 off, tweak {tweak:02x?}"
    );
}

fn fixed_work_agrees_at<S: FixedSet>(set: &str) -> usize {
    let mut walks = 0;
    // Every committed walk.
    let text = vectors(&format!("{set}.tsv"));
    let lines = rows(&text);
    assert_eq!(lines.len(), 24, "24 committed walks at {set}");
    for cells in &lines {
        let key = unhex(cells[1]).expect("hex");
        let tweak = unhex(cells[2]).expect("hex");
        agree_on::<S>(set, &key, &tweak);
        // And against the committed bytes themselves.
        let checked = check_public::<S::Public>(&key).expect("a checked key");
        let fixed = FixedKey::<S>::from_checked(&checked).expect("a fixed-work key");
        let derived = fixed
            .rerandomize(&tweak, Row8::Off)
            .expect("no committed walk is refused");
        assert_eq!(derived.as_bytes(), unhex(cells[18]).expect("hex"), "{set}");
        walks += 1;
    }
    // Fresh tweaks on the four test keys, a thread a key.
    let keys = test_keys(set);
    std::thread::scope(|scope| {
        for (number, key) in keys.iter().enumerate() {
            scope.spawn(move || {
                for index in 0..FRESH {
                    let tweak = tweak(SEED, 1_000_000 * number as u64 + index);
                    agree_on::<S>(set, key, &tweak);
                }
            });
        }
    });
    walks + keys.len() * FRESH as usize
}

#[test]
fn fixed_work_agrees() {
    for set in SETS {
        let walks = at_fixed_set!(set, fixed_work_agrees_at(set));
        assert_eq!(walks, 24 + 4 * FRESH as usize);
        println!("fixed_work_agrees {set}: {walks} walks, row 8 variable and off");
    }
}

// --- fixed_work_edges ---

fn fixed_work_edges_at<S: FixedSet>(set: &str) -> usize {
    let e = <S::Public as ParameterSet>::E;
    let mut walks = 0;
    for key in test_keys(set) {
        let checked = check_public::<S::Public>(&key).expect("a checked key");
        let fixed = FixedKey::<S>::from_checked(&checked).expect("a fixed-work key");
        let cases = edges(e);
        assert_eq!(cases.len(), 48);
        for edge in cases {
            let fields = Fields {
                k1: bits(&edge.k1, e - 1),
                d: edge.d,
                k2: bits(&edge.k2, e),
            };
            let variable = checked.walk(&fields, &mut Scale::none(), None);
            let drawn = Drawn::new::<S>(edge.d, &edge.k1, &edge.k2).expect("drawn values");
            for row_8 in [Row8::Variable, Row8::Off] {
                let walked = fixed.walk(&drawn, row_8, &mut ());
                assert_eq!(
                    fixed_outcome(&walked),
                    outcome(&variable),
                    "{set}: {row_8:?}, d {} k1 {:02x?} k2 {:02x?}",
                    edge.d,
                    &edge.k1[..4],
                    &edge.k2[..4]
                );
            }
            assert!(variable.is_ok(), "{set}: an edge walk is refused");
            walks += 1;
        }
    }
    walks
}

#[test]
fn fixed_work_edges() {
    for set in SETS {
        let walks = at_fixed_set!(set, fixed_work_edges_at(set));
        assert_eq!(walks, 4 * 48);
        println!("fixed_work_edges {set}: {walks} walks, row 8 variable and off");
    }
}

// --- fixed_fields_agree, fixed_order_agrees ---

/// A stream of bytes from a seed.
struct Bytes(u64);

impl Bytes {
    fn next(&mut self) -> u8 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) & 0xff) as u8
    }

    /// A canonical encoding of an element of `F_p²`: random bytes, the
    /// top byte of each component below the top byte of `p − 1`.
    fn element<L: ParameterSet>(&mut self) -> Vec<u8> {
        let top = L::ext_encode(L::Ext::one().negate())[L::FP_LEN - 1];
        let mut bytes: Vec<u8> = (0..L::FP2_LEN).map(|_| self.next()).collect();
        for component in 0..2 {
            bytes[(component + 1) * L::FP_LEN - 1] %= top;
        }
        bytes
    }
}

fn encoded<F: Fe>(value: F) -> Vec<u8> {
    let mut out = [0u8; rerandomizable_keys_walk::fixed::field::MAX_LEN];
    value.encode(&mut out);
    out[..F::LEN].to_vec()
}

/// The values both tests start from: 0, 1, `p − 1`, and random ones.
fn field_values<L: ParameterSet>(random: usize, seed: u64) -> Vec<Vec<u8>> {
    let mut values = vec![
        L::ext_encode(L::Ext::zero()),
        L::ext_encode(L::Ext::one()),
        L::ext_encode(L::Ext::one().negate()),
        // (p − 1)·i, and (p − 1) + (p − 1)·i
        L::ext_encode(L::ext_i().negate()),
        L::ext_encode(L::Ext::one().add(L::ext_i()).negate()),
    ];
    let mut bytes = Bytes(seed);
    values.extend((0..random).map(|_| bytes.element::<L>()));
    values
}

fn fixed_fields_agree_at<S: FixedSet>(set: &str) -> usize {
    type L<S> = <S as FixedSet>::Public;
    assert_eq!(
        <S::Ext as Fe>::LEN,
        L::<S>::FP2_LEN,
        "{set}: the encoding's length"
    );
    let values = field_values::<L<S>>(200, 4);
    for (index, left_bytes) in values.iter().enumerate() {
        let here = L::<S>::ext_decode(left_bytes).expect("canonical");
        let there = <S::Ext as Fe>::decode(left_bytes).expect("canonical");
        // The encodings.
        assert_eq!(&encoded(there), left_bytes, "{set}: encode");
        // The character. Zero is a square in both.
        assert_eq!(
            there.is_square().reveal(),
            here.is_square(),
            "{set}: character of value {index}"
        );
        assert_eq!(there.is_zero().reveal(), here.is_zero(), "{set}: zero");
        // The inverse; zero has none there and zero here.
        match here.inv() {
            Some(inverse) => assert_eq!(
                encoded(there.invert()),
                L::<S>::ext_encode(inverse),
                "{set}: inverse"
            ),
            None => assert!(there.invert().is_zero().reveal(), "{set}: inverse of 0"),
        }
        // A square root, up to sign.
        let (root, found) = there.sqrt();
        match here.sqrt() {
            Some(expected) => {
                assert!(found.reveal(), "{set}: a root exists");
                let (plus, minus) = (
                    L::<S>::ext_encode(expected),
                    L::<S>::ext_encode(expected.negate()),
                );
                let got = encoded(root);
                assert!(got == plus || got == minus, "{set}: the root, up to sign");
                assert_eq!(&encoded(root.square()), left_bytes, "{set}: root²");
            }
            None => {
                assert!(!found.reveal(), "{set}: no root");
                assert!(root.is_zero().reveal(), "{set}: the value without a root");
            }
        }
        // Products, sums, differences, negation, squares.
        let right_bytes = &values[(index * 7 + 3) % values.len()];
        let (other_here, other_there) = (
            L::<S>::ext_decode(right_bytes).expect("canonical"),
            <S::Ext as Fe>::decode(right_bytes).expect("canonical"),
        );
        assert_eq!(
            encoded(there.mul(other_there)),
            L::<S>::ext_encode(here.mul(other_here)),
            "{set}: mul"
        );
        assert_eq!(
            encoded(there.square()),
            L::<S>::ext_encode(here.square()),
            "{set}: square"
        );
        assert_eq!(
            encoded(there.add(other_there)),
            L::<S>::ext_encode(here.add(other_here)),
            "{set}: add"
        );
        assert_eq!(
            encoded(there.sub(other_there)),
            L::<S>::ext_encode(here.sub(other_here)),
            "{set}: sub"
        );
        assert_eq!(
            encoded(there.negate()),
            L::<S>::ext_encode(here.negate()),
            "{set}: negate"
        );
        assert_eq!(
            there.equals(other_there).reveal(),
            here.same(other_here),
            "{set}: equals"
        );
        // The selections.
        for mask in [Mask::public(false), Mask::public(true)] {
            let expected = if mask.reveal() {
                right_bytes
            } else {
                left_bytes
            };
            assert_eq!(
                &encoded(<S::Ext as Fe>::select(there, other_there, mask)),
                expected
            );
            let (mut a, mut b) = (there, other_there);
            <S::Ext as Fe>::cond_swap(&mut a, &mut b, mask);
            assert_eq!(&encoded(a), expected, "{set}: cond_swap");
            let negated = if mask.reveal() { here.negate() } else { here };
            assert_eq!(
                encoded(there.cond_negate(mask)),
                L::<S>::ext_encode(negated)
            );
        }
    }
    // The small constants.
    assert_eq!(
        encoded(<S::Ext as Fe>::from_pair(3, 5)),
        L::<S>::ext_encode(
            PubExt::<S>::from_u64(3).add(L::<S>::ext_i().mul(PubExt::<S>::from_u64(5)))
        ),
        "{set}: from_pair"
    );
    assert!(
        <S::Ext as Fe>::decode(&vec![0xff; L::<S>::FP2_LEN]).is_none(),
        "{set}: not canonical"
    );
    values.len()
}

#[test]
fn fixed_fields_agree() {
    for set in SETS {
        let values = at_fixed_set!(set, fixed_fields_agree_at(set));
        println!("fixed_fields_agree {set}: {values} values");
    }
}

fn fixed_order_agrees_at<S: FixedSet>(set: &str) -> usize {
    type L<S> = <S as FixedSet>::Public;
    let values = field_values::<L<S>>(300, 9);
    let width = L::<S>::FP_LEN;
    let mut pairs: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for (index, left) in values.iter().enumerate() {
        let right = &values[(index * 11 + 5) % values.len()];
        // A random pair, and an equal pair.
        pairs.push((left.clone(), right.clone()));
        pairs.push((left.clone(), left.clone()));
        // Pairs that differ in one component only, either way round.
        let mut real_only = left.clone();
        real_only[..width].copy_from_slice(&right[..width]);
        let mut imaginary_only = left.clone();
        imaginary_only[width..].copy_from_slice(&right[width..]);
        pairs.push((left.clone(), real_only.clone()));
        pairs.push((real_only, left.clone()));
        pairs.push((left.clone(), imaginary_only.clone()));
        pairs.push((imaginary_only, left.clone()));
        // Pairs that differ in the lowest or the highest byte alone.
        for position in [0, width - 1, width, 2 * width - 1] {
            let mut near = left.clone();
            near[position] ^= 1;
            if L::<S>::ext_decode(&near).is_some() {
                pairs.push((left.clone(), near.clone()));
                pairs.push((near, left.clone()));
            }
        }
    }
    let (mut below, mut not_below) = (0, 0);
    for (left, right) in &pairs {
        let expected = order::less::<L<S>>(
            L::<S>::ext_decode(left).expect("canonical"),
            L::<S>::ext_decode(right).expect("canonical"),
        );
        let got = less(
            <S::Ext as Fe>::decode(left).expect("canonical"),
            <S::Ext as Fe>::decode(right).expect("canonical"),
        );
        assert_eq!(got.reveal(), expected, "{set}: {left:02x?} < {right:02x?}");
        if expected {
            below += 1;
        } else {
            not_below += 1;
        }
    }
    assert!(below > 100 && not_below > 100, "{set}: both verdicts occur");
    pairs.len()
}

#[test]
fn fixed_order_agrees() {
    for set in SETS {
        let pairs = at_fixed_set!(set, fixed_order_agrees_at(set));
        println!("fixed_order_agrees {set}: {pairs} pairs");
    }
}

// --- fixed_flags ---

fn cross<S: FixedSet>(value: <S::Public as ParameterSet>::Ext) -> S::Ext {
    <S::Ext as Fe>::decode(&<S::Public as ParameterSet>::ext_encode(value)).expect("canonical")
}

fn fixed_flags_at<S: FixedSet>(set: &str) {
    type L<S> = <S as FixedSet>::Public;
    let small = |n: u64| PubExt::<S>::from_u64(n);
    // The class test: A = 0, A² = 3, 2·A² = 9, and their negatives.
    let root_3 = small(3).sqrt().expect("3 has a root in F_p²");
    let half = small(2).inv().expect("2 has an inverse");
    let root_9_2 = small(9).mul(half).sqrt().expect("9/2 has a root in F_p²");
    for excluded in [
        PubExt::<S>::zero(),
        root_3,
        root_3.negate(),
        root_9_2,
        root_9_2.negate(),
    ] {
        assert!(
            row_7_excluded(cross::<S>(excluded)).reveal(),
            "{set}: excluded"
        );
        assert!(order::excluded_class(excluded));
    }
    // And it is not set on the test keys or on small coefficients.
    for key in test_keys(set) {
        let a = L::<S>::ext_decode(&key).expect("canonical");
        assert!(!row_7_excluded(cross::<S>(a)).reveal(), "{set}: a key");
    }
    for n in [1, 2, 3, 4, 6, 9] {
        assert!(!row_7_excluded(cross::<S>(small(n))).reveal(), "{set}: {n}");
    }

    // The search with a bound of zero finds nothing, and with the
    // specification's bound it finds the variable-time search's index.
    let key = &test_keys(set)[0];
    let checked = check_public::<L<S>>(key).expect("a checked key");
    let fixed = FixedKey::<S>::from_checked(&checked).expect("a fixed-work key");
    let a = cross::<S>(checked.coefficient());
    let (_, index, none) = row_4_second_point(a, fixed.unit(), 0);
    assert!(none.reveal() && index == 0, "{set}: a bound of zero");
    for n in [1u64, 2, 3, 5, 7, 11] {
        let a1 = checked.coefficient().mul(small(n));
        let expected = rerandomizable_keys_walk::walk::row_4_second_point::<L<S>>(a1, 128);
        let (x, index, none) = row_4_second_point(cross::<S>(a1), fixed.unit(), 128);
        match expected {
            Some((n_expected, x_expected)) => {
                assert!(!none.reveal());
                assert_eq!(index, u64::from(n_expected), "{set}: the index");
                assert_eq!(encoded(x), L::<S>::ext_encode(x_expected), "{set}: x_n");
                // A bound below the index finds nothing.
                let (_, _, none) = row_4_second_point(cross::<S>(a1), fixed.unit(), n_expected - 1);
                assert!(none.reveal(), "{set}: a bound below the index");
            }
            None => assert!(none.reveal()),
        }
    }

    // The verdict is the earliest of several masks set at once.
    let set_mask = Mask::public(true);
    let verdict_of = |intermediate: bool, second: bool, endpoint: bool, counter: &[usize]| {
        let mut flags = Flags::NONE;
        if intermediate {
            flags.intermediate = set_mask;
        }
        if second {
            flags.second_point = set_mask;
        }
        if endpoint {
            flags.endpoint = set_mask;
        }
        for index in counter {
            flags.counterexample[*index] = set_mask;
        }
        flags.verdict()
    };
    assert_eq!(verdict_of(false, false, false, &[]), Ok(()));
    let all = [0, 1, 2, 3, 4, 5];
    for counter in [&[][..], &all[..], &[3][..]] {
        assert_eq!(
            verdict_of(true, true, true, counter),
            Err(Stop::Refused(Refusal::Intermediate))
        );
        assert_eq!(
            verdict_of(true, false, true, counter),
            Err(Stop::Refused(Refusal::Intermediate))
        );
        assert_eq!(
            verdict_of(false, true, true, counter),
            Err(Stop::Refused(Refusal::SecondPoint))
        );
        assert_eq!(
            verdict_of(false, false, true, counter),
            Err(Stop::Refused(Refusal::Endpoint))
        );
    }
    // Without a refusal, any of the six is a counterexample, and the
    // first of them is the one named.
    for index in all {
        let alone = verdict_of(false, false, false, &[index]);
        assert!(
            matches!(alone, Err(Stop::Counterexample(_))),
            "{set}: {index}"
        );
        let with_later = verdict_of(false, false, false, &all[index..]);
        assert_eq!(alone, with_later, "{set}: the first of the six is named");
    }
}

#[test]
fn fixed_flags() {
    for set in SETS {
        at_fixed_set!(set, fixed_flags_at(set));
    }
}
