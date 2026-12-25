// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The random source the caller injects.

/// The source had no bytes to give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceRefused;

/// The one source of randomness of this stage.
///
/// The caller passes it to every function that draws. Each function's
/// documentation says how many bytes it asks for and in what order, so a
/// recorded stream replays.
pub trait RandomSource {
    /// Fills `buffer` with uniform bytes, or refuses and leaves no
    /// promise about what `buffer` holds.
    ///
    /// # Errors
    ///
    /// [`SourceRefused`] when the source cannot fill the buffer.
    fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused>;
}
