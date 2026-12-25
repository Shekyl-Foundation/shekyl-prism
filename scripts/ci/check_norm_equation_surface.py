#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The public surface of prism-norm-equation is the committed list.

`prism-norm-equation/surface.txt` lists every public item of signer stage
3, read from its sources by the same reader as `prism-int`'s list
(`check_int_surface.py`): each `pub` function, type, constant and
re-export, each trait implementation and each derive. A change to the
surface that does not change that file in the same commit fails here
(ruling G2 of `docs/SIGNER_SPEC.md`; 3.10 says what the surface is at each
part).

1. `prism-norm-equation/src/lib.rs` exists, and the list read from the
   sources has the stage's entry points in it: F1 to F6, the error type and
   the random-source trait (the subject exists).
2. The list read from the sources is the committed file, byte for byte.
3. No variant of the error type carries an integer: an error of this stage
   can be about a secret, and is formatted by whoever receives it
   (`docs/SIGNER_SPEC.md` 3.2).

Within a file the list stops at `#[cfg(test)]`, as `prism-int`'s does.

`--write` rewrites the committed file. `--selftest` plants each breach.
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_int_surface import surface as written_surface

ROOT = Path(__file__).resolve().parents[2]
CRATE = "prism-norm-equation"
SOURCES = f"{CRATE}/src"
LIST = f"{CRATE}/surface.txt"
SCRIPT = "check_norm_equation_surface.py"
SUBJECT = ("pub fn uniform<", "pub fn sqrt_mod<", "pub fn is_probable_prime<", "pub fn cornacchia_prime<",
           "pub fn cornacchia_extended<", "pub fn reduce_lattice<", "pub fn close_vector<", "pub enum Error",
           "pub enum Cap", "pub trait RandomSource", "pub use error::{Cap, Error}")
# A variant of the error type with a payload that is not the cap, the
# integer layer's own error or a static name.
CARRIED = re.compile(r"^\s+(\w+)\((?!Cap\)|IntError\)|&'static str\))", re.M)


def surface(texts):
    return written_surface(texts, CRATE, SCRIPT)


def error_fault(texts):
    """Rule 3, read from the source of the error type."""
    source = texts.get("error.rs", "")
    found = re.search(r"pub enum Error \{(.*?)\n\}", source, re.S)
    if not found:
        return "error.rs has no `pub enum Error`"
    carried = CARRIED.search(found[1])
    if carried:
        return f"the error variant `{carried[1]}` carries a value that is not a cap, an integer error or a name"
    return None


def fault(texts, committed):
    """The first breach, or None."""
    if "lib.rs" not in texts:
        return f"{SOURCES}/lib.rs is absent"
    listing = surface(texts)
    for wanted in SUBJECT:
        if wanted not in listing:
            return f"the surface read from the sources has no `{wanted}`"
    problem = error_fault(texts)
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
    lattice = texts["lattice.rs"]
    error = texts["error.rs"]
    cases = [("the sources as they are", texts, committed, None)]
    opened = lattice.replace("\nfn dot<", "\npub fn dot<", 1)
    cases.append(("a private helper made public", {**texts, "lattice.rs": opened}, committed, "is not the surface"))
    renamed = lattice.replace("pub fn close_vector<", "pub fn nearest<", 1)
    changed = {**texts, "lattice.rs": renamed}
    cases.append(("an entry point renamed", changed, surface(changed), "has no"))
    carrying = error.replace("    Source,\n", "    Source,\n    /// x\n    Value(Int<4>),\n", 1)
    changed = {**texts, "error.rs": carrying}
    cases.append(("an error variant carrying an integer", changed, surface(changed), "carries a value"))
    plant = "\n#[cfg(test)]\nmod more {\n    pub fn helper() {}\n}\n"
    cases.append(("a public function in a test module", {**texts, "lattice.rs": lattice + plant}, committed, None))
    cases.append(("the crate root gone", {"lattice.rs": lattice, "error.rs": error}, committed, "absent"))
    failed = 0
    for label, sources, listing, expected in cases:
        if expected and sources.get("lattice.rs") == lattice and sources.get("error.rs") == error and "lib.rs" in sources:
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
