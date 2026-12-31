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
    /// F7: attempts until a root is found.
    Root,
    /// F8: candidates drawn from the box.
    Box,
    /// F8: steps of Euclid's algorithm in `Z[i]` on the coefficients.
    Gauss,
    /// F10: passes, each one multiplier of a generator, tried or skipped.
    Passes,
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
            Self::Root => "root",
            Self::Box => "box",
            Self::Gauss => "gauss",
            Self::Passes => "passes",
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

/// The names an [`Error::Invariant`] carries: every one the crate
/// returns, so that a test can format them all.
pub(crate) mod invariant {
    pub(crate) const SQRT_SHARED_OPERAND: &str =
        "sqrt_mod: the operand shares a factor with the modulus";
    pub(crate) const SQRT_WRONG_ROOT: &str = "sqrt_mod: the root does not square to the operand";
    pub(crate) const SQRT_SHARED_CANDIDATE: &str =
        "sqrt_mod: a candidate shares a factor with the modulus";
    pub(crate) const SQRT_ORDER: &str = "sqrt_mod: the order of a power did not fall";
    pub(crate) const SQRT_NO_TWOS: &str = "sqrt_mod: the modulus less one is zero";
    pub(crate) const PRIME_PAIR: &str = "cornacchia_prime: the squares do not sum to the operand";
    pub(crate) const LISTED_PRIME: &str = "cornacchia_extended: a listed prime has no pair";
    pub(crate) const EXTENDED_PAIR: &str =
        "cornacchia_extended: the squares do not sum to the target";
    pub(crate) const LATTICE_CONTRACT: &str = "lattice: n is below one, or x is outside its range";
    pub(crate) const NOT_REDUCED: &str =
        "reduce_lattice: the basis is not a reduced basis of the lattice";
    pub(crate) const NOT_A_BASIS: &str = "close_vector: not a basis of the lattice";
    pub(crate) const NOT_IN_LATTICE: &str = "close_vector: the vector is not in the lattice";
    pub(crate) const NOT_CLOSE: &str =
        "close_vector: a coordinate of the difference is above one half";

    pub(crate) const ROOT: &str = "sample_root: the root is out of range or is no root";
    pub(crate) const SHORTEST_MARKED: &str =
        "shortest_equivalent: a value of the pair, the form or the norm is marked";
    pub(crate) const SHORTEST_NORM: &str =
        "shortest_equivalent: the norm is not positive, or does not divide the first diagonal";
    pub(crate) const SHORTEST_SECOND: &str =
        "shortest_equivalent: the norm does not divide the second diagonal";
    pub(crate) const SHORTEST_HERMITIAN: &str =
        "shortest_equivalent: the norm does not divide the Hermitian product";
    pub(crate) const SHORTEST_UNIT: &str =
        "shortest_equivalent: the determinant over the norm is not a unit";
    pub(crate) const SHORTEST_FORM: &str = "shortest_equivalent: the form is not the pair's";
    pub(crate) const SHORTEST_BOUND: &str =
        "shortest_equivalent: the least norm is above its bound";
    pub(crate) const SHORTEST_TERMINAL: &str = "shortest_equivalent: the pair is not terminal";

    pub(crate) const EQUIVALENT_MARKED: &str =
        "small_prime_equivalent: a value of the pair or the form is marked";
    pub(crate) const EQUIVALENT_NORM: &str =
        "small_prime_equivalent: the norm is not positive, or does not divide the element's norm";
    pub(crate) const EQUIVALENT_FORM: &str =
        "small_prime_equivalent: the form's value is not the element's norm over the ideal's";
    pub(crate) const EQUIVALENT_HERMITIAN: &str =
        "small_prime_equivalent: the norm does not divide the Hermitian product";
    pub(crate) const EQUIVALENT_UNIT: &str =
        "small_prime_equivalent: the determinant over the norm is not a unit";
    pub(crate) const EQUIVALENT_INPUT_FIRST: &str =
        "small_prime_equivalent: the norm does not divide the first diagonal of the input pair";
    pub(crate) const EQUIVALENT_INPUT_SECOND: &str =
        "small_prime_equivalent: the norm does not divide the second diagonal of the input pair";
    pub(crate) const EQUIVALENT_INPUT_HERMITIAN: &str =
        "small_prime_equivalent: the norm does not divide the Hermitian product of the input pair";
    pub(crate) const EQUIVALENT_INPUT_UNIT: &str =
        "small_prime_equivalent: the determinant of the input pair over the norm is not a unit";
    pub(crate) const EQUIVALENT_INPUT_FORM: &str =
        "small_prime_equivalent: the form is not the input pair's";
    pub(crate) const EQUIVALENT_INPUT_TERMINAL: &str =
        "small_prime_equivalent: the input pair is not terminal";
    pub(crate) const EQUIVALENT_ADMISSION: &str =
        "small_prime_equivalent: admission refused a candidate of a class inside the guard";
    pub(crate) const COMPLETION: &str = "complete: the completion's determinant is not one";
    pub(crate) const EQUATION_GENERATOR_NORM: &str =
        "norm_equation: a generator's norm is not a multiple of the ideal's";
    pub(crate) const EQUATION_INVERSE: &str =
        "norm_equation: the first numerator has no inverse modulo the norm";
    pub(crate) const EQUATION_SUM: &str =
        "norm_equation: the shifted target is not a multiple of the norm";
    pub(crate) const EQUATION_HALF: &str = "norm_equation: a halving is not exact";
    pub(crate) const EQUATION_PRODUCT: &str =
        "norm_equation: a product of numerators is not twice an element's";
    pub(crate) const EQUATION_DEGREE: &str =
        "norm_equation: an element's norm is not a multiple of four times the ideal's";
    pub(crate) const EQUATION_THETA: &str = "norm_equation: the product over the norm is not exact";
    pub(crate) const EQUATION_THETA_CLASS: &str =
        "norm_equation: an integral theta is neither one nor i modulo twice the order";
    pub(crate) const EQUATION_BETA: &str =
        "norm_equation: an element times the input's first vector over the norm is not exact";
    pub(crate) const EQUATION_E1: &str =
        "norm_equation: the first identity, an output is not in the input ideal";
    pub(crate) const EQUATION_E2: &str =
        "norm_equation: the second identity, an output's norm is not the ideal's times its degree";
    pub(crate) const EQUATION_E3: &str =
        "norm_equation: the third identity, the degrees do not sum to the power of two";
    pub(crate) const EQUATION_E4: &str =
        "norm_equation: the fourth identity, the first degree is even";
    pub(crate) const EQUATION_E5_ORDER: &str =
        "norm_equation: the fifth identity, theta is not in the order";
    pub(crate) const EQUATION_E5_NORM: &str =
        "norm_equation: the fifth identity, theta's norm is not the product of the degrees";
    pub(crate) const EQUATION_E5_PRODUCT: &str =
        "norm_equation: the fifth identity, theta is not the product over the norm";
    pub(crate) const EQUATION_E6: &str =
        "norm_equation: the sixth identity, theta has no half-integer coordinate";
    /// Every name above.
    #[cfg(test)]
    pub(crate) const ALL: [&str; 52] = [
        SQRT_SHARED_OPERAND,
        SQRT_WRONG_ROOT,
        SQRT_SHARED_CANDIDATE,
        SQRT_ORDER,
        SQRT_NO_TWOS,
        PRIME_PAIR,
        LISTED_PRIME,
        EXTENDED_PAIR,
        LATTICE_CONTRACT,
        NOT_REDUCED,
        NOT_A_BASIS,
        NOT_IN_LATTICE,
        NOT_CLOSE,
        ROOT,
        SHORTEST_MARKED,
        SHORTEST_NORM,
        SHORTEST_SECOND,
        SHORTEST_HERMITIAN,
        SHORTEST_UNIT,
        SHORTEST_FORM,
        SHORTEST_BOUND,
        SHORTEST_TERMINAL,
        EQUIVALENT_MARKED,
        EQUIVALENT_NORM,
        EQUIVALENT_FORM,
        EQUIVALENT_HERMITIAN,
        EQUIVALENT_UNIT,
        EQUIVALENT_INPUT_FIRST,
        EQUIVALENT_INPUT_SECOND,
        EQUIVALENT_INPUT_HERMITIAN,
        EQUIVALENT_INPUT_UNIT,
        EQUIVALENT_INPUT_FORM,
        EQUIVALENT_INPUT_TERMINAL,
        EQUIVALENT_ADMISSION,
        COMPLETION,
        EQUATION_GENERATOR_NORM,
        EQUATION_INVERSE,
        EQUATION_SUM,
        EQUATION_HALF,
        EQUATION_PRODUCT,
        EQUATION_DEGREE,
        EQUATION_THETA,
        EQUATION_THETA_CLASS,
        EQUATION_BETA,
        EQUATION_E1,
        EQUATION_E2,
        EQUATION_E3,
        EQUATION_E4,
        EQUATION_E5_ORDER,
        EQUATION_E5_NORM,
        EQUATION_E5_PRODUCT,
        EQUATION_E6,
    ];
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
    /// F8: the ideal's class is one Stage 2's admission refuses whole,
    /// so no equivalent ideal is admitted (`docs/SIGNER_SPEC.md` 3.5.2,
    /// step 0). Nothing was drawn from the source. The caller draws
    /// another ideal.
    RefusedClass,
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
            Self::RefusedClass => f.write_str("admission refuses the ideal's class"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    //! No error says an integer: its text is its kind and a name.

    use super::{invariant, Cap, Error};
    use prism_int::IntError;

    /// Every error the crate can return.
    fn every_error() -> Vec<Error> {
        let caps = [
            Cap::Uniform,
            Cap::Euclid,
            Cap::Nonresidue,
            Cap::Valuation,
            Cap::Root,
            Cap::Box,
            Cap::Gauss,
            Cap::Passes,
        ];
        let integer = [
            IntError::Overflow,
            IntError::DivisionByZero,
            IntError::Inexact,
            IntError::Negative,
            IntError::Modulus,
            IntError::Count,
            IntError::StepBound,
        ];
        let mut errors = vec![Error::Source, Error::RefusedClass];
        errors.extend(caps.map(Error::Exhausted));
        errors.extend(integer.map(Error::Int));
        errors.extend(invariant::ALL.map(Error::Invariant));
        errors
    }

    /// Neither way of formatting an error prints a digit, so none prints
    /// an integer: an operand cannot reach a log through an error.
    #[test]
    fn no_error_formats_an_integer() {
        for error in every_error() {
            for text in [
                format!("{error}"),
                format!("{error:?}"),
                format!("{error:#?}"),
            ] {
                assert!(!text.is_empty());
                assert!(!text.chars().any(|c| c.is_ascii_digit()), "{text}");
            }
        }
    }

    /// The names of the caps are the rows of the specification's table.
    #[test]
    fn the_caps_have_the_table_names() {
        let names = [
            Cap::Uniform,
            Cap::Euclid,
            Cap::Nonresidue,
            Cap::Valuation,
            Cap::Root,
            Cap::Box,
            Cap::Gauss,
            Cap::Passes,
        ]
        .map(Cap::name);
        assert_eq!(
            names,
            [
                "uniform",
                "euclid",
                "nonresidue",
                "valuation",
                "root",
                "box",
                "gauss",
                "passes"
            ]
        );
    }

    /// Every invariant the sources return is one of the listed names: no
    /// source file builds one from a literal, which the test above would
    /// not see.
    #[test]
    fn every_invariant_is_listed() {
        let sources = [
            include_str!("cornacchia.rs"),
            include_str!("lattice.rs"),
            include_str!("prime.rs"),
            include_str!("square_root.rs"),
            include_str!("uniform.rs"),
            include_str!("sample.rs"),
            include_str!("equivalent.rs"),
            include_str!("candidate.rs"),
            include_str!("equation.rs"),
            include_str!("width.rs"),
        ];
        for source in sources {
            let library = source.split("#[cfg(test)]").next().unwrap();
            for (at, _) in library.match_indices("Error::Invariant(") {
                let rest = &library[at + "Error::Invariant(".len()..];
                // A name of the module, or the parameter of a check that
                // two functions share, whose callers are read below.
                assert!(
                    rest.trim_start().starts_with("invariant::")
                        || rest.starts_with("name)")
                        || rest.starts_with("names.form)"),
                    "{}",
                    &rest[..40]
                );
            }
            // The statement's two quotients are shared by F8 and F9: each
            // call names both of its invariants, or passes on the two it
            // was given.
            for (at, _) in library.match_indices("generator_and_unit(") {
                let call = &library[at..];
                let call = &call[..call.find(')').unwrap()];
                assert!(
                    call.matches("invariant::").count() == 2
                        || call.contains("names.hermitian, names.unit")
                        || call.contains("<const G"),
                    "{call}"
                );
            }
            // The test of the input pair's form is shared likewise: each
            // set of its names is five names of the module.
            for (at, _) in library.match_indices("FormNames = FormNames {") {
                let names = &library[at..];
                let names = &names[..names.find('}').unwrap()];
                assert!(names.matches(": invariant::").count() == 5, "{names}");
            }
            for (at, _) in library.match_indices("pair_form(") {
                let call = &library[at..];
                let call = &call[..call.find(')').unwrap()];
                assert!(
                    call.contains("&NAMES") || call.contains("&INPUT") || call.contains("<const G"),
                    "{call}"
                );
            }
            for (at, _) in library.match_indices("require_two_squares(") {
                let call = &library[at..];
                let call = &call[..call.find(')').unwrap()];
                assert!(
                    call.contains("invariant::")
                        || call.contains("name: &'static str")
                        || call.contains("<const N"),
                    "{call}"
                );
            }
        }
        let mut names = invariant::ALL.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), invariant::ALL.len());
    }
}
