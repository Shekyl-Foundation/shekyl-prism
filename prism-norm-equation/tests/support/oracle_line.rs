// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! How a witness and a tally are written on one line of `equation.tsv`.
//!
//! The unit tests and `tests/equation.rs` both compare a call with the
//! oracle. The bytes are this format and no other.

/// The fifteen integers of a witness, then `b` as `0x0` or `0x1`.
pub(super) fn witness_line(
    coordinates: impl IntoIterator<Item = String>,
    halved: bool,
) -> Vec<String> {
    let mut out: Vec<String> = coordinates.into_iter().collect();
    out.push(format!("0x{}", u8::from(halved)));
    out
}

/// `name=count` for each nonzero event, then `generators` and `passes`
/// when those are nonzero, sorted.
pub(super) fn tally_line(
    events: impl IntoIterator<Item = (&'static str, u32)>,
    generators: u32,
    passes: u32,
) -> Vec<String> {
    let mut out: Vec<String> = events
        .into_iter()
        .chain([("generators", generators), ("passes", passes)])
        .filter(|(_, count)| *count > 0)
        .map(|(name, count)| format!("{name}={count}"))
        .collect();
    out.sort();
    out
}
