#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""The functional signer stages say they are not constant time, in three places.

Ruling G8 of `docs/SIGNER_SPEC.md` builds stages 3 to 5 of the signer
functionally and hardens them last. Until that hardening passes (G4), the
code is variable-time on secret values, and guardrail 4 of the ruling
requires it to say so. `docs/SIGNER_SPEC.md` 3.10 names the places, and
this check fails if the sentence is removed from any of them:

1. the crate's own documentation, `prism-norm-equation/src/lib.rs`, in its
   crate-level comment;
2. the front crate's `hazmat` module, in the comment on the re-export
   `pub use prism_norm_equation as norm_equation`;
3. the README's row for the crate.

The subject exists: each of the three files is read, the re-export and
the README row are found before the sentence is looked for in them, and
the crate is a member of the workspace.

`--selftest` removes the sentence from each place, and removes each
place, and requires a refusal.
"""
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LABEL = "Not constant time: variable-time on secret values until the hardening stage (G4)"
CRATE = "prism-norm-equation"
PLACES = (f"{CRATE}/src/lib.rs", "shekyl-prism/src/hazmat.rs", "README.md", "Cargo.toml")
REEXPORT = "pub use prism_norm_equation as norm_equation;"


def flat(text):
    """`text` with comment markers and line breaks folded, so a wrapped sentence is still found."""
    return re.sub(r"\s+", " ", re.sub(r"^\s*//[/!]?", "", text, flags=re.M))


def fault(texts):
    """The first breach, or None."""
    for place in PLACES:
        if place not in texts:
            return f"{place} is absent"
    members = tomllib.loads(texts["Cargo.toml"]).get("workspace", {}).get("members", [])
    if CRATE not in members:
        return f"{CRATE} is not a member of the workspace"
    root = texts[f"{CRATE}/src/lib.rs"]
    crate_comment = "\n".join(line for line in root.splitlines() if line.startswith("//!"))
    if LABEL not in flat(crate_comment):
        return f"the crate documentation of {CRATE} does not say: {LABEL}"
    hazmat = texts["shekyl-prism/src/hazmat.rs"]
    at = hazmat.find(REEXPORT)
    if at < 0:
        return f"shekyl-prism/src/hazmat.rs has no `{REEXPORT}`"
    # The comment on the re-export: the `///` lines directly above it, with its attributes.
    above = hazmat[:at].splitlines()
    comment = []
    while above and above[-1].lstrip().startswith(("///", "#[")):
        comment.append(above.pop())
    if LABEL not in flat("\n".join(reversed(comment))):
        return f"the comment on the re-export of {CRATE} in hazmat does not say: {LABEL}"
    rows = [line for line in texts["README.md"].splitlines() if line.startswith(f"| `{CRATE}` |")]
    if len(rows) != 1:
        return f"README.md has {len(rows)} rows for `{CRATE}`, not one"
    if LABEL not in rows[0]:
        return f"the README row of {CRATE} does not say: {LABEL}"
    return None


def read():
    return {place: (ROOT / place).read_text() for place in PLACES if (ROOT / place).is_file()}


def selftest():
    texts = read()
    cases = [("the files as they are", texts, None)]
    for place in PLACES[:3]:
        without = {**texts, place: texts[place].replace(LABEL, "Variable time", 1)}
        cases.append((f"the sentence removed from {place}", without, "does not say"))
        cases.append((f"{place} gone", {k: v for k, v in texts.items() if k != place}, "absent"))
    lib = f"{CRATE}/src/lib.rs"
    moved = texts[lib].replace("//! **" + LABEL, "//! x\n\n// " + LABEL, 1)
    cases.append(("the sentence in an ordinary comment of the crate root", {**texts, lib: moved}, "does not say"))
    hazmat = "shekyl-prism/src/hazmat.rs"
    cases.append(("the re-export gone", {**texts, hazmat: texts[hazmat].replace(REEXPORT, "", 1)}, "has no"))
    elsewhere = texts[hazmat].replace(LABEL, "x", 1) + f"\n// {LABEL}\n"
    cases.append(("the sentence elsewhere in hazmat", {**texts, hazmat: elsewhere}, "does not say"))
    cases.append(("the README row gone",
                  {**texts, "README.md": texts["README.md"].replace(f"| `{CRATE}` |", "| `x` |", 1)}, "rows for"))
    cases.append(("the crate out of the workspace",
                  {**texts, "Cargo.toml": texts["Cargo.toml"].replace(f'    "{CRATE}",\n', "", 1)}, "not a member"))
    failed = 0
    for label, planted, expected in cases:
        if expected and planted == texts:
            print(f"selftest: {label}: the plant did not apply", file=sys.stderr)
            failed = 1
        got = fault(planted)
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
    if arguments:
        print("usage: check_signer_label.py [--selftest]", file=sys.stderr)
        return 2
    problem = fault(read())
    if problem:
        print(problem, file=sys.stderr)
        return 1
    print(f"{CRATE}: labelled not constant time in its documentation, at its hazmat re-export and in the README")
    return 0


if __name__ == "__main__":
    sys.exit(main())
