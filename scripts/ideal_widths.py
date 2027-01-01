#!/usr/bin/env python3
# Copyright (c) 2025-2026, The Shekyl Foundation
#
# All rights reserved.
# BSD-3-Clause
"""Recompute SIGNER_SPEC §§2.2.4, 2.3, 2.4.1 and the rows of 3.7 from the integer parameters.

D1 checks the arithmetic consequences of W1–W4. D16 separates ordinary
full products on accepted inputs from intentionally modular inverse products.
"""
import re
from math import isqrt

from int_vectors import WIDTHS as INTEGER_VECTOR_WIDTHS
from stage2c_fixtures import SET_WIDTHS
from stage2c_oracle import ROOT, signer_parameters

WORD_BITS = 64
GUARD_FACTOR = 256
NORM_FACTOR = 4 * GUARD_FACTOR
# F8's box, and the largest modulus of an entry of the completion of two
# of its coefficients to determinant 1: √2 times a coefficient's (3.5.2).
BOX_RADIUS = 64
COMPLETION_ENTRY = 128


def ceil_root(n):
    return 1 + isqrt(n - 1)


def limbs(bits):
    return (bits + WORD_BITS - 1) // WORD_BITS


def widths(name):
    exponent, prime, fixed_norm = signer_parameters(name)
    norm_bits = (prime.bit_length() + 1) // 2 + 32
    norm_limit = 1 << norm_bits
    degree_bits = 2 * exponent - 5
    degree_limit = 1 << degree_bits
    signing_limit = norm_limit * degree_limit
    root_prime = ceil_root(prime)
    generic = 4 * signing_limit + prime // 2 + 1
    guarded = 2 * GUARD_FACTOR * root_prime * (degree_limit + 3)
    classes = [
        (signing_limit, generic),
        (norm_limit, 4 * norm_limit + prime // 2 + 1),
        (degree_limit, 4 * degree_limit + prime // 2 + 1),
        (fixed_norm + 1, 4 * fixed_norm + prime // (2 * fixed_norm) + 1),
        (signing_limit, guarded),
    ]
    gram = max(9 * diagonal for _, diagonal in classes)
    coordinate = max(4 * ceil_root(2 * norm * diagonal) for norm, diagonal in classes)
    largest_norm = max(norm for norm, _ in classes)
    constructor = max(max(8 * norm**2 + prime, 2 * norm * diagonal, diagonal**2)
                      for norm, diagonal in classes)
    narrow = limbs(max(gram, coordinate, largest_norm - 1).bit_length())
    bits = WORD_BITS * narrow
    radix = 1 << bits
    multiply_back = radix * largest_norm  # exclusive limit as printed in §2.3
    wide = limbs(max(constructor, multiply_back).bit_length())
    c = ceil_root(NORM_FACTOR * root_prime * norm_limit)
    guard = prime * (NORM_FACTOR * norm_limit)**2
    membership = 32 * ((prime + 1) // 2 + 1) * c**2 * norm_limit
    norm_form_bits = (2 * norm_limit - 1).bit_length()
    carried_bits = (signing_limit - 1).bit_length()
    intersection_bits = ((degree_limit - 1) * c).bit_length()
    # q is odd, so each centred coefficient is at most (q-1)/2.
    assert intersection_bits == c.bit_length() + degree_bits
    assert max(degree_limit, signing_limit, (degree_limit - 1) * c) < radix
    assert degree_limit <= radix // 4
    assert max(guard, membership, (degree_limit - 1) * radix) < radix**2
    # Exact integer comparison for the two tighter A4 and A8 bounds.
    a4 = NORM_FACTOR * ceil_root(prime + 1) * norm_limit**2
    a8 = ceil_root(4 * norm_limit**2 * (8 * norm_limit**2 + prime) *
                   NORM_FACTOR * norm_limit // isqrt(prime) + 1)
    assert a8 < a4 < guard
    assert wide == 2 * narrow
    admission = [narrow, wide, norm_bits, norm_form_bits, c.bit_length(),
                 guard.bit_length(), membership.bit_length(), wide * WORD_BITS]
    margins = [degree_bits, carried_bits, bits - carried_bits, intersection_bits,
               bits - intersection_bits]
    reduction = [generic.bit_length(), guarded.bit_length(), gram.bit_length(),
                 coordinate.bit_length(), carried_bits, (narrow, bits),
                 constructor.bit_length(), multiply_back.bit_length(), (wide, wide * WORD_BITS)]
    intersection = [degree_bits, carried_bits, intersection_bits, bits,
                    ((degree_limit - 1) * radix).bit_length(), wide * WORD_BITS]
    return admission, margins, reduction, intersection


def check_table(section, anchor, values, names):
    """Require the named table, column identities, complete row count and every cell."""
    start = section.index(anchor)
    header = section.rindex("\n| |", 0, start)
    lines = section[header:].strip().split("\n\n", 1)[0].splitlines()
    assert re.findall(r"p\d+", lines[0]) == names, lines[0]
    for line, row in zip(lines[2:], zip(*values, strict=True), strict=True):
        cells = line.split("|")[2:-1]
        for name, cell, expected in zip(names, cells, row, strict=True):
            actual = tuple(map(int, re.findall(r"\d+", cell.replace(",", ""))))
            want = expected if isinstance(expected, tuple) else (expected,)
            assert actual == want, (name, line.split("|")[1], actual, want)


def stage3_number_rows(name, general_limbs):
    """The rows of 3.7 that part 3b's functions rest on, by the row's first cell.

    F2 takes the modulus D of key generation and F4 and F5 a cofactor of M;
    F6's products are of two integers of at most b(n) bits. The other rows
    of the table belong to the parts that build F7 to F10.
    """
    exponent, prime, fixed_norm = signer_parameters(name)
    general = WORD_BITS * general_limbs
    modulus_bits = fixed_norm.bit_length()
    # 2W' + 1 = b(D), with W' the set's width in bits.
    assert modulus_bits % 2 == 1
    n_bits = isqrt(prime // 2).bit_length()
    m_bits = exponent + 2
    rows = {
        "`L`": prime.bit_length(),
        "F7: the modulus `D`": modulus_bits,
        "F2, F7: a product of two residues modulo `D`": 2 * modulus_bits,
        "F9: `n`, at most": n_bits,
        "F10: `M`": m_bits,
        "F6: a product in the closest-vector step": 2 * n_bits,
        "F4, F5: a product of two residues modulo a cofactor of `M`": 2 * m_bits,
        "The general width, `64·G`": general,
    }
    # F2's modulus is at most half the width (2.1.4), and so is a cofactor
    # of M for the root of −1 that F4 takes; every product fits.
    assert max(modulus_bits, m_bits) <= general // 2
    assert max(rows.values()) == general
    return rows


def stage3_ideal_rows(name, general_limbs):
    """The rows of 3.7 that F7 and F9 of part 3c rest on, and the crossings to Stage 2's width.

    F7 is given `D` or a challenge degree `q`; its root is lifted to below
    twice the modulus and passed to Stage 2 at the coordinate width. F9
    takes the terminal pair of an ideal of norm `T` and divides Hermitian
    numerators by `2T`. F8 takes the terminal pair of the ideal of norm `D`
    and forms Hermitian products of two combinations of it.
    """
    exponent, prime, fixed_norm = signer_parameters(name)
    general = WORD_BITS * general_limbs
    coordinate = WORD_BITS * SET_WIDTHS[name]
    length = prime.bit_length()
    degree_bits = 2 * exponent - 5
    norm_bits = (length + 1) // 2 + 32 + degree_bits
    hermitian_bits = norm_bits + (length + 1) // 2 + 4
    # F8 (3.7, "Where each comes from"). The terminal pair has
    # N4(U) ≤ N4(V) ≤ 2pT. A coefficient of the box has modulus at most
    # ⌈√(2·64²)⌉ = 91; an entry of the completion at most √2 times that,
    # 128 (3.5.2, step 3). A Hermitian product of Û = a·U + b·V and W = c·U + d·V is
    # at most (|a| + |b|)·(|c| + |d|)·N4(V) by Cauchy–Schwarz, and N4(Û)
    # is below it. A candidate norm is N4(Û)/(4T).
    box_modulus, completion_modulus = ceil_root(2 * BOX_RADIUS**2), COMPLETION_ENTRY
    assert box_modulus == 91 and completion_modulus**2 == 2 * (2 * BOX_RADIUS**2)
    source = (ROOT / "prism-norm-equation/src/candidate.rs").read_text()
    assert f"pub const BOX_RADIUS: u64 = {BOX_RADIUS};" in source
    most_p, most_t = (1 << length) - 1, (1 << fixed_norm.bit_length()) - 1
    second = 2 * most_p * most_t
    numerator = (2 * box_modulus) * (2 * completion_modulus) * second
    # (|a| + |b|)² is at most 4·(2·64²) exactly.
    candidate = 4 * (2 * BOX_RADIUS**2) * second // (4 * most_t)
    accepted_bits = (length + 1) // 2 + 32
    assert numerator.bit_length() <= general and candidate.bit_length() <= general
    # The test of the class (3.5.2, step 0): the form's second diagonal
    # is N4(V)/(4T) ≤ p/2, and its square is compared with 2¹⁶·p.
    diagonal_square = (second // (4 * most_t)) ** 2
    assert diagonal_square.bit_length() <= general and (most_p << 16).bit_length() <= general
    assert "prime.shl(2 * GUARD_BITS)" in source and "use prism_ideal::geometry::GUARD_BITS;" in source
    assert "pub const GUARD_BITS: u32 = 8;" in (ROOT / "prism-ideal/src/geometry.rs").read_text()
    # An accepted norm and its root, below twice it, cross to Stage 2.
    assert accepted_bits + 1 <= coordinate
    rows = {
        "F7: the modulus `q`": degree_bits,
        "F9, F10 in signing: the norm `T = N·q`": norm_bits,
        "F9: a Hermitian numerator of the input pair": hermitian_bits,
        "F9: `N4(V)` of the input pair": norm_bits + length + 1,
        "F8: a numerator before the division by `2T`": numerator.bit_length(),
        "F8: a candidate norm before the test of Q4": candidate.bit_length(),
        "F8: an accepted norm": accepted_bits,
        "F8: the square of the form's second diagonal, in the test of the class": diagonal_square.bit_length(),
    }
    # F7's modular products take a modulus of at most half the general
    # width, and a lift (one bit more than its modulus) crosses to Stage 2.
    assert max(degree_bits, fixed_norm.bit_length()) <= general // 2
    assert max(degree_bits, fixed_norm.bit_length()) + 1 <= coordinate
    # F9's numerators are formed at the general width.
    assert hermitian_bits <= general and norm_bits + length + 1 <= general
    # The pair itself, and `T`, are Stage 2's and cross from its width.
    assert norm_bits <= coordinate
    return rows


def stage3_target_rows(name, radius, multiplier_limit):
    """Section 3.7, R19. Bound both endpoints for every 4 ≤ t ≤ e."""
    exponent, prime, _ = signer_parameters(name)
    largest_norm = isqrt(prime // 2)
    # Each component of 2na + bg has magnitude at most 4Rn. After
    # the drop test the second Gaussian component contributes less than
    # 2^t, so only the first can contribute to the negative endpoint.
    negative_bound = 16 * (radius * multiplier_limit) ** 2 * largest_norm
    assert exponent >= 4 and negative_bound < 1 << exponent, name
    magnitude_bits = max(negative_bound, 1 << exponent).bit_length()
    return {"F10: `2^t`, `m`, `d₁`, `d₂`": magnitude_bits}


def stage3_equation_rows(name, general_limbs, radius, multiplier_limit):
    """The rows of 3.7 that F10 rests on beyond `m` and `M` (3.7, "Where each comes from", F10).

    Each row is the table's expression from the parameters, held to a
    value built at the bounds the derivation names: coefficients of
    magnitude `R = 2¹⁷`, `|g| ≤ n` componentwise, `λ ≤ 20,000`, step 2's
    bound on the `z₂` of a kept pass, `d_k ≤ 2^e`, and the input pair of
    an ideal of norm `T` with `N4(V) ≤ 2pT` and `|det(U, V)| = 2T`.
    """
    exponent, prime, _ = signer_parameters(name)
    general = WORD_BITS * general_limbs
    length = prime.bit_length()
    n = isqrt(prime // 2)
    n_bits = n.bit_length()
    norm_bits = (length + 1) // 2 + 32 + 2 * exponent - 5
    most_t, most_d = (1 << norm_bits) - 1, 1 << exponent
    # x₀ = 2n·a₀ + b₀·g₀ − b₁·g₁ at its largest; the z₂ of a kept pass
    # has p·λ²·|b|² < p·λ²·2R², and the drop test forms that product.
    numerator = multiplier_limit * (2 * n * radius + 2 * radius * n)
    drop_product = prime * multiplier_limit**2 * 2 * radius**2
    four_norm = 2 * numerator**2 + drop_product
    # γ in J: N4(γ) = 4n·d. γ·s: two numerators of N4 at most 4n·d and 4n·T.
    gamma_norm = n * most_d
    gamma_s = 4 * isqrt(4 * n * most_d) * isqrt(4 * n * most_t)
    four_t_d = 4 * most_t * most_d
    # E1: |det(β, V)| ≤ √(N4(β)·N4(V)/p) = 2√2·T·√d, times |det(U, V)| = 2T.
    dividend = 2 * most_t * isqrt(8 * most_t**2 * most_d)
    rows = {
        "F10: a numerator of `λ·α₀`": n_bits + 35,
        "F10: `4·nrd(λ·α₀)`": max(2 * n_bits + 70, length + 65) + 1,
        "F10: `nrd(γ_k) = n·d_k`": exponent + n_bits + 2,
        "F10: a term of `γ_k·s`": n_bits + (norm_bits + exponent + 2) // 2 + 5,
        "F10, E2 and E5": norm_bits + exponent + 3,
        "F10, E1": 2 * norm_bits + (exponent + 1) // 2 + 3,
        "Margin of the largest value": general - (2 * norm_bits + (exponent + 1) // 2 + 3),
    }
    built = (numerator, max(four_norm, drop_product), gamma_norm, gamma_s, four_t_d, dividend)
    for (label, bits), value in zip(rows.items(), built):
        assert value.bit_length() <= bits, (name, label, value.bit_length(), bits)
    assert rows["Margin of the largest value"] > 0
    return rows


def check_rows(section, anchor, results, names):
    """Each named row of the table under `anchor`, once, and every cell of it."""
    start = section.index(anchor)
    lines = section[start:].split("\n\n", 3)[2].splitlines()
    assert re.findall(r"p\d+", lines[0]) == names, lines[0]
    for label in results[0]:
        found = [line for line in lines[2:] if line.split("|")[1].strip().startswith(label)]
        assert len(found) == 1, (label, len(found))
        cells = found[0].split("|")[-len(names) - 1:-1]
        for name, cell, rows in zip(names, cells, results, strict=True):
            assert int(cell.replace(",", "")) == rows[label], (name, label, cell, rows[label])


def main():
    if not __debug__:
        raise SystemExit("width checks require assertions")
    names = list(SET_WIDTHS)
    results = [widths(name) for name in names]
    spec = (ROOT / "docs/SIGNER_SPEC.md").read_text()
    tables = ["| `W`, limbs", "| The carried norm: `B +", "| `M₀`, generic signing",
              "| A Montgomery product before reduction"]
    for table, values in zip(tables, zip(*results, strict=True), strict=True):
        check_table(spec, table, values, names)
    rust = (ROOT / "prism-ideal/src/lib.rs").read_text()
    actual = re.findall(r"impl IdealSet<(\d+), (\d+)> for (P\d+) \{\}", rust)
    expected = [(str(result[0][0]), str(result[0][1]), name.upper())
                for name, result in zip(names, results, strict=True)]
    assert actual == expected, (actual, expected)
    general = INTEGER_VECTOR_WIDTHS[2:]  # one- and two-word primitive tests precede the signer widths
    for name, (admission, _, _, _), capacity in zip(names, results, general, strict=True):
        narrow, wide = admission[:2]
        assert narrow == SET_WIDTHS[name] and wide <= capacity
        print(f"{name}: coordinate {narrow} limbs, constructor {wide} limbs")
    stage3 = [stage3_number_rows(name, capacity) for name, capacity in zip(names, general, strict=True)]
    check_rows(spec, "### 3.7 Widths", stage3, names)
    for name, rows in zip(names, stage3, strict=True):
        print(f"{name}: stage 3 number theory, {len(rows)} rows of 3.7")
    shared = (ROOT / "prism-vectors/data/signer/shared.txt").read_text()
    generator_bits, = re.findall(r"^generator_bits (\d+)$", shared, re.MULTILINE)
    pass_cap, = re.findall(r"^steps_per_generator (\d+)$", shared, re.MULTILINE)
    targets = [stage3_target_rows(name, 1 << int(generator_bits), int(pass_cap)) for name in names]
    check_rows(spec, "### 3.7 Widths", targets, names)
    print("F10 kept-target magnitude bits:", *(next(iter(row.values())) for row in targets))
    ideal = [stage3_ideal_rows(name, capacity) for name, capacity in zip(names, general, strict=True)]
    check_rows(spec, "### 3.7 Widths", ideal, names)
    equation = [stage3_equation_rows(name, capacity, 1 << int(generator_bits), int(pass_cap))
                for name, capacity in zip(names, general, strict=True)]
    check_rows(spec, "### 3.7 Widths", equation, names)
    # The test of F10's largest values at each set takes the table's rows,
    # and puts the largest value one bit past the general width.
    module = (ROOT / "prism-norm-equation/src/equation/tests.rs").read_text()
    taken = re.findall(r'largest::<P\d+, \d+, \d+, (\d+)>\("(p\d+)", \[([\d, ]+)\]\);', module)
    expected = [(str(capacity), name, ", ".join(str(rows[label]) for label in list(rows)[:6]))
                for name, capacity, rows in zip(names, general, equation, strict=True)]
    assert taken == expected, (taken, expected)
    print("F10 rows of 3.7, and the test of the largest values:", len(equation[0]), "rows a set")
    # The largest root F7's test passes through each crossing is the table's.
    sample = (ROOT / "prism-norm-equation/src/sample.rs").read_text()
    crossed = re.findall(r"at::<(\d+), (\d+)>\((\d+)\);", sample)
    expected = [(str(capacity), str(SET_WIDTHS[name]), str(rows["F7: the modulus `D`"]))
                for name, capacity, rows in zip(names, general, stage3, strict=True)]
    assert crossed == expected, (crossed, expected)
    # The largest pair F9's test takes at each set is the table's: the
    # prime's length and the length of `T`, with `N4(V)` one bit below its row.
    shortest = (ROOT / "prism-norm-equation/src/equivalent.rs").read_text()
    taken = re.findall(r"at::<(\d+), (\d+)>\((\d+), (\d+)\);", shortest)
    expected = [(str(capacity), str(SET_WIDTHS[name]), str(signer_parameters(name)[1].bit_length()),
                 str(rows["F9, F10 in signing: the norm `T = N·q`"]))
                for name, capacity, rows in zip(names, general, ideal, strict=True)]
    assert taken == expected, (taken, expected)
    # The largest candidate F8's test takes at each set is the table's:
    # the prime's length and the length of D, at the general width, and
    # at a width of D's limbs, which the element's norm does not fit.
    candidate = (ROOT / "prism-norm-equation/src/candidate.rs").read_text()
    taken = re.findall(r'largest::<(\d+), (\d+)>\("(p\d+)", (\d+), (\d+)\);', candidate)
    expected = [(str(capacity), str(limbs(signer_parameters(name)[2].bit_length())), name,
                 str(signer_parameters(name)[1].bit_length()), str(signer_parameters(name)[2].bit_length()))
                for name, capacity in zip(names, general, strict=True)]
    assert taken == expected, (taken, expected)
    for name, rows in zip(names, ideal, strict=True):
        print(f"{name}: stage 3 sampler and equivalent ideals, {len(rows)} rows of 3.7, "
              "the largest root, the largest pair and the largest candidate cross")


if __name__ == "__main__":
    main()
