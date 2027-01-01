// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

// The reference's norm-equation witnesses, for our postconditions.
//
// Reads prism-norm-equation/tests/data/ideal.tsv (written by
// scripts/stage3c_oracle.py) and takes each `shortest` line of the set
// named on the command line: an odd norm T and the root (x, y) of a left
// ideal of that norm in the generic form (docs/SIGNER_SPEC.md 2.4.2).
// The same ideal is built in the reference, as O0·T + O0·(x + y·i + j)/2
// with quat_lideal_create, and given to quat_qlapoti with the level's own
// constants: its exponent QUAT_qlapoti_used_power_of_two, which is e − 2,
// its box of QUAT_qlapoti_gen_bound_bits and its count of generators.
//
// Each call writes one line to standard output:
//
//   reference <set> <T> <x> <y> <t> = <b> <μ₁> <μ₂> <θ> <small>
//
// with b = 1 when the reference returned 3 (a solution for t − 1) and 0
// when it returned 1, and each element as the four numerators of
// (a + b·i + c·j + d·k)/2, the numerator convention of 2.2.1. A call that
// returns 0 writes `failed` after the `=`. An element whose numerators
// over 2 are not integers stops the program: every one of them is in O0.
//
// Nothing here checks a witness. The crate's test
// (`equation::tests::the_references_witnesses_pass_our_postconditions`)
// forms β_k = μ_k·small/n and θ with our arithmetic and gives them to
// E1 to E6 at t (3.6, 3.8, R8). scripts/check_equation_conventions.sh
// builds this program against the pinned reference and compares its
// output with the committed file.
//
// randombytes is defined here, from a fixed public seed, so that the
// reference's draws, and so the committed file, are reproducible. The
// values are test operands, not secrets.

#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <quaternion.h>
#include <id2iso.h>
#include "internal.h"

#define MAX_FIELDS 16

// mini-gmp does not provide this. The reference calls it only to report.
int
gmp_printf(const char *fmt, ...)
{
    (void)fmt;
    return 0;
}

static uint64_t rng_state;

// SplitMix64: a public expansion of the seed.
static uint64_t
splitmix64(void)
{
    uint64_t z = (rng_state += 0x9E3779B97F4A7C15ULL);
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}

int
randombytes(unsigned char *x, unsigned long long xlen)
{
    unsigned long long filled = 0;
    while (filled < xlen) {
        uint64_t word = splitmix64();
        for (int byte = 0; byte < 8 && filled < xlen; byte++, filled++) {
            x[filled] = (unsigned char)(word & 0xffu);
            word >>= 8;
        }
    }
    return 0;
}

int
randombytes_select(unsigned char *buf, unsigned long long n)
{
    return randombytes(buf, n);
}

void
randombytes_init(unsigned char *entropy_input, unsigned char *personalization_string, int security_strength)
{
    (void)entropy_input;
    (void)personalization_string;
    (void)security_strength;
}

static long line_number;

// An integer of the file: 0x… after an optional -.
static void
parse(ibz_t *out, const char *field)
{
    const char *digits = field;
    int negative = 0;
    if (*digits == '-') {
        negative = 1;
        digits++;
    }
    if (digits[0] != '0' || digits[1] != 'x' || ibz_set_from_str(out, digits + 2, 16) != 1) {
        fprintf(stderr, "line %ld: not an integer: %s\n", line_number, field);
        exit(2);
    }
    if (negative)
        ibz_neg(out, out);
}

// An integer as the file writes it: 0x… in lower case after an optional -.
static void
show(const ibz_t *value)
{
    ibz_t magnitude;
    ibz_init(&magnitude);
    ibz_abs(&magnitude, value);
    char *digits = malloc((size_t)ibz_size_in_base(&magnitude, 16) + 2);
    if (!digits || ibz_convert_to_str(&magnitude, digits, 16) != 1) {
        fprintf(stderr, "line %ld: an integer could not be written\n", line_number);
        exit(2);
    }
    for (char *at = digits; *at; at++)
        if (*at >= 'A' && *at <= 'F')
            *at = (char)(*at - 'A' + 'a');
    printf("\t%s0x%s", ibz_cmp_int32(value, 0) < 0 ? "-" : "", digits);
    free(digits);
    ibz_finalize(&magnitude);
}

// The four numerators of an element over 2: 2·coord/denom, exactly.
static void
show_element(const quat_alg_elem_t *element, const char *name)
{
    ibz_t twice, quotient, remainder;
    ibz_init(&twice);
    ibz_init(&quotient);
    ibz_init(&remainder);
    for (int at = 0; at < 4; at++) {
        ibz_add(&twice, &element->coord[at], &element->coord[at]);
        ibz_div(&quotient, &remainder, &twice, &element->denom);
        if (!ibz_is_zero(&remainder)) {
            fprintf(stderr, "line %ld: %s has a numerator over 2 that is not an integer\n", line_number, name);
            exit(1);
        }
        show(&quotient);
    }
    ibz_finalize(&twice);
    ibz_finalize(&quotient);
    ibz_finalize(&remainder);
}

int
main(int argc, char **argv)
{
    if (argc != 4) {
        fprintf(stderr, "usage: %s <ideal.tsv> <set> <seed>\n", argv[0]);
        return 2;
    }
    FILE *file = fopen(argv[1], "r");
    if (!file) {
        perror(argv[1]);
        return 2;
    }
    char *end = NULL;
    rng_state = strtoull(argv[3], &end, 0);
    if (!end || *end) {
        fprintf(stderr, "not a seed: %s\n", argv[3]);
        return 2;
    }
    ibz_t norm;
    quat_alg_elem_t generator, mu1, mu2, theta, smallest;
    quat_left_ideal_t ideal;
    ibz_init(&norm);
    quat_alg_elem_init(&generator);
    quat_alg_elem_init(&mu1);
    quat_alg_elem_init(&mu2);
    quat_alg_elem_init(&theta);
    quat_alg_elem_init(&smallest);
    quat_left_ideal_init(&ideal);

    long calls = 0, failed = 0;
    char *line = NULL;
    size_t capacity = 0;
    ssize_t length;
    while ((length = getline(&line, &capacity, file)) > 0) {
        line_number++;
        if (line[length - 1] == '\n')
            line[length - 1] = 0;
        char *fields[MAX_FIELDS];
        int count = 0;
        for (char *field = strtok(line, "\t"); field && count < MAX_FIELDS; field = strtok(NULL, "\t"))
            fields[count++] = field;
        // shortest <set> <T> <x> <y> = <n> <g0> <g1> <e0> <e1>
        if (count != 11 || strcmp(fields[0], "shortest") != 0 || strcmp(fields[1], argv[2]) != 0)
            continue;
        parse(&norm, fields[2]);
        parse(&generator.coord[0], fields[3]);
        parse(&generator.coord[1], fields[4]);
        ibz_set(&generator.coord[2], 1);
        ibz_set(&generator.coord[3], 0);
        ibz_set(&generator.denom, 2);

        quat_lideal_create(&ideal, &generator, &norm, &MAXORD_O0, &QUATALG_PINFTY);
        if (ibz_cmp(&ideal.norm, &norm) != 0) {
            fprintf(stderr, "line %ld: the reference's ideal has not the line's norm\n", line_number);
            return 1;
        }
        int found = quat_qlapoti(&mu1,
                                 &mu2,
                                 &theta,
                                 &smallest,
                                 &ideal,
                                 &QUATALG_PINFTY,
                                 QUAT_qlapoti_iteration_bound,
                                 QUAT_qlapoti_gen_bound_bits,
                                 QUAT_qlapoti_used_power_of_two,
                                 &QUAT_cornacchia_extended_params);
        calls++;
        printf("reference\t%s\t%s\t%s\t%s\t%d\t=", argv[2], fields[2], fields[3], fields[4],
               QUAT_qlapoti_used_power_of_two);
        if (found == 0) {
            printf("\tfailed\n");
            failed++;
            continue;
        }
        if (found != 1 && found != 3) {
            fprintf(stderr, "line %ld: quat_qlapoti returned %d\n", line_number, found);
            return 1;
        }
        printf("\t%d", found == 3);
        show_element(&mu1, "mu1");
        show_element(&mu2, "mu2");
        show_element(&theta, "theta");
        show_element(&smallest, "small");
        printf("\n");
    }
    free(line);
    fclose(file);
    ibz_finalize(&norm);
    quat_alg_elem_finalize(&generator);
    quat_alg_elem_finalize(&mu1);
    quat_alg_elem_finalize(&mu2);
    quat_alg_elem_finalize(&theta);
    quat_alg_elem_finalize(&smallest);
    quat_left_ideal_finalize(&ideal);

    fprintf(stderr, "%s: %ld calls, %ld failed\n", argv[2], calls, failed);
    if (calls == 0) {
        fprintf(stderr, "no `shortest` line of the set %s\n", argv[2]);
        return 1;
    }
    return 0;
}
