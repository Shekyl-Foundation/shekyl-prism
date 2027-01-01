#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Two builds of the probe, compared function by function.

Usage: compare_probes.py ARCH PROBE_A PROBE_B

A probe built in another directory is not the same file, and its
`.text` is not the same bytes: the crates' symbol hashes depend on the
path, and the functions are laid out in another order. What can be
compared is each function's sequence of instructions. This prints the
functions that one build has and the other lacks, and those whose
mnemonics differ, by name with the hashes taken out. Operands are not
compared: they hold addresses.

Exit 0 when it ran; the lists are the result.
"""

import re
import subprocess
import sys

TOOLS = {"x86_64": "", "aarch64": "aarch64-linux-gnu-"}


def functions(arch, path):
    out = subprocess.run([TOOLS[arch] + "objdump", "-d", "-C", "--no-show-raw-insn", "-j", ".text", path],
                         capture_output=True, text=True, check=True).stdout
    found, name = {}, None
    for line in out.splitlines():
        head = re.match(r"^[0-9a-f]+ <(.*)>:$", line)
        if head:
            name = re.sub(r"\[[0-9a-f]+\]", "", head.group(1))
            found.setdefault(name, [])
            continue
        if name is None or not line.strip():
            continue
        fields = re.sub(r"^ *[0-9a-f]+:\t", "", line).split()
        # Padding between functions is layout, not code.
        if fields and fields[0] not in ("int3", "nop", "nopw", "nopl", "cs", "data16", "xchg", "udf"):
            found[name].append(fields[0])
    return found


def main():
    arch, a, b = sys.argv[1:4]
    fa, fb = functions(arch, a), functions(arch, b)
    only_a, only_b = sorted(set(fa) - set(fb)), sorted(set(fb) - set(fa))
    differ = sorted(n for n in fa if n in fb and fa[n] != fb[n])
    print(f"{arch}: {len(fa)} and {len(fb)} functions; {len(only_a)} only in the first, "
          f"{len(only_b)} only in the second, {len(differ)} with other instructions")
    for title, names in (("only in the first", only_a), ("only in the second", only_b), ("other instructions", differ)):
        for n in names:
            print(f"  {title}: {n}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
