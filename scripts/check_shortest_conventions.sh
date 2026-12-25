#!/bin/sh
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
#
# Gives the ideals of stage 3's committed `shortest` lines to the C
# reference (scripts/c/shortest_conventions.c) at each level it builds:
# the reference builds the same ideal from its norm and root and returns
# an equivalent ideal from the first vector of its reduced basis, whose
# norm is compared with F9's least norm n (docs/SIGNER_SPEC.md 3.5.3,
# 3.8). Fails if the two norms differ on any ideal, or if the reference's
# ideal has not the line's norm.
#
# Usage: PRISM_REF_BUILD=/path/to/cmake-build scripts/check_shortest_conventions.sh
# The build is the one scripts/check_int_conventions.sh takes, with the
# three levels built.
# PRISM_IDEAL_VECTORS names another file than the committed one, for a
# planted fault.
set -eu

root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
build=${PRISM_REF_BUILD:?set PRISM_REF_BUILD to the reference cmake build}
src=${PRISM_REF_SOURCE:-$root/external/PRISM_v2}
vectors=${PRISM_IDEAL_VECTORS:-$root/prism-norm-equation/tests/data/ideal.tsv}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The level and the parameter set it is: lvl1 is p248, lvl3 is p376 and
# lvl5 is p500 (docs/SIGNER_SPEC.md 3.8).
for level in "lvl1 p248" "lvl3 p376" "lvl5 p500"; do
    # shellcheck disable=SC2086
    set -- $level
    variant=$1
    name=$2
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
        -o "$work/shortest_conventions_$variant" "$root/scripts/c/shortest_conventions.c" \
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
    echo "$variant: $name"
    "$work/shortest_conventions_$variant" "$vectors" "$name"
done
