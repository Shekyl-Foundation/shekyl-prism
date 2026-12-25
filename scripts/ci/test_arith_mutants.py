#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause

"""Exercise the arithmetic generator and runner without a Rust installation."""

import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
import arith_mutants as arith


# Whole replacement expressions, including the unchanged arguments.
CASES = {
    "a.add(b)": {"add-sub": ["a.sub(b)"]},
    "a.sub(b)": {"add-sub": ["a.add(b)"]},
    "a.mul(b)": {"mul-add": ["a.add(b)"], "low-checked": ["a.mul_low(b)"]},
    "a.mul_low(b)": {"low-checked": ["a.mul(b)"]},
    "ring.add(a, b)": {"ring-add-sub": ["ring.sub(a, b)"]},
    "ring.sub(a, &b)": {"ring-add-sub": ["ring.add(a, &b)"], "ring-sub-swap": ["ring.sub(&b, a)"]},
    "self.mul(&x, &y)": {"ring-mul-add": ["self.add(&x, &y)"]},
    "u[i].mul_word(&m[0])": {"word-mul-add": ["u[i].add(&(&m[0]).resize())"]},
    "g.a.bit_length()": {"length-count": ["g.a.bit_length().add(&prism_int::SecretInt::one())",
                                          "g.a.bit_length().sub(&prism_int::SecretInt::one())",
                                          "(g.a.bit_length() + 1)", "(g.a.bit_length() - 1)"]},
    "x.magnitude_bit(bit)": {"index-count": ["x.magnitude_bit((bit) + 1)", "x.magnitude_bit((bit) - 1)"]},
    "t.truncate::<W>()": {"truncate-resize": ["t.resize::<W>()"]},
    "v.each_ref().map(Scalar::resize)": {"resize-truncate": ["v.each_ref().map(Scalar::truncate)"]},
    "v.each_ref().map(Scalar::truncate)": {"truncate-resize": ["v.each_ref().map(Scalar::resize)"]},
    "f(a, Scalar::resize, b)": {"resize-truncate": ["f(a, Scalar::truncate, b)"]},
    "v.map(Scalar::bit_length)": {"length-count": [
        "v.map(|value| value.bit_length().add(&prism_int::SecretInt::one()))",
        "v.map(|value| value.bit_length().sub(&prism_int::SecretInt::one()))"]},
    "one.shl(1).ok()?.rem_euclid(q)": {"drop-rem": ["one.shl(1).ok()?.clone()"],
                                       "shift-dir": ["one.shr(1).rem_euclid(q)"],
                                       "shift-count": ["one.shl((1) + 1).ok()?.rem_euclid(q)",
                                                       "one.shl((1) - 1).ok()?.rem_euclid(q)"]},
    "x.rem_euclid(q).ok()?": {"drop-rem": ["x.clone()"]},
    "Scalar::swap(&mut g.a, &mut g.c, &bit);": {"drop-swap": [""]},
    "a.is_zero()": {},
    "core::mem::swap(&mut a, &mut b);": {},
    "let c = Scalar::swap(a, b, &bit)": {},
    "a.neg()": {"drop-neg": ["a"]},
    "v[i].neg()": {"drop-neg": ["v[i].clone()"]},
    "a.shl(n).ok()?": {"shift-dir": ["a.shr(n)"],
                       "shift-count": ["a.shl((n) + 1).ok()?", "a.shl((n) - 1).ok()?"]},
    "a.abs()": {"drop-neg": ["a"]},
    "a.and(&b)": {"and-or": ["a.or(&b)"],
                  "drop-conjunct": ["a.not().not()", "(&b).not().not()"]},
    "a.or(b)": {"and-or": ["a.and(b)"]},
    "a.not()": {"drop-not": ["a"]},
    "v[i].ct_lt(&b)": {"cmp-swap": ["(&b).ct_lt(&(v[i]))"],
                       "cmp-boundary": ["(&b).ct_lt(&(v[i])).not()"],
                       "cmp-negate": ["v[i].ct_lt(&b).not()"]},
    "a.get()?.ct_lt(&b)": {"cmp-swap": ["(&b).ct_lt(&(a.get()?))"],
                           "cmp-boundary": ["(&b).ct_lt(&(a.get()?)).not()"],
                           "cmp-negate": ["a.get()?.ct_lt(&b).not()"]},
    "a.ct_eq(b)": {"cmp-negate": ["a.ct_eq(b).not()"]},
    "a.shl(n)": {"shift-dir": ["a.shr(n)"], "shift-count": ["a.shl((n) + 1)", "a.shl((n) - 1)"]},
    "a.shr(n)": {"shift-dir": ["a.shl(n)"], "shift-count": ["a.shr((n) + 1)", "a.shr((n) - 1)"]},
    "a.shl_secret(n)": {"shift-dir": ["a.shr_secret(n)"]},
    "a.shr_secret(n)": {"shift-dir": ["a.shl_secret(n)"]},
    "x.resize::<M>()": {"resize-truncate": ["x.truncate::<M>()"]},
    "x.resize()": {"resize-truncate": ["x.truncate()"]},
    "v[i].mark_if(c);": {"drop-mark": [""]},
    "if !a.is_odd() {}": {"pred-negate": ["if !!(a.is_odd()) {}"]},
    "if a.is_odd() {}": {"pred-negate": ["if !(a.is_odd()) {}"]},
    "a.is_odd()": {"pred-negate": ["a.is_odd().not()"]},
    "a.is_negative()": {"pred-negate": ["a.is_negative().not()"]},
    "a.low_bits_zero(n)": {"pred-negate": ["a.low_bits_zero(n).not()"],
                           "shift-count": ["a.low_bits_zero((n) + 1)", "a.low_bits_zero((n) - 1)"]},
    "T::select(f(x,y), b, c)": {"select-swap": ["T::select(b, f(x,y), c)"]},
}

# The public integers of signer stage 3: fallible methods return `Result`,
# predicates `bool`, and a product has one form.
PUBLIC_CASES = {
    "a.mul(b)?": {"mul-add": ["a.add(b)?"]},
    "a.shl(n)?": {"shift-dir": ["a.shr(n)"], "shift-count": ["a.shl((n) + 1)?", "a.shl((n) - 1)?"]},
    "a.shr(n)": {"shift-dir": ["a.shl(n)?"], "shift-count": ["a.shr((n) + 1)", "a.shr((n) - 1)"]},
    "a.neg()": {"drop-neg": ["a.clone()"]},
    "let odd = a.is_odd();": {"pred-negate": ["let odd = (!(a.is_odd()));"]},
    "if a.is_odd() {}": {"pred-negate": ["if !(a.is_odd()) {}"]},
    "a.mul_mod(&b, m)?": {"modmul-add": ["a.add(&b)?.rem_euclid(m)?"]},
    "a.pow_mod(&e, m)?": {"exponent-count": ["a.pow_mod(&(&e).add(&prism_int::Int::one())?, m)?",
                                             "a.pow_mod(&(&e).sub(&prism_int::Int::one())?, m)?"]},
    "a.rem_euclid(m)?": {"drop-rem": ["a.clone()"]},
    "a.div_exact(d)?": {"drop-div": ["a.clone()"]},
    "a.div_exact(d).map_err(|_| E)": {"drop-div": ["Ok(a.clone())"]},
    "a.low_bits(3)?": {"shift-count": ["a.low_bits((3) + 1)?", "a.low_bits((3) - 1)?"]},
    "a.bit_length()": {"length-count": ["(a.bit_length() + 1)", "(a.bit_length() - 1)"]},
    "if a.is_zero() {}": {"pred-negate": ["if !(a.is_zero()) {}"]},
    "x.rem_euclid(m)?.is_zero()": {"drop-rem": ["x.clone().is_zero()"],
                                   "pred-negate": ["(!(x.rem_euclid(m)?.is_zero()))"]},
}
PUBLIC_FILE = f"{arith.PUBLIC}/src/fixture.rs"

# The names the generator gave before the call forms of ledger O51, on a
# text that sets the new forms beside the old: the same names, with the
# same occurrence numbers, in the same order.
STABLE = "fn f() { a.mul(b); ring.mul(a, b); a.mul(b); a.mul(b).bit_length(); x.resize(); v.map(Scalar::resize); x.resize(); }"
STABLE_NAMES = [
    "fixture.rs: mul-add f: a . mul ( b )",
    "fixture.rs: mul-add f: a . mul ( b ) (occurrence 2)",
    "fixture.rs: mul-add f: a . mul ( b ) (occurrence 3)",
    "fixture.rs: resize-truncate f: x . resize ( )",
    "fixture.rs: resize-truncate f: x . resize ( ) (occurrence 2)",
]
NEW_RULES = ("ring-add-sub", "ring-mul-add", "ring-sub-swap", "low-checked", "word-mul-add", "length-count",
             "index-count", "truncate-resize", "modmul-add", "exponent-count", "drop-rem", "drop-div", "drop-swap")

NON_SITES = '''
use crate::width::resize;
use prism_int::{SecretInt as Scalar, SecretInt::truncate};
/// [`Scalar::resize`] and [`Scalar::bit_length`]
pub(crate) fn resize(x: u8) {}
fn truncate(x: u8) {}
fn bit_length(x: u8) {}
fn plain() { width::resize(&x); Scalar::resize::<4>(&x); other.add(a, b); pool.ring.mul(a, b); ring.add(a, b, c);
             let f = scalar::resize; path::Scalar::resize::<W>; v.map(Scalar::resize::<4>); }
// x.neg()
/// a.and(b)
/*! x.add(y) */
/* outer /* inner */ .sub(b) */
const A: &str = "x.ct_lt(b)";
const B: &[u8] = br##"x.resize() " a.mul(b)"##;
#[cfg(test)]
mod nested { fn f() { x.sub(y); } }
#[cfg(test)]
pub(crate) fn test_only() { a.shl(n); }
'''

FAKE_CARGO = '''#!/usr/bin/env python3
from pathlib import Path
import sys, time
if "--locked" not in sys.argv[1:]:
    sys.exit("expected cargo test --locked")
s = Path("prism-ideal/src/admission.rs").read_text()
if "--no-run" in sys.argv:
    sys.exit("x.sub(y)" in s or "baseline-build-error" in s)
# Include a known baseline duration so process startup jitter under load
# cannot turn an otherwise fast caught mutant into a timeout.
if "x.add(y).mul(y); x.add(y).shl(n);" in s:
    time.sleep(0.35)
if "bad-noop" in s and ".skip(0)" in s:
    sys.exit(1)
if "bad-positive" in s and ".skip(1)" in s:
    sys.exit(0)
if "x.add(y)" not in s:
    sys.exit(1)
if "x.add(y).add(y)" in s or ".skip(1)" in s or "baseline-test-error" in s:
    sys.exit(1)
if "x.add(y).shr(n)" in s:
    time.sleep(10)
'''


class ArithmeticMutations(unittest.TestCase):
    def test_exact_mutants_and_single_span(self):
        prefix = NON_SITES + "\nfn check() { "
        suffix = " }"
        for original, expected in CASES.items():
            with self.subTest(original=original):
                source = prefix + original + suffix
                sites = list(arith.inventory("fixture.rs", source))
                self.assertEqual(sites, list(arith.inventory("fixture.rs", source)))
                actual = {}
                for site in sites:
                    changed = site.apply(source)
                    actual.setdefault(site.rule, []).append(changed[len(prefix):-len(suffix)])
                    restored = changed[:site.start] + source[site.start:site.end] + changed[site.start+len(site.replacement):]
                    self.assertNotEqual(changed, source)
                    self.assertEqual(restored, source)
                self.assertEqual(actual, expected)

    def test_public_integer_mutants(self):
        prefix, suffix = "fn check() { ", " }"
        for original, expected in PUBLIC_CASES.items():
            with self.subTest(original=original):
                source = prefix + original + suffix
                actual = {}
                for site in arith.inventory(PUBLIC_FILE, source):
                    changed = site.apply(source)
                    actual.setdefault(site.rule, []).append(changed[len(prefix):-len(suffix)])
                self.assertEqual(actual, expected)

    def test_names_before_the_new_call_forms_are_kept(self):
        sites = list(arith.inventory("fixture.rs", STABLE))
        self.assertEqual([m.name for m in sites if m.rule not in NEW_RULES and "Scalar ::" not in m.site],
                         STABLE_NAMES)
        self.assertEqual(len({m.name for m in sites}), len(sites))
        # The new forms are there, beside them.
        self.assertEqual(sorted({m.rule for m in sites if m.rule in NEW_RULES}),
                         ["length-count", "low-checked", "ring-mul-add"])
        self.assertEqual([m.name for m in sites if "Scalar ::" in m.site],
                         ["fixture.rs: resize-truncate f: Scalar :: resize"])

    def test_every_two_operand_call_in_scope_is_on_a_named_modulus(self):
        # A two-operand add, sub or mul on another receiver is not a site.
        # None exists in the scoped files; one that appears is listed here.
        others = []
        for file in arith.FILES:
            tree = arith.Syntax((arith.ROOT/file).read_text())
            for i in tree.production():
                if i and arith.ring_call(tree, i) is False:
                    others.append(f"{file}: {' '.join(tree.words[tree.receiver(i-2):i+1])}")
        self.assertEqual(others, [])

    def test_non_sites_and_stable_names(self):
        self.assertEqual(list(arith.inventory("fixture.rs", NON_SITES)), [])
        self.assertEqual(list(arith.inventory(PUBLIC_FILE, NON_SITES)), [])
        source = "fn f() { a.mul(b); a.mul(b); }"
        names = lambda s: [m.name for m in arith.inventory("fixture.rs", s)]
        self.assertEqual(names(source), names("\n" + source.replace("a.mul", "a /* gap */ . mul")))
        # Two calls, each under the two rules a secret product has.
        self.assertEqual(len(set(names(source))), 4)

    def test_complete_runner_and_failed_baselines(self):
        def snapshot(root):
            return {p.relative_to(root): hashlib.sha256(p.read_bytes()).digest()
                    for p in root.rglob("*") if p.is_file()}

        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            root = base/"repo"
            for file in arith.FILES:
                path = root/file
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_text("")
            original = "fn verdict() { rest.into_iter(); x.add(y).mul(y); x.add(y).shl(n); }"
            admission = root/arith.FILES[0]
            cargo = base/"cargo"
            cargo.write_text(FAKE_CARGO)
            cargo.chmod(0o755)
            for case in ("ok", "baseline-build-error", "baseline-test-error", "bad-noop", "bad-positive"):
                admission.write_text(original + f" // {case}")
                before = snapshot(root)
                out = base/case
                result = subprocess.run(
                    [sys.executable, "-B", arith.__file__, "--root", root, "--out", out],
                    env={**os.environ, "PATH": str(base)+os.pathsep+os.environ["PATH"]},
                    capture_output=True, text=True,
                )
                self.assertEqual(before, snapshot(root))
                if case == "ok":
                    self.assertEqual(result.returncode, 0, result.stderr)
                    for name in arith.OUTCOMES:
                        self.assertTrue((out/f"{name}.txt").read_text().strip(), name)
                    self.assertIn("control .skip(1): caught", result.stdout)
                    self.assertIn("control .skip(0): missed", result.stdout)
                else:
                    self.assertNotEqual(result.returncode, 0)
                    expected = "baseline" if case.startswith("baseline") else "incorrect control outcome"
                    self.assertIn(expected, result.stderr)
                    self.assertFalse((out/"caught.txt").exists())


if __name__ == "__main__":
    unittest.main()
