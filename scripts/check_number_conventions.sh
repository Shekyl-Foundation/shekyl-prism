#!/bin/sh
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
#
# Gives stage 3's committed vectors for the square root modulo a prime and
# the two sums of two squares to the C reference's functions
# (scripts/c/number_conventions.c) at each level it builds, and fails if
# any result differs. Each level takes the lines of its own set's width;
# the first also takes the one- and two-limb lines, which hold the small
# cases.
#
# Usage: PRISM_REF_BUILD=/path/to/cmake-build scripts/check_number_conventions.sh
# The build is the one scripts/check_int_conventions.sh takes, with the
# three levels built.
set -eu

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
build=${PRISM_REF_BUILD:?set PRISM_REF_BUILD to the reference cmake build}
src=${PRISM_REF_SOURCE:-$root/external/PRISM_v2}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The level, then the limb widths of the lines it is given: p248 is 26
# limbs, p376 is 38 and p500 is 49 (docs/SIGNER_SPEC.md 2.1.2).
for level in "lvl1 1 2 26" "lvl3 38" "lvl5 49"; do
    # shellcheck disable=SC2086
    set -- $level
    variant=$1
    shift
    /usr/bin/cc -O2 -std=gnu11 \
        -DENABLE_SIGN -DGMP_LIMB_BITS=64 -DHAVE_UINT128 -DMINI_GMP \
        -DPRISM_BUILD_TYPE_REF -DPRISM_VARIANT="$variant" -DRADIX_64 \
        -DTARGET_AMD64 -DTARGET_OS_UNIX \
        -I"$src/include" -I"$src/src/common/generic/include" \
        -I"$src/src/quaternion/ref/generic/include" \
        -I"$src/src/quaternion/ref/generic/internal_quaternion_headers" \
        -I"$src/src/precomp/ref/$variant/include" \
        -I"$src/src/gf/ref/include" -I"$src/src/gf/ref/$variant/include" \
        -I"$src/src/ec/ref/include" -I"$src/src/hd/ref/include" \
        -I"$src/src/id2iso/ref/include" -I"$src/src/mini-gmp" \
        -o "$work/number_conventions_$variant" "$root/scripts/c/number_conventions.c" \
        -Wl,--start-group \
        "$build/src/id2iso/ref/$variant/libprism_id2iso_$variant.a" \
        "$build/src/quaternion/ref/generic/libprism_quaternion_generic.a" \
        "$build/src/hd/ref/$variant/libprism_hd_$variant.a" \
        "$build/src/ec/ref/$variant/libprism_ec_$variant.a" \
        "$build/src/gf/ref/$variant/libprism_gf_$variant.a" \
        "$build/src/mp/ref/generic/libprism_mp_generic.a" \
        "$build/src/precomp/ref/$variant/libprism_precomp_$variant.a" \
        "$build/libGMP.a" \
        "$build/src/common/generic/libprism_common_sys.a" \
        -Wl,--end-group -lm
    echo "$variant: widths $*"
    "$work/number_conventions_$variant" "$root/prism-norm-equation/tests/data/number.tsv" "$@"
done
