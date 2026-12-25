// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! Number theory on public integers: F1 to F6 of `docs/SIGNER_SPEC.md`
//! 3.3.
//!
//! Variable time, all of it. An operand here can be a secret that was
//! declassified or that was created from the random source
//! (`docs/SIGNER_SPEC.md` 3.9).

pub use crate::cornacchia::{
    cornacchia_extended, cornacchia_prime, valuation_steps, TwoSquares, SMALL_PRIMES,
};
pub use crate::error::euclid_steps;
pub use crate::lattice::{close_vector, reduce_lattice, Basis2, Vector2};
pub use crate::prime::is_probable_prime;
pub use crate::square_root::{sqrt_mod, NONRESIDUE_CANDIDATES};
pub use crate::uniform::{uniform, uniform_symmetric, UNIFORM_DRAWS};
