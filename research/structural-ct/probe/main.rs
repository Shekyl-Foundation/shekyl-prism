// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! research/structural-ct probe. Not part of any crate on dev.
//!
//! Built as an example inside a detached checkout of dev `fcca2ea` by
//! `../setup.sh`. It times nothing. It exercises `GuardedIdeal::admit` and
//! `GuardedIdeal::intersection` (which contains the Fermat ladder) on one
//! case of a case file, for three instruments:
//!
//! - Memcheck: the secret buffer's address and length are printed, the
//!   driver marks it undefined through vgdb, then touches RESUME.
//! - QEMU `-d nochain,exec`: the region from a probe's entry to `probe_end`.
//! - objdump: the probe and control symbols name the scanned code.
//!
//! Usage: structural_ct MODE SET CASEFILE INDEX [RESUME]
//!   MODE: admit | inter | control-branch | control-index | control-div | expand
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../stage2c/reducer.rs"]
mod reducer;

use prism_field::{ParameterSet, P248, P324, P376, P500, P664};
use prism_int::SecretInt;
use reducer::{Basis, Bounds, ReductionSet};
use shekyl_prism::hazmat::ideal::{GenericHnf, GuardedIdeal};
use std::hint::black_box;
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

/// Largest buffer any set needs: 27 entries of (8·27 + 1) bytes at P664.
const ENTRIES: usize = 27;
const MAX_BUFFER: usize = ENTRIES * (8 * 27 + 1);

fn magnitude(hex: &str) -> Vec<u8> {
    hex.trim_start_matches('-')
        .as_bytes()
        .rchunks(2)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
        .collect()
}

fn parse<const W: usize>(hex: &str) -> SecretInt<W> {
    let x = SecretInt::from_le_bytes(&magnitude(hex));
    if hex.starts_with('-') {
        x.neg()
    } else {
        x
    }
}

/// Public encoding of a decoded value into the secret buffer: magnitude
/// little endian in 8·W bytes, then a sign byte.
fn put(out: &mut [u8], hex: &str, w: usize) {
    let m = magnitude(hex);
    assert!(m.len() <= 8 * w, "value wider than the set");
    out[..m.len()].copy_from_slice(&m);
    out[8 * w] = u8::from(hex.starts_with('-') && m.iter().any(|&b| b != 0));
}

/// Constant-time read of one entry, as `scripts/ci/stage2c/probe.rs` does.
#[inline(always)]
fn read<const W: usize>(bytes: &[u8]) -> SecretInt<W> {
    let (mag, sign) = bytes.split_at(8 * W);
    let n = SecretInt::<W>::from_le_bytes(mag);
    let negative = SecretInt::<1>::from_u64(u64::from(sign[0])).is_odd();
    SecretInt::select(&n, &n.neg(), &negative)
}

struct Decoded<const W: usize> {
    norm: SecretInt<W>,
    hnf: [[SecretInt<W>; 4]; 4],
    u: [SecretInt<W>; 4],
    v: [SecretInt<W>; 4],
    root: [SecretInt<W>; 2],
}

#[inline(always)]
fn decode<const W: usize>(buf: &[u8]) -> Decoded<W> {
    let stride = 8 * W + 1;
    let mut it = buf.chunks_exact(stride).map(read::<W>);
    let norm = it.next().unwrap();
    let hnf = std::array::from_fn(|_| std::array::from_fn(|_| it.next().unwrap()));
    let u = std::array::from_fn(|_| it.next().unwrap());
    let v = std::array::from_fn(|_| it.next().unwrap());
    let root = std::array::from_fn(|_| it.next().unwrap());
    Decoded { norm, hnf, u, v, root }
}

#[inline(always)]
fn run_admit<S: ReductionSet<W, D>, const W: usize, const D: usize>(buf: &[u8]) {
    let d = decode::<W>(buf);
    let key = GuardedIdeal::<S, W, D>::admit(d.norm, &d.hnf, d.u, d.v);
    black_box(&key);
    mark_admitted();
    black_box(key);
}

#[inline(always)]
fn run_inter<S: ReductionSet<W, D>, const W: usize, const D: usize>(buf: &[u8], scalar: &[u8]) {
    let d = decode::<W>(buf);
    let key = GuardedIdeal::<S, W, D>::admit(d.norm, &d.hnf, d.u, d.v);
    mark_admitted();
    // The admission verdict is the documented exit of `admit`; this
    // `if let` is its consequence in the harness, not in the library.
    if let Some(key) = key {
        let found = key.intersection(scalar, &d.root);
        black_box(found);
    }
}

macro_rules! probes {
    ($($set:ty, $w:literal, $admit:ident, $inter:ident);*) => {$(
        #[inline(never)]
        fn $admit(buf: &[u8]) { run_admit::<$set, $w, { 2 * $w }>(buf) }
        #[inline(never)]
        fn $inter(buf: &[u8], scalar: &[u8]) { run_inter::<$set, $w, { 2 * $w }>(buf, scalar) }
    )*};
}
probes!(P248, 11, probe_admit_p248, probe_inter_p248;
        P324, 14, probe_admit_p324, probe_inter_p324;
        P376, 16, probe_admit_p376, probe_inter_p376;
        P500, 21, probe_admit_p500, probe_inter_p500;
        P664, 27, probe_admit_p664, probe_inter_p664);

#[inline(never)]
fn mark_admitted() {
    black_box(7_u64);
}

#[inline(never)]
fn probe_end() {
    black_box(0_u64);
}

static TABLE: [u64; 256] = {
    let mut t = [0u64; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        i += 1;
    }
    t
};

/// Known-leaky controls on the same marked buffer. Memcheck must flag the
/// branch and the index, QEMU must see the branch, objdump must see the divide.
#[inline(never)]
fn control_branch(buf: &[u8]) {
    if buf[0] & 1 == 0 {
        black_box(1_u64);
    } else {
        black_box(2_u64);
        black_box(3_u64);
    }
}

#[inline(never)]
fn control_index(buf: &[u8]) {
    black_box(TABLE[usize::from(buf[0])]);
}

#[inline(never)]
fn control_div(buf: &[u8]) {
    let x = u64::from_le_bytes(buf[..8].try_into().unwrap());
    let y = u64::from(buf[8]) | 1;
    black_box(black_box(x) / black_box(y));
}

fn prepare(bytes: &mut [u8], resume: Option<&Path>) {
    if let Some(resume) = resume {
        println!("{:p} {}", bytes.as_ptr(), bytes.len());
        io::stdout().flush().unwrap();
        while !resume.exists() {
            std::thread::sleep(Duration::from_millis(1));
        }
        black_box(&mut *bytes);
    }
}

struct Case {
    fields: Vec<String>,
}

fn case_line(path: &str, index: usize) -> Case {
    let text = std::fs::read_to_string(path).unwrap();
    let line = text.lines().nth(index).expect("index past the case file");
    let cols: Vec<&str> = line.split('\t').collect();
    assert_eq!(cols.len(), 3, "name, verdict, inputs");
    Case { fields: cols[2].split_ascii_whitespace().map(str::to_owned).collect() }
}

/// `public_hex` without its `0x`, in the case-file convention.
fn hexstr<const W: usize>(x: &prism_int::Int<W>) -> String {
    x.public_hex().replacen("0x", "", 1)
}

/// Fill the secret buffer and the public scalar for one case.
fn load<S: ParameterSet, const W: usize>(case: &Case, buf: &mut [u8]) -> Vec<u8> {
    let f = &case.fields;
    assert_eq!(f.len(), 14, "n xn yn u0..u3 v0..v3 s xq yq");
    let stride = 8 * W + 1;
    buf.fill(0);
    let hnf = GenericHnf::from_norm_and_root(&parse::<W>(&f[0]), &[parse(&f[1]), parse(&f[2])]);
    let mut hex: Vec<String> = vec![f[0].clone()];
    for col in hnf.columns() {
        for x in col {
            hex.push(hexstr(&x.declassify().unwrap()));
        }
    }
    hex.extend(f[3..11].iter().cloned());
    hex.push(f[12].clone());
    hex.push(f[13].clone());
    assert_eq!(hex.len(), ENTRIES);
    for (i, h) in hex.iter().enumerate() {
        put(&mut buf[i * stride..(i + 1) * stride], h, W);
    }
    let mut scalar = magnitude(&f[11]);
    assert!(scalar.len() <= S::S_LEN);
    scalar.resize(S::S_LEN, 0);
    scalar
}

/// Fill `u`, `v` of generated keys (`-` in the case file) with the
/// reduced basis of `Basis::secret_candidate`. Prints the completed file.
fn expand<S: ReductionSet<W, D>, const W: usize, const D: usize>(path: &str) {
    let bounds = Bounds::<W, D>::new::<S>();
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let mut f: Vec<String> = cols[2].split_ascii_whitespace().map(str::to_owned).collect();
        let mut verdict = cols[1].to_owned();
        if f[3] == "-" {
            let n = parse::<W>(&f[0]);
            match Basis::secret_candidate::<S, D>(&n, &[parse(&f[1]), parse(&f[2])], &bounds) {
                Some((_, reduced)) => {
                    let hexes: Vec<String> = reduced.u.iter().chain(&reduced.v)
                        .map(|x| hexstr(&x.declassify().unwrap())).collect();
                    f.splice(3..11, hexes);
                }
                None => verdict = "gen-refused".into(),
            }
        }
        println!("{}\t{}\t{}", cols[0], verdict, f.join(" "));
    }
}

/// Outside any instrument: each case's verdict is the path the probe takes.
/// `ok`: admitted, intersection unmarked. `marked`: admitted, intersection
/// marked. `reject-admission`: refused. `challenge-refused`: no intersection.
fn check<S: ReductionSet<W, D>, const W: usize, const D: usize>(path: &str, buf: &mut [u8]) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut counts = std::collections::BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let verdict = line.split('\t').nth(1).unwrap();
        let buf = &mut buf[..ENTRIES * (8 * W + 1)];
        let scalar = load::<S, W>(&case_line(path, i), buf);
        let d = decode::<W>(buf);
        let key = GuardedIdeal::<S, W, D>::admit(d.norm, &d.hnf, d.u, d.v);
        let got = match key {
            None => "reject-admission",
            Some(key) => match key.intersection(&scalar, &d.root) {
                None => "challenge-refused",
                Some(found) => if found.norm.declassify().is_ok() { "ok" } else { "marked" },
            },
        };
        assert_eq!(got, verdict, "{} line {i}", S::NAME);
        *counts.entry(got).or_insert(0) += 1;
    }
    println!("{} {path}: every verdict reproduced {counts:?}", S::NAME);
}

fn run<S: ReductionSet<W, D>, const W: usize, const D: usize>(args: &[String], buf: &mut [u8]) {
    let mode = args[1].as_str();
    if mode == "expand" {
        return expand::<S, W, D>(&args[3]);
    }
    if mode == "check" {
        return check::<S, W, D>(&args[3], buf);
    }
    let resume = args.get(5).map(Path::new);
    let len = ENTRIES * (8 * W + 1);
    let buf = &mut buf[..len];
    let scalar = if mode.starts_with("control") {
        let index: usize = args[4].parse().unwrap();
        buf[0] = index as u8;
        buf[8] = (index >> 8) as u8;
        Vec::new()
    } else {
        let case = case_line(&args[3], args[4].parse().unwrap());
        load::<S, W>(&case, buf)
    };
    prepare(buf, resume);
    match (mode, S::NAME) {
        ("control-branch", _) => control_branch(buf),
        ("control-index", _) => control_index(buf),
        ("control-div", _) => control_div(buf),
        ("admit", "p248") => probe_admit_p248(buf),
        ("admit", "p324") => probe_admit_p324(buf),
        ("admit", "p376") => probe_admit_p376(buf),
        ("admit", "p500") => probe_admit_p500(buf),
        ("admit", "p664") => probe_admit_p664(buf),
        ("inter", "p248") => probe_inter_p248(buf, &scalar),
        ("inter", "p324") => probe_inter_p324(buf, &scalar),
        ("inter", "p376") => probe_inter_p376(buf, &scalar),
        ("inter", "p500") => probe_inter_p500(buf, &scalar),
        ("inter", "p664") => probe_inter_p664(buf, &scalar),
        other => panic!("unknown mode {other:?}"),
    }
    probe_end();
}

fn main() {
    // Allocated first, before any input-dependent work, so its address is
    // the same in every launch of a static binary.
    let mut buf = vec![0u8; MAX_BUFFER];
    let args: Vec<String> = std::env::args().collect();
    assert!(args.len() >= 5, "structural_ct MODE SET CASEFILE INDEX [RESUME]");
    match args[2].as_str() {
        "p248" => run::<P248, 11, 22>(&args, &mut buf),
        "p324" => run::<P324, 14, 28>(&args, &mut buf),
        "p376" => run::<P376, 16, 32>(&args, &mut buf),
        "p500" => run::<P500, 21, 42>(&args, &mut buf),
        "p664" => run::<P664, 27, 54>(&args, &mut buf),
        s => panic!("unknown set {s}"),
    }
}
