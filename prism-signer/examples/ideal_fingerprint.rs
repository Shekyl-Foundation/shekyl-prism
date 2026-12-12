// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Research harness for branch `experiment/ideal-class-fingerprint`.
//!
//! Signs `count` messages under a fixed *test* key with the native stream
//! keyed (production) and from a public seed (baseline). The same message
//! and caller randomness are used in both modes, so each pair shares its
//! salt and challenge degree q. Writes one TSV row per signature: public
//! data and local counters only. No seed or secret is printed.
//!
//! usage: ideal_fingerprint <backend-dir> <lvl1|lvl3|lvl5> <key-index> <count> <keyed|public|both> <out.tsv>

use prism_field::{P248, P376, P500};
use prism_signer::{limits, SecretSeed, Session, StreamSource};
use prism_verify::set::Committed;
use sha3::{
    digest::{ExtendableOutput, Update, XofReader},
    Shake256,
};
use std::io::Write;
use std::time::Instant;

fn xof(parts: &[&[u8]], out: &mut [u8]) {
    let mut h = Shake256::default();
    for p in parts {
        h.update(&(p.len() as u64).to_le_bytes());
        h.update(p);
    }
    h.finalize_xof().read(out);
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn run<L: Committed>(
    program: &std::path::Path,
    key: u32,
    count: u32,
    modes: &[StreamSource],
    out: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    // A fixed, published test key: SHAKE256("prism-ideal-fingerprint-test-key", index).
    let mut bytes = [0u8; limits::STREAM_LEN];
    xof(
        &[b"prism-ideal-fingerprint-test-key", &key.to_le_bytes()],
        &mut bytes,
    );
    let seed = SecretSeed::from_bytes(bytes);
    let session = Session::<L>::open(program, &seed)?;
    let pk = hex(session.public_key());
    // FP_START offsets the message index, for a fresh replication batch.
    let start: u32 = std::env::var("FP_START")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    for i in start..start + count {
        let mut message = [0u8; 32];
        xof(
            &[b"message", &key.to_le_bytes(), &i.to_le_bytes()],
            &mut message,
        );
        let mut nonce = [0u8; limits::CALLER_RANDOMNESS_LEN];
        xof(
            &[b"nonce", &key.to_le_bytes(), &i.to_le_bytes()],
            &mut nonce,
        );
        for mode in modes {
            let started = Instant::now();
            let result = session.sign_with_stream(&message, &nonce, *mode);
            let micros = started.elapsed().as_micros();
            let name = match mode {
                StreamSource::Keyed => "keyed",
                _ => "public",
            };
            match result {
                Ok(r) => writeln!(
                    out,
                    "{key}\t{name}\t{i}\t{pk}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{micros}\tok",
                    hex(&message),
                    hex(&nonce),
                    r.hash_candidates,
                    r.prime_candidates,
                    r.backend_errors,
                    r.verification_rejections,
                    hex(&r.signature)
                )?,
                Err(e) => writeln!(
                    out,
                    "{key}\t{name}\t{i}\t{pk}\t{}\t{}\t0\t0\t0\t0\t-\t{micros}\terr:{e}",
                    hex(&message),
                    hex(&nonce)
                )?,
            }
        }
        out.flush()?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 7 {
        return Err("usage: ideal_fingerprint <backend-dir> <lvl1|lvl3|lvl5> <key-index> <count> <keyed|public|both> <out.tsv>".into());
    }
    let level = args[2].as_str();
    let program = std::path::PathBuf::from(&args[1]).join(format!("prism_signer_{level}"));
    let key: u32 = args[3].parse()?;
    let count: u32 = args[4].parse()?;
    let modes: Vec<StreamSource> = match args[5].as_str() {
        "keyed" => vec![StreamSource::Keyed],
        "public" => vec![StreamSource::Public],
        "both" => vec![StreamSource::Keyed, StreamSource::Public],
        _ => return Err("mode is keyed, public or both".into()),
    };
    let mut out = std::io::BufWriter::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&args[6])?,
    );
    match level {
        "lvl1" => run::<P248>(&program, key, count, &modes, &mut out),
        "lvl3" => run::<P376>(&program, key, count, &modes, &mut out),
        "lvl5" => run::<P500>(&program, key, count, &modes, &mut out),
        _ => Err("level is lvl1, lvl3 or lvl5".into()),
    }
}
