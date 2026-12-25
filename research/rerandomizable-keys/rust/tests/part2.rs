// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The part 2 tests of `SPEC.md` section G that run on the Rust walk,
//! each by its name there.
//!
//! The answers are the Sage reference's (`../vectors/<set>.tsv`,
//! `refusals.tsv`) and, for the stream, an independent cSHAKE256's
//! (`stream.tsv`). `walk_agrees` is the binary `agree`, on a run too
//! large to commit. The toy-prime tests are `../sage/toy.py`.

use prism_field::{Field, ParameterSet};
use prism_verify::prepared::PreparedKey;
use rerandomizable_keys_walk::order::{class_coefficients, least};
use rerandomizable_keys_walk::stream::{bits_hex, fields, stream};
use rerandomizable_keys_walk::vectors::{compare_walk, hex, rows, unhex, verdict, SETS};
use rerandomizable_keys_walk::walk::{
    check_public_scaled, row_4_second_point, row_7_excluded, second_point_b0, SECOND_POINT_BOUND,
};
use rerandomizable_keys_walk::xonly::{double_times, Curve, Point, Scale};
use rerandomizable_keys_walk::{
    at_set, check_public, key_points, rerandomize_public, Refusal, Stop,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn vectors(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../vectors")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("cannot read {}", path.display()))
}

fn test_keys(set: &str) -> Vec<Vec<u8>> {
    let text = vectors("keys.tsv");
    let keys: Vec<Vec<u8>> = rows(&text)
        .iter()
        .filter(|cells| cells[0] == set)
        .map(|cells| unhex(cells[1]).expect("a key is hex"))
        .collect();
    assert_eq!(keys.len(), 4, "four test keys at {set}");
    keys
}

/// A source of nonzero factors of `F_p²`, from a fixed seed.
fn factors<L: ParameterSet>(seed: u64) -> impl FnMut() -> L::Ext {
    let mut state = seed | 1;
    move || {
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let (re, im) = (next() | 1, next());
        L::Ext::from_u64(re).add(L::ext_i().mul(L::Ext::from_u64(im)))
    }
}

// --- walk_vectors, second_point, hop2_never_backtracks, derived_is_a_key ---

fn walk_vectors_at<L: ParameterSet>(set: &str) {
    let text = vectors(&format!("{set}.tsv"));
    let lines = rows(&text);
    assert_eq!(lines.len(), 24, "24 committed walks at {set}");
    let mut directions: BTreeMap<String, u32> = BTreeMap::new();
    for (index, cells) in lines.iter().enumerate() {
        let compared = compare_walk::<L>(cells, &mut Scale::none()).unwrap_or_else(|mismatch| {
            panic!(
                "{set} walk {index}: first differing value {}: sage {} rust {}",
                mismatch.column, mismatch.sage, mismatch.rust
            )
        });
        let trace = compared.trace;
        *directions.entry(trace.d.clone().expect("d")).or_default() += 1;
        // B.5: reached for free.
        assert_eq!(
            trace.codomain_zero_is_dual,
            Some(true),
            "{set} walk {index}"
        );
        // second_point
        assert_eq!(trace.second_point_ok, Some(true), "{set} walk {index}");
        assert!(trace.n.is_some());
        // hop2_never_backtracks
        assert_eq!(trace.never_backtracks, Some(true), "{set} walk {index}");
        // derived_is_a_key
        let derived = compared.derived.expect("no committed walk is refused");
        assert!(check_public::<L>(&derived).is_ok(), "{set} walk {index}");
        assert!(
            PreparedKey::<L>::prepare(&derived).is_ok(),
            "{set} walk {index}"
        );
    }
    assert_eq!(
        directions.len(),
        3,
        "all three values of d appear at {set}: {directions:?}"
    );
}

#[test]
fn walk_vectors() {
    for set in SETS {
        at_set!(set, walk_vectors_at(set));
    }
}

// --- walk_scale_free ---

fn walk_scale_free_at<L: ParameterSet>(set: &str) {
    let text = vectors(&format!("{set}.tsv"));
    let lines = rows(&text);
    assert!(!lines.is_empty());
    for (index, cells) in lines.iter().enumerate() {
        for seed in [1u64, 0x9e37_79b9_7f4a_7c15 ^ index as u64] {
            let mut draw = factors::<L>(seed);
            let mut scale = Scale::with(&mut draw);
            if let Err(mismatch) = compare_walk::<L>(cells, &mut scale) {
                panic!(
                    "{set} walk {index}, rescaled with seed {seed}: {} differs: sage {} rust {}",
                    mismatch.column, mismatch.sage, mismatch.rust
                );
            }
        }
    }
    // Refusals are unchanged too.
    let refusals = vectors("refusals.tsv");
    let mut seen = 0;
    for cells in rows(&refusals).iter().filter(|cells| cells[0] == set) {
        let key = unhex(cells[2]).expect("hex");
        let mut draw = factors::<L>(7 + seen);
        let mut scale = Scale::with(&mut draw);
        let checked = check_public_scaled::<L>(&key, &mut scale);
        assert_eq!(verdict(&checked), cells[4], "{set} {}", cells[1]);
        let tweak = unhex(cells[3]).expect("hex");
        let walked = checked.and_then(|key| key.rerandomize(&tweak, &mut scale, None));
        assert_eq!(verdict(&walked), cells[5], "{set} {}", cells[1]);
        seen += 1;
    }
    assert!(seen > 0);
}

#[test]
fn walk_scale_free() {
    for set in SETS {
        at_set!(set, walk_scale_free_at(set));
    }
}

/// The rescaling in `walk_scale_free` does change coordinates: a `Scale`
/// with factors returns other coordinates for the same point.
#[test]
fn walk_scale_free_rescales() {
    type F = <prism_field::P248 as ParameterSet>::Ext;
    let mut draw = factors::<prism_field::P248>(3);
    let mut scale = Scale::with(&mut draw);
    let point = Point::affine(F::from_u64(5));
    let moved = scale.point(point);
    assert!(moved.same(point));
    assert!(!moved.z.same(point.z));
    let curve = Curve::from_coefficient(F::from_u64(6));
    let rescaled = scale.curve(curve);
    assert!(!rescaled.c24.same(curve.c24));
    assert!(rescaled
        .coefficient()
        .expect("a curve")
        .same(F::from_u64(6)));
}

// --- stream_layout ---

fn stream_layout_at<L: ParameterSet>(set: &str) {
    let text = vectors("stream.tsv");
    let (mut hashed, mut patterns) = (0, 0);
    for cells in rows(&text).iter().filter(|cells| cells[0] == set) {
        let raw = unhex(cells[3]).expect("hex");
        if cells[1] != "-" {
            let key = unhex(cells[1]).expect("hex");
            let tweak = unhex(cells[2]).expect("hex");
            assert_eq!(
                hex(&stream::<L>(&key, &tweak).expect("a stream")),
                cells[3],
                "{set}"
            );
            hashed += 1;
        } else {
            patterns += 1;
        }
        let drawn = fields::<L>(&raw).expect("3·W bytes");
        assert_eq!(drawn.k1.len(), L::E as usize - 1);
        assert_eq!(drawn.k2.len(), L::E as usize);
        assert_eq!(bits_hex(&drawn.k1), cells[4], "{set} k1");
        assert_eq!(format!("{:x}", drawn.d), cells[5], "{set} d");
        assert_eq!(bits_hex(&drawn.k2), cells[6], "{set} k2");
    }
    assert_eq!((hashed, patterns), (8, 5), "{set}");
    // The stream of all 0xff: every bit of every scalar is set.
    let width = (L::E as usize + 1).div_ceil(8);
    let drawn = fields::<L>(&vec![0xff; 3 * width]).expect("3·W bytes");
    assert!(drawn.k1.iter().all(|bit| *bit) && drawn.k2.iter().all(|bit| *bit));
    // 2^(e+1) − 1 modulo 3: e + 1 is odd at the five sets, so it is 1.
    assert_eq!(drawn.d, if (L::E + 1) % 2 == 0 { 0 } else { 1 });
    assert!(fields::<L>(&vec![0; 3 * width - 1]).is_none());
}

#[test]
fn stream_layout() {
    for set in SETS {
        at_set!(set, stream_layout_at(set));
    }
}

// --- the refusals ---

fn refusals_at<L: ParameterSet>(set: &str, group: &str) -> usize {
    let text = vectors("refusals.tsv");
    let mut seen = 0;
    for cells in rows(&text)
        .iter()
        .filter(|cells| cells[0] == set && cells[1].starts_with(group))
    {
        let key = unhex(cells[2]).expect("hex");
        let tweak = unhex(cells[3]).expect("hex");
        assert_eq!(
            verdict(&check_public::<L>(&key)),
            cells[4],
            "{set} {}",
            cells[1]
        );
        assert_eq!(
            verdict(&rerandomize_public::<L>(&key, &tweak)),
            cells[5],
            "{set} {}",
            cells[1]
        );
        seen += 1;
    }
    seen
}

fn refusals(group: &str, a_set: usize) {
    for set in SETS {
        assert_eq!(
            at_set!(set, refusals_at(set, group)),
            a_set,
            "{group} at {set}"
        );
    }
}

#[test]
fn refuses_non_least() {
    refusals("refuses_non_least/", 20);
}

#[test]
fn refuses_excluded() {
    refusals("refuses_excluded/", 7);
}

#[test]
fn refuses_non_supersingular() {
    refusals("refuses_non_supersingular/", 2);
}

#[test]
fn refuses_lengths() {
    refusals("refuses_lengths/", 6);
}

#[test]
fn refuses_canonical() {
    refusals("refuses_canonical/", 3);
}

#[test]
fn refusal_order() {
    refusals("refusal_order/", 10);
    refusals("control/", 1);
}

/// The refusals file names each row of `check_public` and row 7.
#[test]
fn refusals_cover_rows_1_to_7() {
    let text = vectors("refusals.tsv");
    let mut rows_seen: BTreeMap<String, u32> = BTreeMap::new();
    for cells in rows(&text) {
        *rows_seen.entry(cells[5].to_string()).or_default() += 1;
    }
    for verdict in [
        "1:Length",
        "2:Canonical",
        "3:Origin",
        "4:Singular",
        "5:Model",
        "6:Basis",
        "7:Length",
        "-",
    ] {
        assert!(rows_seen.contains_key(verdict), "no case gives {verdict}");
    }
}

#[test]
fn refusal_rows_and_names() {
    let all = [
        (Refusal::KeyLength, 1, "Length"),
        (Refusal::Canonical, 2, "Canonical"),
        (Refusal::Origin, 3, "Origin"),
        (Refusal::Singular, 4, "Singular"),
        (Refusal::Model, 5, "Model"),
        (Refusal::KeyBasis, 6, "Basis"),
        (Refusal::TweakLength, 7, "Length"),
        (Refusal::Intermediate, 8, "Intermediate"),
        (Refusal::SecondPoint, 9, "SecondPoint"),
        (Refusal::Endpoint, 10, "Endpoint"),
        (Refusal::DerivedBasis, 11, "Basis"),
    ];
    for (index, (refusal, row, name)) in all.iter().enumerate() {
        assert_eq!((refusal.row(), refusal.name()), (*row, *name));
        if index > 0 {
            assert!(all[index - 1].0 < *refusal, "the enum is in B.1's order");
        }
    }
}

// --- walk_refusals_by_construction ---

fn walk_refusals_by_construction_at<L: ParameterSet>(set: &str) {
    // No key or tweak that reaches Intermediate, SecondPoint, Endpoint or
    // the walk's Basis is known. They are tested at the step.
    let three = L::Ext::from_u64(3);
    let root_3 = three.sqrt().expect("3 is a square in F_p²");
    let half_9 = L::Ext::from_u64(9).mul(L::Ext::from_u64(2).inv().expect("2 has an inverse"));
    let root_92 = half_9.sqrt().expect("9/2 is a square in F_p²");
    for coefficient in [
        L::Ext::zero(),
        root_3,
        root_3.negate(),
        root_92,
        root_92.negate(),
    ] {
        assert!(row_7_excluded(coefficient), "{set}");
    }
    for key in test_keys(set) {
        let a = L::ext_decode(&key).expect("a key");
        assert!(!row_7_excluded(a), "{set}");
        // The search with a bound of zero finds nothing; with the bound of
        // B.6 it finds a candidate, and the first is the least.
        assert!(row_4_second_point::<L>(a, 0).is_none(), "{set}");
        let (n, x) = row_4_second_point::<L>(a, SECOND_POINT_BOUND).expect("a candidate");
        assert!(n >= 1);
        assert!(row_4_second_point::<L>(a, n - 1).is_none(), "{set}");
        assert!(!x.square().add(a.mul(x)).add(L::Ext::one()).is_square());
        assert!(!x.is_square(), "x_n is a non-square");
    }
}

/// P7: zero is a square. With `A₁ = −(u² + 1)/u` the first candidate,
/// `x₁ = u`, is the abscissa of a point of order 2 and its test value is
/// zero; the search passes over it.
fn zero_is_a_square_at<L: ParameterSet>(set: &str) {
    let b0 = L::Ext::from_u64(second_point_b0::<L>().expect("b0"));
    let u = L::Ext::one().add(L::ext_i().mul(b0));
    let a1 = u
        .square()
        .add(L::Ext::one())
        .mul(u.inv().expect("u is not zero"))
        .negate();
    assert!(
        u.square().add(a1.mul(u)).add(L::Ext::one()).is_zero(),
        "{set}"
    );
    assert!(L::Ext::zero().is_square(), "{set}");
    let found = row_4_second_point::<L>(a1, SECOND_POINT_BOUND);
    assert!(
        found.is_some_and(|(n, _)| n > 1),
        "{set}: the first candidate is passed over, {:?}",
        found.map(|(n, _)| n)
    );
    assert!(row_4_second_point::<L>(a1, 1).is_none(), "{set}");
}

#[test]
fn zero_is_a_square() {
    for set in SETS {
        at_set!(set, zero_is_a_square_at(set));
    }
}

#[test]
fn walk_refusals_by_construction() {
    for set in SETS {
        at_set!(set, walk_refusals_by_construction_at(set));
    }
}

/// `b₀` of B.6 at the five sets, as `mixing_table.py` prints it.
#[test]
fn second_point_b0_is_the_table() {
    assert_eq!(second_point_b0::<prism_field::P248>(), Some(5));
    assert_eq!(second_point_b0::<prism_field::P324>(), Some(2));
    assert_eq!(second_point_b0::<prism_field::P376>(), Some(6));
    assert_eq!(second_point_b0::<prism_field::P500>(), Some(4));
    assert_eq!(second_point_b0::<prism_field::P664>(), Some(5));
}

// --- model_is_pinned ---

fn model_is_pinned_at<L: ParameterSet>(set: &str) {
    let text = vectors(&format!("{set}.tsv"));
    let mut seen = 0;
    for cells in rows(&text) {
        let key = check_public::<L>(&unhex(cells[1]).expect("hex")).expect("a test key");
        let drawn = fields::<L>(&unhex(cells[3]).expect("hex")).expect("a stream");
        let models = key.hop_1_from_models(drawn.d, &drawn.k1).expect("hop 1");
        // Four of the six models: the kernel's top is (0,0) in the other two.
        assert_eq!(models.len(), 4, "{set}");
        for pinned in &models {
            assert_eq!(hex(&pinned.a1), cells[11], "{set}: A1 from another model");
            assert_eq!(
                hex(&pinned.x_q2),
                cells[12],
                "{set}: x(Q2) from another model"
            );
        }
        seen += 1;
    }
    assert_eq!(seen, 24);
}

#[test]
fn model_is_pinned() {
    for set in SETS {
        at_set!(set, model_is_pinned_at(set));
    }
}

// --- q_is_above_zero ---

/// `(keys, keys on which the walk's Q is the verifier's)`.
fn q_is_above_zero_on<L: ParameterSet>(keys: &[Vec<u8>]) -> (u32, u32) {
    let (mut seen, mut same) = (0, 0);
    for key in keys {
        let points = match key_points::<L>(key) {
            Ok(points) => points,
            Err(stop) => panic!("a key is refused: {stop:?}"),
        };
        let curve = Curve::from_coefficient(points.a);
        let scale = &mut Scale::none();
        let top = |point: Point<L::Ext>, scale: &mut Scale<'_, L::Ext>| {
            double_times(curve, point, L::E - 1, scale)
        };
        for candidate in points.candidates {
            assert!(
                top(candidate, scale).is_zero_zero(),
                "a candidate for Q is not above (0,0)"
            );
        }
        for point in [points.p, points.r] {
            let summit = top(point, scale);
            assert!(
                !summit.is_zero_zero() && !summit.is_infinity(),
                "P or R is above (0,0)"
            );
        }
        assert!(!points.candidates[0].same(points.candidates[1]));
        let is_first = points.verifier_q.same(points.candidates[0]);
        let is_second = points.verifier_q.same(points.candidates[1]);
        assert!(
            is_first != is_second,
            "the verifier's Q is exactly one of the two candidates"
        );
        seen += 1;
        same += u32::from(is_first);
    }
    (seen, same)
}

fn least_model<L: ParameterSet>(key: &[u8]) -> Vec<u8> {
    let a = L::ext_decode(key).expect("a key");
    let candidates = class_coefficients(a).expect("a key's class");
    L::ext_encode(least::<L>(&candidates).expect("a least"))
}

fn committed_keys(level: &str) -> Vec<Vec<u8>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../prism-vectors/data/verify");
    let mut paths: Vec<PathBuf> = Vec::new();
    for directory in [root.clone(), root.join("accept")] {
        for entry in std::fs::read_dir(&directory).expect("the committed vectors") {
            let path = entry.expect("an entry").path();
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
                .to_string();
            if name.starts_with("s5_") && name.ends_with(".txt") {
                paths.push(path);
            }
        }
    }
    paths.sort();
    let mut keys: Vec<Vec<u8>> = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(&path).expect("a vector");
        let field = |name: &str| {
            text.lines()
                .find_map(|line| {
                    line.strip_prefix(name)
                        .and_then(|rest| rest.strip_prefix(' '))
                })
                .map(str::to_string)
        };
        if field("level").as_deref() != Some(level) {
            continue;
        }
        let key = unhex(&field("A").expect("a key")).expect("hex");
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

#[test]
fn q_is_above_zero() {
    let mut report = Vec::new();
    let (mut total, mut total_same) = (0, 0);
    for (level, set) in [("NIST-I", "p248"), ("NIST-III", "p376"), ("NIST-V", "p500")] {
        let keys = committed_keys(level);
        let (seen, same) = at_set!(set, q_is_above_zero_on(&keys));
        report.push(format!("{set}: {same} of {seen} committed keys as given"));
        total += seen;
        total_same += same;
        let least: Vec<Vec<u8>> = keys
            .iter()
            .map(|key| at_set!(set, least_model(key)))
            .collect();
        let (seen, same) = at_set!(set, q_is_above_zero_on(&least));
        report.push(format!(
            "{set}: {same} of {seen} least models of committed keys"
        ));
    }
    assert_eq!(total, 113, "the 113 distinct committed keys");
    report.push(format!(
        "committed keys as given: the walk's Q is the verifier's on {total_same} of {total}"
    ));
    let (mut tests, mut tests_same) = (0, 0);
    for set in SETS {
        let keys = test_keys(set);
        let (seen, same) = at_set!(set, q_is_above_zero_on(&keys));
        tests += seen;
        tests_same += same;
    }
    report.push(format!(
        "test keys: the walk's Q is the verifier's on {tests_same} of {tests}"
    ));
    println!("Q_IS_ABOVE_ZERO {}", report.join("; "));
    // Both choices occur: the rule of A1 is not the verifier's.
    assert!(total_same > 0 && total_same < total);
}

// --- no panic and no counterexample on arbitrary bytes ---

#[test]
fn arbitrary_bytes_refuse() {
    type L = prism_field::P248;
    let mut state = 0x1234_5678_9abc_def1u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut refused: BTreeMap<String, u32> = BTreeMap::new();
    for _ in 0..2000 {
        let mut key: Vec<u8> = (0..<L as ParameterSet>::PUBLIC_KEY_LEN)
            .map(|_| next() as u8)
            .collect();
        // Keep both components below p most of the time.
        key[31] &= 0x03;
        key[63] &= 0x03;
        let result = rerandomize_public::<L>(&key, &[0u8; 32]);
        assert!(
            !matches!(result, Err(Stop::Counterexample(_))),
            "a counterexample: {result:?}"
        );
        *refused.entry(verdict(&result)).or_default() += 1;
    }
    println!("ARBITRARY_BYTES {refused:?}");
    assert!(refused.contains_key("5:Model"));
}
