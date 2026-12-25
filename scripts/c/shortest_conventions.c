// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

// The least norm of an ideal's class, ours against the C reference's.
//
// Reads prism-norm-equation/tests/data/ideal.tsv (written by
// scripts/stage3c_oracle.py from Python's integers, and read by the
// crate's own tests) and takes each `shortest` line of the set named on
// the command line: an odd norm T, the root (x, y) of a left ideal of
// that norm in the generic form, and the norm n of the shortest
// equivalent ideal as F9 computes it (docs/SIGNER_SPEC.md 2.4.2, 3.5.3).
//
// The same ideal is built in the reference, as O0·T + O0·(x + y·i + j)/2
// with quat_lideal_create, and given to quat_lideal_shortest_equivalent.
// The norm of what that returns is compared with n.
//
// n is the least norm in the class and does not depend on a basis, which
// is why it is the one value of F9 that compares (3.8). The reference
// takes the first vector of an LLL-reduced basis, which is short and is
// not proved shortest. So:
//
// - equal: counted. It is so on every committed line;
// - the reference's norm smaller: a failure. Ours claimed a minimum and
//   the reference holds an element below it;
// - the reference's norm larger: also a failure here, and the message
//   says which way. It would not show ours wrong, since ours would then
//   be the smaller norm of an ideal of the same class; but the lines are
//   committed and each was equal when it was written, so a difference in
//   either direction is a change in one of the two and is looked at.
//
// The pair (g, e) is not compared: shortest vectors of equal norm differ
// by the basis, and the reference returns a lattice and not a pair.
//
// Built and run by scripts/check_shortest_conventions.sh against the
// pinned reference build, once for each level. The values are test
// operands made from a fixed stream, not secrets.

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

int
main(int argc, char **argv)
{
    if (argc != 3) {
        fprintf(stderr, "usage: %s <ideal.tsv> <set>\n", argv[0]);
        return 2;
    }
    FILE *file = fopen(argv[1], "r");
    if (!file) {
        perror(argv[1]);
        return 2;
    }
    ibz_t norm, n;
    quat_alg_elem_t generator, element;
    quat_left_ideal_t ideal, shortest;
    ibz_init(&norm);
    ibz_init(&n);
    quat_alg_elem_init(&generator);
    quat_alg_elem_init(&element);
    quat_left_ideal_init(&ideal);
    quat_left_ideal_init(&shortest);

    long equal = 0, reference_larger = 0, failures = 0;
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
        if (strcmp(fields[5], "=") != 0) {
            fprintf(stderr, "line %ld: not a line of a set\n", line_number);
            return 2;
        }
        parse(&norm, fields[2]);
        parse(&generator.coord[0], fields[3]);
        parse(&generator.coord[1], fields[4]);
        ibz_set(&generator.coord[2], 1);
        ibz_set(&generator.coord[3], 0);
        ibz_set(&generator.denom, 2);
        parse(&n, fields[6]);

        quat_lideal_create(&ideal, &generator, &norm, &MAXORD_O0, &QUATALG_PINFTY);
        if (ibz_cmp(&ideal.norm, &norm) != 0) {
            fprintf(stderr, "line %ld: the reference's ideal has not the line's norm\n", line_number);
            failures++;
            continue;
        }
        quat_lideal_shortest_equivalent(&shortest, &element, &ideal, &QUATALG_PINFTY);
        int order = ibz_cmp(&shortest.norm, &n);
        if (order == 0) {
            equal++;
        } else if (order > 0) {
            fprintf(stderr, "line %ld: the reference's equivalent ideal has a larger norm than n\n", line_number);
            reference_larger++;
            failures++;
        } else {
            fprintf(stderr, "line %ld: the reference's equivalent ideal has a smaller norm than n\n", line_number);
            failures++;
        }
    }
    free(line);
    fclose(file);
    ibz_finalize(&norm);
    ibz_finalize(&n);
    quat_alg_elem_finalize(&generator);
    quat_alg_elem_finalize(&element);
    quat_left_ideal_finalize(&ideal);
    quat_left_ideal_finalize(&shortest);

    long total = equal + failures;
    printf("%ld ideals: %ld with the reference's norm equal to n, %ld with it larger, %ld differences\n",
           total, equal, reference_larger, failures);
    if (total == 0) {
        fprintf(stderr, "no `shortest` line of the set %s\n", argv[2]);
        return 1;
    }
    return failures == 0 ? 0 : 1;
}
