#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Mutation-test Rust arithmetic calls in a private copy of the workspace."""

import argparse
from collections import Counter
from dataclasses import dataclass
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time


# Every source file whose arithmetic is method calls, by crate. The ideal
# layer's first: shard zero's controls are in its first file. A file's
# mutants are run against its own crate's tests.
SOURCES = {
    "prism-ideal": ("admission", "geometry", "intersection", "modulus", "reduce"),
    # Signer stage 3 (docs/SIGNER_SPEC.md 3.10): all of the crate's arithmetic.
    "prism-norm-equation": ("candidate", "cornacchia", "equation", "equivalent", "lattice", "prime", "sample",
                            "square_root", "uniform", "width"),
}
FILES = tuple(f"{crate}/src/{name}.rs" for crate, names in SOURCES.items() for name in names)
ROOT = Path(__file__).resolve().parents[2]
TEST = ("cargo", "test", "--release", "--locked", "-p")


def crate_of(file):
    return file.split("/", 1)[0]
OUTCOMES = ("caught", "missed", "unviable", "timeout")
TIMEOUT_MULTIPLE = 4

# Comments nest in Rust. Raw strings end at a quote with the opening
# delimiter's hash count. Consume both before interpreting punctuation.
TOKEN = re.compile(r"""\s+|//[^\n]*|/\*|(?:br|cr|r)(\#*)"|(?:b|c)?"(?:\\.|[^"\\])*"|
    b?'(?:\\(?:x[\da-fA-F]{2}|u\{[^}]+\}|.)|[^'\\\n])'|(?:r\#)?\w+|::|\.\.=|\.\.|.""",
                   re.S | re.X)
COMMENT = re.compile(r"/\*|\*/")


def lex(source):
    words, offsets = [], []
    at = 0
    while at < len(source):
        match = TOKEN.match(source, at)
        word = match[0]
        start, at = at, match.end()
        if word.isspace() or word.startswith("//"):
            continue
        if word == "/*":
            depth = 1
            for mark in COMMENT.finditer(source, at):
                depth += 1 if mark[0] == "/*" else -1
                if not depth:
                    at = mark.end()
                    break
            else:
                raise ValueError("unterminated block comment")
            continue
        if match[1] is not None:
            end = '"' + match[1]
            close = source.find(end, at)
            if close < 0:
                raise ValueError("unterminated raw string")
            at = close + len(end)
            word = source[start:at]
        words.append(word)
        offsets.append((start, at))
    return words, offsets


class Syntax:
    """Postfix expression boundaries and argument lists in the scoped Rust files."""

    def __init__(self, source):
        self.source = source
        self.words, self.offsets = lex(source)
        self.pairs = {}
        stack = []
        closing = {")": "(", "}": "{", "]": "["}
        for i, word in enumerate(self.words):
            if word in closing.values():
                stack.append(i)
            elif word in closing:
                if not stack:
                    raise ValueError("unexpected closing delimiter")
                j = stack.pop()
                if self.words[j] != closing[word]:
                    raise ValueError("unbalanced delimiters")
                self.pairs[i] = j
                self.pairs[j] = i
        if stack:
            raise ValueError("unclosed delimiter")

    def text(self, lo, hi):
        return self.source[self.offsets[lo][0]:self.offsets[hi][1]]

    def receiver(self, end):
        """Read a primary and its field, index, path and call suffixes backwards."""
        w = self.words
        i = end
        if w[i] == "?":
            return self.receiver(i-1)
        if w[i] in (")", "]"):
            i = self.pairs[i]
            if i and (w[i-1].isidentifier() or w[i-1] in (")", "]", ">")):
                return self.receiver(i-1)
        elif w[i] == ">":
            level = 1
            while level and i:
                i -= 1
                level += (w[i] == ">") - (w[i] == "<")
            if level:
                raise ValueError("unmatched generic argument")
        if i >= 2 and w[i-1] in (".", "::"):
            return self.receiver(i-2)
        return i

    def args(self, opening):
        result = []
        start = i = opening + 1
        end = self.pairs[opening]
        while i < end:
            if self.words[i] in ("[", "{", "("):
                i = self.pairs[i]
            elif self.words[i] == ",":
                result.append((start, i-1))
                start = i+1
            i += 1
        if start < end:
            result.append((start, end-1))
        return result

    def production(self):
        """Skip entire test items, including inline test modules and methods."""
        i = 0
        w = self.words
        while i < len(w):
            if w[i:i+7] == ["#", "[", "cfg", "(", "test", ")", "]"]:
                i += 7
                while i < len(w) and w[i] not in (";", "{"):
                    i = self.pairs.get(i, i) + 1
                if i == len(w):
                    raise ValueError("unterminated test item")
                i = self.pairs.get(i, i) + 1
                continue
            yield i
            i += 1


@dataclass(frozen=True)
class Mutation:
    file: str
    rule: str
    site: str
    start: int
    end: int
    replacement: str

    @property
    def name(self):
        return f"{self.file}: {self.rule} {self.site}"

    def apply(self, source):
        return source[:self.start] + self.replacement + source[self.end:]


OPPOSITE = {"add": "sub", "sub": "add", "mul": "add", "and": "or", "or": "and",
            "shl": "shr", "shr": "shl", "shl_secret": "shr_secret", "shr_secret": "shl_secret",
            "resize": "truncate", "truncate": "resize"}
RULE = {"add": "add-sub", "sub": "add-sub", "mul": "mul-add", "and": "and-or", "or": "and-or",
        "resize": "resize-truncate", "truncate": "truncate-resize",
        **dict.fromkeys(("shl", "shr", "shl_secret", "shr_secret"), "shift-dir")}
# The methods a site is read from, by the number of arguments of the call.
# `add`, `sub` and `mul` with two operands are the challenge ring's
# (`Modulus`): the receiver names the modulus, the operands are residues.
NO_ARGUMENT = ("abs", "neg", "resize", "truncate", "not", "is_odd", "is_negative", "bit_length", "is_zero")
TWO_ARGUMENTS = ("mul_mod", "pow_mod")
RING = ("add", "sub", "mul")
# A two-operand `add`, `sub` or `mul` is a site only on these receivers:
# the name every scoped file gives a `Modulus`, and `self` inside its own
# methods. Another receiver is not a site, and the self-test lists it.
RING_RECEIVERS = ("ring", "self")
OTHER = ("select", "neg", "abs", "not", "ct_lt", "ct_eq", "is_odd", "is_negative", "low_bits_zero", "mark_if",
         "mul_low", "mul_word", "bit_length", "magnitude_bit", "mul_mod", "pow_mod", "rem_euclid", "div_exact",
         "low_bits", "swap", "is_zero")
# A method named as a function item, `Scalar::resize` in `.map(Scalar::resize)`.
ITEMS = ("resize", "truncate", "bit_length")
# The crate whose integers are the public type: its fallible methods
# return `Result`, its predicates `bool`. Everywhere else a scoped file's
# arithmetic is on the secret type.
PUBLIC = "prism-norm-equation"


def ring_call(tree, i):
    """A two-operand `add`, `sub` or `mul` on a named modulus, or `None`; else the reason it is not one."""
    w = tree.words
    if w[i] not in RING or w[i-1] != "." or w[i+1:i+2] != ["("] or len(tree.args(i+1)) != 2:
        return None
    return w[i-2] in RING_RECEIVERS and tree.receiver(i-2) == i-2


def inventory(file, source):
    tree = Syntax(source)
    w = tree.words
    scope = ""
    seen = Counter()
    for i in tree.production():
        method = w[i]
        if method == "fn":
            scope = w[i+1]
        if i == 0 or (w[i-1] not in (".", "::") and method != "select"):
            continue
        if method not in OPPOSITE and method not in OTHER:
            continue
        if (method in ITEMS and w[i-1] == "::" and w[i+1:i+2] in ([")"], [","])
                and i >= 3 and w[i-2][:1].isupper() and w[i-3] in ("(", ",")):
            # A function item in argument position. A `use` line, a
            # definition, a path call and a longer path are none of these.
            site = f"{scope}: " + " ".join(w[i-2:i+1])
            seen[site] += 1
            if seen[site] > 1:
                site += f" (occurrence {seen[site]})"
            lo, hi = tree.offsets[i-2][0], tree.offsets[i][1]
            if method == "bit_length":
                for op, sign in (("add", "+"), ("sub", "-")):
                    closure = f"|value| value.bit_length().{op}(&prism_int::SecretInt::one())"
                    yield Mutation(file, "length-count", f"{site} {sign}1", lo, hi, closure)
            else:
                yield Mutation(file, RULE[method], site, tree.offsets[i][0], hi, OPPOSITE[method])
            continue
        opening = i+1
        if w[opening:opening+2] == ["::", "<"]:
            depth = 1
            opening += 2
            while depth and opening < len(w):
                depth += (w[opening] == "<") - (w[opening] == ">")
                opening += 1
        if w[opening:opening+1] != ["("] or w[i-1] == "fn":
            continue
        end = tree.pairs[opening]
        args = tree.args(opening)
        if method == "select":
            if len(args) != 3:
                continue
            start = tree.receiver(i)
        elif method == "swap":
            # The secret type's conditional exchange, a statement:
            # `Scalar::swap(a, b, &bit);`. `core::mem::swap` has two
            # arguments and is not one.
            if w[i-1] != "::" or len(args) != 3 or w[end+1:end+2] != [";"]:
                continue
            start = tree.receiver(i)
        else:
            if w[i-1] != ".":
                continue
            ring = ring_call(tree, i)
            if method == "is_zero" and crate_of(file) != PUBLIC:
                continue
            arity = 0 if method in NO_ARGUMENT else 2 if method in TWO_ARGUMENTS or ring else 1
            if len(args) != arity:
                continue
            start = tree.receiver(i-2)
        public = crate_of(file) == PUBLIC
        site = f"{scope}: " + " ".join(w[start:end+1])
        seen[site] += 1
        if seen[site] > 1:
            site += f" (occurrence {seen[site]})"

        def change(rule, lo, hi, replacement, variant=""):
            return Mutation(file, rule, site + variant, tree.offsets[lo][0],
                            tree.offsets[hi][1], replacement)

        if method not in ("select", "swap") and ring:
            # The challenge ring: the same names as the integers', with
            # two operands. Its mutants are its own rules.
            if method == "mul":
                yield change("ring-mul-add", i, i, "add")
            else:
                yield change("ring-add-sub", i, i, OPPOSITE[method])
            if method == "sub":
                a, b = args
                between = source[tree.offsets[a[1]][1]:tree.offsets[b[0]][0]]
                yield change("ring-sub-swap", a[0], b[1], tree.text(*b) + between + tree.text(*a))
            continue
        if method == "shl" and w[end+1:end+6] == [".", "ok", "(", ")", "?"]:
            # Public Int::shl returns Result, Int::shr is infallible.
            # Keep the value type seen by the enclosing expression.
            yield change("shift-dir", i, end+5, "shr" + tree.text(opening, end))
        elif public and method == "shl" and w[end+1:end+2] == ["?"]:
            yield change("shift-dir", i, end+1, "shr" + tree.text(opening, end))
        elif public and method == "shr":
            yield change("shift-dir", i, end, "shl" + tree.text(opening, end) + "?")
        elif method in OPPOSITE:
            yield change(RULE[method], i, i, OPPOSITE[method])
        if method in ("neg", "abs", "not"):
            # Indexing borrows an array element. Preserve ownership of the
            # result where removing the arithmetic would move that element.
            # The public integer is not Copy and is often held by reference.
            owned = method in ("neg", "abs") and (public or w[i-2] == "]")
            yield change("drop-not" if method == "not" else "drop-neg", i-1, end, ".clone()" if owned else "")
        if method == "mul" and not public:
            # The secret type's two products: checked, and the low half.
            yield change("low-checked", i, i, "mul_low")
        if method == "mul_low":
            yield change("low-checked", i, i, "mul")
        if method == "mul_word":
            yield change("word-mul-add", i, end, f"add(&({tree.text(*args[0])}).resize())")
        if method == "bit_length":
            whole = tree.text(start, end)
            if public:
                forms = ((" +1", f"({whole} + 1)"), (" -1", f"({whole} - 1)"))
            else:
                # The ideal layer takes the length of public and of secret
                # integers, and the type is not in the text: both forms at
                # every site, and the one of the other type does not build.
                one = "(&prism_int::SecretInt::one())"
                forms = ((" +1", f"{whole}.add{one}"), (" -1", f"{whole}.sub{one}"),
                         (" +1 public", f"({whole} + 1)"), (" -1 public", f"({whole} - 1)"))
            for variant, replacement in forms:
                yield change("length-count", start, end, replacement, variant)
        if method == "magnitude_bit":
            for op in ("+", "-"):
                yield change("index-count", *args[0], f"({tree.text(*args[0])}) {op} 1", f" {op}1")
        if method == "mul_mod":
            a, modulus = args
            yield change("modmul-add", i, end, f"add({tree.text(*a)})?.rem_euclid({tree.text(*modulus)})")
        if method == "pow_mod":
            for op, sign in (("add", "+"), ("sub", "-")):
                moved = f"&({tree.text(*args[0])}).{op}(&prism_int::Int::one())?"
                yield change("exponent-count", *args[0], moved, f" {sign}1")
        if method in ("rem_euclid", "div_exact"):
            # The reduction, or the division, is not made. The result is
            # the receiver, owned: the call's `Result` goes with it, with
            # the `?`, `.ok()?` or `.map_err(..)?` that unwrapped it.
            last = end
            if w[end+1:end+2] == ["?"]:
                last = end+1
            elif w[end+1:end+2] == ["."] and w[end+2:end+3] in (["ok"], ["map_err"]) and w[end+3:end+4] == ["("]:
                closing = tree.pairs[end+3]
                if w[closing+1:closing+2] == ["?"]:
                    last = closing+1
                elif w[end+2] == "map_err":
                    # The mapped `Result` is the value of the expression.
                    name = "drop-rem" if method == "rem_euclid" else "drop-div"
                    yield change(name, start, closing, f"Ok({tree.text(start, i-2)}.clone())")
                    continue
            yield change("drop-rem" if method == "rem_euclid" else "drop-div", i-1, last, ".clone()")
        if method == "and":
            # SecretBit is not Copy or Clone. Two complements preserve the
            # bit and its mark and produce an owned result from either operand.
            yield change("drop-conjunct", i-1, end, ".not().not()", " keep left")
            yield change("drop-conjunct", start, end, f"({tree.text(*args[0])}).not().not()", " keep right")
        if method == "ct_lt":
            swapped = f"({tree.text(*args[0])}).ct_lt(&({tree.text(start, i-2)}))"
            yield change("cmp-swap", start, end, swapped)
            yield change("cmp-boundary", start, end, swapped + ".not()")
        if method == "swap":
            yield change("drop-swap", start, end+1, "")
            continue
        if method in ("ct_eq", "ct_lt", "is_odd", "is_negative", "low_bits_zero", "is_zero"):
            rule = "cmp-negate" if method.startswith("ct_") else "pred-negate"
            if w[start-1] in ("if", "!") and w[end+1:end+2] != ["."]:
                # In an if condition or under !, the returned predicate is
                # a public bool. Its complement uses the Rust operator.
                yield change(rule, start, end, f"!({tree.text(start, end)})")
            elif public:
                yield change(rule, start, end, f"(!({tree.text(start, end)}))")
            else:
                yield change(rule, end, end, ").not()")
        if method in ("shl", "shr", "low_bits_zero", "low_bits"):
            for op in ("+", "-"):
                yield change("shift-count", *args[0], f"({tree.text(*args[0])}) {op} 1", f" {op}1")
        if method == "mark_if" and w[end+1:end+2] == [";"]:
            yield change("drop-mark", start, end+1, "")
        if method == "select":
            a, b, _ = args
            between = source[tree.offsets[a[1]][1]:tree.offsets[b[0]][0]]
            yield change("select-swap", a[0], b[1], tree.text(*b) + between + tree.text(*a))


def invoke(command, tree, timeout=None):
    # Cargo starts test executables as children. Stop the whole process
    # group before restoring the source or starting the next mutant.
    env = dict(os.environ, CARGO_TARGET_DIR=str(tree / "target"))
    with tempfile.TemporaryFile() as log:
        with subprocess.Popen(command, cwd=tree, env=env, stdout=log, stderr=subprocess.STDOUT,
                              start_new_session=True) as child:
            try:
                code = child.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait()
                return None, "timed out"
        log.seek(max(0, log.tell()-4096))
        return code, log.read().decode(errors="replace")


def trial(tree, command, timeout):
    code, msg = invoke([*command, "--no-run"], tree)
    if code:
        return "unviable", msg
    code, msg = invoke(command, tree, timeout)
    if code is None:
        return "timeout", msg
    return ("caught" if code else "missed"), msg


def run(root, out, shard, of, command=TEST, files=FILES):
    """`command` is completed by the crate of the file a mutant is in."""
    started = time.monotonic()
    if not 0 <= shard < of or out.resolve().is_relative_to(root.resolve()):
        raise ValueError("invalid shard or output directory inside the checkout")
    # Reserve a fresh directory: a second or interrupted run must never
    # pick up outcome lists from an earlier one.
    out.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(dir=out.resolve().parent) as tmp:
        tree = Path(tmp) / "tree"
        shutil.copytree(root, tree, ignore=shutil.ignore_patterns(".git", "target", "__pycache__"))
        sources = {file: (tree/file).read_bytes().decode() for file in files}
        all_sites = [m for file, source in sources.items() for m in inventory(file, source)]
        sites = all_sites[shard::of]
        if not sites or len({m.name for m in all_sites}) != len(all_sites):
            raise ValueError("empty shard or duplicate mutant name")
        (out/"mutants.json").write_text(json.dumps([{"file": m.file, "name": m.name} for m in sites]))
        # One baseline for each crate this shard has a mutant in, and the
        # first file's for the controls of shard zero.
        crates = {crate_of(site.file) for site in sites} | ({crate_of(files[0])} if shard == 0 else set())
        timeouts = {}
        for crate in sorted(crates):
            code, log = invoke([*command, crate, "--no-run"], tree)
            if code:
                raise ValueError("baseline build failed: " + log)
            before = time.monotonic()
            code, log = invoke([*command, crate], tree, timeout=600)
            if code != 0:
                raise ValueError("baseline tests failed: " + log)
            timeouts[crate] = (time.monotonic()-before) * TIMEOUT_MULTIPLE

        def exercise(site):
            path = tree/site.file
            original = sources[site.file]
            path.write_bytes(site.apply(original).encode())
            try:
                crate = crate_of(site.file)
                return trial(tree, [*command, crate], timeouts[crate])
            finally:
                path.write_bytes(original.encode())

        if shard == 0:
            # Omit just the second of the eleven checks folded by verdict.
            file = files[0]
            syntax = Syntax(sources[file])
            anchor = ["rest", ".", "into_iter", "(", ")"]
            matches = [i for i in syntax.production() if syntax.words[i:i+len(anchor)] == anchor]
            if len(matches) != 1:
                raise ValueError("admission verdict control anchor changed")
            pos = syntax.offsets[matches[0]+len(anchor)-1][1]
            controls = {}
            for suffix, expected in ((".skip(1)", "caught"), (".skip(0)", "missed")):
                control = Mutation(file, "control", suffix, pos, pos, suffix)
                outcome, log = exercise(control)
                print(f"control {suffix}: {outcome} (expected {expected})", flush=True)
                controls[suffix] = outcome
                if outcome != expected:
                    raise ValueError("incorrect control outcome: " + log)
            (out/"controls.json").write_text(json.dumps(controls))
        for name in OUTCOMES:
            (out/f"{name}.txt").touch()
        for site in sites:
            result, log = exercise(site)
            print(f"{result}: {site.name}", flush=True)
            if result == "unviable":
                print("\n".join(line for line in log.splitlines() if line.startswith("error")), flush=True)
            with (out/f"{result}.txt").open("a") as handle:
                print(site.name, file=handle)
        (out/"seconds.json").write_text(json.dumps(time.monotonic()-started))
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--shard", type=int, default=0)
    parser.add_argument("--of", type=int, default=1)
    args = parser.parse_args()
    if args.list:
        for file in FILES:
            for site in inventory(file, (args.root/file).read_text()):
                print(site.name)
        return 0
    if args.out is None:
        parser.error("--out outside the checkout is required")
    try:
        return run(args.root, args.out, args.shard, args.of)
    except (OSError, ValueError) as error:
        print(f"void arithmetic run: {error}", file=sys.stderr)
        return 4


if __name__ == "__main__":
    sys.exit(main())
