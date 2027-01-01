// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Stage 3 of the PRISM signer: `docs/SIGNER_SPEC.md`, section 3.
//!
//! **Not constant time: variable-time on secret values until the hardening stage (G4).**
//! This is the functional stage. Its loops, retries and early exits
//! depend on the values it is given, and some of those values are secret.
//! The specification's inventory (3.9) lists every such place, and the
//! hardening stage starts from that list.
//!
//! What exists: [`number`], the number theory on public integers, F1 to
//! F6 of section 3.3 (part 3b); [`sample`], the random left ideal of a
//! given prime norm, F7 of section 3.4; [`equivalent`], the
//! equivalent ideal of small prime norm, F8, and the shortest equivalent
//! ideal, F9, of section 3.5 (part 3c); and [`equation`], the norm
//! equation, F10 of section 3.6 (part 3d).
//!
//! # Rules every function here keeps
//!
//! - It computes in the public integer [`prism_int::Int`], whose
//!   arithmetic refuses an overflow and wipes on drop.
//! - Every loop has a public cap, a [`Cap`], and reaching it is
//!   [`Error::Exhausted`] with that cap.
//! - Randomness comes from the one [`RandomSource`] the caller passes.
//!   Nothing reads the clock, the operating system or a global.
//! - An identity the specification states is checked before a result is
//!   returned, and its failure is [`Error::Invariant`]: an error, never a
//!   panic.
//! - An error carries no integer.
#![forbid(unsafe_code)]
#![deny(missing_docs)]
// The library does not unwrap. Tests may.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod candidate;
mod cornacchia;
pub mod equation;
pub mod equivalent;
mod error;
mod lattice;
pub mod number;
mod prime;
pub mod sample;
mod source;
mod square_root;
mod uniform;
mod width;

pub use error::{Cap, Error};
pub use source::{RandomSource, SourceRefused};

// After every public item: the surface check reads a file up to its first
// test-only item.
#[cfg(test)]
mod measure;
