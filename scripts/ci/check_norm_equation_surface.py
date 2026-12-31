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

4. A type that holds a secret cannot be printed or compared. Every
   `struct` with fields says in its documentation which it is, with
   `**A secret.**` or `**Public.**`. One that holds a secret has no
   `derive` of `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` or `Hash`,
   and the crate has no hand-written `impl` of one of those or of
   `Display` for it (`docs/SIGNER_SPEC.md` 3.2). The type's compile-fail
   examples hold the same from the other side.

Within a file the list stops at `#[cfg(test)]`, as `prism-int`'s does.
A module the crate root declares as `#[cfg(test)]` and then `mod name;`
is a test module in a file of its own, and `name.rs` is not read: it is
in no build of the library.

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
           "pub enum Cap", "pub trait RandomSource", "pub use error::{Cap, Error}", "pub fn sample_root<",
           "pub struct Root<", "pub fn shortest_equivalent<", "pub struct Shortest<")
# A variant of the error type with a payload that is not the cap, the
# integer layer's own error or a static name.
CARRIED = re.compile(r"^\s+(\w+)\((?!Cap\)|IntError\)|&'static str\))", re.M)


TEST_MODULE = re.compile(r"^#\[cfg\(test\)\]\nmod (\w+);", re.M)


def library(texts):
    """The sources without the file of each test module of the crate root."""
    apart = {f"{name}.rs" for name in TEST_MODULE.findall(texts.get("lib.rs", ""))}
    return {name: text for name, text in texts.items() if name not in apart}


def surface(texts):
    return written_surface(library(texts), CRATE, SCRIPT)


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


# A struct with its documentation and attributes: the lines above it that
# are comments or attributes, then its name, then `{` if it has fields.
STRUCT = re.compile(r"((?:^[ \t]*(?:///|#\[)[^\n]*\n)*)^[ \t]*(?:pub(?:\([a-z]+\))? )?struct (\w+)[^;{(]*([;{(])", re.M)
SECRET_MARK = "**A secret.**"
PUBLIC_MARK = "**Public.**"
SHOWN = ("Debug", "Display", "PartialEq", "Eq", "PartialOrd", "Ord", "Hash")


def secret_fault(texts):
    """Rule 4, read from every source up to its test module."""
    secrets = []
    for name, text in sorted(texts.items()):
        body = text.split("#[cfg(test)]", 1)[0]
        for found in STRUCT.finditer(body):
            above, struct, opener = found[1], found[2], found[3]
            if opener == ";":
                continue
            if SECRET_MARK in above:
                derived = re.findall(r"#\[derive\(([^)]*)\)\]", above)
                for trait in SHOWN:
                    if any(re.search(rf"\b{trait}\b", group) for group in derived):
                        return f"{name}: `{struct}` holds a secret and derives `{trait}`"
                secrets.append(struct)
            elif PUBLIC_MARK not in above:
                return (f"{name}: the documentation of `{struct}` says neither `{SECRET_MARK}` nor "
                        f"`{PUBLIC_MARK}`")
    for name, text in sorted(texts.items()):
        body = text.split("#[cfg(test)]", 1)[0]
        for struct in secrets:
            written = re.search(rf"impl\b[^{{;]*\b({'|'.join(SHOWN)})\b[^{{;]*\bfor {struct}\b", body)
            if written:
                return f"{name}: `{struct}` holds a secret and has an `impl` of `{written[1]}`"
    return None


def fault(texts, committed):
    """The first breach, or None."""
    if "lib.rs" not in texts:
        return f"{SOURCES}/lib.rs is absent"
    texts = library(texts)
    listing = surface(texts)
    for wanted in SUBJECT:
        if wanted not in listing:
            return f"the surface read from the sources has no `{wanted}`"
    problem = error_fault(texts) or secret_fault(texts)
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
    sample = texts["sample.rs"]
    assert "pub struct Root<" in sample
    changed = {**texts, "sample.rs": sample.replace("pub struct Root<", "#[derive(Clone, Debug)]\npub struct Root<", 1)}
    cases.append(("a secret type that derives Debug", changed, surface(changed), "derives `Debug`"))
    changed = {**texts, "sample.rs": sample.replace("pub struct Root<", "#[derive(PartialEq)]\npub struct Root<", 1)}
    cases.append(("a secret type that derives a comparison", changed, surface(changed), "derives `PartialEq`"))
    written = "\nimpl<const N: usize> core::fmt::Display for Root<N> {}\n"
    changed = {**texts, "sample.rs": sample.replace("\n#[cfg(test)]", written + "\n#[cfg(test)]", 1)}
    cases.append(("a secret type with a Display written for it", changed, surface(changed), "an `impl` of `Display`"))
    changed = {**texts, "sample.rs": sample.replace(SECRET_MARK, "A secret.", 1)}
    cases.append(("a type with fields that does not say which it is", changed, surface(changed), "says neither"))
    more = "pub fn helper() {}\n\nstruct Unsaid {\n    value: u8,\n}\n"
    root = texts["lib.rs"]
    changed = {**texts, "more.rs": more, "lib.rs": root + "\n#[cfg(test)]\nmod more;\n"}
    cases.append(("a test module in a file of its own", changed, committed, None))
    changed = {**texts, "more.rs": more, "lib.rs": root + "\nmod more;\n"}
    cases.append(("the same file as a module of the library", changed, surface(changed), "says neither"))
    cases.append(("the crate root gone", {name: text for name, text in texts.items() if name != "lib.rs"},
                  committed, "absent"))
    failed = 0
    for label, sources, listing, expected in cases:
        if expected and sources == texts:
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
