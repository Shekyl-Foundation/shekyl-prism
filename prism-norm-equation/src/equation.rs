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

use prism_field::{DegreeWidth, ParameterSet};
use prism_ideal::reduce::Reduced;
use prism_ideal::IdealSet;
use prism_int::{Int, IntError, SecretInt};
use zeroize::Zeroizing;

use crate::cornacchia::cornacchia_extended;
use crate::equivalent::{exact, from_pair, inner, leave, leave_each, turned};
use crate::error::{invariant, Cap, Error};
use crate::lattice::{close_vector, reduce_lattice, Basis2};
use crate::source::RandomSource;
use crate::uniform::uniform_symmetric;

/// The cap `passes` of 3.2: passes in one call.
pub const PASSES: u32 = 400_000;

/// Passes on one generator before another is drawn (3.6, step 8).
pub const PER_GENERATOR: u32 = 20_000;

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
        per_generator: PER_GENERATOR,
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
pub(crate) struct Caps {
    pub(crate) passes: u32,
    pub(crate) per_generator: u32,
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
#[allow(clippy::too_many_arguments)]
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
#[allow(clippy::too_many_arguments)]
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

/// Steps 1 to 8 of 3.6, to the first accepted candidate or a cap.
#[allow(clippy::too_many_arguments)]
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
    let radius = Int::<G>::one().shl(RADIUS_BITS)?;
    let one = Int::<G>::one();
    let twice_n = n.shl(1)?;
    let power = one.shl(exponent)?;
    // The bound of step 2 without λ²·|b|²: p·λ²·|b|² ≥ 2·n·2^t.
    let threshold = twice_n.mul(&power)?;
    let root = prime.sqrt_floor()?;
    while *tally.passes < caps.passes {
        *tally.generators += 1;
        let a = [
            uniform_symmetric(&radius, source)?,
            uniform_symmetric(&radius, source)?,
        ];
        let b = [
            uniform_symmetric(&radius, source)?,
            uniform_symmetric(&radius, source)?,
        ];
        let generator = combination(&twice_n, g, unit, &a, &b)?;
        let b_norm = b[0].mul(&b[0])?.add(&b[1].mul(&b[1])?)?;
        let mut lattice: Option<(Int<G>, Basis2<G>)> = None;
        let mut multiplier = Int::<G>::zero();
        let mut ended = false;
        for count in 1..=caps.per_generator {
            if *tally.passes == caps.passes {
                ended = true;
                break;
            }
            *tally.passes += 1;
            multiplier = multiplier.add(&one)?;
            if count == 1 && generator[0].gcd(n)? != one {
                tally.count(Event::GeneratorNotUnit);
                ended = true;
                break;
            }
            if count == 1
                && caps.conditions.generator_norm
                && norm_over(prime, &generator, n)?.gcd(n)? != one
            {
                tally.conditions[0] += 1;
                ended = true;
                break;
            }
            if multiplier.gcd(n)? != one {
                tally.count(Event::Skipped);
                continue;
            }
            let squared = multiplier.mul(&multiplier)?;
            // Step 2 (R19): the drop first, and the target only on a kept
            // pass.
            if prime.mul(&squared)?.mul(&b_norm)? >= threshold {
                tally.count(Event::StepTwoDrop);
                ended = true;
                break;
            }
            let target = power.sub(&squared.shl(1)?.mul(&norm_over(prime, &generator, n)?)?)?;
            if target <= Int::zero() {
                tally.count(Event::TargetNotPositive);
            }
            // Step 3: once for a generator, at its first kept pass.
            let (x, basis) = match lattice.take() {
                Some(kept) => kept,
                None => {
                    let x = if *n == one {
                        Int::zero()
                    } else {
                        let inverse = generator[0]
                            .inv_mod(n)?
                            .ok_or(Error::Invariant(invariant::EQUATION_INVERSE))?;
                        generator[1].mul(&inverse)?.rem_euclid(n)?
                    };
                    let basis = reduce_lattice(n, &x)?;
                    (x, basis)
                }
            };
            let alpha = scaled(&generator, &multiplier)?;
            match pass::<P, G>(n, &alpha, &x, &basis, &target, &caps.conditions, tally)? {
                Pass::Candidate(first, second) => {
                    match step_seven(prime, n, first, second, tally)? {
                        Some(found) => return Ok(found),
                        None => {
                            ended = true;
                            break;
                        }
                    }
                }
                Pass::Refused => {}
            }
            // Step 8: kept for the next multiplier only if gcd(x₀, x₁) = 1
            // and the longer reduced vector is shorter than ⌊√p⌋.
            let longer = &basis[1];
            let length = longer[0]
                .mul(&longer[0])?
                .add(&longer[1].mul(&longer[1])?)?;
            if generator[0].gcd(&generator[1])? != one || length >= root {
                tally.count(Event::NotRetained);
                ended = true;
                break;
            }
            lattice = Some((x, basis));
        }
        if !ended {
            tally.count(Event::GeneratorCap);
        }
    }
    Err(Error::Exhausted(Cap::Passes))
}

/// `nrd(α₀)/n` for a generator `α₀` of `J`, from its numerators: both
/// divisions are exact.
fn norm_over<const G: usize>(
    prime: &Int<G>,
    generator: &[Int<G>; 4],
    n: &Int<G>,
) -> Result<Int<G>, Error> {
    let reduced_norm = exact(
        &inner(prime, generator, generator)?,
        &Int::from_u64(4),
        invariant::EQUATION_GENERATOR_NORM,
    )?;
    exact(&reduced_norm, n, invariant::EQUATION_GENERATOR_NORM)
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
    let half = |value: Int<G>| exact(&value, &Int::from_u64(2), invariant::EQUATION_HALF);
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
    let two = Int::<G>::from_u64(2);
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

/// The numerators of the product of two elements given by numerators.
/// The product of the numerators is twice the numerators of the product,
/// so each component is halved, and a component that is odd means the
/// operands were not both in `O0`.
fn multiply<const G: usize>(
    prime: &Int<G>,
    left: &[Int<G>; 4],
    right: &[Int<G>; 4],
) -> Result<[Int<G>; 4], Error> {
    let [a, b, c, d] = left;
    let [e, f, g, h] = right;
    let product = [
        a.mul(e)?
            .sub(&b.mul(f)?)?
            .sub(&prime.mul(&c.mul(g)?.add(&d.mul(h)?)?)?)?,
        a.mul(f)?
            .add(&b.mul(e)?)?
            .add(&prime.mul(&c.mul(h)?.sub(&d.mul(g)?)?)?)?,
        a.mul(g)?
            .add(&c.mul(e)?)?
            .sub(&b.mul(h)?)?
            .add(&d.mul(f)?)?,
        a.mul(h)?
            .add(&d.mul(e)?)?
            .add(&b.mul(g)?)?
            .sub(&c.mul(f)?)?,
    ];
    divided(&product, &Int::from_u64(2), invariant::EQUATION_PRODUCT)
}

/// Each component times `k`.
fn scaled<const G: usize>(x: &[Int<G>; 4], k: &Int<G>) -> Result<[Int<G>; 4], Error> {
    Ok([x[0].mul(k)?, x[1].mul(k)?, x[2].mul(k)?, x[3].mul(k)?])
}

fn conjugate<const G: usize>(x: &[Int<G>; 4]) -> [Int<G>; 4] {
    let [a, b, c, d] = x;
    [a.clone(), b.neg(), c.neg(), d.neg()]
}

fn sum<const G: usize>(x: &[Int<G>; 4], y: &[Int<G>; 4]) -> Result<[Int<G>; 4], Error> {
    Ok([
        x[0].add(&y[0])?,
        x[1].add(&y[1])?,
        x[2].add(&y[2])?,
        x[3].add(&y[3])?,
    ])
}

fn subtract<const G: usize>(x: &[Int<G>; 4], y: &[Int<G>; 4]) -> Result<[Int<G>; 4], Error> {
    Ok([
        x[0].sub(&y[0])?,
        x[1].sub(&y[1])?,
        x[2].sub(&y[2])?,
        x[3].sub(&y[3])?,
    ])
}

/// Each component divided exactly, or the named invariant.
fn divided<const G: usize>(
    x: &[Int<G>; 4],
    divisor: &Int<G>,
    name: &'static str,
) -> Result<[Int<G>; 4], Error> {
    Ok([
        exact(&x[0], divisor, name)?,
        exact(&x[1], divisor, name)?,
        exact(&x[2], divisor, name)?,
        exact(&x[3], divisor, name)?,
    ])
}

/// `N4(x)/(4n)`: the reduced norm of an element of `J` over `n`.
fn norm_four<const G: usize>(prime: &Int<G>, x: &[Int<G>; 4], n: &Int<G>) -> Result<Int<G>, Error> {
    exact(&inner(prime, x, x)?, &n.shl(2)?, invariant::EQUATION_DEGREE)
}

/// `det(X, Y) = x₁·y₂ − y₁·x₂` with `X = x₁ + x₂·j`, as its components.
fn determinant<const G: usize>(x: &[Int<G>; 4], y: &[Int<G>; 4]) -> Result<[Int<G>; 2], Error> {
    let [a, b, c, d] = x;
    let [e, f, g, h] = y;
    Ok([
        a.mul(g)?
            .sub(&b.mul(h)?)?
            .sub(&e.mul(c)?)?
            .add(&f.mul(d)?)?,
        a.mul(h)?
            .add(&b.mul(g)?)?
            .sub(&e.mul(d)?)?
            .sub(&f.mul(c)?)?,
    ])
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
mod tests {
    //! The lines `toy` of `tests/data/equation.tsv` against the oracle,
    //! tally included, whether the call ends in a witness or an error;
    //! E1 to E6 each refused by its name; and the exponent's range at
    //! both ends. `tests/equation.rs` has the lines at the five sets.
    //!
    //! Every value here is a public fixture.

    use super::{
        attempt, check, combination, conjugate, determinant, inner, is_member, multiply, scaled,
        step_seven, Caps, Conditions, Event, Tally, Witness, LEAST_EXPONENT, PASSES, PER_GENERATOR,
        PLAIN, RADIUS_BITS,
    };
    use crate::error::{invariant, Error};
    use crate::source::{RandomSource, SourceRefused};
    use prism_field::{DegreeLimbs, DegreeWidth};
    use prism_int::{Int, IntError};
    use zeroize::Zeroizing;

    const FILE: &str = include_str!("../tests/data/equation.tsv");

    fn int<const N: usize>(text: &str) -> Int<N> {
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let digits = digits.strip_prefix("0x").expect("hexadecimal");
        let mut limbs = Vec::new();
        let mut end = digits.len();
        while end > 0 {
            let start = end.saturating_sub(16);
            limbs.push(u64::from_str_radix(&digits[start..end], 16).expect("hexadecimal"));
            end = start;
        }
        Int::from_le_limbs(&limbs, negative).expect("fits")
    }

    fn four<const N: usize>(fields: &[&str]) -> [Int<N>; 4] {
        core::array::from_fn(|at| int(fields[at]))
    }

    /// A recorded stream: hexadecimal, `byte*count`, or `-` for none.
    struct Recorded {
        bytes: Vec<u8>,
        used: usize,
    }

    impl Recorded {
        fn new(text: &str) -> Self {
            let mut bytes = Vec::new();
            if let Some((byte, count)) = text.split_once('*') {
                let byte = u8::from_str_radix(byte, 16).expect("a byte");
                bytes.resize(count.parse().expect("a count"), byte);
            } else if text != "-" {
                for at in (0..text.len()).step_by(2) {
                    bytes.push(u8::from_str_radix(&text[at..at + 2], 16).expect("a byte"));
                }
            }
            Self { bytes, used: 0 }
        }
    }

    impl RandomSource for Recorded {
        fn fill(&mut self, buffer: &mut [u8]) -> Result<(), SourceRefused> {
            let end = self.used.checked_add(buffer.len()).ok_or(SourceRefused)?;
            buffer.copy_from_slice(self.bytes.get(self.used..end).ok_or(SourceRefused)?);
            self.used = end;
            Ok(())
        }
    }

    /// The tally as the oracle writes it: `name=count`, sorted, zeros
    /// left out.
    fn tallied(tally: &Tally) -> Vec<String> {
        let mut out: Vec<String> = Event::ALL
            .iter()
            .map(|event| (event.name(), tally.events[event.index()]))
            .chain([
                ("generators", *tally.generators),
                ("passes", *tally.passes),
                ("generator_norm", tally.conditions[0]),
                ("M_zero_mod_8", tally.conditions[1]),
                ("M_four_mod_8_n_even", tally.conditions[2]),
            ])
            .filter(|(_, count)| *count > 0)
            .map(|(name, count)| format!("{name}={count}"))
            .collect();
        out.sort();
        out
    }

    impl<const G: usize> Witness<G> {
        /// The fifteen values in the order of a fixture line, as text:
        /// for the tests here and the measurements, whose witnesses are
        /// of public fixtures. It is in this module so that no build of
        /// the library has it.
        pub(crate) fn shown(&self) -> Vec<String> {
            let mut out: Vec<String> = self
                .first
                .iter()
                .chain(&self.second)
                .chain(&self.theta)
                .chain(&self.degrees)
                .map(Int::public_hex)
                .collect();
            out.push(format!("0x{}", u8::from(*self.halved)));
            out
        }
    }

    /// One line `toy` or `order` at `G` limbs and the primality width
    /// `P`. Returns the branch or the set it names.
    fn toy<P: DegreeWidth, const G: usize>(fields: &[&str]) -> &'static str {
        let branch: &'static str = Box::leak(fields[1].to_owned().into_boxed_str());
        let at = format!("{} line {branch}", fields[0]);
        let prime = int::<G>(fields[3]);
        let norm = int::<G>(fields[4]);
        let [u, v, form] = [5, 9, 13].map(|from| four::<G>(&fields[from..from + 4]));
        let number = |at: usize| fields[at].parse::<u32>().expect("a count");
        let (exponent, set_exponent) = (number(17), number(18));
        // A line `paired` names its switches before the first slash.
        let switches = match (fields[0], fields[1].split('/').next()) {
            ("paired", Some("generator")) => [true, false, false],
            ("paired", Some("sum")) => [false, true, false],
            ("paired", Some("both")) => [true, true, false],
            ("paired", Some("even")) => [false, false, true],
            ("paired", Some("derived")) => [false, true, true],
            ("paired", other) => panic!("switches {other:?}"),
            _ => [false; 3],
        };
        let caps = Caps {
            passes: number(19),
            per_generator: number(20),
            conditions: Conditions {
                generator_norm: switches[0],
                sum_modulo_eight: switches[1],
                sum_even_norm: switches[2],
            },
        };
        let mut source = Recorded::new(fields[21]);
        let results = &fields[23..];
        let mut tally = Tally::new();
        let found = attempt::<P, G>(
            &prime,
            &norm,
            &u,
            &v,
            &form,
            exponent,
            set_exponent,
            &caps,
            &mut source,
            &mut tally,
        );
        let counts = tallied(&tally);
        match found {
            Ok(witness) => {
                assert_eq!(witness.shown(), results[..15], "{at}");
                assert_eq!(counts, results[15..], "{at}");
            }
            Err(Error::Exhausted(cap)) => {
                assert_eq!(format!("exhausted:{}", cap.name()), results[0], "{at}");
                assert_eq!(counts, results[1..], "{at}");
            }
            Err(error) => panic!("{at}: {error:?}"),
        }
        assert_eq!(source.used, source.bytes.len(), "{at}: the bytes used");
        branch
    }

    /// Every line `toy`: the oracle's witness or refusal, its tally and
    /// the bytes it used, each branch of 3.6 by its line.
    #[test]
    fn the_toy_lines_agree_with_the_oracle() {
        let mut branches = Vec::new();
        for line in FILE.lines().filter(|line| line.starts_with("toy\t")) {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields[22], "=");
            branches.push(match fields[2] {
                "2" => toy::<DegreeLimbs<1>, 2>(&fields),
                "4" => toy::<DegreeLimbs<2>, 4>(&fields),
                other => panic!("limbs {other}"),
            });
        }
        assert_eq!(branches.len(), 25);
        // Each event of the tally has a line that names it.
        for event in Event::ALL {
            assert!(branches.contains(&event.name()), "{}", event.name());
        }
        // Step 8's bound at equality: the squared length 5 at `p = 31`,
        // which is `⌊√p⌋`. The oracle holds this line to a result that a
        // generator kept at equality changes.
        assert!(branches.contains(&"not_retained_at_equality"));
        // The other two bounds with an equality a call reaches: `m = 0`
        // is counted with `m ≤ 0`, and `M = 0` is refused with `M ≤ 0`,
        // on one pass of a generator given by its coefficients.
        assert!(branches.contains(&"m_zero_M_zero"));
    }

    /// The lines `paired`: the conditions of [`Conditions`] switched on
    /// (3.10's paired run, O-3.3), through the private entry, since the
    /// public function has no switch. Six at toy primes. Five are each of
    /// the reference's two alone and both, the third alone, and the third
    /// with the second (`derived`), each a call the oracle holds to a
    /// result that is not the plain call's. The sixth has the third on
    /// where `n` is odd: the oracle holds it to the plain call's result,
    /// an accepted pass with `M ≡ 4` modulo 8, which the third without
    /// its test of the parity refuses. And at each set at `t = e`,
    /// at 3.2's caps: the key or the intersection with the reference's
    /// two on, and `derived` on the one of them whose `n` is even. A
    /// plain line never counts a refusal by a condition.
    #[test]
    fn the_paired_lines_agree_with_the_oracle() {
        type Test = DegreeLimbs<16>;
        let mut names = Vec::new();
        for line in FILE.lines().filter(|line| line.starts_with("paired\t")) {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields[22], "=");
            if fields[2] != "2" {
                assert_eq!(
                    fields[19..21],
                    [PASSES.to_string(), PER_GENERATOR.to_string()]
                );
            }
            names.push(match fields[2] {
                "2" => toy::<DegreeLimbs<1>, 2>(&fields),
                "26" => toy::<Test, 26>(&fields),
                "33" => toy::<Test, 33>(&fields),
                "38" => toy::<Test, 38>(&fields),
                "49" => toy::<Test, 49>(&fields),
                "65" => toy::<Test, 65>(&fields),
                other => panic!("limbs {other}"),
            });
        }
        assert_eq!(
            names,
            [
                "generator/generator_norm",
                "sum/M_zero_mod_8",
                "both/both_accept",
                "even/M_four_mod_8_n_even",
                "derived/derived_accept",
                "even/M_four_mod_8_n_odd",
                "both/p248/intersection",
                "derived/p248/key",
                "both/p324/key",
                "derived/p324/key",
                "both/p376/key",
                "derived/p376/intersection",
                "both/p500/key",
                "derived/p500/intersection",
                "both/p664/key",
                "derived/p664/intersection",
            ]
        );
        for line in FILE.lines().filter(|line| !line.starts_with("paired\t")) {
            assert!(
                !line.contains("generator_norm=")
                    && !line.contains("M_zero_mod_8=")
                    && !line.contains("M_four_mod_8_n_even=")
            );
        }
    }

    /// The lines `order`: at each set the order itself, `n = 1`, at
    /// `t = e`, to a cap of 4,096 passes. Every generator is dropped by
    /// step 2 at its first multiplier (3.6, "Step 2's drop at the five
    /// sets"), so the call ends at the cap with that many generators.
    #[test]
    fn the_order_runs_to_the_cap_at_every_set() {
        type Test = DegreeLimbs<16>;
        let mut sets = Vec::new();
        for line in FILE.lines().filter(|line| line.starts_with("order\t")) {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields[22], "=");
            assert_eq!(
                fields[23..],
                [
                    "exhausted:passes",
                    "generators=4096",
                    "passes=4096",
                    "step2_drop=4096"
                ]
            );
            sets.push(match fields[2] {
                "26" => toy::<Test, 26>(&fields),
                "33" => toy::<Test, 33>(&fields),
                "38" => toy::<Test, 38>(&fields),
                "49" => toy::<Test, 49>(&fields),
                "65" => toy::<Test, 65>(&fields),
                other => panic!("limbs {other}"),
            });
        }
        assert_eq!(sets, ["p248", "p324", "p376", "p500", "p664"]);
    }

    /// The lines `gaussian`: the order at each set at `t = e` on eight
    /// generators with `b = 0`, which step 2 keeps. Steps 3 to 5 run with
    /// `n = 1`, every congruence empty, at the set's width: `(A, B)` is
    /// zero, `M = 2^(t+1) − 4·|a|²` is no sum of two squares, and the
    /// generator is not kept. The search returns no witness on the order
    /// at a set (the oracle's note: a generator with `b ≠ 0` is dropped
    /// by step 2, and one with `b = 0` gives two Gaussian integers), so
    /// `n = 1` ends in no witness there.
    #[test]
    fn the_order_on_gaussian_generators_at_every_set() {
        type Test = DegreeLimbs<16>;
        let mut sets = Vec::new();
        for line in FILE.lines().filter(|line| line.starts_with("gaussian\t")) {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields[22], "=");
            assert_eq!(
                fields[23..],
                [
                    "exhausted:passes",
                    "F5_none=8",
                    "generators=8",
                    "not_retained=8",
                    "passes=8"
                ]
            );
            sets.push(match fields[2] {
                "26" => toy::<Test, 26>(&fields),
                "33" => toy::<Test, 33>(&fields),
                "38" => toy::<Test, 38>(&fields),
                "49" => toy::<Test, 49>(&fields),
                "65" => toy::<Test, 65>(&fields),
                other => panic!("limbs {other}"),
            });
        }
        assert_eq!(sets, ["p248", "p324", "p376", "p500", "p664"]);
    }

    /// The identities inside the search, each by its name, on forged
    /// arguments of the private functions: no input F9's tests accept
    /// reaches one. Three uses are reached by no test and cannot be: the
    /// inverse of `x₀` in step 3, which exists once step 1 has found
    /// `gcd(x₀, n) = 1`; the halvings of step 6, exact once `M` has the
    /// residue step 5 requires and `u ≡ A`; and the first halving of step
    /// 7, of a `θ` whose numerators were all found even.
    #[test]
    fn each_inner_identity_has_its_refusal() {
        use super::{carried, norm_four, pass, search};
        use crate::lattice::reduce_lattice;
        type Toy = Int<2>;
        type Width = DegreeLimbs<1>;
        let small = |values: [i64; 4]| values.map(Toy::from_i64);
        let int = Toy::from_i64;
        let (zero, one, seven) = (Toy::zero(), Toy::one(), int(7));
        let refused = |name: &'static str| Some(Error::Invariant(name));
        // Numerators of no element of the order: their product is odd.
        let half = small([1, 0, 0, 0]);
        assert!(multiply(&seven, &half, &half).err() == refused(invariant::EQUATION_PRODUCT));
        // nrd(1) = 1 is no multiple of n = 3.
        let unit = small([2, 0, 0, 0]);
        assert!(norm_four(&seven, &unit, &int(3)).err() == refused(invariant::EQUATION_DEGREE));
        // 1·1 is no multiple of n = 3.
        assert!(carried(&seven, &unit, &unit, &int(3)).err() == refused(invariant::EQUATION_BETA));
        // γ₁ = 1 + 2i has norm 5 = n, so d₁ = 1; γ₂ = 1, and γ₂·conj(γ₁)
        // is no multiple of 5.
        let seventh = |n: i64, first: [i64; 4], second: [i64; 4]| {
            step_seven(
                &seven,
                &int(n),
                small(first),
                small(second),
                &mut Tally::new(),
            )
            .err()
        };
        assert!(seventh(5, [2, 4, 0, 0], [2, 0, 0, 0]) == refused(invariant::EQUATION_THETA));
        // Numerators outside the order with an odd d₁ and an integral θ
        // in the class of 1 or i: the difference has no half.
        assert!(seventh(1, [-3, -2, -3, 0], [-3, -2, 1, 0]) == refused(invariant::EQUATION_HALF));
        // Step 4 on an α whose first numerator shares 3 with n.
        let basis = reduce_lattice(&int(3), &zero).unwrap();
        let passed = pass::<Width, 2>(
            &int(3),
            &small([3, 1, 0, 0]),
            &zero,
            &basis,
            &one,
            &PLAIN,
            &mut Tally::new(),
        );
        assert!(passed.err() == refused(invariant::EQUATION_INVERSE));
        // Step 5 on the lattice of x = 1, where α = (1, 3) has x = 3: the
        // coset is not the target's.
        let basis = reduce_lattice(&int(5), &one).unwrap();
        let passed = pass::<Width, 2>(
            &int(5),
            &small([1, 3, 0, 0]),
            &one,
            &basis,
            &int(2),
            &PLAIN,
            &mut Tally::new(),
        );
        assert!(passed.err() == refused(invariant::EQUATION_SUM));
        // Step 2 on a pair that is no pair of an ideal of norm 3: the
        // generator a = 0, b = 1 is (g, ε) itself, of norm 2 for
        // (g, ε) = (1, 1) and of norm 1/4 for (1, 0).
        let caps = Caps {
            passes: 1,
            per_generator: 1,
            conditions: PLAIN,
        };
        for epsilon in [one.clone(), zero.clone()] {
            let mut source = Recorded::new("000002000002010002000002");
            let searched = search::<Width, 2>(
                &seven,
                &int(3),
                &[one.clone(), zero.clone()],
                &[epsilon, zero.clone()],
                10,
                &caps,
                &mut source,
                &mut Tally::new(),
            );
            assert!(searched.err() == refused(invariant::EQUATION_GENERATOR_NORM));
            assert_eq!(source.used, 12);
        }
    }

    /// E1's membership test against the lattice itself. The pair of an
    /// ideal has `det(U, V) = 2T` times a unit, so one component of the
    /// determinant is zero on every input F10 is given, and half of the
    /// test's arithmetic is idle there. Here the lattice is
    /// `c·Z[i] ⊕ e·Z[i]` for Gaussian `c` and `e`, whose members are the
    /// `(w₁, w₂)` with `c` dividing `w₁` and `e` dividing `w₂`, found by
    /// trying every quotient in a box; the pair is its diagonal basis
    /// and two others of the same lattice, so the determinant is real,
    /// imaginary and neither. Every `w` of a box is asked, 2,401 a pair.
    /// A pair of determinant zero has no member.
    #[test]
    fn membership_is_the_lattices() {
        type Toy = Int<2>;
        type Gauss = [i64; 2];
        let times = |x: Gauss, y: Gauss| [x[0] * y[0] - x[1] * y[1], x[0] * y[1] + x[1] * y[0]];
        // k·(x₁, x₂) + (y₁, y₂) for a Gaussian k.
        let moved = |k: Gauss, x: [i64; 4], y: [i64; 4]| {
            let (first, second) = (times(k, [x[0], x[1]]), times(k, [x[2], x[3]]));
            [
                first[0] + y[0],
                first[1] + y[1],
                second[0] + y[2],
                second[1] + y[3],
            ]
        };
        let divides =
            |c: Gauss, x: Gauss| (-6..=6).any(|q0| (-6..=6).any(|q1| times(c, [q0, q1]) == x));
        let wide = |x: [i64; 4]| x.map(Toy::from_i64);
        let lattices: [(Gauss, Gauss); 6] = [
            ([2, 0], [1, 0]),
            ([0, 2], [1, 0]),
            ([1, 2], [1, 0]),
            ([2, 1], [1, 1]),
            ([1, 1], [1, -2]),
            ([3, 0], [0, 1]),
        ];
        let mut members = 0;
        for (c, e) in lattices {
            let (u0, v0) = ([c[0], c[1], 0, 0], [0, 0, e[0], e[1]]);
            for (shear_v, shear_u) in [([0, 0], [0, 0]), ([1, 0], [0, 0]), ([1, -1], [0, 1])] {
                let v = moved(shear_v, u0, v0);
                let u = moved(shear_u, v, u0);
                for index in 0..2401_i64 {
                    let w = [index / 343, index / 49 % 7, index / 7 % 7, index % 7].map(|k| k - 3);
                    let truth = divides(c, [w[0], w[1]]) && divides(e, [w[2], w[3]]);
                    assert_eq!(
                        is_member(&wide(u), &wide(v), &wide(w)),
                        Ok(truth),
                        "{c:?} {e:?} {u:?} {v:?} {w:?}"
                    );
                    members += usize::from(truth);
                }
            }
        }
        assert!(members > 2401, "{members}");
        let flat = wide([1, 2, 3, 4]);
        assert_eq!(is_member(&flat, &flat, &flat), Ok(false));
    }

    /// The control of `scripts/stage3d_oracle.py`, `check_controls`: at
    /// `p = 31`, the order, `t = 5`. With `β₁ = 1` and `β₂ = j` the first
    /// five identities hold and `θ = j` is integral; each variant fails
    /// its named identity first. An identity that says the same of `β₁`
    /// and of `β₂`, or two things of one value, has a variant for each:
    /// E1 on either element with the other in the ideal, E2 on either
    /// element by its norm and by a degree below one, and the order's
    /// two parities in E5.
    #[test]
    fn each_identity_has_its_refusal() {
        type Toy = Int<2>;
        let small = |values: [i64; 4]| values.map(Toy::from_i64);
        let prime = Toy::from_i64(31);
        let norm = Toy::one();
        let (u, v) = (small([2, 0, 0, 0]), small([0, -1, 1, 0]));
        let witness =
            |first: [i64; 4], second: [i64; 4], theta: [i64; 4], d: [i64; 2], b: bool| Witness {
                first: small(first),
                second: small(second),
                theta: small(theta),
                degrees: d.map(Toy::from_i64),
                halved: Zeroizing::new(b),
            };
        let (one, j) = ([2, 0, 0, 0], [0, 0, 2, 0]);
        let (zero, half) = ([0, 0, 0, 0], [1, 0, 0, 0]);
        // 1, j and 0 are in the ideal and 1/2 is not, so each variant of
        // E1 has one element outside it and the other inside.
        for (element, inside) in [(one, true), (j, true), (zero, true), (half, false)] {
            assert_eq!(is_member(&u, &v, &small(element)), Ok(inside));
        }
        let cases = [
            (witness(half, j, j, [1, 31], false), invariant::EQUATION_E1),
            (
                witness(one, half, j, [1, 31], false),
                invariant::EQUATION_E1,
            ),
            // E2 by the norm of β₁, then of β₂, the other degree right.
            (witness(one, j, j, [3, 31], false), invariant::EQUATION_E2),
            (witness(one, j, j, [1, 29], false), invariant::EQUATION_E2),
            // E2 by a degree below one, with its norm: β₁ = 0, then β₂ = 0.
            (
                witness(zero, j, zero, [0, 31], false),
                invariant::EQUATION_E2,
            ),
            (
                witness(one, zero, zero, [1, 0], false),
                invariant::EQUATION_E2,
            ),
            (witness(one, j, j, [1, 31], true), invariant::EQUATION_E3),
            (
                witness([8, 0, 0, 0], [8, 0, 0, 0], [32, 0, 0, 0], [16, 16], false),
                invariant::EQUATION_E4,
            ),
            // θ = 1/2, outside the order by one parity alone, and θ = i/2,
            // by the other alone.
            (
                witness(one, j, half, [1, 31], false),
                invariant::EQUATION_E5_ORDER,
            ),
            (
                witness(one, j, [0, 1, 0, 0], [1, 31], false),
                invariant::EQUATION_E5_ORDER,
            ),
            // θ = 1, in the order, of norm 1 and not 31.
            (
                witness(one, j, one, [1, 31], false),
                invariant::EQUATION_E5_NORM,
            ),
            // θ = −j, in the order and of norm 31, and not j.
            (
                witness(one, j, [0, 0, -2, 0], [1, 31], false),
                invariant::EQUATION_E5_PRODUCT,
            ),
            (witness(one, j, j, [1, 31], false), invariant::EQUATION_E6),
        ];
        for (case, name) in cases {
            assert!(
                check(&prime, &norm, &u, &v, 5, &case) == Err(Error::Invariant(name)),
                "{name}"
            );
        }
    }

    /// `t` outside `[4, e]`, and a primality width below `e + 2` bits, are
    /// the integer layer's `Count` before anything is read or drawn; `t`
    /// at either end is taken.
    #[test]
    fn the_exponent_is_refused_outside_its_range_before_a_draw() {
        type Toy = Int<2>;
        let small = |values: [i64; 4]| values.map(Toy::from_i64);
        let prime = Toy::from_i64(7);
        let (u, v, form) = (
            small([2, 0, 0, 0]),
            small([0, -1, 1, 0]),
            small([1, 2, 0, -1]),
        );
        let caps = Caps {
            passes: 1,
            per_generator: 1,
            conditions: PLAIN,
        };
        let run = |exponent: u32, set_exponent: u32| {
            let mut source = Recorded::new("-");
            let mut tally = Tally::new();
            let found = attempt::<DegreeLimbs<1>, 2>(
                &prime,
                &Toy::one(),
                &u,
                &v,
                &form,
                exponent,
                set_exponent,
                &caps,
                &mut source,
                &mut tally,
            );
            (found.err(), source.used, *tally.passes)
        };
        let count = Some(Error::Int(IntError::Count));
        assert_eq!(run(LEAST_EXPONENT - 1, 60), (count, 0, 0));
        assert_eq!(run(61, 60), (count, 0, 0));
        assert_eq!(run(0, 60), (count, 0, 0));
        // e + 2 = 65 bits does not fit the 64 of the width.
        assert_eq!(run(LEAST_EXPONENT, 63), (count, 0, 0));
        // At each end the call goes on, to the source, which refuses.
        assert_eq!(run(LEAST_EXPONENT, 60), (Some(Error::Source), 0, 0));
        assert_eq!(run(62, 62), (Some(Error::Source), 0, 0));
    }

    /// The F10 rows of 3.7 at each set, each reached through the module's
    /// own arithmetic by operands at the bounds the table's derivation
    /// names, at the general width `G`, and held within its row and to a
    /// stated number of bits below it. E1's dividend, the largest value of
    /// the stage, reaches its row exactly at every set; `4·T·d_k` is within
    /// one bit. A numerator of `λ·α₀` and `nrd(γ_k)` are within two, since
    /// the rows round `λ ≤ 20,000` up to `2¹⁵` and a coefficient's modulus
    /// up to `√2·2¹⁷`. A term of `γ_k·s` is within four: a product of
    /// numerators is at most `4n·√(T·d)`, and the row rounds a half up
    /// and adds two bits for sums. `4·nrd(λ·α₀)` is within five: its row
    /// squares the first row's rounding, and the code forms step 2's
    /// product and `2·λ²·nrd(α₀)/n` in its place, both within the row.
    /// E1's dividend taken one bit past the width is the integer layer's
    /// `Overflow`. `scripts/ideal_widths.py` reads the rows below against
    /// the table.
    fn largest<S, const W: usize, const D: usize, const G: usize>(set: &str, rows: [u32; 6])
    where
        S: prism_ideal::IdealSet<W, D>,
    {
        use prism_field::ParameterSet;
        let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set's prime");
        let prime = crate::width::resize::<W, G>(&narrow).expect("fits");
        let exponent = <S as ParameterSet>::E;
        let one = Int::<G>::one();
        let n = prime.shr(1).sqrt_floor().unwrap();
        let length = prime.bit_length();
        let norm_bits = length.div_ceil(2) + 32 + 2 * exponent - 5;
        let most_t = one.shl(norm_bits).unwrap().sub(&one).unwrap();
        let most_d = one.shl(exponent).unwrap();
        let radius = one.shl(RADIUS_BITS).unwrap();
        let multiplier = Int::<G>::from_u64(u64::from(PER_GENERATOR));
        let reached = |at: usize, value: &Int<G>, slack: u32| {
            let bits = value.bit_length();
            assert!(
                bits <= rows[at] && bits + slack >= rows[at],
                "{set}, row {at}: {bits}"
            );
        };
        // A numerator of λ·α₀: x₀ = 2n·a₀ + b₀·g₀ − b₁·g₁ at its largest,
        // g = (−n, −n), times the largest multiplier.
        let generator = combination(
            &n.shl(1).unwrap(),
            &[n.neg(), n.neg()],
            &[one.clone(), Int::zero()],
            &[radius.clone(), radius.clone()],
            &[radius.neg(), radius.clone()],
        )
        .unwrap();
        let alpha = scaled(&generator, &multiplier).unwrap();
        reached(0, &alpha[0], 2);
        // 4·nrd(λ·α₀), and the product of step 2's drop test.
        let squared = multiplier.mul(&multiplier).unwrap();
        let b_norm = radius.mul(&radius).unwrap().shl(1).unwrap();
        reached(1, &inner(&prime, &alpha, &alpha).unwrap(), 5);
        assert!(
            prime
                .mul(&squared)
                .unwrap()
                .mul(&b_norm)
                .unwrap()
                .bit_length()
                <= rows[1]
        );
        // γ in J with N4(γ) = 4n·d: nrd(γ) = n·d, and a term of γ·conj(γ).
        let root = |value: Int<G>| value.sqrt_floor().unwrap().shl(1).unwrap();
        let gamma = [
            root(n.mul(&most_d).unwrap()),
            Int::zero(),
            Int::zero(),
            Int::zero(),
        ];
        let gamma_norm = inner(&prime, &gamma, &gamma).unwrap().shr(2);
        reached(2, &gamma_norm, 2);
        assert!(
            multiply(&prime, &gamma, &conjugate(&gamma)).unwrap()[0] <= gamma_norm.shl(1).unwrap()
        );
        // γ·s with N4(U) = 4n·T: the product before its halving.
        let u = [
            root(n.mul(&most_t).unwrap()),
            Int::zero(),
            Int::zero(),
            Int::zero(),
        ];
        reached(3, &gamma[0].mul(&u[0]).unwrap(), 4);
        assert!(multiply(&prime, &gamma, &u).is_ok());
        // β with N4(β) = 4T·d, and a term of β·conj(β).
        let beta = [
            root(most_t.mul(&most_d).unwrap()),
            Int::zero(),
            Int::zero(),
            Int::zero(),
        ];
        reached(4, &inner(&prime, &beta, &beta).unwrap(), 1);
        assert!(multiply(&prime, &beta, &conjugate(&beta)).is_ok());
        // E1: the pair U = (x, 0, 0, 0), V = (0, 0, y, 0) with N4(V) about
        // 2pT and det(U, V) = x·y about 2T; the dividend det(β, V)·conj(d).
        let y = most_t.shl(1).unwrap().sqrt_floor().unwrap();
        let x = most_t.shl(1).unwrap().div_rem_floor(&y).unwrap().0;
        let pair_u = [x, Int::zero(), Int::zero(), Int::zero()];
        let pair_v = [Int::zero(), Int::zero(), y, Int::zero()];
        let d = determinant(&pair_u, &pair_v).unwrap();
        let numerator = determinant(&beta, &pair_v).unwrap();
        reached(5, &numerator[0].mul(&d[0]).unwrap(), 0);
        assert!(is_member(&pair_u, &pair_v, &beta).is_ok());
        // One bit past the width: the dividend does not fit.
        let past = u32::try_from(64 * G).unwrap() + 1 - rows[5];
        let wide = scaled(&beta, &one.shl(past).unwrap()).unwrap();
        assert!(
            is_member(&pair_u, &pair_v, &wide) == Err(Error::Int(IntError::Overflow)),
            "{set}"
        );
    }

    #[test]
    fn the_largest_values_fit_at_every_set() {
        use prism_field::{P248, P324, P376, P500, P664};
        largest::<P248, 11, 22, 26>("p248", [160, 321, 375, 579, 900, 1425]);
        largest::<P324, 14, 28, 33>("p324", [198, 397, 489, 750, 1165, 1841]);
        largest::<P376, 16, 32, 38>("p376", [226, 453, 569, 870, 1350, 2133]);
        largest::<P500, 21, 42, 49>("p500", [287, 575, 754, 1148, 1783, 2813]);
        largest::<P664, 27, 54, 65>("p664", [369, 739, 1000, 1517, 2357, 3715]);
    }

    /// The largest `M` at one set through F5 at the primality width F10
    /// is given: `M ≤ 2·2^t ≤ 2^(e+1)` (3.7), so the sum has at most
    /// `e + 2` bits, which `Fits` binds the width to when the call is
    /// compiled. `2^(e+1)` itself, which F5 takes by its valuation of 2,
    /// and the largest prime of residue 1 modulo 4 below it,
    /// `2^(e+1) − below`, which takes F3 at full length: each has its
    /// pair, and neither overflows.
    fn largest_sum<S: prism_field::ParameterSet, const G: usize>(set: &str, below: u64) {
        type Test = DegreeLimbs<16>;
        let top = Int::<G>::one().shl(S::E + 1).unwrap();
        let prime = top.sub(&Int::from_u64(below)).unwrap();
        for target in [top, prime] {
            let (x, y) = crate::cornacchia::cornacchia_extended::<Test, G>(&target)
                .unwrap_or_else(|error| panic!("{set}: {error:?}"))
                .unwrap_or_else(|| panic!("{set}: no pair"));
            assert!(
                x.mul(&x).unwrap().add(&y.mul(&y).unwrap()).unwrap() == target,
                "{set}"
            );
        }
    }

    #[test]
    fn the_largest_sum_has_its_pair_at_every_set() {
        use prism_field::{P248, P324, P376, P500, P664};
        largest_sum::<P248, 26>("p248", 75);
        largest_sum::<P324, 33>("p324", 399);
        largest_sum::<P376, 38>("p376", 259);
        largest_sum::<P500, 49>("p500", 91);
        largest_sum::<P664, 65>("p664", 2115);
    }

    /// The residue enumeration of step 7 (3.6, "Step 7, derived"; 3.8),
    /// through `step_seven` itself. In the order, `n = 1`, take `γ₁ = 1`
    /// and `γ₂ = θ` with integer coordinates: `d₁ = 1` is odd and step 7's
    /// `θ` is `γ₂`. Over the 256 vectors of residues modulo 4, the
    /// integral `θ` of norm 7 modulo 8 are 32 classes. Step 7 transforms
    /// and accepts 8 of them, four as the class of 1 and four as the
    /// class of `i`, and drops the generator on the other 24; none is
    /// outside the two classes. The 8 are the 7 of those 32 that the
    /// reference's table (`get_endtype`, **Read**, with its last two
    /// coordinates in the natural order) transforms, and
    /// `(2, 2, 0, 3)`, which its comment lists and its code refuses. Its
    /// eighth entry, `(2, 2, 2, 3)`, has norm 3 modulo 8 and is none of
    /// the 32. The outcome depends on the residues alone: three primes
    /// that are 7 modulo 8 and three representatives of each class agree.
    #[test]
    fn step_seven_is_the_enumeration_of_its_classes() {
        type Toy = Int<2>;
        const REFERENCE: [[i64; 4]; 8] = [
            [2, 0, 2, 1],
            [2, 0, 2, 3],
            [2, 2, 0, 1],
            [2, 2, 2, 3],
            [0, 2, 1, 2],
            [0, 2, 3, 2],
            [2, 2, 1, 0],
            [2, 2, 3, 0],
        ];
        let one = Toy::one();
        for (prime, shift) in [(7, 0), (7, 4), (23, 0), (23, -8), (31, 4), (31, -8)] {
            let at = format!("p = {prime}, shift {shift}");
            let mut integral = Vec::new();
            let mut accepted = Vec::new();
            let mut outside = 0;
            let mut tally = Tally::new();
            for index in 0..256_i64 {
                let class = [index / 64, index / 16 % 4, index / 4 % 4, index % 4];
                let theta = class.map(|residue| residue + shift);
                let [a, b, c, d] = theta;
                let seventh = |tally: &mut Tally| {
                    step_seven(
                        &Toy::from_i64(prime),
                        &one,
                        [2, 0, 0, 0].map(Toy::from_i64),
                        theta.map(|k| Toy::from_i64(2 * k)),
                        tally,
                    )
                };
                // Neither 1 nor i modulo 2·O0: the invariant, by its name.
                // Such a θ has an even norm, which an odd d₁ excludes.
                if (a - d).rem_euclid(2) == (b - c).rem_euclid(2) {
                    outside += 1;
                    assert!(
                        seventh(&mut Tally::new()).err()
                            == Some(Error::Invariant(invariant::EQUATION_THETA_CLASS)),
                        "{at}, {class:?}"
                    );
                    continue;
                }
                if (a * a + b * b + prime * (c * c + d * d)).rem_euclid(8) != 7 {
                    continue;
                }
                integral.push(class);
                let found = seventh(&mut tally)
                    .unwrap_or_else(|error| panic!("{at}, {class:?}: {error:?}"));
                if let Some(found) = found {
                    assert!(*found.halved, "{at}, {class:?}");
                    accepted.push(class);
                }
            }
            assert_eq!(integral.len(), 32, "{at}");
            assert_eq!(outside, 128, "{at}");
            let mut expected: Vec<[i64; 4]> = REFERENCE
                .into_iter()
                .filter(|class| integral.contains(class))
                .collect();
            assert_eq!(expected.len(), 7, "{at}");
            assert!(!integral.contains(&[2, 2, 2, 3]), "{at}");
            expected.push([2, 2, 0, 3]);
            expected.sort_unstable();
            accepted.sort_unstable();
            assert_eq!(accepted, expected, "{at}");
            let counts: Vec<(&str, u32)> = Event::ALL
                .iter()
                .map(|event| (event.name(), tally.events[event.index()]))
                .filter(|(_, count)| *count > 0)
                .collect();
            assert_eq!(
                counts,
                [
                    ("one_accept", 4),
                    ("one_drop", 12),
                    ("i_accept", 4),
                    ("i_drop", 12)
                ],
                "{at}"
            );
        }
    }

    /// `tests/data/reference.tsv`, the pinned reference's own witnesses,
    /// which `scripts/check_equation_conventions.sh` writes and the
    /// `c-vectors` job holds the file to.
    const REFERENCE: &str = include_str!("../tests/data/reference.tsv");

    /// The reference's witnesses at one set through E1 to E6 (3.8, R8).
    /// The reference gives `μ₁`, `μ₂`, `θ` and `small` for the ideal of a
    /// `shortest` line of `ideal.tsv`, at its exponent `e − 2`; `small` is
    /// in `I` with `nrd(small) = T·n`, and `μ_k` in its equivalent `J` with
    /// `nrd(μ_k) = n·d_k`. Our arithmetic forms `β_k = μ_k·small/n` and
    /// `d_k`, and `θ` is the reference's own, so E5 compares the
    /// reference's `θ` with `β₂·conj(β₁)/T` in our convention. The input
    /// pair is Stage 2's reduction, as in signing. Returns how many lines
    /// were checked and how many of them have `b = 1`.
    fn reference_set<S, const W: usize, const D: usize, const G: usize>(set: &str) -> [usize; 2]
    where
        S: prism_ideal::reduce::ReductionSet<W, D>,
    {
        use super::{divided, norm_four};
        use crate::equivalent::{exact, leave, leave_each};
        use prism_ideal::reduce::{Basis, Bounds, Class, Reduced, Schedule};
        use prism_ideal::GenericHnf;
        use prism_int::SecretInt;
        let bounds = Bounds::<W, D>::new::<S>().expect("the set's bounds fit");
        let narrow = prism_ideal::field_prime::<S, W, D>().expect("the set's prime");
        let prime = crate::width::resize::<W, G>(&narrow).expect("fits");
        let mut counts = [0; 2];
        let lines = REFERENCE
            .lines()
            .filter(|line| line.starts_with("reference\t"))
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|fields| fields[1] == set);
        for (index, fields) in lines.enumerate() {
            let at = format!("{set}, reference line {index}");
            assert_eq!(fields.len(), 24, "{at}");
            assert_eq!(fields[6], "=", "{at}");
            let narrow_norm = SecretInt::<W>::from_public(&int(fields[2]));
            let root = [3, 4].map(|at| SecretInt::<W>::from_public(&int(fields[at])));
            let (u, v) = GenericHnf::from_norm_and_root(&narrow_norm, &root).generators();
            let reduced: Reduced<W> =
                Basis::from_intersection(&narrow_norm, u, v, Class::Generic, &bounds)
                    .reduce(Schedule::StepTable);
            let norm: Int<G> = leave(&narrow_norm).expect("fits");
            let u = leave_each(&reduced.u).expect("fits");
            let v = leave_each(&reduced.v).expect("fits");
            let exponent: u32 = fields[5].parse().expect("t");
            let halved = match fields[7] {
                "0" => false,
                "1" => true,
                other => panic!("{at}: b is {other}"),
            };
            let [mu1, mu2, theta, small] = [8, 12, 16, 20].map(|at| four::<G>(&fields[at..]));
            let n = exact(
                &inner(&prime, &small, &small).unwrap(),
                &norm.shl(2).unwrap(),
                "nrd(small) is not a multiple of T",
            )
            .unwrap_or_else(|error| panic!("{at}: {error:?}"));
            let beta = |mu: &[Int<G>; 4]| {
                divided(
                    &multiply(&prime, mu, &small).unwrap(),
                    &n,
                    "μ·small is not a multiple of n",
                )
                .unwrap_or_else(|error| panic!("{at}: {error:?}"))
            };
            let degree = |mu: &[Int<G>; 4]| {
                norm_four(&prime, mu, &n).unwrap_or_else(|error| panic!("{at}: {error:?}"))
            };
            let witness = Witness {
                first: beta(&mu1),
                second: beta(&mu2),
                theta,
                degrees: [degree(&mu1), degree(&mu2)],
                halved: Zeroizing::new(halved),
            };
            check(&prime, &norm, &u, &v, exponent, &witness)
                .unwrap_or_else(|error| panic!("{at}: {error:?}"));
            // The controls: the conventions are what the pass rests on. The
            // other order of θ's product, β₁·conj(β₂)/T = conj(θ), is
            // refused by E5; and β formed as small·μ/n, the other order of
            // that product, is refused.
            let other_theta = Witness {
                first: witness.first.clone(),
                second: witness.second.clone(),
                theta: conjugate(&witness.theta),
                degrees: witness.degrees.clone(),
                halved: Zeroizing::new(halved),
            };
            assert_eq!(
                check(&prime, &norm, &u, &v, exponent, &other_theta),
                Err(Error::Invariant(invariant::EQUATION_E5_PRODUCT)),
                "{at}"
            );
            // small·μ is not a multiple of n, or what it gives fails E1–E6.
            let after = |mu: &[Int<G>; 4]| divided(&multiply(&prime, &small, mu)?, &n, "");
            let refused = match (after(&mu1), after(&mu2)) {
                (Ok(first), Ok(second)) => {
                    let other_beta = Witness {
                        first,
                        second,
                        theta: witness.theta.clone(),
                        degrees: witness.degrees.clone(),
                        halved: Zeroizing::new(halved),
                    };
                    check(&prime, &norm, &u, &v, exponent, &other_beta).is_err()
                }
                _ => true,
            };
            assert!(refused, "{at}");
            counts[0] += 1;
            counts[1] += usize::from(halved);
        }
        counts
    }

    /// Every witness of the reference at the three sets it builds for
    /// passes E1 to E6 at the exponent it was made at, `e − 2`: sixteen a
    /// set, on the ideals of both sizes of `ideal.tsv`, some with `b = 1`.
    #[test]
    fn the_references_witnesses_pass_our_postconditions() {
        use prism_field::{P248, P376, P500};
        let counts = [
            reference_set::<P248, 11, 22, 26>("p248"),
            reference_set::<P376, 16, 32, 38>("p376"),
            reference_set::<P500, 21, 42, 49>("p500"),
        ];
        assert_eq!(counts.map(|[checked, _]| checked), [16; 3]);
        assert!(counts.iter().all(|[_, halved]| *halved >= 1), "{counts:?}");
    }
}
