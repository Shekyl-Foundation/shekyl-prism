// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The lines `toy` of `tests/data/equation.tsv` against the oracle,
//! tally included, whether the call ends in a witness or an error;
//! E1 to E6 each refused by its name; and the exponent's range at
//! both ends. `tests/equation.rs` has the lines at the five sets.
//!
//! Every value here is a public fixture.

#[path = "../../tests/support/oracle_line.rs"]
mod oracle_line;

use super::{
    attempt, check, combination, conjugate, determinant, inner, is_member, multiply, scaled,
    step_seven, Caps, Conditions, Event, Tally, Witness, GENERATOR_PASSES, LEAST_EXPONENT, PASSES,
    PER_GENERATOR, PLAIN, RADIUS_BITS,
};
use crate::error::{invariant, Error};
use crate::source::{RandomSource, SourceRefused};
use core::num::NonZeroU32;
use prism_field::{DegreeLimbs, DegreeWidth};
use prism_int::{Int, IntError};
use zeroize::Zeroizing;

const FILE: &str = include_str!("../../tests/data/equation.tsv");

fn int<const N: usize>(text: &str) -> Int<N> {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let digits = digits.strip_prefix("0x").expect("hexadecimal");
    let mut limbs = Vec::new();
    let mut end = digits.len();
    while end > 0 {
        let start = end.saturating_sub(16);
        limbs.push(u64::from_str_radix(&digits[start..end], 16).expect("hexadecimal"));
        end = start;
    }
    Int::from_le_limbs(&limbs, negative).expect("fits")
}

fn four<const N: usize>(fields: &[&str]) -> [Int<N>; 4] {
    core::array::from_fn(|at| int(fields[at]))
}

/// A recorded stream: hexadecimal, `byte*count`, or `-` for none.
struct Recorded {
    bytes: Vec<u8>,
    used: usize,
}

impl Recorded {
    fn new(text: &str) -> Self {
        let mut bytes = Vec::new();
        if let Some((byte, count)) = text.split_once('*') {
            let byte = u8::from_str_radix(byte, 16).expect("a byte");
            bytes.resize(count.parse().expect("a count"), byte);
        } else if text != "-" {
            for at in (0..text.len()).step_by(2) {
                bytes.push(u8::from_str_radix(&text[at..at + 2], 16).expect("a byte"));
            }
        }
        Self { bytes, used: 0 }
    }
}

impl RandomSource for Recorded {
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
        let end = self.used.checked_add(buffer.len()).ok_or(SourceRefused)?;
        buffer.copy_from_slice(self.bytes.get(self.used..end).ok_or(SourceRefused)?);
        self.used = end;
        Ok(())
    }
}

/// The tally as the oracle writes it: `name=count`, sorted, zeros
/// left out. The refusals of the three conditions are written as events
/// are, under the oracle's names for them.
fn tallied(tally: &Tally) -> Vec<String> {
    oracle_line::tally_line(
        Event::ALL
            .iter()
            .map(|event| (event.name(), tally.events[event.index()]))
            .chain([
                ("generator_norm", tally.conditions[0]),
                ("M_zero_mod_8", tally.conditions[1]),
                ("M_four_mod_8_n_even", tally.conditions[2]),
            ]),
        *tally.generators,
        *tally.passes,
    )
}

fn shown<const G: usize>(witness: &Witness<G>) -> Vec<String> {
    oracle_line::witness_line(
        witness
            .first
            .iter()
            .chain(&witness.second)
            .chain(&witness.theta)
            .chain(&witness.degrees)
            .map(Int::public_hex),
        *witness.halved,
    )
}

impl<const G: usize> Witness<G> {
    /// [`shown`], for the measurements, whose witnesses are of public
    /// fixtures. It is in this module so that no build of the library
    /// has it.
    pub(crate) fn shown(&self) -> Vec<String> {
        shown(self)
    }
}

/// One line `toy`, `order`, `gaussian` or `paired` at `G` limbs and the
/// primality width `P`. The caller names the line from `fields`, which is
/// `'static`.
fn toy<P: DegreeWidth, const G: usize>(fields: &[&str]) {
    let branch = fields[1];
    let at = format!("{} line {branch}", fields[0]);
    let prime = int::<G>(fields[3]);
    let norm = int::<G>(fields[4]);
    let [u, v, form] = [5, 9, 13].map(|from| four::<G>(&fields[from..from + 4]));
    let number = |at: usize| fields[at].parse::<u32>().expect("a count");
    let (exponent, set_exponent) = (number(17), number(18));
    // A line `paired` names its switches before the first slash.
    let switches = match (fields[0], fields[1].split('/').next()) {
        ("paired", Some("generator")) => [true, false, false],
        ("paired", Some("sum")) => [false, true, false],
        ("paired", Some("both")) => [true, true, false],
        ("paired", Some("even")) => [false, false, true],
        ("paired", Some("derived")) => [false, true, true],
        ("paired", other) => panic!("switches {other:?}"),
        _ => [false; 3],
    };
    let caps = Caps {
        passes: number(19),
        per_generator: NonZeroU32::new(number(20)).expect("a generator has at least one pass"),
        conditions: Conditions {
            generator_norm: switches[0],
            sum_modulo_eight: switches[1],
            sum_even_norm: switches[2],
        },
    };
    let mut source = Recorded::new(fields[21]);
    let results = &fields[23..];
    let mut tally = Tally::new();
    let found = attempt::<P, G>(
        &prime,
        &norm,
        &u,
        &v,
        &form,
        exponent,
        set_exponent,
        &caps,
        &mut source,
        &mut tally,
    );
    let counts = tallied(&tally);
    match found {
        Ok(witness) => {
            assert_eq!(shown(&witness), results[..15], "{at}");
            assert_eq!(counts, results[15..], "{at}");
        }
        Err(Error::Exhausted(cap)) => {
            assert_eq!(format!("exhausted:{}", cap.name()), results[0], "{at}");
            assert_eq!(counts, results[1..], "{at}");
        }
        Err(error) => panic!("{at}: {error:?}"),
    }
    assert_eq!(source.used, source.bytes.len(), "{at}: the bytes used");
}

/// Every line `toy`: the oracle's witness or refusal, its tally and
/// the bytes it used, each branch of 3.6 by its line.
#[test]
fn the_toy_lines_agree_with_the_oracle() {
    let mut branches = Vec::new();
    for line in FILE.lines().filter(|line| line.starts_with("toy\t")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields[22], "=");
        match fields[2] {
            "2" => toy::<DegreeLimbs<1>, 2>(&fields),
            "4" => toy::<DegreeLimbs<2>, 4>(&fields),
            other => panic!("limbs {other}"),
        }
        branches.push(fields[1]);
    }
    assert_eq!(branches.len(), 26);
    // Each event of the tally has a line that names it.
    for event in Event::ALL {
        assert!(branches.contains(&event.name()), "{}", event.name());
    }
    // Step 8's bound at equality: the squared length 5 at `p = 31`,
    // which is `⌊√p⌋`. The oracle holds this line to a result that a
    // generator kept at equality changes.
    assert!(branches.contains(&"not_retained_at_equality"));
    // The other two bounds with an equality a call reaches: `m = 0`
    // is counted with `m ≤ 0`, and `M = 0` is refused with `M ≤ 0`,
    // on one pass of a generator given by its coefficients.
    assert!(branches.contains(&"m_zero_M_zero"));
    // The least cap on a generator, one pass: every generator of that
    // line spends its pass and the call ends at the cap `passes`. A
    // call's cap on a generator is not zero by its type, and the
    // library's is the public constant.
    assert!(branches.contains(&"least_generator_cap"));
    assert_eq!(GENERATOR_PASSES.get(), PER_GENERATOR);
}

/// The lines `paired`: the conditions of [`Conditions`] switched on
/// (3.10's paired run, O-3.3), through the private entry, since the
/// public function has no switch. Six at toy primes. Five are each of
/// the reference's two alone and both, the third alone, and the third
/// with the second (`derived`), each a call the oracle holds to a
/// result that is not the plain call's. The sixth has the third on
/// where `n` is odd: the oracle holds it to the plain call's result,
/// an accepted pass with `M ≡ 4` modulo 8, which the third without
/// its test of the parity refuses. And at each set at `t = e`,
/// at 3.2's caps: the key or the intersection with the reference's
/// two on, and `derived` on the one of them whose `n` is even. A
/// plain line never counts a refusal by a condition.
#[test]
fn the_paired_lines_agree_with_the_oracle() {
    type Test = DegreeLimbs<16>;
    let mut names = Vec::new();
    for line in FILE.lines().filter(|line| line.starts_with("paired\t")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields[22], "=");
        if fields[2] != "2" {
            assert_eq!(
                fields[19..21],
                [PASSES.to_string(), PER_GENERATOR.to_string()]
            );
        }
        match fields[2] {
            "2" => toy::<DegreeLimbs<1>, 2>(&fields),
            "26" => toy::<Test, 26>(&fields),
            "33" => toy::<Test, 33>(&fields),
            "38" => toy::<Test, 38>(&fields),
            "49" => toy::<Test, 49>(&fields),
            "65" => toy::<Test, 65>(&fields),
            other => panic!("limbs {other}"),
        }
        names.push(fields[1]);
    }
    assert_eq!(
        names,
        [
            "generator/generator_norm",
            "sum/M_zero_mod_8",
            "both/both_accept",
            "even/M_four_mod_8_n_even",
            "derived/derived_accept",
            "even/M_four_mod_8_n_odd",
            "both/p248/intersection",
            "derived/p248/key",
            "both/p324/key",
            "derived/p324/key",
            "both/p376/key",
            "derived/p376/intersection",
            "both/p500/key",
            "derived/p500/intersection",
            "both/p664/key",
            "derived/p664/intersection",
        ]
    );
    for line in FILE.lines().filter(|line| !line.starts_with("paired\t")) {
        assert!(
            !line.contains("generator_norm=")
                && !line.contains("M_zero_mod_8=")
                && !line.contains("M_four_mod_8_n_even=")
        );
    }
}

/// The lines `order`: at each set the order itself, `n = 1`, at
/// `t = e`, to a cap of 4,096 passes. Every generator is dropped by
/// step 2 at its first multiplier (3.6, "Step 2's drop at the five
/// sets"), so the call ends at the cap with that many generators.
#[test]
fn the_order_runs_to_the_cap_at_every_set() {
    type Test = DegreeLimbs<16>;
    let mut sets = Vec::new();
    for line in FILE.lines().filter(|line| line.starts_with("order\t")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields[22], "=");
        assert_eq!(
            fields[23..],
            [
                "exhausted:passes",
                "generators=4096",
                "passes=4096",
                "step2_drop=4096"
            ]
        );
        match fields[2] {
            "26" => toy::<Test, 26>(&fields),
            "33" => toy::<Test, 33>(&fields),
            "38" => toy::<Test, 38>(&fields),
            "49" => toy::<Test, 49>(&fields),
            "65" => toy::<Test, 65>(&fields),
            other => panic!("limbs {other}"),
        }
        sets.push(fields[1]);
    }
    assert_eq!(sets, ["p248", "p324", "p376", "p500", "p664"]);
}

/// The lines `gaussian`: the order at each set at `t = e` on eight
/// generators with `b = 0`, which step 2 keeps. Steps 3 to 5 run with
/// `n = 1`, every congruence empty, at the set's width: `(A, B)` is
/// zero, `M = 2^(t+1) − 4·|a|²` is no sum of two squares, and the
/// generator is not kept. The search returns no witness on the order
/// at a set (the oracle's note: a generator with `b ≠ 0` is dropped
/// by step 2, and one with `b = 0` gives two Gaussian integers), so
/// `n = 1` ends in no witness there.
#[test]
fn the_order_on_gaussian_generators_at_every_set() {
    type Test = DegreeLimbs<16>;
    let mut sets = Vec::new();
    for line in FILE.lines().filter(|line| line.starts_with("gaussian\t")) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields[22], "=");
        assert_eq!(
            fields[23..],
            [
                "exhausted:passes",
                "F5_none=8",
                "generators=8",
                "not_retained=8",
                "passes=8"
            ]
        );
        match fields[2] {
            "26" => toy::<Test, 26>(&fields),
            "33" => toy::<Test, 33>(&fields),
            "38" => toy::<Test, 38>(&fields),
            "49" => toy::<Test, 49>(&fields),
            "65" => toy::<Test, 65>(&fields),
            other => panic!("limbs {other}"),
        }
        sets.push(fields[1]);
    }
    assert_eq!(sets, ["p248", "p324", "p376", "p500", "p664"]);
}

/// The identities inside the search, each by its name, on forged
/// arguments of the private functions: no input F9's tests accept
/// reaches one. Three uses are reached by no test and cannot be: the
/// inverse of `x₀` in step 3, which exists once step 1 has found
/// `gcd(x₀, n) = 1`; the halvings of step 6, exact once `M` has the
/// residue step 5 requires and `u ≡ A`; and the first halving of step
/// 7, of a `θ` whose numerators were all found even.
#[test]
fn each_inner_identity_has_its_refusal() {
    use super::{carried, norm_four, pass, search};
    use crate::lattice::reduce_lattice;
    type Toy = Int<2>;
    type Width = DegreeLimbs<1>;
    let small = |values: [i64; 4]| values.map(Toy::from_i64);
    let int = Toy::from_i64;
    let (zero, one, seven) = (Toy::zero(), Toy::one(), int(7));
    let refused = |name: &'static str| Some(Error::Invariant(name));
    // Numerators of no element of the order: their product is odd.
    let half = small([1, 0, 0, 0]);
    assert!(multiply(&seven, &half, &half).err() == refused(invariant::EQUATION_PRODUCT));
    // nrd(1) = 1 is no multiple of n = 3.
    let unit = small([2, 0, 0, 0]);
    assert!(norm_four(&seven, &unit, &int(3)).err() == refused(invariant::EQUATION_DEGREE));
    // 1·1 is no multiple of n = 3.
    assert!(carried(&seven, &unit, &unit, &int(3)).err() == refused(invariant::EQUATION_BETA));
    // γ₁ = 1 + 2i has norm 5 = n, so d₁ = 1; γ₂ = 1, and γ₂·conj(γ₁)
    // is no multiple of 5.
    let seventh = |n: i64, first: [i64; 4], second: [i64; 4]| {
        step_seven(
            &seven,
            &int(n),
            small(first),
            small(second),
            &mut Tally::new(),
        )
        .err()
    };
    assert!(seventh(5, [2, 4, 0, 0], [2, 0, 0, 0]) == refused(invariant::EQUATION_THETA));
    // Numerators outside the order with an odd d₁ and an integral θ
    // in the class of 1 or i: the difference has no half.
    assert!(seventh(1, [-3, -2, -3, 0], [-3, -2, 1, 0]) == refused(invariant::EQUATION_HALF));
    // Step 4 on an α whose first numerator shares 3 with n.
    let basis = reduce_lattice(&int(3), &zero).unwrap();
    let passed = pass::<Width, 2>(
        &int(3),
        &small([3, 1, 0, 0]),
        &zero,
        &basis,
        &one,
        &PLAIN,
        &mut Tally::new(),
    );
    assert!(passed.err() == refused(invariant::EQUATION_INVERSE));
    // Step 5 on the lattice of x = 1, where α = (1, 3) has x = 3: the
    // coset is not the target's.
    let basis = reduce_lattice(&int(5), &one).unwrap();
    let passed = pass::<Width, 2>(
        &int(5),
        &small([1, 3, 0, 0]),
        &one,
        &basis,
        &int(2),
        &PLAIN,
        &mut Tally::new(),
    );
    assert!(passed.err() == refused(invariant::EQUATION_SUM));
    // Step 2 on a pair that is no pair of an ideal of norm 3: the
    // generator a = 0, b = 1 is (g, ε) itself, of norm 2 for
    // (g, ε) = (1, 1) and of norm 1/4 for (1, 0).
    let caps = Caps {
        passes: 1,
        per_generator: NonZeroU32::MIN,
        conditions: PLAIN,
    };
    for epsilon in [one.clone(), zero.clone()] {
        let mut source = Recorded::new("000002000002010002000002");
        let searched = search::<Width, 2>(
            &seven,
            &int(3),
            &[one.clone(), zero.clone()],
            &[epsilon, zero.clone()],
            10,
            &caps,
            &mut source,
            &mut Tally::new(),
        );
        assert!(searched.err() == refused(invariant::EQUATION_GENERATOR_NORM));
        assert_eq!(source.used, 12);
    }
}

/// E1's membership test against the lattice itself. The pair of an
/// ideal has `det(U, V) = 2T` times a unit, so one component of the
/// determinant is zero on every input F10 is given, and half of the
/// test's arithmetic is idle there. Here the lattice is
/// `c·Z[i] ⊕ e·Z[i]` for Gaussian `c` and `e`, whose members are the
/// `(w₁, w₂)` with `c` dividing `w₁` and `e` dividing `w₂`, found by
/// trying every quotient in a box; the pair is its diagonal basis
/// and two others of the same lattice, so the determinant is real,
/// imaginary and neither. Every `w` of a box is asked, 2,401 a pair.
/// A pair of determinant zero has no member.
#[test]
fn membership_is_the_lattices() {
    type Toy = Int<2>;
    type Gauss = [i64; 2];
    let times = |x: Gauss, y: Gauss| [x[0] * y[0] - x[1] * y[1], x[0] * y[1] + x[1] * y[0]];
    // k·(x₁, x₂) + (y₁, y₂) for a Gaussian k.
    let moved = |k: Gauss, x: [i64; 4], y: [i64; 4]| {
        let (first, second) = (times(k, [x[0], x[1]]), times(k, [x[2], x[3]]));
        [
            first[0] + y[0],
            first[1] + y[1],
            second[0] + y[2],
            second[1] + y[3],
        ]
    };
    let divides =
        |c: Gauss, x: Gauss| (-6..=6).any(|q0| (-6..=6).any(|q1| times(c, [q0, q1]) == x));
    let wide = |x: [i64; 4]| x.map(Toy::from_i64);
    let lattices: [(Gauss, Gauss); 6] = [
        ([2, 0], [1, 0]),
        ([0, 2], [1, 0]),
        ([1, 2], [1, 0]),
        ([2, 1], [1, 1]),
        ([1, 1], [1, -2]),
        ([3, 0], [0, 1]),
    ];
    let mut members = 0;
    for (c, e) in lattices {
        let (u0, v0) = ([c[0], c[1], 0, 0], [0, 0, e[0], e[1]]);
        for (shear_v, shear_u) in [([0, 0], [0, 0]), ([1, 0], [0, 0]), ([1, -1], [0, 1])] {
            let v = moved(shear_v, u0, v0);
            let u = moved(shear_u, v, u0);
            for index in 0..2401_i64 {
                let w = [index / 343, index / 49 % 7, index / 7 % 7, index % 7].map(|k| k - 3);
                let truth = divides(c, [w[0], w[1]]) && divides(e, [w[2], w[3]]);
                assert_eq!(
                    is_member(&wide(u), &wide(v), &wide(w)),
                    Ok(truth),
                    "{c:?} {e:?} {u:?} {v:?} {w:?}"
                );
                members += usize::from(truth);
            }
        }
    }
    assert!(members > 2401, "{members}");
    let flat = wide([1, 2, 3, 4]);
    assert_eq!(is_member(&flat, &flat, &flat), Ok(false));
}

/// The control of `scripts/stage3d_oracle.py`, `check_controls`: at
/// `p = 31`, the order, `t = 5`. With `β₁ = 1` and `β₂ = j` the first
/// five identities hold and `θ = j` is integral; each variant fails
/// its named identity first. An identity that says the same of `β₁`
/// and of `β₂`, or two things of one value, has a variant for each:
/// E1 on either element with the other in the ideal, E2 on either
/// element by its norm and by a degree below one, and the order's
/// two parities in E5.
#[test]
fn each_identity_has_its_refusal() {
    type Toy = Int<2>;
    let small = |values: [i64; 4]| values.map(Toy::from_i64);
    let prime = Toy::from_i64(31);
    let norm = Toy::one();
    let (u, v) = (small([2, 0, 0, 0]), small([0, -1, 1, 0]));
    let witness =
        |first: [i64; 4], second: [i64; 4], theta: [i64; 4], d: [i64; 2], b: bool| Witness {
            first: small(first),
            second: small(second),
            theta: small(theta),
            degrees: d.map(Toy::from_i64),
            halved: Zeroizing::new(b),
        };
    let (one, j) = ([2, 0, 0, 0], [0, 0, 2, 0]);
    let (zero, half) = ([0, 0, 0, 0], [1, 0, 0, 0]);
    // 1, j and 0 are in the ideal and 1/2 is not, so each variant of
    // E1 has one element outside it and the other inside.
    for (element, inside) in [(one, true), (j, true), (zero, true), (half, false)] {
        assert_eq!(is_member(&u, &v, &small(element)), Ok(inside));
    }
    let cases = [
        (witness(half, j, j, [1, 31], false), invariant::EQUATION_E1),
        (
            witness(one, half, j, [1, 31], false),
            invariant::EQUATION_E1,
        ),
        // E2 by the norm of β₁, then of β₂, the other degree right.
        (witness(one, j, j, [3, 31], false), invariant::EQUATION_E2),
        (witness(one, j, j, [1, 29], false), invariant::EQUATION_E2),
        // E2 by a degree below one, with its norm: β₁ = 0, then β₂ = 0.
        (
            witness(zero, j, zero, [0, 31], false),
            invariant::EQUATION_E2,
        ),
        (
            witness(one, zero, zero, [1, 0], false),
            invariant::EQUATION_E2,
        ),
        (witness(one, j, j, [1, 31], true), invariant::EQUATION_E3),
        (
            witness([8, 0, 0, 0], [8, 0, 0, 0], [32, 0, 0, 0], [16, 16], false),
            invariant::EQUATION_E4,
        ),
        // θ = 1/2, outside the order by one parity alone, and θ = i/2,
        // by the other alone.
        (
            witness(one, j, half, [1, 31], false),
            invariant::EQUATION_E5_ORDER,
        ),
        (
            witness(one, j, [0, 1, 0, 0], [1, 31], false),
            invariant::EQUATION_E5_ORDER,
        ),
        // θ = 1, in the order, of norm 1 and not 31.
        (
            witness(one, j, one, [1, 31], false),
            invariant::EQUATION_E5_NORM,
        ),
        // θ = −j, in the order and of norm 31, and not j.
        (
            witness(one, j, [0, 0, -2, 0], [1, 31], false),
            invariant::EQUATION_E5_PRODUCT,
        ),
        (witness(one, j, j, [1, 31], false), invariant::EQUATION_E6),
    ];
    for (case, name) in cases {
        assert!(
            check(&prime, &norm, &u, &v, 5, &case) == Err(Error::Invariant(name)),
            "{name}"
        );
    }
}

/// `t` outside `[4, e]`, and a primality width below `e + 2` bits, are
/// the integer layer's `Count` before anything is read or drawn; `t`
/// at either end is taken.
#[test]
fn the_exponent_is_refused_outside_its_range_before_a_draw() {
    type Toy = Int<2>;
    let small = |values: [i64; 4]| values.map(Toy::from_i64);
    let prime = Toy::from_i64(7);
    let (u, v, form) = (
        small([2, 0, 0, 0]),
        small([0, -1, 1, 0]),
        small([1, 2, 0, -1]),
    );
    let caps = Caps {
        passes: 1,
        per_generator: NonZeroU32::MIN,
        conditions: PLAIN,
    };
    let run = |exponent: u32, set_exponent: u32| {
        let mut source = Recorded::new("-");
        let mut tally = Tally::new();
        let found = attempt::<DegreeLimbs<1>, 2>(
            &prime,
            &Toy::one(),
            &u,
            &v,
            &form,
            exponent,
            set_exponent,
            &caps,
            &mut source,
            &mut tally,
        );
        (found.err(), source.used, *tally.passes)
    };
    let count = Some(Error::Int(IntError::Count));
    assert_eq!(run(LEAST_EXPONENT - 1, 60), (count, 0, 0));
    assert_eq!(run(61, 60), (count, 0, 0));
    assert_eq!(run(0, 60), (count, 0, 0));
    // e + 2 = 65 bits does not fit the 64 of the width.
    assert_eq!(run(LEAST_EXPONENT, 63), (count, 0, 0));
    // At each end the call goes on, to the source, which refuses.
    assert_eq!(run(LEAST_EXPONENT, 60), (Some(Error::Source), 0, 0));
    assert_eq!(run(62, 62), (Some(Error::Source), 0, 0));
}

/// The F10 rows of 3.7 at each set, each reached through the module's
/// own arithmetic by operands at the bounds the table's derivation
/// names, at the general width `G`, and held within its row and to a
/// stated number of bits below it. E1's dividend, the largest value of
/// the stage, reaches its row exactly at every set; `4·T·d_k` is within
/// one bit. A numerator of `λ·α₀` and `nrd(γ_k)` are within two, since
/// the rows round `λ ≤ 20,000` up to `2¹⁵` and a coefficient's modulus
/// up to `√2·2¹⁷`. A term of `γ_k·s` is within four: a product of
/// numerators is at most `4n·√(T·d)`, and the row rounds a half up
/// and adds two bits for sums. `4·nrd(λ·α₀)` is within five: its row
/// squares the first row's rounding, and the code forms step 2's
/// product and `2·λ²·nrd(α₀)/n` in its place, both within the row.
/// E1's dividend taken one bit past the width is the integer layer's
/// `Overflow`. `scripts/ideal_widths.py` reads the rows below against
/// the table.
fn largest<S, const W: usize, const D: usize, const G: usize>(set: &str, rows: [u32; 6])
where
    S: prism_ideal::IdealSet<W, D>,
{
    use prism_field::ParameterSet;
    let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set's prime");
    let prime = crate::width::resize::<W, G>(&narrow).expect("fits");
    let exponent = <S as ParameterSet>::E;
    let one = Int::<G>::one();
    let n = prime.shr(1).sqrt_floor().unwrap();
    let length = prime.bit_length();
    let norm_bits = length.div_ceil(2) + 32 + 2 * exponent - 5;
    let most_t = one.shl(norm_bits).unwrap().sub(&one).unwrap();
    let most_d = one.shl(exponent).unwrap();
    let radius = one.shl(RADIUS_BITS).unwrap();
    let multiplier = Int::<G>::from_u64(u64::from(PER_GENERATOR));
    let reached = |at: usize, value: &Int<G>, slack: u32| {
        let bits = value.bit_length();
        assert!(
            bits <= rows[at] && bits + slack >= rows[at],
            "{set}, row {at}: {bits}"
        );
    };
    // A numerator of λ·α₀: x₀ = 2n·a₀ + b₀·g₀ − b₁·g₁ at its largest,
    // g = (−n, −n), times the largest multiplier.
    let generator = combination(
        &n.shl(1).unwrap(),
        &[n.neg(), n.neg()],
        &[one.clone(), Int::zero()],
        &[radius.clone(), radius.clone()],
        &[radius.neg(), radius.clone()],
    )
    .unwrap();
    let alpha = scaled(&generator, &multiplier).unwrap();
    reached(0, &alpha[0], 2);
    // 4·nrd(λ·α₀), and the product of step 2's drop test.
    let squared = multiplier.mul(&multiplier).unwrap();
    let b_norm = radius.mul(&radius).unwrap().shl(1).unwrap();
    reached(1, &inner(&prime, &alpha, &alpha).unwrap(), 5);
    assert!(
        prime
            .mul(&squared)
            .unwrap()
            .mul(&b_norm)
            .unwrap()
            .bit_length()
            <= rows[1]
    );
    // γ in J with N4(γ) = 4n·d: nrd(γ) = n·d, and a term of γ·conj(γ).
    let root = |value: Int<G>| value.sqrt_floor().unwrap().shl(1).unwrap();
    let gamma = [
        root(n.mul(&most_d).unwrap()),
        Int::zero(),
        Int::zero(),
        Int::zero(),
    ];
    let gamma_norm = inner(&prime, &gamma, &gamma).unwrap().shr(2);
    reached(2, &gamma_norm, 2);
    assert!(multiply(&prime, &gamma, &conjugate(&gamma)).unwrap()[0] <= gamma_norm.shl(1).unwrap());
    // γ·s with N4(U) = 4n·T: the product before its halving.
    let u = [
        root(n.mul(&most_t).unwrap()),
        Int::zero(),
        Int::zero(),
        Int::zero(),
    ];
    reached(3, &gamma[0].mul(&u[0]).unwrap(), 4);
    assert!(multiply(&prime, &gamma, &u).is_ok());
    // β with N4(β) = 4T·d, and a term of β·conj(β).
    let beta = [
        root(most_t.mul(&most_d).unwrap()),
        Int::zero(),
        Int::zero(),
        Int::zero(),
    ];
    reached(4, &inner(&prime, &beta, &beta).unwrap(), 1);
    assert!(multiply(&prime, &beta, &conjugate(&beta)).is_ok());
    // E1: the pair U = (x, 0, 0, 0), V = (0, 0, y, 0) with N4(V) about
    // 2pT and det(U, V) = x·y about 2T; the dividend det(β, V)·conj(d).
    let y = most_t.shl(1).unwrap().sqrt_floor().unwrap();
    let x = most_t.shl(1).unwrap().div_rem_floor(&y).unwrap().0;
    let pair_u = [x, Int::zero(), Int::zero(), Int::zero()];
    let pair_v = [Int::zero(), Int::zero(), y, Int::zero()];
    let d = determinant(&pair_u, &pair_v).unwrap();
    let numerator = determinant(&beta, &pair_v).unwrap();
    reached(5, &numerator[0].mul(&d[0]).unwrap(), 0);
    assert!(is_member(&pair_u, &pair_v, &beta).is_ok());
    // One bit past the width: the dividend does not fit.
    let past = u32::try_from(64 * G).unwrap() + 1 - rows[5];
    let wide = scaled(&beta, &one.shl(past).unwrap()).unwrap();
    assert!(
        is_member(&pair_u, &pair_v, &wide) == Err(Error::Int(IntError::Overflow)),
        "{set}"
    );
}

#[test]
fn the_largest_values_fit_at_every_set() {
    use prism_field::{P248, P324, P376, P500, P664};
    largest::<P248, 11, 22, 26>("p248", [160, 321, 375, 579, 900, 1425]);
    largest::<P324, 14, 28, 33>("p324", [198, 397, 489, 750, 1165, 1841]);
    largest::<P376, 16, 32, 38>("p376", [226, 453, 569, 870, 1350, 2133]);
    largest::<P500, 21, 42, 49>("p500", [287, 575, 754, 1148, 1783, 2813]);
    largest::<P664, 27, 54, 65>("p664", [369, 739, 1000, 1517, 2357, 3715]);
}

/// The largest `M` at one set through F5 at the primality width F10
/// is given: `M ≤ 2·2^t ≤ 2^(e+1)` (3.7), so the sum has at most
/// `e + 2` bits, which `Fits` binds the width to when the call is
/// compiled. `2^(e+1)` itself, which F5 takes by its valuation of 2,
/// and the largest prime of residue 1 modulo 4 below it,
/// `2^(e+1) − below`, which takes F3 at full length: each has its
/// pair, and neither overflows.
fn largest_sum<S: prism_field::ParameterSet, const G: usize>(set: &str, below: u64) {
    type Test = DegreeLimbs<16>;
    let top = Int::<G>::one().shl(S::E + 1).unwrap();
    let prime = top.sub(&Int::from_u64(below)).unwrap();
    for target in [top, prime] {
        let (x, y) = crate::cornacchia::cornacchia_extended::<Test, G>(&target)
            .unwrap_or_else(|error| panic!("{set}: {error:?}"))
            .unwrap_or_else(|| panic!("{set}: no pair"));
        assert!(
            x.mul(&x).unwrap().add(&y.mul(&y).unwrap()).unwrap() == target,
            "{set}"
        );
    }
}

#[test]
fn the_largest_sum_has_its_pair_at_every_set() {
    use prism_field::{P248, P324, P376, P500, P664};
    largest_sum::<P248, 26>("p248", 75);
    largest_sum::<P324, 33>("p324", 399);
    largest_sum::<P376, 38>("p376", 259);
    largest_sum::<P500, 49>("p500", 91);
    largest_sum::<P664, 65>("p664", 2115);
}

/// The residue enumeration of step 7 (3.6, "Step 7, derived"; 3.8),
/// through `step_seven` itself. In the order, `n = 1`, take `γ₁ = 1`
/// and `γ₂ = θ` with integer coordinates: `d₁ = 1` is odd and step 7's
/// `θ` is `γ₂`. Over the 256 vectors of residues modulo 4, the
/// integral `θ` of norm 7 modulo 8 are 32 classes. Step 7 transforms
/// and accepts 8 of them, four as the class of 1 and four as the
/// class of `i`, and drops the generator on the other 24; none is
/// outside the two classes. The 8 are the 7 of those 32 that the
/// reference's table (`get_endtype`, **Read**, with its last two
/// coordinates in the natural order) transforms, and
/// `(2, 2, 0, 3)`, which its comment lists and its code refuses. Its
/// eighth entry, `(2, 2, 2, 3)`, has norm 3 modulo 8 and is none of
/// the 32. The outcome depends on the residues alone: three primes
/// that are 7 modulo 8 and three representatives of each class agree.
#[test]
fn step_seven_is_the_enumeration_of_its_classes() {
    type Toy = Int<2>;
    const REFERENCE: [[i64; 4]; 8] = [
        [2, 0, 2, 1],
        [2, 0, 2, 3],
        [2, 2, 0, 1],
        [2, 2, 2, 3],
        [0, 2, 1, 2],
        [0, 2, 3, 2],
        [2, 2, 1, 0],
        [2, 2, 3, 0],
    ];
    let one = Toy::one();
    for (prime, shift) in [(7, 0), (7, 4), (23, 0), (23, -8), (31, 4), (31, -8)] {
        let at = format!("p = {prime}, shift {shift}");
        let mut integral = Vec::new();
        let mut accepted = Vec::new();
        let mut outside = 0;
        let mut tally = Tally::new();
        for index in 0..256_i64 {
            let class = [index / 64, index / 16 % 4, index / 4 % 4, index % 4];
            let theta = class.map(|residue| residue + shift);
            let [a, b, c, d] = theta;
            let seventh = |tally: &mut Tally| {
                step_seven(
                    &Toy::from_i64(prime),
                    &one,
                    [2, 0, 0, 0].map(Toy::from_i64),
                    theta.map(|k| Toy::from_i64(2 * k)),
                    tally,
                )
            };
            // Neither 1 nor i modulo 2·O0: the invariant, by its name.
            // Such a θ has an even norm, which an odd d₁ excludes.
            if (a - d).rem_euclid(2) == (b - c).rem_euclid(2) {
                outside += 1;
                assert!(
                    seventh(&mut Tally::new()).err()
                        == Some(Error::Invariant(invariant::EQUATION_THETA_CLASS)),
                    "{at}, {class:?}"
                );
                continue;
            }
            if (a * a + b * b + prime * (c * c + d * d)).rem_euclid(8) != 7 {
                continue;
            }
            integral.push(class);
            let found =
                seventh(&mut tally).unwrap_or_else(|error| panic!("{at}, {class:?}: {error:?}"));
            if let Some(found) = found {
                assert!(*found.halved, "{at}, {class:?}");
                accepted.push(class);
            }
        }
        assert_eq!(integral.len(), 32, "{at}");
        assert_eq!(outside, 128, "{at}");
        let mut expected: Vec<[i64; 4]> = REFERENCE
            .into_iter()
            .filter(|class| integral.contains(class))
            .collect();
        assert_eq!(expected.len(), 7, "{at}");
        assert!(!integral.contains(&[2, 2, 2, 3]), "{at}");
        expected.push([2, 2, 0, 3]);
        expected.sort_unstable();
        accepted.sort_unstable();
        assert_eq!(accepted, expected, "{at}");
        let counts: Vec<(&str, u32)> = Event::ALL
            .iter()
            .map(|event| (event.name(), tally.events[event.index()]))
            .filter(|(_, count)| *count > 0)
            .collect();
        assert_eq!(
            counts,
            [
                ("one_accept", 4),
                ("one_drop", 12),
                ("i_accept", 4),
                ("i_drop", 12)
            ],
            "{at}"
        );
    }
}

/// `tests/data/reference.tsv`, the pinned reference's own witnesses,
/// which `scripts/check_equation_conventions.sh` writes and the
/// `c-vectors` job holds the file to.
const REFERENCE: &str = include_str!("../../tests/data/reference.tsv");

/// The reference's witnesses at one set through E1 to E6 (3.8, R8).
/// The reference gives `μ₁`, `μ₂`, `θ` and `small` for the ideal of a
/// `shortest` line of `ideal.tsv`, at its exponent `e − 2`; `small` is
/// in `I` with `nrd(small) = T·n`, and `μ_k` in its equivalent `J` with
/// `nrd(μ_k) = n·d_k`. Our arithmetic forms `β_k = μ_k·small/n` and
/// `d_k`, and `θ` is the reference's own, so E5 compares the
/// reference's `θ` with `β₂·conj(β₁)/T` in our convention. The input
/// pair is Stage 2's reduction, as in signing. Returns how many lines
/// were checked and how many of them have `b = 1`.
fn reference_set<S, const W: usize, const D: usize, const G: usize>(set: &str) -> [usize; 2]
where
    S: prism_ideal::reduce::ReductionSet<W, D>,
{
    use super::{divided, norm_four};
    use crate::equivalent::{exact, leave, leave_each};
    use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, Schedule};
    use prism_ideal::GenericHnf;
    use prism_int::SecretInt;
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
    let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set's prime");
    let prime = crate::width::resize::<W, G>(&narrow).expect("fits");
    let mut counts = [0; 2];
    let lines = REFERENCE
        .lines()
        .filter(|line| line.starts_with("reference\t"))
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|fields| fields[1] == set);
    for (index, fields) in lines.enumerate() {
        let at = format!("{set}, reference line {index}");
        assert_eq!(fields.len(), 24, "{at}");
        assert_eq!(fields[6], "=", "{at}");
        let narrow_norm = SecretInt::<W>::from_public(&int(fields[2]));
        let root = [3, 4].map(|at| SecretInt::<W>::from_public(&int(fields[at])));
        let (u, v) = GenericHnf::from_norm_and_root(&narrow_norm, &root).generators();
        let reduced: Reduced<W> =
            Basis::from_intersection(&narrow_norm, u, v, Class::Generic, &bounds)
                .reduce(Schedule::StepTable);
        let norm: Int<G> = leave(&narrow_norm).expect("fits");
        let u = leave_each(&reduced.u).expect("fits");
        let v = leave_each(&reduced.v).expect("fits");
        let exponent: u32 = fields[5].parse().expect("t");
        let halved = match fields[7] {
            "0" => false,
            "1" => true,
            other => panic!("{at}: b is {other}"),
        };
        let [mu1, mu2, theta, small] = [8, 12, 16, 20].map(|at| four::<G>(&fields[at..]));
        let n = exact(
            &inner(&prime, &small, &small).unwrap(),
            &norm.shl(2).unwrap(),
            "nrd(small) is not a multiple of T",
        )
        .unwrap_or_else(|error| panic!("{at}: {error:?}"));
        let beta = |mu: &[Int<G>; 4]| {
            divided(
                &multiply(&prime, mu, &small).unwrap(),
                &n,
                "μ·small is not a multiple of n",
            )
            .unwrap_or_else(|error| panic!("{at}: {error:?}"))
        };
        let degree = |mu: &[Int<G>; 4]| {
            norm_four(&prime, mu, &n).unwrap_or_else(|error| panic!("{at}: {error:?}"))
        };
        let witness = Witness {
            first: beta(&mu1),
            second: beta(&mu2),
            theta,
            degrees: [degree(&mu1), degree(&mu2)],
            halved: Zeroizing::new(halved),
        };
        check(&prime, &norm, &u, &v, exponent, &witness)
            .unwrap_or_else(|error| panic!("{at}: {error:?}"));
        // The controls: the conventions are what the pass rests on. The
        // other order of θ's product, β₁·conj(β₂)/T = conj(θ), is
        // refused by E5; and β formed as small·μ/n, the other order of
        // that product, is refused.
        let other_theta = Witness {
            first: witness.first.clone(),
            second: witness.second.clone(),
            theta: conjugate(&witness.theta),
            degrees: witness.degrees.clone(),
            halved: Zeroizing::new(halved),
        };
        assert_eq!(
            check(&prime, &norm, &u, &v, exponent, &other_theta),
            Err(Error::Invariant(invariant::EQUATION_E5_PRODUCT)),
            "{at}"
        );
        // small·μ is not a multiple of n, or what it gives fails E1–E6.
        let after = |mu: &[Int<G>; 4]| divided(&multiply(&prime, &small, mu)?, &n, "");
        let refused = match (after(&mu1), after(&mu2)) {
            (Ok(first), Ok(second)) => {
                let other_beta = Witness {
                    first,
                    second,
                    theta: witness.theta.clone(),
                    degrees: witness.degrees.clone(),
                    halved: Zeroizing::new(halved),
                };
                check(&prime, &norm, &u, &v, exponent, &other_beta).is_err()
            }
            _ => true,
        };
        assert!(refused, "{at}");
        counts[0] += 1;
        counts[1] += usize::from(halved);
    }
    counts
}

/// Every witness of the reference at the three sets it builds for
/// passes E1 to E6 at the exponent it was made at, `e − 2`: sixteen a
/// set, on the ideals of both sizes of `ideal.tsv`, some with `b = 1`.
#[test]
fn the_references_witnesses_pass_our_postconditions() {
    use prism_field::{P248, P376, P500};
    let counts = [
        reference_set::<P248, 11, 22, 26>("p248"),
        reference_set::<P376, 16, 32, 38>("p376"),
        reference_set::<P500, 21, 42, 49>("p500"),
    ];
    assert_eq!(counts.map(|[checked, _]| checked), [16; 3]);
    assert!(counts.iter().all(|[_, halved]| *halved >= 1), "{counts:?}");
}
