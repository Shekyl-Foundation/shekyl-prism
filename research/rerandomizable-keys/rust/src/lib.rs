// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The public walk of the rerandomizable-keys research line, in Rust.
//!
//! `check_public` and `rerandomize_public` of `../SPEC.md`, sections B.1
//! to B.7 as amended on 2026-12-24, written from that text.
//!
//! **Research code. Variable time, and no constant-time claim.** Its
//! running time depends on the key and on the tweak. It exists to show
//! that a second implementation, on abscissas alone, returns the bytes
//! and the refusals of the Sage reference on full points. It is not a
//! member of the repository's workspace and nothing depends on it.
//!
//! The arithmetic is this crate's own ([`xonly`]): the library keeps its
//! doubling and addition private, and this crate does not change that.
//! Every function that returns a projective value passes it through a
//! [`xonly::Scale`], so a test can multiply both coordinates of every
//! such value by a random factor and require the same bytes
//! (`walk_scale_free`).
//!
//! Each row of the specification's table B.9 is one function in
//! [`walk`], so that a fixed-work method (part 4 of the line) replaces a
//! function and touches no caller.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod control;
pub mod order;
pub mod stream;
pub mod vectors;
pub mod walk;
pub mod xonly;

pub use walk::{check_public, key_points, rerandomize_public, CheckedKey, Refusal, Stop, Trace};
