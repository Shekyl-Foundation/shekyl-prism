// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

use super::{SecretBit, SecretInt};

#[test]
fn boolean_operations_compute_the_truth_table_and_preserve_each_mark() {
    let fields = |b: SecretBit| (b.bit, b.overflowed);
    for a in [false, true] {
        for am in [false, true] {
            let left = SecretBit {
                bit: u8::from(a),
                overflowed: u8::from(am),
            };
            // NOT complements the bit; the single input supplies the mark.
            assert_eq!(fields(left.not()), (u8::from(!a), u8::from(am)));
            for b in [false, true] {
                for bm in [false, true] {
                    let right = SecretBit {
                        bit: u8::from(b),
                        overflowed: u8::from(bm),
                    };
                    let mark = u8::from(am || bm);
                    assert_eq!(fields(left.and(&right)), (u8::from(a && b), mark));
                    assert_eq!(fields(left.or(&right)), (u8::from(a || b), mark));
                }
            }
        }
    }
}

#[test]
fn oddness_reads_only_bit_zero_and_preserves_the_mark() {
    for n in [0, 1, 2, 3, 254, 255] {
        for mark in [0, 1] {
            let odd = SecretInt::from_parts(&[n], 0, mark).is_odd();
            assert_eq!((odd.bit, odd.overflowed), ((n % 2) as u8, mark));
        }
    }
}

#[test]
fn low_bits_zero_excludes_the_bit_at_the_count() {
    for bits in [0, 1, 63, 64] {
        for index in [0, 1, 62, 63, 64] {
            let n = 1_u128 << index;
            for mark in [0, 1] {
                let value = SecretInt::from_parts(&[n as u64, (n >> 64) as u64], 0, mark);
                let result = value.low_bits_zero(bits);
                // The only set bit belongs to the low part exactly when index < bits.
                assert_eq!(
                    (result.bit, result.overflowed),
                    (u8::from(index >= bits), mark)
                );
            }
        }
    }
}

#[test]
fn narrowing_clears_the_sign_of_zero_and_marks_nonzero_discarded_limbs() {
    for low in [0, 3] {
        for high in [0, 1] {
            let narrowed = SecretInt::from_parts(&[low, high], 1, 0).resize::<1>();
            assert_eq!(
                (narrowed.limbs, narrowed.negative, narrowed.overflowed),
                ([low], u8::from(low != 0), u8::from(high != 0))
            );
        }
    }
}

#[test]
fn multiplication_keeps_input_marks_and_word_multiplication_marks_a_lost_carry() {
    for magnitude in [3, u64::MAX] {
        for a_mark in [0, 1] {
            for b_mark in [0, 1] {
                let a = SecretInt::from_parts(&[magnitude], 1, a_mark);
                let b = SecretInt::from_parts(&[2], 0, b_mark);
                let product = u128::from(magnitude) * 2;
                let low = a.mul_low(&b);
                let signed = a.mul_word(&b);
                let marked = a_mark != 0 || b_mark != 0;
                assert_eq!(
                    (low.limbs, low.negative, low.overflowed),
                    ([product as u64], 0, u8::from(marked))
                );
                assert_eq!(
                    (signed.limbs, signed.negative, signed.overflowed),
                    (
                        [product as u64],
                        1,
                        u8::from(marked || product > u128::from(u64::MAX))
                    )
                );
            }
        }
    }
}

#[test]
fn secret_shifts_match_public_shifts_and_preserve_invalid_inputs() {
    fn check<const N: usize>() {
        let width = 64 * N as u32;
        // One bit crosses the top on a left shift by one; low bits test limb crossings.
        let mut words = [0; N];
        words[0] = 3;
        words[N - 1] = 1 << 63;
        for value_mark in [0, 1] {
            let value = SecretInt::from_parts(&words, 1, value_mark);
            for count in [0, 1, 63, 64, 65, width - 1, width, width + 1] {
                for sign in [0, 1] {
                    for count_mark in [0, 1] {
                        let amount = SecretInt::from_parts(&[u64::from(count)], sign, count_mark);
                        for (actual, expected) in [
                            (value.shl_secret(&amount), value.shl(count)),
                            (value.shr_secret(&amount), value.shr(count)),
                        ] {
                            let invalid = expected.overflowed != 0
                                || (sign != 0 && count != 0)
                                || count_mark != 0;
                            assert_eq!(
                                (actual.limbs, actual.negative, actual.overflowed),
                                (expected.limbs, expected.negative, u8::from(invalid))
                            );
                        }
                    }
                }
            }
        }
    }
    check::<2>();
    check::<3>();
}

#[test]
fn word_division_matches_wide_division_and_rejects_each_invalid_input() {
    for d in [1 << 63, (1 << 63) + 1, u64::MAX] {
        for high in [d - 1, d] {
            for low in [0, 1, u64::MAX] {
                let n = (u128::from(high) << 64) + u128::from(low);
                let quotient = n / u128::from(d);
                for a_mark in [0, 1] {
                    for b_mark in [0, 1] {
                        for a_sign in [0, 1] {
                            for b_sign in [0, 1] {
                                let a = SecretInt::from_parts(&[low, high], a_sign, a_mark);
                                let b = SecretInt::from_parts(&[d], b_sign, b_mark);
                                let actual = a.div_word(&b).declassify();
                                if a_mark == 0
                                    && b_mark == 0
                                    && a_sign == 0
                                    && b_sign == 0
                                    && quotient <= u128::from(u64::MAX)
                                {
                                    assert_eq!(actual, Ok(crate::Int::from_u64(quotient as u64)));
                                } else {
                                    assert_eq!(actual, Err(crate::SecretError::Overflowed));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
