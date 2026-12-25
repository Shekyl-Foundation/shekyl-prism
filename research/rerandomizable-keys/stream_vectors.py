#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Write `vectors/stream.tsv`, the answers of `stream_layout`.

Standard library, and the cSHAKE256 of `scripts/challenge_scalar.py`,
which is written out there with its own Keccak. The Rust walk takes its
cSHAKE256 from the `sha3` crate, so the two share no code.

For each set: the stream of `SPEC.md` B.3 for a few keys and tweaks,
with its three fields; and the fields of a stream that is all `0xff`,
which no key and tweak are known to give. `--check` compares the file
with what this script writes.
"""
import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "vectors" / "stream.tsv"
DOMAIN = b"shekyl-prism-rerand-walk-v1"
SETS = {"p248": (248, 5), "p324": (324, 3), "p376": (376, 65), "p500": (500, 27), "p664": (664, 17)}

spec = importlib.util.spec_from_file_location("challenge_scalar", ROOT / "scripts" / "challenge_scalar.py")
challenge_scalar = importlib.util.module_from_spec(spec)
spec.loader.exec_module(challenge_scalar)


def fields(e, raw):
    width = (e + 1 + 7) // 8
    assert len(raw) == 3 * width
    first = int.from_bytes(raw[:width], "little")
    second = int.from_bytes(raw[width : 2 * width], "little")
    third = int.from_bytes(raw[2 * width :], "little")
    k1 = first & ((1 << (e - 1)) - 1)
    d = (second & ((1 << (e + 1)) - 1)) % 3
    k2 = third & ((1 << e) - 1)
    return k1, d, k2


def keys():
    found = {name: [] for name in SETS}
    for line in (HERE / "vectors" / "keys.tsv").read_text().splitlines():
        if line and not line.startswith("#"):
            name, key, _ = line.split("\t")
            found[name].append(bytes.fromhex(key))
    return found


def text():
    lines = [
        "# The stream of SPEC.md B.3 and its three fields. Written by stream_vectors.py.",
        "# A row with `-` for the key and the tweak gives the fields of the stream as written,",
        "# which is no hash output.",
        "# set\tkey\ttweak\tstream\tk1\td\tk2",
    ]
    tweaks = [bytes(32), bytes([0xFF] * 32), bytes(range(32)), bytes([0x80] + [0] * 31)]
    for name, (e, f) in SETS.items():
        set_id = e.to_bytes(2, "little") + f.to_bytes(2, "little")
        width = (e + 1 + 7) // 8
        for key in keys()[name][:2]:
            for tweak in tweaks:
                raw = challenge_scalar.cshake256(set_id + key + tweak, 3 * width, DOMAIN)
                k1, d, k2 = fields(e, raw)
                lines.append("\t".join([name, key.hex(), tweak.hex(), raw.hex(), f"{k1:x}", f"{d:x}", f"{k2:x}"]))
        patterns = [
            bytes([0xFF] * (3 * width)),
            bytes(3 * width),
            bytes([0xFF] * width) + bytes(width) + bytes([0xFF] * width),
            bytes(width) + bytes([0xFF] * width) + bytes(width),
            bytes((7 * index + 1) % 256 for index in range(3 * width)),
        ]
        for raw in patterns:
            k1, d, k2 = fields(e, raw)
            lines.append("\t".join([name, "-", "-", raw.hex(), f"{k1:x}", f"{d:x}", f"{k2:x}"]))
    return "\n".join(lines) + "\n"


def main():
    challenge_scalar.check_keccak()
    if "--check" in sys.argv:
        if OUT.read_text() != text():
            raise SystemExit("vectors/stream.tsv is not what this script writes")
        print("vectors/stream.tsv is current")
        return
    OUT.write_text(text())
    print(f"wrote {OUT.name}")


if __name__ == "__main__":
    main()
