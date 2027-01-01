#!/bin/sh
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

# Build the probe of part 4's structural runs, for x86-64 and AArch64.
#
#     build_probes.sh OUT
#
# Release profile, the pinned toolchain, no target-cpu flag. Static, with
# a fixed load address, so that a block's address is the same in every
# launch; line tables only, so that an address has a source line and its
# inline frames; and the v0 symbol names, which spell a generic
# function's set. None of the three changes an instruction of the walk's.
# The same x86-64 binary serves Memcheck and the trace. OUT is a target
# directory of its own; nothing in it is committed.
set -eu
out=$1
here=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
flags='-C target-feature=+crt-static -C relocation-model=static -C symbol-mangling-version=v0'
cd "$here/../rust"
for target in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu; do
    case $target in
        aarch64-*) linker='-C linker=aarch64-linux-gnu-gcc' ;;
        *) linker='' ;;
    esac
    RUSTFLAGS="$flags $linker" CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
        cargo build --release --locked --bin ct_probe --target "$target" --target-dir "$out"
    sha256sum "$out/$target/release/ct_probe"
done
cc -O2 -o "$out/tracehash" "$here/../../structural-ct/tracehash/tracehash.c"
