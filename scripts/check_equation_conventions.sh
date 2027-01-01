#!/bin/sh
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
#
# Gives the ideals of stage 3's committed `shortest` lines to the C
# reference's norm equation (scripts/c/equation_conventions.c) at each
# level it builds, and compares the witnesses it writes with the
# committed file prism-norm-equation/tests/data/reference.tsv, which
# the crate's test puts through E1 to E6 (docs/SIGNER_SPEC.md 3.6, 3.8,
# R8). Fails if the reference's output differs from the file, so the
# file is the pinned reference's and not an edited copy.
#
# Usage: PRISM_REF_BUILD=/path/to/cmake-build scripts/check_equation_conventions.sh [write]
# The build is the one scripts/check_int_conventions.sh takes, with the
# three levels built. `write` replaces the committed file instead of
# comparing with it.
set -eu

mode=${1:-compare}
case "$mode" in
    compare | write) ;;
    *) echo "usage: $0 [write]" >&2; exit 2 ;;
esac
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
build=${PRISM_REF_BUILD:?set PRISM_REF_BUILD to the reference cmake build}
src=${PRISM_REF_SOURCE:-$root/external/PRISM_v2}
ideals=$root/prism-norm-equation/tests/data/ideal.tsv
committed=$root/prism-norm-equation/tests/data/reference.tsv
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The reference hands Cornacchia a non-positive M, which the pinned loop
# divides by zero on: the exporter links a copy of the quaternion archive
# with the patch that refuses it (the file sourced here).
. "$root/scripts/c/patched_quaternion.sh"

# The seed of the stream that replaces the reference's randombytes: the
# bytes of "SHEKYL3D", read as one number. Public; a test operand.
seed=0x5348454b594c3344

{
    echo "# The pinned reference's quat_qlapoti on the ideals of the \`shortest\` lines of ideal.tsv,"
    echo "# at its own exponent e - 2; written by scripts/check_equation_conventions.sh, seed $seed."
    echo "# The reference is linked with scripts/c/cornacchia-positive.patch: without it this run divides by zero."
    echo "# reference, set, T, lifted root (2), t, =, b, mu1 (4), mu2 (4), theta (4), small (4): numerators over 2."
} >"$work/reference.tsv"

# The level and the parameter set it is: lvl1 is p248, lvl3 is p376 and
# lvl5 is p500 (docs/SIGNER_SPEC.md 3.8).
for level in "lvl1 p248" "lvl3 p376" "lvl5 p500"; do
    # shellcheck disable=SC2086
    set -- $level
    variant=$1
    name=$2
    quat=$(patched_quaternion)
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
        -o "$work/equation_conventions_$variant" "$root/scripts/c/equation_conventions.c" \
        -Wl,--start-group \
        "$build/src/id2iso/ref/$variant/libprism_id2iso_$variant.a" \
        "$quat" \
        "$build/src/hd/ref/$variant/libprism_hd_$variant.a" \
        "$build/src/ec/ref/$variant/libprism_ec_$variant.a" \
        "$build/src/gf/ref/$variant/libprism_gf_$variant.a" \
        "$build/src/mp/ref/generic/libprism_mp_generic.a" \
        "$build/src/precomp/ref/$variant/libprism_precomp_$variant.a" \
        "$build/libGMP.a" \
        "$build/src/common/generic/libprism_common_sys.a" \
        -Wl,--end-group -lm
    "$work/equation_conventions_$variant" "$ideals" "$name" "$seed" >>"$work/reference.tsv"
done

if [ "$mode" = write ]; then
    cp "$work/reference.tsv" "$committed"
    echo "wrote $committed"
    exit 0
fi
if [ ! -f "$committed" ]; then
    echo "no committed file $committed" >&2
    exit 1
fi
if ! cmp -s "$work/reference.tsv" "$committed"; then
    echo "the pinned reference's witnesses differ from $committed" >&2
    diff "$work/reference.tsv" "$committed" | head -20 >&2 || true
    exit 1
fi
echo "the pinned reference's witnesses are the committed file: $(grep -c '^reference' "$committed") lines"
