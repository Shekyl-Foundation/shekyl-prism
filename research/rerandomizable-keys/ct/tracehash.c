// Copyright (c) 2025-2026, The Shekyl Foundation
//
// All rights reserved.
// BSD-3-Clause

/* Reads a QEMU `-d nochain,exec` log on stdin and reports the translation
 * block PCs executed between the first entry to START and the first entry
 * to END. Every entry to MARK (if given) is reported as a segment boundary.
 * Output (text): `count N`, `hash H` (FNV-1a 64 over the PCs), `mark I` per
 * boundary (with the hash so far), and `chk I H` every 65536 PCs, so two runs that differ can be
 * located to a window. With DUMP=FROM:TO the PCs at those indices are printed.
 * Usage: tracehash START END [MARK] < log
 *
 * Part 4's copy of research/structural-ct/tracehash/tracehash.c, with one
 * addition: IGNORE=ADDR,ADDR,... names blocks that are left out of the
 * sequence (not counted, not hashed). It is for looking past a split
 * that has been located and reported, at what comes after it; the run
 * with nothing ignored is always reported first.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

int main(int argc, char **argv) {
    if (argc < 3) return 2;
    uint64_t start = strtoull(argv[1], 0, 16), end = strtoull(argv[2], 0, 16);
    uint64_t mark = argc > 3 ? strtoull(argv[3], 0, 16) : 0;
    long long dfrom = -1, dto = -1;
    const char *d = getenv("DUMP");
    if (d) sscanf(d, "%lld:%lld", &dfrom, &dto);
    uint64_t ignore[256];
    int ignored = 0;
    const char *g = getenv("IGNORE");
    while (g && *g && ignored < 256) {
        char *stop;
        ignore[ignored++] = strtoull(g, &stop, 16);
        g = *stop ? stop + 1 : stop;
    }
    static char line[4096];
    int active = 0, done = 0;
    uint64_t h = 1469598103934665603ULL, n = 0;
    while (fgets(line, sizeof line, stdin)) {
        if (done || line[0] != 'T') continue;
        char *p = strchr(line, '[');
        if (!p) continue;
        p = strchr(p, '/');
        if (!p) continue;
        uint64_t pc = strtoull(p + 1, 0, 16);
        if (!active) {
            if (pc != start) continue;
            active = 1;
        } else if (pc == end) {
            done = 1;
            continue;
        }
        int skip = 0;
        for (int i = 0; i < ignored; i++) skip |= pc == ignore[i];
        if (skip) continue;
        if (mark && pc == mark) printf("mark %llu %016llx\n", (unsigned long long)n, (unsigned long long)h);
        if (n >= (uint64_t)dfrom && (long long)n <= dto) printf("pc %llu %llx\n", (unsigned long long)n, (unsigned long long)pc);
        for (int i = 0; i < 8; i++) { h ^= (pc >> (8 * i)) & 0xff; h *= 1099511628211ULL; }
        n++;
        if ((n & 0xffff) == 0) printf("chk %llu %016llx\n", (unsigned long long)n, (unsigned long long)h);
    }
    printf("count %llu\nhash %016llx\ncomplete %d\n", (unsigned long long)n, (unsigned long long)h, done);
    return done ? 0 : 1;
}
