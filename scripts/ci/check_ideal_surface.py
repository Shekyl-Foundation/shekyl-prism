#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The public surface of `prism-ideal` is the committed list, and no more.

`prism-ideal/surface.txt` lists every public item of the signer's ideal
layer, read from its sources by the same reader as `prism-int`'s list
(`check_int_surface.py`): each `pub` function, type, constant and
re-export, each trait implementation and each derive. A change to the
surface that does not change that file in the same commit fails here
(ruling G2 of `docs/SIGNER_SPEC.md`).

1. `prism-ideal/src/lib.rs` exists, and the list read from the sources
   has the layer's entry points in it: admission, the intersection and the
   reduction (the subject exists).
2. The list read from the sources is the committed file, byte for byte.
3. No public function names `SecretBit` in its signature. Admission
   computes eleven secret bits and releases their conjunction; a public
   function that returned or took a bit would be a second way out
   (`docs/SIGNER_SPEC.md` 2.2.3).

A module that `lib.rs` declares under `#[cfg(test)]` is not read: it is no
part of the library. Within a file the list stops at `#[cfg(test)]`, as
`prism-int`'s does.

`--write` rewrites the committed file. `--selftest` plants each breach.
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_int_surface import surface as written_surface

ROOT = Path(__file__).resolve().parents[2]
CRATE = "prism-ideal"
SOURCES = f"{CRATE}/src"
LIST = f"{CRATE}/surface.txt"
SCRIPT = "check_ideal_surface.py"
SUBJECT = ("pub struct GuardedIdeal<", "pub fn admit(", "pub fn intersection(", "pub fn reduce(self",
           "pub fn secret_candidate<", "pub use admission::{GenericHnf, GuardedIdeal}", "pub trait IdealSet<")
SECRET_BIT = "SecretBit"
TEST_MODULE = re.compile(r"#\[cfg\(test\)\]\n(?:#\[path = [^\n]*\]\n)?mod (\w+);")


def library(texts):
    """`texts` without the modules `lib.rs` declares for tests only, and `lib.rs` without those declarations.

    The reader stops a file at its first test module, and the crate root
    declares its test modules before its re-exports.
    """
    root = texts.get("lib.rs", "")
    tests = {f"{name}.rs" for name in TEST_MODULE.findall(root)}
    kept = {name: text for name, text in texts.items() if name not in tests}
    if "lib.rs" in kept:
        kept["lib.rs"] = TEST_MODULE.sub("", root)
    return kept


def surface(texts):
    return written_surface(library(texts), CRATE, SCRIPT)


def bit_fault(listing):
    """Rule 3, read from the list."""
    for line in listing.splitlines():
        stripped = line.strip()
        if stripped.startswith(("pub fn ", "pub const fn ")) and SECRET_BIT in stripped:
            return f"`{stripped}` puts a secret bit on the public surface"
    return None


def fault(texts, committed):
    """The first breach, or None."""
    if "lib.rs" not in texts:
        return f"{SOURCES}/lib.rs is absent"
    listing = surface(texts)
    for wanted in SUBJECT:
        if wanted not in listing:
            return f"the surface read from the sources has no `{wanted}`"
    problem = bit_fault(listing)
    if problem:
        return problem
    if listing != committed:
        return (f"{LIST} is not the surface of the sources. If the change is meant, run "
                f"`python3 scripts/ci/{SCRIPT} --write` and commit the file")
    return None


def read():
    return {path.name: path.read_text() for path in sorted((ROOT / SOURCES).glob("*.rs"))}


def selftest():
    texts = read()
    committed = surface(texts)
    admission = texts["admission.rs"]
    marker = "    /// The checks on an offered ideal"

    def with_admission(text):
        changed = {**texts, "admission.rs": text}
        return changed, surface(changed)

    cases = [("the sources as they are", texts, committed, None)]
    added = admission.replace(marker, "    /// x\n    pub fn peek(&self) -> u64 {\n        0\n    }\n\n" + marker, 1)
    cases.append(("a new public function", with_admission(added)[0], committed, "is not the surface"))
    leaked = admission.replace(marker, "    /// x\n    pub fn first_check(&self) -> SecretBit {\n        todo!()\n    }\n\n" + marker, 1)
    changed, listing = with_admission(leaked)
    cases.append(("a public function returning a bit", changed, listing, "secret bit"))
    opened = admission.replace("    fn checks(", "    pub fn checks(", 1)
    cases.append(("the eleven checks made public", with_admission(opened)[0], committed, "is not the surface"))
    renamed = admission.replace("    pub fn admit(", "    pub fn accept(", 1)
    changed, listing = with_admission(renamed)
    cases.append(("admission renamed", changed, listing, "has no"))
    # A test module's `pub` is not surface; the same text in a library module is.
    plant = "\n/// x\npub fn helper() {}\n"
    in_test = {**texts, "corpus.rs": texts["corpus.rs"] + plant}
    cases.append(("a public function in a test module", in_test, committed, None))
    in_library = {**texts, "geometry.rs": plant + texts["geometry.rs"]}
    cases.append(("the same in a library module", in_library, committed, "is not the surface"))
    cases.append(("the crate root gone", {"admission.rs": admission}, committed, "absent"))
    failed = 0
    for label, sources, listing, expected in cases:
        if admission == sources.get("admission.rs") and label.startswith(("a new", "a public function ret", "the eleven", "admission ren")):
            print(f"selftest: {label}: the plant did not apply", file=sys.stderr)
            failed = 1
        got = fault(sources, listing)
        if (got is None) != (expected is None) or (expected and expected not in got):
            print(f"selftest: {label}: got {got!r}", file=sys.stderr)
            failed = 1
    if not failed:
        print(f"selftest: {len(cases)} cases")
    return failed


def main():
    arguments = sys.argv[1:]
    if arguments == ["--selftest"]:
        return selftest()
    texts = read()
    if arguments == ["--write"]:
        (ROOT / LIST).write_text(surface(texts))
        print(f"wrote {LIST}")
        return 0
    if arguments:
        print(f"usage: {SCRIPT} [--write | --selftest]", file=sys.stderr)
        return 2
    path = ROOT / LIST
    if not path.is_file():
        print(f"{LIST} is absent", file=sys.stderr)
        return 1
    problem = fault(texts, path.read_text())
    if problem:
        print(problem, file=sys.stderr)
        return 1
    print(f"{LIST}: {len(path.read_text().splitlines())} lines, as the sources")
    return 0


if __name__ == "__main__":
    sys.exit(main())
