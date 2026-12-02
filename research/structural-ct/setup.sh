#!/bin/sh
# Copy the probe into a detached checkout of dev at fcca2ea as an example.
# Usage: setup.sh DEV_CHECKOUT   (a `git worktree add --detach DIR fcca2ea`)
# The checkout is local scratch: nothing there is committed.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
dev=$1
test "$(git -C "$dev" rev-parse HEAD)" = fcca2ea47952bd14316c4e53c8696d40baf2b269
mkdir -p "$dev/shekyl-prism/examples/structural_ct"
cp "$here/probe/main.rs" "$dev/shekyl-prism/examples/structural_ct/main.rs"
grep -q 'name = "structural_ct"' "$dev/shekyl-prism/Cargo.toml" || cat >> "$dev/shekyl-prism/Cargo.toml" <<'T'

[[example]]
name = "structural_ct"
required-features = ["signer"]
T
