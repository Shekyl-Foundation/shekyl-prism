// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Admission, signing intersection and guarded reduction on secret inputs under
//! Memcheck (`scripts/ci/check_ct_taint.py`, `docs/SIGNER_SPEC.md` 2.4).
//!
//! Cargo builds this example with the release profile, so each generic
//! function is compiled here the way a signer that links the library
//! compiles it. The runner marks the secret bytes undefined through the
//! debugger before any of them is read. Memcheck then reports every branch
//! that depends on one.
//!
//! The input file holds thirteen secret integers and the public challenge
//! scalar. Each integer is a little-endian magnitude at the set's limb
//! width followed by one sign byte, as `scripts/stage2c_fixtures.py`
//! writes them: the key's norm, its root, the pair `(u, v)`, and the root
//! of the challenge ideal.
#![forbid(unsafe_code)]

use std::hint::black_box;
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use prism_field::{P248, P324, P376, P500, P664};
use prism_ideal::reduce::{Basis, Bounds, Class, ReductionSet, Schedule};
use prism_ideal::{GenericHnf, GuardedIdeal};
use prism_int::SecretInt;

/// Bytes of one limb of an input magnitude.
const LIMB_BYTES: usize = 8;
/// Bytes of the sign that follows a magnitude.
const SIGN_BYTES: usize = 1;
/// The norm, the key's root, `u`, `v` and the challenge root.
const SECRET_INPUTS: usize = 1 + 2 + 4 + 4 + 2;
/// How often the example looks for the runner's resume file.
const RESUME_POLL: Duration = Duration::from_millis(1);

/// Announce the secret bytes and wait until the runner has marked them.
///
/// The runner changes only Memcheck's shadow of the bytes. The buffer is
/// passed through `black_box` afterwards, so no value read before the
/// wait can stand in for a byte read after it.
fn taint(secret: &mut [u8], resume: Option<&Path>) {
    if let Some(resume) = resume {
        println!("{:p} {}", secret.as_ptr(), secret.len());
        io::stdout().flush().expect("stdout is open");
        // Stay schedulable so vgdb can deliver its monitor command without
        // ptrace privileges. The runner creates this file after marking.
        while !resume.exists() {
            std::thread::sleep(RESUME_POLL);
        }
    }
    black_box(secret);
}

fn read_scalar<const W: usize>(bytes: &[u8]) -> SecretInt<W> {
    let (magnitude, sign) = bytes.split_at(W * LIMB_BYTES);
    let n = SecretInt::from_le_bytes(magnitude);
    let negative = SecretInt::<1>::from_u64(u64::from(sign[0])).is_odd();
    SecretInt::select(&n, &n.neg(), &negative)
}

fn run<S: ReductionSet<W, D>, const W: usize, const D: usize>(
    bytes: &mut [u8],
    resume: Option<&Path>,
) {
    let stride = W * LIMB_BYTES + SIGN_BYTES;
    let (secret, scalar) = bytes.split_at_mut(SECRET_INPUTS * stride);
    assert_eq!(scalar.len(), S::S_LEN, "one public challenge scalar");
    taint(secret, resume);
    let mut values = secret.chunks_exact(stride).map(read_scalar::<W>);
    let mut next = || values.next().expect("thirteen secret inputs");
    let norm = next();
    let key_root = [next(), next()];
    let u = std::array::from_fn(|_| next());
    let v = std::array::from_fn(|_| next());
    let challenge_root = [next(), next()];
    let hnf = GenericHnf::from_norm_and_root(&norm, &key_root);
    // The verdict left the secret domain inside `admit`. Memcheck still
    // holds it undefined, so this one test of it is reported and the
    // runner accepts it by this line.
    let Some(key) = GuardedIdeal::<S, W, D>::admit(norm, hnf.columns(), u, v) else {
        panic!("the fixture is an admitted key");
    };
    let intersection = black_box(&key)
        .intersection(black_box(scalar), black_box(&challenge_root))
        .expect("the fixture's challenge is valid");
    let bounds = Bounds::<W, D>::new::<S>().expect("the set's reduction bounds fit");
    let basis = Basis::from_intersection(
        &intersection.norm,
        intersection.u,
        intersection.v,
        Class::Guarded,
        &bounds,
    );
    black_box(basis.reduce(Schedule::StepTable));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [set, input, rest @ ..] = args.as_slice() else {
        panic!("expected SET FILE [RESUME]");
    };
    let resume = rest.first().map(Path::new);
    let mut bytes = std::fs::read(input).expect("the input file is readable");
    match set.as_str() {
        "p248" => run::<P248, _, _>(&mut bytes, resume),
        "p324" => run::<P324, _, _>(&mut bytes, resume),
        "p376" => run::<P376, _, _>(&mut bytes, resume),
        "p500" => run::<P500, _, _>(&mut bytes, resume),
        "p664" => run::<P664, _, _>(&mut bytes, resume),
        other => panic!("unknown parameter set {other}"),
    }
}
