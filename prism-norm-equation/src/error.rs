// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The one error type of the stage, and the names of its caps.

use core::fmt;

use prism_int::{Int, IntError};

use crate::source::SourceRefused;

/// A counted loop of this stage: a row of the cap table of
/// `docs/SIGNER_SPEC.md` 3.2. Parts 3c and 3d add theirs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    /// F1: draws until one is below the bound.
    Uniform,
    /// F4, F6: division steps.
    Euclid,
    /// F2: candidates for a non-residue.
    Nonresidue,
    /// F5: divisions by one listed prime, and the multiplications of its
    /// power.
    Valuation,
}

impl Cap {
    /// The cap's name in the specification's table.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Uniform => "uniform",
            Self::Euclid => "euclid",
            Self::Nonresidue => "nonresidue",
            Self::Valuation => "valuation",
        }
    }
}

/// The division steps Euclid's algorithm is allowed at `N` limbs, the cap
/// `euclid`: two for each bit of the width, the integer layer's own rule
/// (`docs/SIGNER_SPEC.md` 2.1.6).
#[must_use]
pub const fn euclid_steps<const N: usize>() -> u32 {
    2 * Int::<N>::BITS
}

/// Why a function of this stage returned no result.
///
/// No variant carries an integer, and none is formatted with one. Which
/// variant is returned, and which cap an [`Error::Exhausted`] names, can
/// depend on secret values: they are for this stage's tests and
/// measurements, and the signer's entry returns one failure to its caller
/// (`docs/SIGNER_SPEC.md` 3.9, H12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A counted loop reached its cap.
    Exhausted(Cap),
    /// The random source refused.
    Source,
    /// The integer layer refused: an overflow, or an operand it does not
    /// take.
    Int(IntError),
    /// An identity the specification states did not hold. The name says
    /// which. Reached only by an input outside the function's contract,
    /// or by an error in the specification.
    Invariant(&'static str),
}

impl From<IntError> for Error {
    fn from(error: IntError) -> Self {
        Self::Int(error)
    }
}

impl From<SourceRefused> for Error {
    fn from(_: SourceRefused) -> Self {
        Self::Source
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted(cap) => write!(f, "the cap `{}` was reached", cap.name()),
            Self::Source => f.write_str("the random source refused"),
            Self::Int(error) => write!(f, "the integer layer refused: {error}"),
            Self::Invariant(name) => write!(f, "an invariant did not hold: {name}"),
        }
    }
}

impl std::error::Error for Error {}
