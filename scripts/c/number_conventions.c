// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

// Stage 3's committed vectors for the square root modulo a prime and the
// two sums of two squares, given to the C reference.
//
// Reads prism-norm-equation/tests/data/number.tsv (written by
// scripts/stage3_oracle.py from Python's integers, and read by the
// crate's own test) and gives the operands of each `sqrt`, `cornacchia`
// and `extended` line of the widths named on the command line to the
// reference's ibz_sqrt_mod_p, ibz_cornacchia_prime (with n = 1) and
// ibz_cornacchia_extended (with the level's own parameters). A result
// that differs is printed with its line number and the program exits 1.
// So the three agree: Python, the Rust crate, and the reference
// (docs/SIGNER_SPEC.md 3.8).
//
// The reference's functions have contracts ours do not, and a line
// outside one is not given to it and is counted:
//
// - ibz_sqrt_mod_p and ibz_cornacchia_prime assume a prime. On a
//   composite the first can search for a non-residue for ever. The file
//   has composite moduli, which reach our invariants.
// - ibz_cornacchia_prime divides by zero for an integer below one, and
//   ibz_cornacchia_extended does not end for a target below one.
//
// What is compared, where the two conventions are not the same:
//
// - A residue that is zero. The reference sets the root to zero and
//   returns 0, "no root"; ours is the root zero (3.3, F2). The value is
//   compared and the return is counted apart.
// - The order and the signs of a pair. For a prime the reference returns
//   the remainder it stopped at first, and ours puts the larger first;
//   for the extended form both return what their products of Gaussian
//   integers give, and the factors differ in order. The pair is compared
//   as a set of magnitudes, which is the representation, and the pairs
//   that are the same in order, and in order and sign, are counted.
// - A limit of ours. A modulus or a cofactor longer than our width takes
//   is our refusal; the reference's integers grow. Counted, not compared.
//
// Built and run by scripts/check_number_conventions.sh against the pinned
// reference build, once for each level. The values are test operands,
// not secrets.

#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <quaternion.h>
#include <id2iso.h>
#include "internal.h"

#define MAX_FIELDS 16

static long line_number;
static long failures;

enum {
    C_ROOT, C_NO_ROOT, C_ZERO, C_PAIR, C_NO_PAIR, C_PRODUCT, C_NO_PRODUCT, C_COUNT
};
static const char *const NAMES[C_COUNT] = {
    "ibz_sqrt_mod_p: a root",
    "ibz_sqrt_mod_p: no root",
    "ibz_sqrt_mod_p: the residue zero",
    "ibz_cornacchia_prime: a pair",
    "ibz_cornacchia_prime: no pair",
    "ibz_cornacchia_extended: a pair",
    "ibz_cornacchia_extended: no pair",
};
static long compared[C_COUNT];
// Lines of the widths asked for that are outside the reference's contract.
static long outside;
// All pairs; those the reference returned in the file's order, up to
// sign; and those it returned as the file has them, signs and order.
static long pairs, ordered, identical;
// Lines within the reference's contract that ours refuses by a limit of
// its own, which the reference's growing integers do not have.
static long limited;

static void
fail(int what, const char *detail)
{
    fprintf(stderr, "line %ld: %s differs (%s)\n", line_number, NAMES[what], detail);
    failures++;
}

// An integer of the file: 0x… after an optional -. Returns 0 for a field
// that is a refusal's name.
static int
parse(ibz_t *out, const char *field)
{
    const char *digits = field;
    int negative = 0;
    if (*digits == '-') {
        negative = 1;
        digits++;
    }
    if (digits[0] != '0' || digits[1] != 'x')
        return 0;
    if (ibz_set_from_str(out, digits + 2, 16) != 1) {
        fprintf(stderr, "line %ld: not an integer: %s\n", line_number, field);
        exit(2);
    }
    if (negative)
        ibz_neg(out, out);
    return 1;
}

// The file's result is a refusal by one of our limits: a modulus or a
// cofactor longer than the width takes.
static int
is_limit(char **result, int results)
{
    return results == 1 && (strcmp(result[0], "overflow") == 0 || strcmp(result[0], "modulus") == 0);
}

// The file's result is the refusal "none", and nothing else is.
static int
is_none(char **result, int results)
{
    return results == 1 && strcmp(result[0], "none") == 0;
}

// The reference's pair is the file's, as a set of magnitudes.
static void
same_pair(int what, const ibz_t *x, const ibz_t *y, char **result, int results)
{
    ibz_t first, second, ax, ay;
    ibz_init(&first);
    ibz_init(&second);
    ibz_init(&ax);
    ibz_init(&ay);
    compared[what]++;
    if (results != 2 || !parse(&first, result[0]) || !parse(&second, result[1])) {
        fail(what, "the file has no pair, the reference has one");
    } else {
        pairs++;
        if (ibz_cmp(x, &first) == 0 && ibz_cmp(y, &second) == 0)
            identical++;
        ibz_abs(&ax, x);
        ibz_abs(&ay, y);
        ibz_abs(&first, &first);
        ibz_abs(&second, &second);
        if (ibz_cmp(&ax, &first) == 0 && ibz_cmp(&ay, &second) == 0)
            ordered++;
        else if (ibz_cmp(&ax, &second) != 0 || ibz_cmp(&ay, &first) != 0)
            fail(what, "pair");
    }
    ibz_finalize(&first);
    ibz_finalize(&second);
    ibz_finalize(&ax);
    ibz_finalize(&ay);
}

int
main(int argc, char **argv)
{
    if (argc < 3) {
        fprintf(stderr, "usage: %s <number.tsv> <width in limbs>...\n", argv[0]);
        return 2;
    }
    FILE *file = fopen(argv[1], "r");
    if (file == NULL) {
        perror(argv[1]);
        return 2;
    }
    ibz_t a, modulus, x, y, one;
    ibz_init(&a);
    ibz_init(&modulus);
    ibz_init(&x);
    ibz_init(&y);
    ibz_init(&one);
    ibz_set(&one, 1);
    char *line = NULL;
    size_t capacity = 0;
    ssize_t length;
    while ((length = getline(&line, &capacity, file)) > 0) {
        line_number++;
        if (line[0] == '#')
            continue;
        if (line[length - 1] == '\n')
            line[length - 1] = '\0';
        char *fields[MAX_FIELDS];
        int count = 0;
        for (char *rest = line, *field; (field = strsep(&rest, "\t")) != NULL && count < MAX_FIELDS;)
            fields[count++] = field;
        int equals = 0;
        while (equals < count && strcmp(fields[equals], "=") != 0)
            equals++;
        if (count < 4 || equals == count || equals + 1 == count) {
            fprintf(stderr, "line %ld: not a line of the file\n", line_number);
            return 2;
        }
        const char *op = fields[0];
        int wanted = 0;
        for (int i = 2; i < argc; i++)
            wanted |= strcmp(fields[1], argv[i]) == 0;
        if (!wanted)
            continue;
        char **operand = fields + 2;
        int operands = equals - 2;
        char **result = fields + equals + 1;
        int results = count - equals - 1;

        if (strcmp(op, "sqrt") == 0) {
            if (operands != 2 || !parse(&a, operand[0]) || !parse(&modulus, operand[1]))
                return 2;
            if (ibz_cmp(&modulus, &ibz_const_two) <= 0 || !ibz_probab_prime(&modulus, 40)) {
                outside++;
                continue;
            }
            if (is_limit(result, results)) {
                limited++;
                continue;
            }
            ibz_set(&x, -1);
            int found = ibz_sqrt_mod_p(&x, &a, &modulus);
            ibz_mod(&y, &a, &modulus);
            if (ibz_is_zero(&y)) {
                compared[C_ZERO]++;
                if (found != 0 || !ibz_is_zero(&x) || results != 1 || strcmp(result[0], "0x0") != 0)
                    fail(C_ZERO, "the reference sets zero and returns 0, and the file has the root zero");
            } else if (found) {
                compared[C_ROOT]++;
                if (results != 1 || !parse(&y, result[0]))
                    fail(C_ROOT, "the file has no root, the reference has one");
                else if (ibz_cmp(&x, &y) != 0)
                    fail(C_ROOT, "value");
            } else {
                compared[C_NO_ROOT]++;
                if (!is_none(result, results))
                    fail(C_NO_ROOT, "the reference has no root");
            }
        } else if (strcmp(op, "cornacchia") == 0) {
            if (operands != 1 || !parse(&modulus, operand[0]))
                return 2;
            if (ibz_cmp(&modulus, &one) <= 0 || !ibz_probab_prime(&modulus, 40)) {
                outside++;
                continue;
            }
            if (is_limit(result, results)) {
                limited++;
                continue;
            }
            if (ibz_cornacchia_prime(&x, &y, &one, &modulus)) {
                same_pair(C_PAIR, &x, &y, result, results);
            } else {
                compared[C_NO_PAIR]++;
                if (!is_none(result, results))
                    fail(C_NO_PAIR, "the reference has no pair");
            }
        } else if (strcmp(op, "extended") == 0) {
            // The first operand is the width of the primality test, which
            // is ours; the reference's is its own.
            if (operands != 2 || !parse(&a, operand[1]))
                return 2;
            if (ibz_cmp(&a, &one) < 0) {
                outside++;
                continue;
            }
            if (is_limit(result, results)) {
                limited++;
                continue;
            }
            if (ibz_cornacchia_extended(&x, &y, &a, &QUAT_cornacchia_extended_params)) {
                same_pair(C_PRODUCT, &x, &y, result, results);
            } else {
                compared[C_NO_PRODUCT]++;
                if (!is_none(result, results))
                    fail(C_NO_PRODUCT, "the reference has no pair");
            }
        }
    }
    free(line);
    fclose(file);
    ibz_finalize(&a);
    ibz_finalize(&modulus);
    ibz_finalize(&x);
    ibz_finalize(&y);
    ibz_finalize(&one);

    long total = 0;
    for (int what = 0; what < C_COUNT; what++) {
        printf("%-34s %ld\n", NAMES[what], compared[what]);
        total += compared[what];
        if (compared[what] == 0) {
            fprintf(stderr, "%s was given nothing\n", NAMES[what]);
            failures++;
        }
    }
    printf("%ld pairs: %ld in the file's order up to sign, %ld with its signs too\n", pairs, ordered, identical);
    printf("%ld lines our limits refuse\n", limited);
    printf("%ld lines outside the reference's contract\n", outside);
    printf("%ld comparisons, %ld differences\n", total, failures);
    return failures == 0 ? 0 : 1;
}
