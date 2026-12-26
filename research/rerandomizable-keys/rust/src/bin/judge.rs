// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The judge of section F's positive control: the library's verifier,
//! answering one request a line.
//!
//!     judge SET
//!
//! It reads requests on standard input and writes one answer a line on
//! standard output. Every value is lower-case hex. There are three
//! requests:
//!
//! - `pair KEY`: the verifier's own pair for a key, `ok xP xQ xR`, the
//!   three abscissas as the verifier computes them
//!   (`prism_isogeny::torsion::even_basis`, through this crate's
//!   `key_points`); or `refused NAME` for a key the verifier does not
//!   take. The key's model is not tested: the verifier has no model
//!   rule for a key.
//! - `scalar KEY SIGNATURE SCALAR`:
//!   `prism_verify::research::verify_scalar` at the set's full
//!   challenge width; `accepted`, or `refused NAME`.
//! - `verify KEY MESSAGE SIGNATURE`: `prism_verify::verify`; `accepted`,
//!   or `refused NAME`.
//!
//! `NAME` is the `VerifyError`'s. A line that is none of the three is
//! answered `error …` and the program goes on. It ends at the end of its
//! input.
//!
//! The mover (`../sage/control.py`) shares no code with this program: it
//! takes from it a key's pair and a verdict, and nothing else.

use prism_field::ParameterSet;
use prism_verify::VerifyError;
use rerandomizable_keys_walk::at_set;
use rerandomizable_keys_walk::key_points;
use rerandomizable_keys_walk::vectors::{hex, unhex};
use rerandomizable_keys_walk::Stop;
use std::io::{BufRead, Write};

fn verdict(result: Result<(), VerifyError>) -> String {
    match result {
        Ok(()) => "accepted".to_string(),
        Err(error) => format!("refused {error:?}"),
    }
}

fn pair<L: ParameterSet>(key: &[u8]) -> String {
    match key_points::<L>(key) {
        Ok(points) => {
            let abscissas = [points.p, points.verifier_q, points.r].map(|point| point.x_affine());
            match abscissas {
                [Some(p), Some(q), Some(r)] => format!(
                    "ok {} {} {}",
                    hex(&L::ext_encode(p)),
                    hex(&L::ext_encode(q)),
                    hex(&L::ext_encode(r))
                ),
                _ => "refused Basis".to_string(),
            }
        }
        Err(Stop::Refused(refusal)) => format!("refused {}", refusal.name()),
        Err(Stop::Counterexample(statement)) => format!("error counterexample: {statement}"),
    }
}

fn answer<L: ParameterSet>(line: &str) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some(values) = words.get(1..).and_then(|rest| {
        rest.iter()
            .map(|word| unhex(word))
            .collect::<Option<Vec<_>>>()
    }) else {
        return "error not hex".to_string();
    };
    match (words.first().copied(), values.as_slice()) {
        (Some("pair"), [key]) => pair::<L>(key),
        (Some("scalar"), [key, signature, scalar]) => verdict(
            prism_verify::research::verify_scalar::<L>(key, signature, scalar, L::CHALLENGE_BITS),
        ),
        (Some("verify"), [key, message, signature]) => {
            verdict(prism_verify::verify::<L>(key, message, signature))
        }
        _ => "error unknown request".to_string(),
    }
}

fn serve<L: ParameterSet>() {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.expect("a line of standard input");
        writeln!(stdout, "{}", answer::<L>(&line)).expect("standard output");
        stdout.flush().expect("standard output");
    }
}

fn main() {
    let set = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: judge SET");
        std::process::exit(2);
    });
    at_set!(set.as_str(), serve());
}
