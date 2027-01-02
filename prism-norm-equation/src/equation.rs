// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! F10, the norm equation of `docs/SIGNER_SPEC.md` 3.6.
//!
//! From the terminal pair of a left ideal `I` of norm `T`, two elements
//! `β₁`, `β₂` of `I` with `nrd(β_k) = T·d_k`, `d₁ + d₂ = 2^(t − b)`, `d₁`
//! odd, and `θ = β₂·conj(β₁)/T` in `O0` and not in `Z + Z·i + Z·j + Z·k`
//! (E1 to E6). The search runs in `J`, the shortest equivalent ideal F9
//! finds, whose pair is `(2n, 0, 0, 0)` and `(g, ε)`; at the end
//! `β_k = γ_k·s/n` with `s = U/2`, `U` the first vector of the input pair.
//!
//! Elements are held as numerators: `(a, b, c, d)` is
//! `(a + b·i + c·j + d·k)/2`, with `i² = −1`, `j² = −p` and `k = ij`.
//! `N4(x) = a² + b² + p·(c² + d²)` is four times the reduced norm.
//!
//! **Not constant time:** every count, branch and exit of this file
//! depends on the input ideal and the stream (3.9, H11 and H12).

use core::marker::PhantomData;
use core::num::NonZeroU32;

use prism_field::{DegreeWidth, ParameterSet};
use prism_ideal::reduce::Reduced;
use prism_ideal::IdealSet;
use prism_int::{Int, IntError, SecretInt};
use zeroize::Zeroizing;

use crate::cornacchia::cornacchia_extended;
use crate::equivalent::{
    conjugate, determinant, divided, exact, from_pair, inner, leave, leave_each, multiply,
    norm_four, scaled, subtract, sum, turned, N4_FACTOR, NUMERATOR_DENOMINATOR,
};
use crate::error::{invariant, Cap, Error};
use crate::lattice::{close_vector, reduce_lattice, Basis2};
use crate::source::RandomSource;
use crate::uniform::uniform_symmetric;

/// The cap `passes` of 3.2: passes in one call.
pub const PASSES: u32 = 400_000;

/// Passes on one generator before another is drawn (3.6, step 8).
pub const PER_GENERATOR: u32 = 20_000;

/// [`PER_GENERATOR`] as a call carries it: not zero.
pub(crate) const GENERATOR_PASSES: NonZeroU32 = match NonZeroU32::new(PER_GENERATOR) {
    Some(cap) => cap,
    None => panic!("a generator has at least one pass"),
};

/// The least exponent `t` F10 takes (3.6, the contract).
pub const LEAST_EXPONENT: u32 = 4;

/// The bits of the radius of a generator's coefficients: each is drawn
/// from `[−2¹⁷, 2¹⁷]` (3.6, step 1).
const RADIUS_BITS: u32 = 17;

/// What happened in a call, beyond its passes and generators: one count
/// for each, with the oracle's name (`scripts/stage3d_oracle.py`).
///
/// `TargetNotPositive` and `StepTwoDrop` are disjoint (R19): a dropped
/// generator forms no target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Step 1: `gcd(x₀, n) ≠ 1`, and the generator is refused.
    GeneratorNotUnit,
    /// Step 8: a multiplier sharing a factor with `n`, skipped.
    Skipped,
    /// Step 2: the generator is dropped by the bound on its `z₂`.
    StepTwoDrop,
    /// Step 2: a kept pass whose target `m` is at most zero.
    TargetNotPositive,
    /// Step 5: `M ≤ 0`.
    SumNotPositive,
    /// Step 5: `M` is not 0 modulo 4, both parities even.
    WrongResidueForZero,
    /// Step 5: `M` is not 1 modulo 4, one parity odd.
    WrongResidueForOne,
    /// Step 5: `M` is not 2 modulo 4, both parities odd.
    WrongResidueForTwo,
    /// Step 5: F5 finds no pair.
    NoTwoSquares,
    /// Step 5: `u` and `v` exchanged so that `u ≡ A` modulo 2.
    Exchange,
    /// Step 8: a generator not kept after a refused pass.
    NotRetained,
    /// Step 8: a generator ran through all its multipliers.
    GeneratorCap,
    /// Step 7: `d₁` even, and the generator is dropped.
    EvenFirstDegree,
    /// Step 7: `θ` has a half-integer coordinate; accepted with `b = 0`.
    Untransformed,
    /// Step 7, `θ ≡ 1` modulo `2·O0`: accepted with `b = 1`.
    OneAccept,
    /// Step 7, `θ ≡ 1` modulo `2·O0`: `d₁'` even, and the generator is
    /// dropped.
    OneDrop,
    /// Step 7, `θ ≡ i` modulo `2·O0`: accepted with `b = 1`.
    IAccept,
    /// Step 7, `θ ≡ i` modulo `2·O0`: `d₁'` even, and the generator is
    /// dropped.
    IDrop,
}

impl Event {
    /// Every event, in the order of their counts.
    pub const ALL: [Self; 18] = [
        Self::GeneratorNotUnit,
        Self::Skipped,
        Self::StepTwoDrop,
        Self::TargetNotPositive,
        Self::SumNotPositive,
        Self::WrongResidueForZero,
        Self::WrongResidueForOne,
        Self::WrongResidueForTwo,
        Self::NoTwoSquares,
        Self::Exchange,
        Self::NotRetained,
        Self::GeneratorCap,
        Self::EvenFirstDegree,
        Self::Untransformed,
        Self::OneAccept,
        Self::OneDrop,
        Self::IAccept,
        Self::IDrop,
    ];

    /// The event's name in the oracle's tally.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::GeneratorNotUnit => "generator_nonunit",
            Self::Skipped => "skipped",
            Self::StepTwoDrop => "step2_drop",
            Self::TargetNotPositive => "m_nonpositive",
            Self::SumNotPositive => "M_nonpositive",
            Self::WrongResidueForZero => "M_wrong_residue_for_0",
            Self::WrongResidueForOne => "M_wrong_residue_for_1",
            Self::WrongResidueForTwo => "M_wrong_residue_for_2",
            Self::NoTwoSquares => "F5_none",
            Self::Exchange => "exchange",
            Self::NotRetained => "not_retained",
            Self::GeneratorCap => "generator_cap",
            Self::EvenFirstDegree => "even_first_degree",
            Self::Untransformed => "untransformed",
            Self::OneAccept => "one_accept",
            Self::OneDrop => "one_drop",
            Self::IAccept => "i_accept",
            Self::IDrop => "i_drop",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The passes, generators and events of one call.
///
/// **A secret.** In signing the counts are a function of the key and of
/// the response (3.9, H11). They are wiped when this is dropped.
pub(crate) struct Tally {
    pub(crate) passes: Zeroizing<u32>,
    pub(crate) generators: Zeroizing<u32>,
    /// In the order of [`Event::ALL`].
    pub(crate) events: Zeroizing<[u32; Event::ALL.len()]>,
    /// What the three conditions refused, in the order of
    /// [`Conditions`]: zero in every call of the public function.
    pub(crate) conditions: Zeroizing<[u32; 3]>,
}

impl Tally {
    pub(crate) fn new() -> Self {
        Self {
            passes: Zeroizing::new(0),
            generators: Zeroizing::new(0),
            events: Zeroizing::new([0; Event::ALL.len()]),
            conditions: Zeroizing::new([0; 3]),
        }
    }

    fn count(&mut self, event: Event) {
        self.events[event.index()] += 1;
    }
}

/// A solution of the norm equation, and the tally of the call that
/// found it.
///
/// **A secret.** In signing it is a function of the key and of the
/// response. The type has no `Debug` and no `Display`, compares with
/// nothing, and its integers and counts are wiped when it is dropped.
///
/// ```
/// fn named<T>() {}
/// named::<prism_norm_equation::equation::Solution<4>>();
/// ```
///
/// ```compile_fail
/// fn prints<T: core::fmt::Debug>() {}
/// prints::<prism_norm_equation::equation::Solution<4>>();
/// ```
///
/// ```compile_fail
/// fn compares<T: PartialEq>() {}
/// compares::<prism_norm_equation::equation::Solution<4>>();
/// ```
pub struct Solution<const G: usize> {
    witness: Witness<G>,
    tally: Tally,
}

/// `β₁`, `β₂`, `θ`, `d₁`, `d₂` and `b`.
///
/// **A secret.** As [`Solution`] is: no `Debug`, no `Display`, wiped
/// when dropped.
pub(crate) struct Witness<const G: usize> {
    first: [Int<G>; 4],
    second: [Int<G>; 4],
    theta: [Int<G>; 4],
    degrees: [Int<G>; 2],
    pub(crate) halved: Zeroizing<bool>,
}

impl<const G: usize> Solution<G> {
    /// `β₁`, as numerators.
    #[must_use]
    pub fn first(&self) -> &[Int<G>; 4] {
        &self.witness.first
    }

    /// `β₂`, as numerators.
    #[must_use]
    pub fn second(&self) -> &[Int<G>; 4] {
        &self.witness.second
    }

    /// `θ = β₂·conj(β₁)/T`, as numerators.
    #[must_use]
    pub fn theta(&self) -> &[Int<G>; 4] {
        &self.witness.theta
    }

    /// `d₁` and `d₂`.
    #[must_use]
    pub fn degrees(&self) -> &[Int<G>; 2] {
        &self.witness.degrees
    }

    /// The bit `b`: `d₁ + d₂ = 2^(t − b)`.
    #[must_use]
    pub fn halved(&self) -> bool {
        *self.witness.halved
    }

    /// The passes the call spent.
    #[must_use]
    pub fn passes(&self) -> u32 {
        *self.tally.passes
    }

    /// The generators the call drew.
    #[must_use]
    pub fn generators(&self) -> u32 {
        *self.tally.generators
    }

    /// How many times `event` happened in the call.
    #[must_use]
    pub fn count(&self, event: Event) -> u32 {
        self.tally.events[event.index()]
    }
}

/// **Public.** The primality width `P` holds every `M` of the set `S`: `M` has at
/// most `e + 2` bits (3.7), and F5 tests no integer longer than `M`.
/// Evaluated where [`norm_equation`] is compiled for a set and a width,
/// so a width too narrow does not build.
struct Fits<S, P>(PhantomData<(S, P)>);

impl<S: ParameterSet, P: DegreeWidth> Fits<S, P> {
    const SUM: () = assert!(
        P::BITS >= S::E as usize + 2,
        "the primality width is narrower than the norm equation's sum of two squares"
    );
}

/// F10: a solution of the norm equation for the ideal of norm `norm`
/// whose terminal pair and form are `reduced`, at the exponent `exponent`,
/// for the field prime `prime`, drawing from `source`.
///
/// `prime`, `norm` and `reduced` are what F9 ([`shortest_equivalent`])
/// takes, and F9's tests of them are this function's: the thirteen
/// integers leave the secret type through the same counted exit (X2 of
/// 3.9). The prime is taken as F8 takes it (R17). `P` is the width of
/// the primality test, which must hold `e + 2` bits for the set `S`; a
/// narrower one does not compile.
///
/// Every output is held to E1 to E6 of 3.6, computed from the output and
/// the input pair alone.
///
/// The width is checked when the call is compiled. At `p248` the 1,024-bit
/// width holds `e + 2 = 250` bits, and the call compiles:
///
/// ```no_run
/// # use prism_field::{DegreeLimbs, P248};
/// # use prism_ideal::reduce::Reduced;
/// # use prism_int::{Int, SecretInt};
/// # use prism_norm_equation::{equation::norm_equation, RandomSource, SourceRefused};
/// # struct Refuses;
/// # impl RandomSource for Refuses {
/// #     fn fill(&mut self, _: &mut [u8]) -> Result<(), SourceRefused> {
/// #         Err(SourceRefused)
/// #     }
/// # }
/// fn call(prime: &Int<26>, norm: &SecretInt<11>, reduced: &Reduced<11>) {
///     let width = norm_equation::<P248, DegreeLimbs<16>, 11, 22, 26>;
///     let _ = width(prime, norm, reduced, 248, &mut Refuses);
/// }
/// let _: fn(&Int<26>, &SecretInt<11>, &Reduced<11>) = call;
/// ```
///
/// The 128-bit width does not hold them, and the same call does not:
///
/// ```compile_fail,E0080
/// # use prism_field::{DegreeLimbs, P248};
/// # use prism_ideal::reduce::Reduced;
/// # use prism_int::{Int, SecretInt};
/// # use prism_norm_equation::{equation::norm_equation, RandomSource, SourceRefused};
/// # struct Refuses;
/// # impl RandomSource for Refuses {
/// #     fn fill(&mut self, _: &mut [u8]) -> Result<(), SourceRefused> {
/// #         Err(SourceRefused)
/// #     }
/// # }
/// fn call(prime: &Int<26>, norm: &SecretInt<11>, reduced: &Reduced<11>) {
///     let width = norm_equation::<P248, DegreeLimbs<2>, 11, 22, 26>;
///     let _ = width(prime, norm, reduced, 248, &mut Refuses);
/// }
/// let _: fn(&Int<26>, &SecretInt<11>, &Reduced<11>) = call;
/// ```
///
/// [`shortest_equivalent`]: crate::equivalent::shortest_equivalent
///
/// # Errors
///
/// [`IntError::Count`] if `exponent` is outside `[4, e]`, before anything
/// is read or drawn. What F9 returns for its input. [`Error::Exhausted`]
/// with [`Cap::Passes`] after [`PASSES`] passes; what F1, F5 and F6 return
/// otherwise, `Exhausted` among it; [`Error::Source`] if the source
/// refuses. [`Error::Invariant`] if an identity of 3.6 fails, E1 to E6
/// each by its name.
pub fn norm_equation<S, P, const W: usize, const D: usize, const G: usize>(
    prime: &Int<G>,
    norm: &SecretInt<W>,
    reduced: &Reduced<W>,
    exponent: u32,
    source: &mut impl RandomSource,
) -> Result<Solution<G>, Error>
where
    S: IdealSet<W, D>,
    P: DegreeWidth,
{
    let () = Fits::<S, P>::SUM;
    let caps = Caps {
        passes: PASSES,
        per_generator: GENERATOR_PASSES,
        conditions: PLAIN,
    };
    within(exponent, S::E, P::BITS)?;
    let norm = leave(norm)?;
    let u = leave_each(&reduced.u)?;
    let v = leave_each(&reduced.v)?;
    let form = leave_each(&reduced.form)?;
    solve::<P, G>(prime, &norm, &u, &v, &form, exponent, S::E, &caps, source)
}

/// **Public.** The caps of a call. The public function takes 3.2's; the tests take
/// smaller ones, to reach them at toy sizes.
///
/// `per_generator` is not zero. The draw of a generator and its first
/// multiplier are one pass (3.6, "Passes"), so every generator spends at
/// least one, and a call that draws generators ends at `passes`. With no
/// pass on a generator it would draw without spending one and end only
/// when its source did, so the type has no such cap.
pub(crate) struct Caps {
    pub(crate) passes: u32,
    pub(crate) per_generator: NonZeroU32,
    pub(crate) conditions: Conditions,
}

/// **Public.** Two conditions of the reference that 3.6 does not take
/// (3.6, "Where we differ"; O-3.3), and a third that 3.6 derives and does
/// not take ("The sum modulo 8"), each behind a switch for the paired
/// run of 3.10. The public function has all three off, and no item
/// outside the crate can name this type: it is not part of the surface.
pub(crate) struct Conditions {
    /// The reference's second test of a generator, `gcd(nrd(α₀), n²) = n`:
    /// a generator whose norm over `n` shares a factor with `n` is
    /// refused at its first pass, after step 1's test.
    pub(crate) generator_norm: bool,
    /// The reference's refusal of `M ≡ 0` modulo 8: such a pass is
    /// refused after step 5's test of the residue modulo 4, before F5.
    pub(crate) sum_modulo_eight: bool,
    /// Not the reference's. A pass with `M ≡ 0` modulo 4 is never
    /// accepted when `n` is even; this refuses, before F5, the part of
    /// those that the second condition leaves: `M ≡ 4` modulo 8 with `n`
    /// even. With the second it is the whole refusal 3.6 derives.
    pub(crate) sum_even_norm: bool,
}

/// No condition: 3.6 as it is written.
pub(crate) const PLAIN: Conditions = Conditions {
    generator_norm: false,
    sum_modulo_eight: false,
    sum_even_norm: false,
};

/// `4 ≤ t ≤ e`, and the primality width holds `e + 2` bits.
fn within(exponent: u32, set_exponent: u32, width: usize) -> Result<(), Error> {
    let wide = usize::try_from(set_exponent)
        .ok()
        .and_then(|bits| bits.checked_add(2))
        .is_some_and(|bits| bits <= width);
    if exponent < LEAST_EXPONENT || exponent > set_exponent || !wide {
        return Err(Error::Int(IntError::Count));
    }
    Ok(())
}

/// F10 on public integers: the input pair given whole, and `e` and the
/// caps given. F9's tests of the input come first, then the search, then
/// E1 to E6 on what it returns.
#[allow(
    clippy::too_many_arguments,
    reason = "solve takes the declassified ideal, the exponent and the caps as 3.6 lists them"
)]
pub(crate) fn solve<P: DegreeWidth, const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    form: &[Int<G>; 4],
    exponent: u32,
    set_exponent: u32,
    caps: &Caps,
    source: &mut impl RandomSource,
) -> Result<Solution<G>, Error> {
    let mut tally = Tally::new();
    let witness = attempt::<P, G>(
        prime,
        norm,
        u,
        v,
        form,
        exponent,
        set_exponent,
        caps,
        source,
        &mut tally,
    )?;
    Ok(Solution { witness, tally })
}

/// [`solve`], counting into a tally the caller holds, so that a test
/// reads the counts of a call that ends in an error as well.
#[allow(
    clippy::too_many_arguments,
    reason = "attempt takes the declassified ideal, the exponent, the caps and the tally the tests read on an error"
)]
pub(crate) fn attempt<P: DegreeWidth, const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    form: &[Int<G>; 4],
    exponent: u32,
    set_exponent: u32,
    caps: &Caps,
    source: &mut impl RandomSource,
    tally: &mut Tally,
) -> Result<Witness<G>, Error> {
    within(exponent, set_exponent, P::BITS)?;
    let shortest = from_pair(prime, norm, u, v, form)?;
    let n = shortest.norm();
    let found = search::<P, G>(
        prime,
        n,
        shortest.generator(),
        shortest.unit(),
        exponent,
        caps,
        source,
        tally,
    )?;
    let witness = Witness {
        first: carried(prime, &found.first, u, n)?,
        second: carried(prime, &found.second, u, n)?,
        theta: quotient(prime, &found.first, &found.second, n)?,
        degrees: [
            norm_four(prime, &found.first, n)?,
            norm_four(prime, &found.second, n)?,
        ],
        halved: found.halved,
    };
    check(prime, norm, u, v, exponent, &witness)?;
    Ok(witness)
}

/// `β = γ·U/n`: an element of `J` carried to the input ideal (3.5.3).
fn carried<const G: usize>(
    prime: &Int<G>,
    gamma: &[Int<G>; 4],
    u: &[Int<G>; 4],
    n: &Int<G>,
) -> Result<[Int<G>; 4], Error> {
    divided(&multiply(prime, gamma, u)?, n, invariant::EQUATION_BETA)
}

/// `θ = γ₂·conj(γ₁)/n`.
fn quotient<const G: usize>(
    prime: &Int<G>,
    first: &[Int<G>; 4],
    second: &[Int<G>; 4],
    n: &Int<G>,
) -> Result<[Int<G>; 4], Error> {
    divided(
        &multiply(prime, second, &conjugate(first))?,
        n,
        invariant::EQUATION_THETA,
    )
}

/// **A secret.** `γ₁`, `γ₂` and `b`, in `J`; dropped once `β₁`, `β₂`
/// and `θ` are formed, and wiped then.
struct Found<const G: usize> {
    first: [Int<G>; 4],
    second: [Int<G>; 4],
    halved: Zeroizing<bool>,
}

/// **A secret.** What a pass gave: a candidate for step 7, or a refusal
/// that leaves the generator to the retention test.
enum Pass<const G: usize> {
    Candidate([Int<G>; 4], [Int<G>; 4]),
    Refused,
}

/// **A secret.** The ideal and the bounds of one call.
///
/// Every generator of the call reads it. Nothing in it changes.
struct Call<'a, const G: usize> {
    prime: &'a Int<G>,
    norm: &'a Int<G>,
    /// `g` of `J`'s pair.
    generator: &'a [Int<G>; 2],
    /// `ε` of `J`'s pair.
    unit: &'a [Int<G>; 2],
    bounds: &'a SearchBounds<G>,
    /// The switches of the paired run: all off in the public function.
    conditions: &'a Conditions,
}

/// **A secret.** What one call fixes before the first draw.
struct SearchBounds<const G: usize> {
    /// Each coefficient is drawn from `[−2^RADIUS_BITS, 2^RADIUS_BITS]`.
    radius: Int<G>,
    one: Int<G>,
    /// `2n`, the first vector of `J`'s pair, as its one nonzero numerator.
    twice_norm: Int<G>,
    /// `2^t`.
    power: Int<G>,
    /// Step 2's bound without `λ²·|b|²`: `p·λ²·|b|² ≥ 2·n·2^t`.
    threshold: Int<G>,
    /// `⌊√p⌋`, step 8's bound on a squared length.
    root: Int<G>,
}

/// **A secret.** One draw: the generator's numerators and `|b|²`.
struct Drawn<const G: usize> {
    element: [Int<G>; 4],
    coefficient_norm: Int<G>,
}

/// **A secret.** Computed once, on a generator's first kept pass.
///
/// `norm_over_norm` is `nrd(α₀)/n`. The lattice of step 3 does not
/// depend on `λ`. A generator that step 1 or step 2 ends never builds one.
struct GeneratorLattice<const G: usize> {
    norm_over_norm: Int<G>,
    /// `x = x₁·x₀⁻¹` modulo `n`, or zero when `n = 1`.
    x: Int<G>,
    basis: Basis2<G>,
}

/// How a generator's run ended.
///
/// **A secret** when it is [`GeneratorEnd::Found`]: `γ₁` and `γ₂` are a
/// function of the ideal and the stream. The other two variants carry
/// nothing.
enum GeneratorEnd<const G: usize> {
    Found(Found<G>),
    /// Refused, or stopped because the pass cap was already reached.
    /// The call draws another generator and does not count a generator cap.
    Dropped,
    /// Every multiplier was spent.
    Capped,
}

/// What the first kept multiplier decided, including step 8.
enum Opening<const G: usize> {
    Found(Found<G>),
    Dropped,
    /// Step 8 keeps the generator. Later multipliers reuse `lattice`.
    Continue(GeneratorLattice<G>),
}

/// What one later multiplier decided. Step 8 has already been decided.
enum MultiplierEnd<const G: usize> {
    Found(Found<G>),
    Dropped,
    Refused,
}

/// Count one pass when the cap allows it.
///
/// A multiplier that would start at the cap is not counted. The generator
/// stops, and that stop is not a generator cap.
fn begin_pass(tally: &mut Tally, caps: &Caps) -> bool {
    if *tally.passes == caps.passes {
        return false;
    }
    *tally.passes += 1;
    true
}

/// Steps 1 to 8 of 3.6, to the first accepted candidate or a cap.
///
/// One draw is [`one_generator`]. Its end is a [`GeneratorEnd`], so a
/// path that stops the generator cannot be reported as a generator cap.
#[allow(
    clippy::too_many_arguments,
    reason = "the search takes the ideal's generator, the exponent and the call's caps as 3.6 lists them"
)]
fn search<P: DegreeWidth, const G: usize>(
    prime: &Int<G>,
    n: &Int<G>,
    g: &[Int<G>; 2],
    unit: &[Int<G>; 2],
    exponent: u32,
    caps: &Caps,
    source: &mut impl RandomSource,
    tally: &mut Tally,
) -> Result<Found<G>, Error> {
    let one = Int::<G>::one();
    let twice_norm = n.shl(1)?;
    let power = one.shl(exponent)?;
    let bounds = SearchBounds {
        radius: one.shl(RADIUS_BITS)?,
        threshold: twice_norm.mul(&power)?,
        one,
        twice_norm,
        power,
        root: prime.sqrt_floor()?,
    };
    let call = Call {
        prime,
        norm: n,
        generator: g,
        unit,
        bounds: &bounds,
        conditions: &caps.conditions,
    };
    while *tally.passes < caps.passes {
        *tally.generators += 1;
        match one_generator::<P, G>(&call, caps, source, tally)? {
            GeneratorEnd::Found(found) => return Ok(found),
            GeneratorEnd::Dropped => {}
            GeneratorEnd::Capped => tally.count(Event::GeneratorCap),
        }
    }
    Err(Error::Exhausted(Cap::Passes))
}

/// One generator: its draw, step 1 on the first pass, then its multipliers.
fn one_generator<P: DegreeWidth, const G: usize>(
    call: &Call<'_, G>,
    caps: &Caps,
    source: &mut impl RandomSource,
    tally: &mut Tally,
) -> Result<GeneratorEnd<G>, Error> {
    let bounds = call.bounds;
    let coefficient_a = [
        uniform_symmetric(&bounds.radius, source)?,
        uniform_symmetric(&bounds.radius, source)?,
    ];
    let coefficient_b = [
        uniform_symmetric(&bounds.radius, source)?,
        uniform_symmetric(&bounds.radius, source)?,
    ];
    let drawn = Drawn {
        element: combination(
            &bounds.twice_norm,
            call.generator,
            call.unit,
            &coefficient_a,
            &coefficient_b,
        )?,
        coefficient_norm: coefficient_b[0]
            .mul(&coefficient_b[0])?
            .add(&coefficient_b[1].mul(&coefficient_b[1])?)?,
    };
    // The draw and λ = 1 are one pass (3.6, "Passes"). Step 1 is that pass.
    // `search` does not reach this refusal: it calls this function only
    // while `tally.passes` is below the cap, and the draws above spend no
    // pass. The test stays (R24), so that the cap is held here by this
    // function's own test and not by its caller's.
    if !begin_pass(tally, caps) {
        return Ok(GeneratorEnd::Dropped);
    }
    if drawn.element[0].gcd(call.norm)? != bounds.one {
        tally.count(Event::GeneratorNotUnit);
        return Ok(GeneratorEnd::Dropped);
    }
    // The first switch: the generator is refused at this pass, after
    // step 1's test, and the pass is spent, as for step 1's refusal.
    if call.conditions.generator_norm
        && norm_over(call, &drawn.element)?.gcd(call.norm)? != bounds.one
    {
        tally.conditions[0] += 1;
        return Ok(GeneratorEnd::Dropped);
    }
    let mut lambda = bounds.one.clone();
    let lattice = match opening_pass::<P, G>(call, &drawn, &lambda, tally)? {
        Opening::Found(found) => return Ok(GeneratorEnd::Found(found)),
        Opening::Dropped => return Ok(GeneratorEnd::Dropped),
        Opening::Continue(lattice) => lattice,
    };
    for _multiplier in 2..=caps.per_generator.get() {
        if !begin_pass(tally, caps) {
            return Ok(GeneratorEnd::Dropped);
        }
        lambda = lambda.add(&bounds.one)?;
        if lambda.gcd(call.norm)? != bounds.one {
            tally.count(Event::Skipped);
            continue;
        }
        match multiplier::<P, G>(call, &drawn, &lattice, &lambda, tally)? {
            MultiplierEnd::Found(found) => return Ok(GeneratorEnd::Found(found)),
            MultiplierEnd::Dropped => return Ok(GeneratorEnd::Dropped),
            MultiplierEnd::Refused => {}
        }
    }
    Ok(GeneratorEnd::Capped)
}

/// λ = 1 after step 1 has kept the generator. Step 2, the lattice, the
/// pass, and step 8, which is decided here and not again.
fn opening_pass<P: DegreeWidth, const G: usize>(
    call: &Call<'_, G>,
    drawn: &Drawn<G>,
    lambda: &Int<G>,
    tally: &mut Tally,
) -> Result<Opening<G>, Error> {
    let Some(squared) = kept_square(call, drawn, lambda, tally)? else {
        return Ok(Opening::Dropped);
    };
    let lattice = generator_lattice(call, &drawn.element)?;
    match run_pass::<P, G>(call, drawn, &lattice, lambda, &squared, tally)? {
        MultiplierEnd::Found(found) => Ok(Opening::Found(found)),
        MultiplierEnd::Dropped => Ok(Opening::Dropped),
        MultiplierEnd::Refused => {
            if keeps_generator(call, drawn, &lattice, tally)? {
                Ok(Opening::Continue(lattice))
            } else {
                Ok(Opening::Dropped)
            }
        }
    }
}

/// A later multiplier of a generator step 8 has kept. The lattice and
/// step 8's answer are the ones the first kept pass computed.
fn multiplier<P: DegreeWidth, const G: usize>(
    call: &Call<'_, G>,
    drawn: &Drawn<G>,
    lattice: &GeneratorLattice<G>,
    lambda: &Int<G>,
    tally: &mut Tally,
) -> Result<MultiplierEnd<G>, Error> {
    let Some(squared) = kept_square(call, drawn, lambda, tally)? else {
        return Ok(MultiplierEnd::Dropped);
    };
    run_pass::<P, G>(call, drawn, lattice, lambda, &squared, tally)
}

/// Step 2. `Some(λ²)` is a kept multiplier; `None` drops the generator.
fn kept_square<const G: usize>(
    call: &Call<'_, G>,
    drawn: &Drawn<G>,
    lambda: &Int<G>,
    tally: &mut Tally,
) -> Result<Option<Int<G>>, Error> {
    let squared = lambda.mul(lambda)?;
    // The drop first (R19). The target is formed only for a kept multiplier.
    if call.prime.mul(&squared)?.mul(&drawn.coefficient_norm)? >= call.bounds.threshold {
        tally.count(Event::StepTwoDrop);
        return Ok(None);
    }
    Ok(Some(squared))
}

/// `nrd(α₀)/n` for a generator `α₀` of `J`, from its numerators: both
/// divisions are exact.
fn norm_over<const G: usize>(call: &Call<'_, G>, element: &[Int<G>; 4]) -> Result<Int<G>, Error> {
    let reduced_norm = exact(
        &inner(call.prime, element, element)?,
        &Int::from_u64(N4_FACTOR),
        invariant::EQUATION_GENERATOR_NORM,
    )?;
    exact(&reduced_norm, call.norm, invariant::EQUATION_GENERATOR_NORM)
}

/// `nrd(α₀)/n`, and the lattice of step 3. Both are properties of the
/// generator: the first kept pass computes them, and a drop before that
/// pass does not.
fn generator_lattice<const G: usize>(
    call: &Call<'_, G>,
    element: &[Int<G>; 4],
) -> Result<GeneratorLattice<G>, Error> {
    let norm_over_norm = norm_over(call, element)?;
    let x = if *call.norm == call.bounds.one {
        Int::zero()
    } else {
        let inverse = element[0]
            .inv_mod(call.norm)?
            .ok_or(Error::Invariant(invariant::EQUATION_INVERSE))?;
        element[1].mul(&inverse)?.rem_euclid(call.norm)?
    };
    let basis = reduce_lattice(call.norm, &x)?;
    Ok(GeneratorLattice {
        norm_over_norm,
        x,
        basis,
    })
}

/// The target, steps 4 to 7. A non-positive target is counted and the
/// pass continues: the shift by `n·(a_k + b_k·i)` can shorten `z₁`, and
/// step 5's `M > 0` decides (3.6, step 2).
fn run_pass<P: DegreeWidth, const G: usize>(
    call: &Call<'_, G>,
    drawn: &Drawn<G>,
    lattice: &GeneratorLattice<G>,
    lambda: &Int<G>,
    squared: &Int<G>,
    tally: &mut Tally,
) -> Result<MultiplierEnd<G>, Error> {
    let target = call
        .bounds
        .power
        .sub(&squared.shl(1)?.mul(&lattice.norm_over_norm)?)?;
    if target <= Int::zero() {
        tally.count(Event::TargetNotPositive);
    }
    let alpha = scaled(&drawn.element, lambda)?;
    match pass::<P, G>(
        call.norm,
        &alpha,
        &lattice.x,
        &lattice.basis,
        &target,
        call.conditions,
        tally,
    )? {
        Pass::Candidate(first, second) => {
            match step_seven(call.prime, call.norm, first, second, tally)? {
                Some(found) => Ok(MultiplierEnd::Found(found)),
                None => Ok(MultiplierEnd::Dropped),
            }
        }
        Pass::Refused => Ok(MultiplierEnd::Refused),
    }
}

/// Step 8, once: `gcd(x₀, x₁) = 1` and the longer reduced vector's
/// squared length below `⌊√p⌋`. Equality in the length drops the generator.
fn keeps_generator<const G: usize>(
    call: &Call<'_, G>,
    drawn: &Drawn<G>,
    lattice: &GeneratorLattice<G>,
    tally: &mut Tally,
) -> Result<bool, Error> {
    let longer = &lattice.basis[1];
    let length = longer[0]
        .mul(&longer[0])?
        .add(&longer[1].mul(&longer[1])?)?;
    // Equality with `⌊√p⌋` drops the generator: the bound is strict.
    let keeps =
        drawn.element[0].gcd(&drawn.element[1])? == call.bounds.one && length < call.bounds.root;
    if !keeps {
        tally.count(Event::NotRetained);
    }
    Ok(keeps)
}

/// Steps 4 and 5, and step 6's candidate: `γ₁` and `γ₂`, or a refusal
/// of the pass. A refused pass can leave its generator usable.
/// `conditions` gives the two switches of [`Conditions`] on the sum.
fn pass<P: DegreeWidth, const G: usize>(
    n: &Int<G>,
    alpha: &[Int<G>; 4],
    x: &Int<G>,
    basis: &Basis2<G>,
    target: &Int<G>,
    conditions: &Conditions,
    tally: &mut Tally,
) -> Result<Pass<G>, Error> {
    let one = Int::<G>::one();
    let residue = if *n == one {
        Int::zero()
    } else {
        let inverse = alpha[0]
            .inv_mod(n)?
            .ok_or(Error::Invariant(invariant::EQUATION_INVERSE))?;
        // τ is reduced before it is rounded: a tie is rounded toward
        // zero, so a target of the other sign can round another way.
        target.mul(&inverse)?.rem_euclid(n)?
    };
    let near = close_vector(n, x, basis, &residue)?;
    let big_a = residue.sub(&near[0])?;
    let big_b = near[1].neg();
    let shifted = target
        .sub(&alpha[0].mul(&big_a)?)?
        .sub(&alpha[1].mul(&big_b)?)?;
    let sum = exact(&shifted, n, invariant::EQUATION_SUM)?
        .shl(1)?
        .sub(&big_a.mul(&big_a)?)?
        .sub(&big_b.mul(&big_b)?)?;
    if sum <= Int::zero() {
        tally.count(Event::SumNotPositive);
        return Ok(Pass::Refused);
    }
    let required = u64::from(big_a.is_odd()) + u64::from(big_b.is_odd());
    if sum.residue_pow2(2)? != required {
        tally.count(match required {
            0 => Event::WrongResidueForZero,
            1 => Event::WrongResidueForOne,
            _ => Event::WrongResidueForTwo,
        });
        return Ok(Pass::Refused);
    }
    if conditions.sum_modulo_eight && sum.residue_pow2(3)? == 0 {
        tally.conditions[1] += 1;
        return Ok(Pass::Refused);
    }
    if conditions.sum_even_norm && !n.is_odd() && sum.residue_pow2(3)? == 4 {
        tally.conditions[2] += 1;
        return Ok(Pass::Refused);
    }
    let Some((mut first_square, mut second_square)) = cornacchia_extended::<P, G>(&sum)? else {
        tally.count(Event::NoTwoSquares);
        return Ok(Pass::Refused);
    };
    if first_square.is_odd() != big_a.is_odd() {
        core::mem::swap(&mut first_square, &mut second_square);
        tally.count(Event::Exchange);
    }
    // Numerators are twice the coordinates: γ_k = α + n·(a_k + b_k·i)
    // adds 2n·a_k and 2n·b_k, with a₁ = (A + u)/2 and so on.
    let twice_n = n.shl(1)?;
    let half = |value: Int<G>| {
        exact(
            &value,
            &Int::from_u64(NUMERATOR_DENOMINATOR),
            invariant::EQUATION_HALF,
        )
    };
    let shifted = |sign_a: &Int<G>, sign_b: &Int<G>| -> Result<[Int<G>; 4], Error> {
        Ok([
            alpha[0].add(&twice_n.mul(&half(big_a.add(sign_a)?)?)?)?,
            alpha[1].add(&twice_n.mul(&half(big_b.add(sign_b)?)?)?)?,
            alpha[2].clone(),
            alpha[3].clone(),
        ])
    };
    let first = shifted(&first_square, &second_square)?;
    let second = shifted(&first_square.neg(), &second_square.neg())?;
    Ok(Pass::Candidate(first, second))
}

/// Step 7: accept `(γ₁, γ₂)` with `b = 0`, transform it and accept with
/// `b = 1`, or drop the generator (`None`).
fn step_seven<const G: usize>(
    prime: &Int<G>,
    n: &Int<G>,
    first: [Int<G>; 4],
    second: [Int<G>; 4],
    tally: &mut Tally,
) -> Result<Option<Found<G>>, Error> {
    if !norm_four(prime, &first, n)?.is_odd() {
        tally.count(Event::EvenFirstDegree);
        return Ok(None);
    }
    let theta = quotient(prime, &first, &second, n)?;
    if theta.iter().any(Int::is_odd) {
        tally.count(Event::Untransformed);
        return Ok(Some(Found {
            first,
            second,
            halved: Zeroizing::new(false),
        }));
    }
    let two = Int::<G>::from_u64(NUMERATOR_DENOMINATOR);
    let quarter = divided(&theta, &two, invariant::EQUATION_HALF)?;
    let [a, b, c, d] = &quarter;
    // θ ≡ 1 modulo 2·O0 when θ − 1 has numerators of an element of O0
    // doubled: a − 1 ≡ d and b ≡ c modulo 2. θ ≡ i likewise with a ≡ d and
    // b − 1 ≡ c.
    let unlike = |x: &Int<G>, y: &Int<G>| x.is_odd() != y.is_odd();
    let (accept, drop, second) = match (unlike(a, d), unlike(b, c)) {
        (true, false) => (Event::OneAccept, Event::OneDrop, second),
        (false, true) => (Event::IAccept, Event::IDrop, turned(&second)),
        _ => return Err(Error::Invariant(invariant::EQUATION_THETA_CLASS)),
    };
    let lower = divided(&subtract(&first, &second)?, &two, invariant::EQUATION_HALF)?;
    let upper = divided(&sum(&first, &second)?, &two, invariant::EQUATION_HALF)?;
    if !norm_four(prime, &lower, n)?.is_odd() {
        tally.count(drop);
        return Ok(None);
    }
    tally.count(accept);
    Ok(Some(Found {
        first: lower,
        second: upper,
        halved: Zeroizing::new(true),
    }))
}

/// `a·(2n, 0, 0, 0) + b·(g, ε)` for Gaussian `a`, `b`: the generator's
/// numerators, as `a₀·X + a₁·JX + b₀·Y + b₁·JY`.
fn combination<const G: usize>(
    twice_n: &Int<G>,
    g: &[Int<G>; 2],
    unit: &[Int<G>; 2],
    a: &[Int<G>; 2],
    b: &[Int<G>; 2],
) -> Result<[Int<G>; 4], Error> {
    let y = [g[0].clone(), g[1].clone(), unit[0].clone(), unit[1].clone()];
    let turned_y = turned(&y);
    let mut out = [
        twice_n.mul(&a[0])?,
        twice_n.mul(&a[1])?,
        Int::zero(),
        Int::zero(),
    ];
    for at in 0..4 {
        out[at] = out[at]
            .add(&b[0].mul(&y[at])?)?
            .add(&b[1].mul(&turned_y[at])?)?;
    }
    Ok(out)
}

/// `w` is in the lattice of the pair `(u, v)`, by Cramer's rule over
/// `Z[i]` (2.2.3): `det(w, v)·conj(d)` and `det(u, w)·conj(d)` are
/// multiples of `|d|²`, `d = det(u, v)`.
fn is_member<const G: usize>(
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    w: &[Int<G>; 4],
) -> Result<bool, Error> {
    let d = determinant(u, v)?;
    let size = d[0].mul(&d[0])?.add(&d[1].mul(&d[1])?)?;
    if size.is_zero() {
        return Ok(false);
    }
    for numerator in [determinant(w, v)?, determinant(u, w)?] {
        // numerator·conj(d)
        let real = numerator[0].mul(&d[0])?.add(&numerator[1].mul(&d[1])?)?;
        let imaginary = numerator[1].mul(&d[0])?.sub(&numerator[0].mul(&d[1])?)?;
        if !real.rem_euclid(&size)?.is_zero() || !imaginary.rem_euclid(&size)?.is_zero() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// E1 to E6 of 3.6 on an output, from the output, `t`, `T`, the prime and
/// the input pair alone: no value of the search is read.
fn check<const G: usize>(
    prime: &Int<G>,
    norm: &Int<G>,
    u: &[Int<G>; 4],
    v: &[Int<G>; 4],
    exponent: u32,
    solution: &Witness<G>,
) -> Result<(), Error> {
    let [first, second, theta] = [&solution.first, &solution.second, &solution.theta];
    let [d1, d2] = &solution.degrees;
    if !is_member(u, v, first)? || !is_member(u, v, second)? {
        return Err(Error::Invariant(invariant::EQUATION_E1));
    }
    let four_t = norm.shl(2)?;
    for (beta, degree) in [(first, d1), (second, d2)] {
        if *degree < Int::one() || inner(prime, beta, beta)? != four_t.mul(degree)? {
            return Err(Error::Invariant(invariant::EQUATION_E2));
        }
    }
    let total = Int::<G>::one().shl(exponent - u32::from(*solution.halved))?;
    if d1.add(d2)? != total {
        return Err(Error::Invariant(invariant::EQUATION_E3));
    }
    if !d1.is_odd() {
        return Err(Error::Invariant(invariant::EQUATION_E4));
    }
    let [a, b, c, d] = theta;
    // E5's three clauses, each with its name. The last implies the other
    // two once E1 and E2 hold and `T` is odd; they are tested first, so
    // that each is a statement about the output a control can fail alone.
    if !(a.is_odd() == d.is_odd() && b.is_odd() == c.is_odd()) {
        return Err(Error::Invariant(invariant::EQUATION_E5_ORDER));
    }
    if inner(prime, theta, theta)? != d1.mul(d2)?.shl(2)? {
        return Err(Error::Invariant(invariant::EQUATION_E5_NORM));
    }
    if multiply(prime, second, &conjugate(first))? != scaled(theta, norm)? {
        return Err(Error::Invariant(invariant::EQUATION_E5_PRODUCT));
    }
    if !theta.iter().any(Int::is_odd) {
        return Err(Error::Invariant(invariant::EQUATION_E6));
    }
    Ok(())
}

#[cfg(test)]
#[path = "equation/tests.rs"]
mod tests;
