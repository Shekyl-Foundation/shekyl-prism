// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

//! The fields of the fixed-work walk: the `fp2` crate's, at the level of
//! masks.
//!
//! `prism-field`'s interface returns `Option` and `bool`, and says it
//! promises no constant time. Under it is the `fp2` crate, whose field
//! types have the operations a fixed-work walk needs: a selection, a
//! conditional swap and negation, and tests that return a mask. This
//! module defines the five extension fields again, with that crate's
//! macros from the moduli `prism-field` uses, and gives them one small
//! interface, [`Fe`].
//!
//! A choice is a [`Mask`]: all ones or zero, never a `bool`. Every mask
//! that reaches this crate's code passes the value barrier of
//! `prism-ct-barrier` first, whether `fp2` computed it or this module
//! did. Without one, a mask can come back from the compiler as a branch.
//!
//! Values cross between `prism-field`'s fields and these by their
//! encodings only.

use prism_ct_barrier::value_barrier_u64;

/// A choice on a secret value: all ones or zero.
///
/// There is no conversion to `bool` but [`Mask::declassify`], which the
/// walk calls at its exits and nowhere else.
#[derive(Clone, Copy)]
pub struct Mask(u32);

impl Mask {
    /// The mask that is never set.
    pub const NONE: Self = Self(0);

    /// The mask of a public condition. Not for a secret one: the argument
    /// is a `bool`.
    pub const fn public(yes: bool) -> Self {
        Self(if yes { u32::MAX } else { 0 })
    }

    /// A mask `fp2` returned, or one this module formed: through the
    /// barrier.
    fn barrier(raw: u32) -> Self {
        // The barrier returns its argument, so the value fits.
        Self(value_barrier_u64(u64::from(raw)) as u32)
    }

    /// All ones when the low bit of `bit` is one.
    pub fn from_bit(bit: u64) -> Self {
        Self::barrier((0u64.wrapping_sub(bit & 1)) as u32)
    }

    /// All ones when `value` is not zero.
    pub fn from_nonzero(value: u64) -> Self {
        Self::from_bit((value | value.wrapping_neg()) >> 63)
    }

    /// All ones when the two values are equal.
    pub fn from_equal(left: u64, right: u64) -> Self {
        Self::from_nonzero(left ^ right).negated()
    }

    /// Both.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Either.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The other one.
    #[must_use]
    pub fn negated(self) -> Self {
        Self(!self.0)
    }

    /// `set` when the mask is set, and `clear` otherwise.
    pub fn choose_u64(self, clear: u64, set: u64) -> u64 {
        let wide = u64::from(self.0) | (u64::from(self.0) << 32);
        clear ^ (wide & (clear ^ set))
    }

    /// The mask as a `bool`: an exit of the walk (`SPEC.md` B.9, W3).
    pub fn declassify(self) -> bool {
        self.0 != 0
    }

    fn raw(self) -> u32 {
        self.0
    }
}

/// The operations the fixed-work walk counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// A product in `F_p²`.
    Mul,
    /// A square in `F_p²`.
    Square,
    /// An inversion in `F_p²`.
    Invert,
    /// A square root in `F_p²`.
    Sqrt,
    /// The quadratic character of an element of `F_p²`.
    Character,
    /// A selection, a conditional swap or a conditional negation.
    Select,
}

impl Op {
    /// The six, in the order of the counts.
    pub const ALL: [Self; 6] = [
        Self::Mul,
        Self::Square,
        Self::Invert,
        Self::Sqrt,
        Self::Character,
        Self::Select,
    ];

    /// The operation's name in the reports.
    pub fn name(self) -> &'static str {
        match self {
            Self::Mul => "mul",
            Self::Square => "square",
            Self::Invert => "invert",
            Self::Sqrt => "sqrt",
            Self::Character => "character",
            Self::Select => "select",
        }
    }
}

/// The counting wrapper: with the feature `fixed-counts`, each operation
/// of [`Fe`] adds one to a count of this thread. Without it this is
/// empty, and the built walk has no counter.
pub mod counts {
    use super::Op;

    #[cfg(feature = "fixed-counts")]
    thread_local! {
        static COUNTS: core::cell::Cell<[u64; 6]> = const { core::cell::Cell::new([0; 6]) };
    }

    /// Count one operation, if this build counts.
    #[inline(always)]
    pub(super) fn count(op: Op) {
        #[cfg(feature = "fixed-counts")]
        COUNTS.with(|counts| {
            let mut now = counts.get();
            now[op as usize] += 1;
            counts.set(now);
        });
        #[cfg(not(feature = "fixed-counts"))]
        let _ = op;
    }

    /// The counts of this thread, in the order of [`Op::ALL`], and zero
    /// them. All zero in a build that does not count.
    pub fn take() -> [u64; 6] {
        #[cfg(feature = "fixed-counts")]
        {
            COUNTS.with(|counts| counts.replace([0; 6]))
        }
        #[cfg(not(feature = "fixed-counts"))]
        {
            [0; 6]
        }
    }

    /// Whether this build counts.
    pub const ENABLED: bool = cfg!(feature = "fixed-counts");
}

/// The longest encoding of an element of `F_p²` at the five sets.
pub const MAX_LEN: usize = 168;

/// An element of `F_p²`, by operations that take and return masks.
///
/// Every method but [`Fe::decode`] is the `fp2` crate's constant-time
/// one. That is the crate's claim; part 4's structural runs are the test.
pub trait Fe: Copy {
    /// The length of an encoding: real part, then imaginary part.
    const LEN: usize;

    /// Zero.
    fn zero() -> Self;
    /// One.
    fn one() -> Self;
    /// `real + imaginary·i` for two small integers.
    fn from_pair(real: u64, imaginary: u64) -> Self;
    /// The sum.
    #[must_use]
    fn add(self, other: Self) -> Self;
    /// The difference.
    #[must_use]
    fn sub(self, other: Self) -> Self;
    /// The negation.
    #[must_use]
    fn negate(self) -> Self;
    /// The product.
    #[must_use]
    fn mul(self, other: Self) -> Self;
    /// The square.
    #[must_use]
    fn square(self) -> Self;
    /// The inverse; zero's is zero.
    #[must_use]
    fn invert(self) -> Self;
    /// A square root and whether there is one. Without one the value is
    /// zero.
    fn sqrt(self) -> (Self, Mask);
    /// Whether the value is a square. Zero is one.
    fn is_square(self) -> Mask;
    /// Whether the value is zero.
    fn is_zero(self) -> Mask;
    /// Whether the two are equal.
    fn equals(self, other: Self) -> Mask;
    /// `set` when the mask is set, and `clear` otherwise.
    #[must_use]
    fn select(clear: Self, set: Self, mask: Mask) -> Self;
    /// Exchange the two when the mask is set.
    fn cond_swap(left: &mut Self, right: &mut Self, mask: Mask);
    /// The negation when the mask is set.
    #[must_use]
    fn cond_negate(self, mask: Mask) -> Self;
    /// The canonical encoding, into the first [`Self::LEN`] bytes.
    fn encode(self, out: &mut [u8; MAX_LEN]);
    /// The element a canonical encoding names. Variable time: for
    /// building a key and for tests, never inside the walk.
    fn decode(bytes: &[u8]) -> Option<Self>;
}

/// `F_p²`'s order (`VERIFIER_SPEC.md`, "Normalization") as a mask:
/// whether `left` is below `right`. The real components are compared as
/// integers first, then the imaginary ones, on the canonical encodings
/// and with no early exit.
pub fn less<F: Fe>(left: F, right: F) -> Mask {
    let (mut a, mut b) = ([0u8; MAX_LEN], [0u8; MAX_LEN]);
    left.encode(&mut a);
    right.encode(&mut b);
    let width = F::LEN / 2;
    // Of each component: the borrow of a − b, and whether a ≠ b. The
    // bytes are taken eight at a time as little-endian words, and the
    // borrow goes through the barrier at every word: without it one
    // compiler (AArch64, part 4's traces) turned the chain into a branch
    // on each borrow.
    let mut borrow = [0u64; 2];
    let mut differs = [0u64; 2];
    for component in 0..2 {
        let mut index = 0;
        while index < width {
            let take = (width - index).min(8);
            let (mut x, mut y) = (0u64, 0u64);
            for byte in 0..take {
                x |= u64::from(a[component * width + index + byte]) << (8 * byte);
                y |= u64::from(b[component * width + index + byte]) << (8 * byte);
            }
            let difference = u128::from(x)
                .wrapping_sub(u128::from(y))
                .wrapping_sub(u128::from(borrow[component]));
            borrow[component] = value_barrier_u64((difference >> 127) as u64);
            differs[component] |= x ^ y;
            index += take;
        }
    }
    let real_less = Mask::from_bit(borrow[0]);
    let real_equal = Mask::from_nonzero(differs[0]).negated();
    let imaginary_less = Mask::from_bit(borrow[1]);
    real_less.or(real_equal.and(imaginary_less))
}

/// The lesser of the two in `F_p²`'s order.
pub fn lesser<F: Fe>(left: F, right: F) -> F {
    F::select(left, right, less(right, left))
}

macro_rules! fixed_field {
    ($modname:ident, $name:ident, [$($limb:expr),+ $(,)?]) => {
        mod $modname {
            use super::counts::count;
            use super::{Fe, Mask, Op, MAX_LEN};

            fp2::define_fp_core!(
                typename = Fp,
                modulus = [$($limb),+],
            );
            fp2::define_fp2_from_type!(
                typename = Fp2,
                base_field = Fp,
                use_sum_of_products = false,
            );

            /// `F_p²` of this set, for the fixed-work walk.
            #[derive(Clone, Copy)]
            pub struct $name(Fp2);

            impl Fe for $name {
                const LEN: usize = Fp2::ENCODED_LENGTH;

                #[inline]
                fn zero() -> Self {
                    Self(Fp2::ZERO)
                }

                #[inline]
                fn one() -> Self {
                    Self(Fp2::ONE)
                }

                fn from_pair(real: u64, imaginary: u64) -> Self {
                    Self(Fp2::from_u64_pair(real, imaginary))
                }

                #[inline]
                fn add(self, other: Self) -> Self {
                    Self(self.0 + other.0)
                }

                #[inline]
                fn sub(self, other: Self) -> Self {
                    Self(self.0 - other.0)
                }

                #[inline]
                fn negate(self) -> Self {
                    Self(-self.0)
                }

                #[inline]
                fn mul(self, other: Self) -> Self {
                    count(Op::Mul);
                    Self(self.0 * other.0)
                }

                #[inline]
                fn square(self) -> Self {
                    count(Op::Square);
                    Self(self.0.square())
                }

                #[inline]
                fn invert(self) -> Self {
                    count(Op::Invert);
                    Self(self.0.invert())
                }

                #[inline]
                fn sqrt(self) -> (Self, Mask) {
                    count(Op::Sqrt);
                    let (root, found) = self.0.sqrt();
                    (Self(root), Mask::barrier(found))
                }

                #[inline]
                fn is_square(self) -> Mask {
                    count(Op::Character);
                    Mask::barrier(self.0.is_square())
                }

                #[inline]
                fn is_zero(self) -> Mask {
                    Mask::barrier(self.0.is_zero())
                }

                #[inline]
                fn equals(self, other: Self) -> Mask {
                    Mask::barrier(self.0.equals(&other.0))
                }

                #[inline]
                fn select(clear: Self, set: Self, mask: Mask) -> Self {
                    count(Op::Select);
                    Self(Fp2::select(&clear.0, &set.0, mask.raw()))
                }

                #[inline]
                fn cond_swap(left: &mut Self, right: &mut Self, mask: Mask) {
                    count(Op::Select);
                    Fp2::cond_swap(&mut left.0, &mut right.0, mask.raw());
                }

                #[inline]
                fn cond_negate(self, mask: Mask) -> Self {
                    count(Op::Select);
                    let mut value = self.0;
                    value.set_cond_neg(mask.raw());
                    Self(value)
                }

                #[inline]
                fn encode(self, out: &mut [u8; MAX_LEN]) {
                    out[..Self::LEN].copy_from_slice(&self.0.encode());
                }

                fn decode(bytes: &[u8]) -> Option<Self> {
                    let (value, ok) = Fp2::decode(bytes);
                    (ok == u32::MAX).then_some(Self(value))
                }
            }
        }
        pub use $modname::$name;
    };
}

fixed_field!(
    p248,
    F248,
    [
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0x04FFFFFFFFFFFFFFu64,
    ]
);

fixed_field!(
    p324,
    F324,
    [
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0x000000000000002Fu64,
    ]
);

fixed_field!(
    p376,
    F376,
    [
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0x40FFFFFFFFFFFFFFu64,
    ]
);

fixed_field!(
    p500,
    F500,
    [
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0x01AFFFFFFFFFFFFFu64,
    ]
);

fixed_field!(
    p664,
    F664,
    [
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0xFFFFFFFFFFFFFFFFu64,
        0x0000000010FFFFFFu64,
    ]
);

/// A set as the fixed-work walk sees it: its field, and the set of
/// `prism-field` it is.
pub trait FixedSet: 'static {
    /// The set's `prism-field` marker, for the stream and the variable
    /// form of row 8.
    type Public: prism_field::ParameterSet;
    /// `F_p²`.
    type Ext: Fe;
}

macro_rules! fixed_set {
    ($marker:ident, $public:ident, $ext:ident) => {
        /// The fixed-work walk's marker of the set of that name.
        #[derive(Clone, Copy, Debug)]
        pub struct $marker;

        impl FixedSet for $marker {
            type Public = prism_field::$public;
            type Ext = $ext;
        }
    };
}

fixed_set!(Fixed248, P248, F248);
fixed_set!(Fixed324, P324, F324);
fixed_set!(Fixed376, P376, F376);
fixed_set!(Fixed500, P500, F500);
fixed_set!(Fixed664, P664, F664);

/// Run a generic function at the fixed-work set a name selects.
#[macro_export]
macro_rules! at_fixed_set {
    ($name:expr, $function:ident ( $($argument:expr),* )) => {
        match $name {
            "p248" => $function::<$crate::fixed::field::Fixed248>($($argument),*),
            "p324" => $function::<$crate::fixed::field::Fixed324>($($argument),*),
            "p376" => $function::<$crate::fixed::field::Fixed376>($($argument),*),
            "p500" => $function::<$crate::fixed::field::Fixed500>($($argument),*),
            "p664" => $function::<$crate::fixed::field::Fixed664>($($argument),*),
            other => panic!("unknown set {other}"),
        }
    };
}
