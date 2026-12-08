#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Admission, signing intersection and guarded reduction under Memcheck taint.

The subject is `prism-ideal/examples/ct_taint.rs`, built by Cargo with the
release profile. Generic code is compiled in the crate that uses it, so
this is the code generation a signer that links the library gets. The
bare `rustc` probe of `check_ct_shift.py` is a different build of the same
source and showed no branch where this one did (`docs/SIGNER_SPEC.md` 2.4,
ledger O49).

For each committed key the runner marks the key's norm, root and pair and
the challenge root undefined before the example reads them. Memcheck then
reports each conditional branch on a value derived from them. One place
must be reported: the admission exit, which is the statement of
`GuardedIdeal::admit` that declassifies the verdict and whatever that
statement calls. Memcheck still holds the verdict undefined after it, so
the example's own test of the returned value may be reported too; in the
builds seen so far the compiler merges it into the exit. A report
anywhere else fails the check.

Three controls run on a copy of the tree with one planted branch each:
on a key coordinate in `Modulus::encode`, on the challenge root in
`GuardedIdeal::intersection`, and on a basis coordinate in `Basis::step`.
Each must be reported at its planted line at every set.

`--tree PATH` checks another checkout with this script: the way to show
what the check reports on a tree that has a branch.
"""
import argparse
import math
import os
import re
import select
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ElementTree
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from stage2c_fixtures import SET_WIDTHS, encode_scalars
from stage2c_oracle import signer_parameters

EXAMPLE = "ct_taint"
EXAMPLE_SOURCE = Path("prism-ideal/examples/ct_taint.rs")
ADMISSION_SOURCE = Path("prism-ideal/src/admission.rs")
MODULUS_SOURCE = Path("prism-ideal/src/modulus.rs")
INTERSECTION_SOURCE = Path("prism-ideal/src/intersection.rs")
REDUCTION_SOURCE = Path("prism-ideal/src/reduce.rs")
KEYS = Path("prism-ideal/examples/stage2c/ideals")

# `prism-field`: CHALLENGE_BITS = e - 3.
CHALLENGE_SLACK_BITS = 3
# Fields of a key row: the norm, its root, u, v, the scalar, the challenge root.
KEY_FIELDS = 14
SCALAR_FIELD = 11
# What the example marks: every field but the public scalar.
SECRET_FIELDS = KEY_FIELDS - 1
MEMCHECK_FAILURE = 93
BRANCH_ON_UNDEFINED = "UninitCondition"
ANNOUNCE_SECONDS = 60
RUN_SECONDS = 600

PLANT_HELPER = """
#[inline(never)]
fn planted_branch_taken() {
    std::hint::black_box(0u8);
}
"""


def plant(secret_bit):
    return [
        f"        if matches!({secret_bit}.declassify(), Ok(true)) {{",
        "            planted_branch_taken();",
        "        }",
    ]


# name, file, the line after which the branch goes, the branch, and the
# signature of a function of that file one report must have been called from.
PLANTS = (
    ("key coordinate in encode", MODULUS_SOURCE,
     "    pub(crate) fn encode(&self, x: &Scalar<W>) -> Scalar<W> {",
     plant("x.is_odd()"),
     "    pub(crate) fn residue(&self, w: &Vector<W>, root: &Gaussian<W>) -> Gaussian<W> {"),
    ("challenge root in intersection", INTERSECTION_SOURCE,
     "    pub fn intersection(&self, scalar: &[u8], root: &Gaussian<W>) -> Option<Intersection<W>> {",
     plant("root[0].is_odd()"), None),
    ("basis coordinate in reduction", REDUCTION_SOURCE,
     "    pub(crate) fn step(&mut self) {",
     plant("self.u[0].is_odd()"), None),
)


class Site:
    """Lines of one source file, by its name as the debug information has it."""

    def __init__(self, path, first, last):
        self.file, self.first, self.last = Path(path).name, first, last

    def holds(self, frame):
        return frame[1] == self.file and self.first <= frame[2] <= self.last

    def __str__(self):
        return f"{self.file}:{self.first}-{self.last}"


def statement_from(tree, path, needle):
    """The lines from the one line holding `needle` to the end of its statement."""
    lines = (tree / path).read_text().splitlines()
    found = [index for index, line in enumerate(lines) if needle in line]
    if len(found) != 1:
        raise ValueError(f"{path}: {len(found)} lines hold {needle!r}, expected one")
    first = found[0]
    indent = len(lines[first]) - len(lines[first].lstrip())
    last = first
    # A continuation line is indented at least as far as the line that
    # starts it; the statement ends before the first line that is not, or
    # on a line that closes it at the starting indent.
    for index in range(first + 1, len(lines)):
        line = lines[index]
        depth = len(line) - len(line.lstrip())
        if not line.strip() or depth < indent:
            break
        last = index
        if depth == indent and line.rstrip().endswith(";"):
            break
    return Site(path, first + 1, last + 1)


def body_of(tree, path, signature):
    """The lines of the one function of `path` with this signature line."""
    lines = (tree / path).read_text().splitlines()
    found = [index for index, line in enumerate(lines) if line == signature]
    if len(found) != 1:
        raise ValueError(f"{path}: {len(found)} lines are {signature.strip()!r}, expected one")
    indent = len(signature) - len(signature.lstrip())
    closing = " " * indent + "}"
    last = next(index for index in range(found[0] + 1, len(lines)) if lines[index] == closing)
    return Site(path, found[0] + 1, last + 1)


def exit_sites(tree):
    admit = statement_from(tree, ADMISSION_SOURCE, ".declassify()")
    verdict = statement_from(tree, EXAMPLE_SOURCE, "let Some(key) = GuardedIdeal")
    return admit, verdict


def build(tree, target):
    env = dict(os.environ, CARGO_PROFILE_RELEASE_DEBUG="line-tables-only")
    target = (target if target is not None else tree / "target").resolve()
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "-p", "prism-ideal", "--example", EXAMPLE,
         "--target-dir", target],
        cwd=tree, env=env, check=True)
    binary = target / "release" / "examples" / EXAMPLE
    if not binary.is_file():
        raise ValueError(f"cargo did not write {binary}")
    return binary


def key_rows(name):
    rows = (ROOT / KEYS / f"{name}.txt").read_text().splitlines()
    if not rows:
        raise ValueError(f"{name}: no committed keys")
    return rows


def encode_key(name, width, row):
    values = [int(field, 16) for field in row.split()]
    if len(values) != KEY_FIELDS:
        raise ValueError(f"{name}: a key row has {KEY_FIELDS} fields, not {len(values)}")
    scalar = values.pop(SCALAR_FIELD)
    exponent, _, _ = signer_parameters(name)
    scalar_bytes = math.ceil((exponent - CHALLENGE_SLACK_BITS) / 8)
    secret = encode_scalars(values, width)
    return secret + scalar.to_bytes(scalar_bytes, "little"), len(secret)


def frames_of(error):
    stack = error.find("stack")
    frames = []
    for frame in stack.findall("frame") if stack is not None else []:
        line = frame.findtext("line")
        frames.append((frame.findtext("fn") or "", frame.findtext("file") or "",
                       int(line) if line else 0))
    return frames


def memcheck(binary, name, encoded, secret_bytes, tmp):
    """Run one key. The (kind, frames) of every Memcheck report."""
    fixture, report, resume = tmp / "key.bin", tmp / "memcheck.xml", tmp / "resume"
    fixture.write_bytes(encoded)
    report.unlink(missing_ok=True)
    prefix = f"--vgdb-prefix={tmp}/vgdb"
    cmd = ["valgrind", "--tool=memcheck", f"--error-exitcode={MEMCHECK_FAILURE}",
           "--error-limit=no", "--read-inline-info=yes", "--xml=yes", f"--xml-file={report}",
           "--vgdb-poll=1000", prefix, binary, name, fixture, resume]
    with subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as proc:
        try:
            if not select.select([proc.stdout], [], [], ANNOUNCE_SECONDS)[0]:
                raise ValueError(f"{name}: the example did not announce its secret bytes")
            announced = re.fullmatch(r"(0x[0-9a-f]+) (\d+)", proc.stdout.readline().strip())
            if not announced or int(announced[2]) != secret_bytes:
                raise ValueError(f"{name}: unexpected announcement, wanted {secret_bytes} bytes")
            monitor = ["vgdb", prefix, f"--pid={proc.pid}", "--cmd-time-out=10", "--max-invoke-ms=0"]
            marked = subprocess.run(
                [*monitor, "-c", f"make_memory undefined {announced[1]} {secret_bytes}",
                 "-c", f"get_vbits {announced[1]} {secret_bytes}"],
                capture_output=True, text=True, timeout=30)
            if marked.returncode:
                raise ValueError(f"{name}: vgdb failed: {marked.stderr}")
            if "".join(marked.stdout.split()).lower() != "ff" * secret_bytes:
                raise ValueError(f"{name}: Memcheck did not mark every secret byte")
            resume.touch(exist_ok=False)
            _, errors = proc.communicate(timeout=RUN_SECONDS)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.communicate()
            resume.unlink(missing_ok=True)
    if proc.returncode not in (0, MEMCHECK_FAILURE):
        raise ValueError(f"{name}: the example failed ({proc.returncode}): {errors}")
    found = [(error.findtext("kind"), frames_of(error))
             for error in ElementTree.parse(report).getroot().findall("error")]
    if bool(found) != (proc.returncode == MEMCHECK_FAILURE):
        raise ValueError(f"{name}: Memcheck's exit status and its report disagree")
    return found


def describe(kind, frames):
    return f"{kind}: " + " < ".join(f"{fn} ({file}:{line})" for fn, file, line in frames[:6])


def classify(reports, admit, verdict, planted=None):
    """Sort reports into the two exits, the planted line, and everything else."""
    sorted_reports = {"admit": [], "verdict": [], "planted": [], "other": []}
    for kind, frames in reports:
        if kind != BRANCH_ON_UNDEFINED or not frames:
            where = "other"
        elif planted and any(planted.holds(frame) for frame in frames):
            where = "planted"
        elif any(admit.holds(frame) for frame in frames):
            where = "admit"
        elif verdict.holds(frames[0]):
            where = "verdict"
        else:
            where = "other"
        sorted_reports[where].append((kind, frames))
    return sorted_reports


def require_exit(label, found):
    if not found["admit"]:
        raise ValueError(f"{label}: no report at the admission exit, so the inputs were not secret")


def check_tree(tree, target, tmp):
    """Every committed key at every set. The number of findings."""
    admit, verdict = exit_sites(tree)
    print(f"exits: admission {admit}, the example's test {verdict}", flush=True)
    binary = build(tree, target)
    findings = 0
    for name, width in SET_WIDTHS.items():
        rows = key_rows(name)
        seen = {}
        for index, row in enumerate(rows, 1):
            encoded, secret_bytes = encode_key(name, width, row)
            found = classify(memcheck(binary, name, encoded, secret_bytes, tmp), admit, verdict)
            require_exit(f"{name} key {index}", found)
            for report in found["other"]:
                seen.setdefault(describe(*report), set()).add(index)
        for text, keys in seen.items():
            print(f"FINDING {name} keys {sorted(keys)}: {text}", flush=True)
        findings += len(seen)
        print(f"{name}: {len(rows)} keys, {len(seen)} places outside the exits", flush=True)
    return findings


def planted_copy(tmp):
    """A copy of the tracked files of this tree, to plant in."""
    copy = tmp / "planted"
    files = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT, text=True).split("\0")
    for name in filter(None, files):
        # A submodule is listed as one entry and is a directory. Nothing
        # the example links is in one.
        if not (ROOT / name).is_file():
            continue
        destination = copy / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / name, destination)
    return copy


def check_plant(copy, target, tmp, plant_row):
    label, path, anchor, branch, caller = plant_row
    source = copy / path
    original = source.read_text()
    lines = original.splitlines()
    anchors = [index for index, line in enumerate(lines) if line == anchor]
    if len(anchors) != 1:
        raise ValueError(f"{path}: {len(anchors)} lines match the plant's anchor, expected one")
    at = anchors[0] + 1
    source.write_text("\n".join(lines[:at] + branch + lines[at:]) + "\n" + PLANT_HELPER)
    planted = Site(path, at + 1, at + len(branch))
    admit, verdict = exit_sites(copy)
    called_from = body_of(copy, path, caller) if caller else None
    try:
        binary = build(copy, target)
        for name, width in SET_WIDTHS.items():
            encoded, secret_bytes = encode_key(name, width, key_rows(name)[0])
            found = classify(memcheck(binary, name, encoded, secret_bytes, tmp),
                             admit, verdict, planted)
            require_exit(f"{label}, {name}", found)
            if found["other"]:
                raise ValueError(f"{label}, {name}: a report away from the planted line: "
                                 + describe(*found["other"][0]))
            if not found["planted"]:
                raise ValueError(f"{label}, {name}: the planted branch at {planted} was not reported")
            if called_from and not any(called_from.holds(frame)
                                       for _, frames in found["planted"] for frame in frames):
                raise ValueError(f"{label}, {name}: no report of the planted branch from {called_from}")
            print(f"control, {label}, {name}: reported at {planted}", flush=True)
    finally:
        source.write_text(original)


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--tree", type=Path, default=ROOT,
                        help="check this checkout, without the planted controls")
    args = parser.parse_args()
    tree = args.tree.resolve()
    with tempfile.TemporaryDirectory() as temp:
        tmp = Path(temp)
        if tree != ROOT:
            # A tree from before this check has no example: lend it ours.
            lent = not (tree / EXAMPLE_SOURCE).exists()
            if lent:
                shutil.copy2(ROOT / EXAMPLE_SOURCE, tree / EXAMPLE_SOURCE)
            try:
                findings = check_tree(tree, None, tmp)
            finally:
                if lent:
                    (tree / EXAMPLE_SOURCE).unlink()
        else:
            findings = check_tree(ROOT, None, tmp)
            copy = planted_copy(tmp)
            target = ROOT / "target" / "ct-taint-planted"
            for plant_row in PLANTS:
                check_plant(copy, target, tmp, plant_row)
    if findings:
        raise SystemExit(f"{findings} places branch on a secret outside the exits")
    print("no branch on a secret outside the two exits")


if __name__ == "__main__":
    main()
