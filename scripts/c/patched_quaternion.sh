# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
#
# Sourced by scripts/export_s5_vectors.sh and
# scripts/check_equation_conventions.sh; not run on its own.
#
# The pinned Cornacchia loop divides by zero when its cofactor is not
# positive, and the reference's norm equation hands it a non-positive M
# (quat_dim2_lattice_qlapoti_cvp_condition tests no sign before it). The
# patch rejects that cofactor before the loop. It is applied to a copy
# of the quaternion archive for an exporter only; the submodule and the
# reference build stay as pinned.
#
# patched_quaternion prints the path of the patched copy, made once in
# $work. It reads $root, $build, $src and $work from the caller.
patched_quaternion() {
    dest=$work/libprism_quaternion_generic.a
    if [ -f "$dest" ]; then
        printf '%s\n' "$dest"
        return
    fi
    cp "$build/src/quaternion/ref/generic/libprism_quaternion_generic.a" "$dest"
    cp "$src/src/quaternion/ref/generic/integers.c" "$work/integers.c"
    patch -d "$work" -p7 --forward --input="$root/scripts/c/cornacchia-positive.patch" >&2
    /usr/bin/cc -O3 -std=gnu11 -DNDEBUG -fPIC -fvisibility=hidden -flto=auto -fno-fat-lto-objects \
        -DENABLE_SIGN -DGMP_LIMB_BITS=64 -DHAVE_UINT128 -DMINI_GMP \
        -DPRISM_BUILD_TYPE_REF -DRADIX_64 -DTARGET_AMD64 -DTARGET_OS_UNIX \
        -I"$src/include" -I"$src/src/common/generic/include" \
        -I"$src/src/quaternion/ref/generic/include" \
        -I"$src/src/quaternion/ref/generic/internal_quaternion_headers" \
        -I"$src/src/mini-gmp" \
        -c -o "$work/integers.c.o" "$work/integers.c"
    ar r "$dest" "$work/integers.c.o" >&2
    printf '%s\n' "$dest"
}
