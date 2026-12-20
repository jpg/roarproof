// SPDX-License-Identifier: Apache-2.0
//
// The seeded generator of the synthetic inputs (docs/bench/PROTOCOL.md) and of
// the cross-reading scripts.
//
//   gen inputs OUTDIR        writes sparse.bin, dense1.bin, dense2.bin, runs.bin
//   gen scripts SEED N FILE  writes N random scripts
//
// Set files (every input, synthetic or real): little-endian u32 words,
//   [bitmap count] then, per bitmap, [n] [n sorted distinct IDs].
//
// Script files: little-endian u32 words, [script count], then per script
// [op count] and its ops, three words each (common.h).

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "experiments/bench/c/common.h"

static int cmp_u32(const void *a, const void *b) {
  uint32_t x = *(const uint32_t *)a, y = *(const uint32_t *)b;
  return x < y ? -1 : x > y;
}

static void write_set(const char *dir, const char *name, const uint32_t *v,
                      uint32_t n) {
  char path[4096];
  snprintf(path, sizeof path, "%s/%s", dir, name);
  FILE *f = fopen(path, "wb");
  if (!f) die("cannot write", path);
  uint32_t one = 1;
  fwrite(&one, 4, 1, f);
  fwrite(&n, 4, 1, f);
  fwrite(v, 4, n, f);
  fclose(f);
}

static void inputs(const char *dir) {
  // sparse: 10,000,000 IDs uniform in [0, 2^32), sorted, repeats dropped.
  uint64_t s = 3;
  uint32_t n = 10000000;
  uint32_t *v = malloc(sizeof(uint32_t) * n);
  for (uint32_t i = 0; i < n; i++) v[i] = (uint32_t)splitmix64(&s);
  qsort(v, n, 4, cmp_u32);
  uint32_t m = 0;
  for (uint32_t i = 0; i < n; i++)
    if (m == 0 || v[m - 1] != v[i]) v[m++] = v[i];
  write_set(dir, "sparse.bin", v, m);
  free(v);

  // dense: every position of [0, 2^24) with probability 1/2, seeds 1 and 2.
  v = malloc(sizeof(uint32_t) << 24);
  for (int seed = 1; seed <= 2; seed++) {
    s = (uint64_t)seed;
    m = 0;
    for (uint32_t x = 0; x < (1u << 24); x += 64) {
      uint64_t w = splitmix64(&s);
      for (int b = 0; b < 64; b++)
        if (w >> b & 1) v[m++] = x + (uint32_t)b;
    }
    write_set(dir, seed == 1 ? "dense1.bin" : "dense2.bin", v, m);
    // The first block alone, which stays in the cache: one container pair.
    uint32_t k = 0;
    while (k < m && v[k] < 65536) k++;
    write_set(dir, seed == 1 ? "dense1_hot.bin" : "dense2_hot.bin", v, k);
  }
  free(v);

  // run-heavy: a gap, then a run, and so on, each of length uniform in
  // [1, 1000], over [0, 2^26).
  v = malloc(sizeof(uint32_t) << 26);
  s = 4;
  m = 0;
  uint64_t x = 0;
  const uint64_t end = 1ull << 26;
  for (;;) {
    x += 1 + splitmix64(&s) % 1000;  // the gap
    if (x >= end) break;
    uint64_t len = 1 + splitmix64(&s) % 1000;
    for (uint64_t k = 0; k < len && x < end; k++) v[m++] = (uint32_t)x++;
    if (x >= end) break;
  }
  write_set(dir, "runs.bin", v, m);
  free(v);
}

// Random scripts over a pool of POOL bitmaps, each started with a few
// blocks that are sparse (arrays), dense (bitsets) or ranges (runs), then
// edited, combined and optimized.
static uint32_t *ops;
static size_t nops, capops;

static void emit(uint32_t code, uint32_t p, uint32_t q, uint32_t x, uint32_t y) {
  if (nops + 3 > capops) {
    capops = capops ? 2 * capops : 1 << 20;
    ops = realloc(ops, capops * 4);
  }
  ops[nops++] = code | p << 8 | q << 16;
  ops[nops++] = x;
  ops[nops++] = y;
}

static uint32_t below(uint64_t *s, uint32_t n) { return (uint32_t)(splitmix64(s) % n); }

// A key: usually one of a few small ones, so that pool bitmaps share keys.
static uint32_t pick_key(uint64_t *s) {
  return below(s, 8) == 0 ? below(s, 65536) : below(s, 6);
}

static void fill(uint64_t *s, uint32_t p) {
  uint32_t blocks = below(s, 4);
  for (uint32_t k = 0; k < blocks; k++) {
    uint32_t base = pick_key(s) << 16;
    switch (below(s, 3)) {
      case 0: {  // an array
        uint32_t n = 1 + below(s, 300);
        for (uint32_t i = 0; i < n; i++) emit(OP_INSERT, p, 0, base | below(s, 65536), 0);
        break;
      }
      case 1: {  // a bitset: more than 4,096 values in a band of 8,192
        uint32_t start = below(s, 65536 - 8192);
        uint32_t n = 4097 + below(s, 3000);
        for (uint32_t i = 0; i < n; i++)
          emit(OP_INSERT, p, 0, base | (start + below(s, 8192)), 0);
        break;
      }
      default: {  // runs
        uint32_t n = 1 + below(s, 20);
        for (uint32_t i = 0; i < n; i++) {
          uint32_t lo = below(s, 65536);
          uint32_t len = 1 + below(s, below(s, 2) ? 50 : 3000);
          if (lo + len > 65536) len = 65536 - lo;
          emit(OP_ADD_RANGE, p, 0, base | lo, len);
        }
        break;
      }
    }
  }
}

static void scripts(uint64_t seed, uint32_t count, const char *path) {
  FILE *f = fopen(path, "wb");
  if (!f) die("cannot write", path);
  uint64_t s = seed;
  fwrite(&count, 4, 1, f);
  for (uint32_t t = 0; t < count; t++) {
    nops = 0;
    for (uint32_t p = 0; p < POOL; p++) fill(&s, p);
    uint32_t steps = 1 + below(&s, 12);
    for (uint32_t k = 0; k < steps; k++) {
      uint32_t r = below(&s, 10);
      uint32_t d = below(&s, POOL), a = below(&s, POOL), b = below(&s, POOL);
      if (r < 4) {
        emit(OP_AND + r, d, a, b, 0);  // and, or, xor, andnot
      } else if (r < 6) {
        uint32_t n = 1 + below(&s, 50);
        uint32_t key = pick_key(&s);
        for (uint32_t i = 0; i < n; i++)
          emit(r == 4 ? OP_INSERT : OP_REMOVE, d, 0, key << 16 | below(&s, 65536), 0);
      } else if (r == 6) {
        emit(OP_REMOVE_FIRST, d, 0, 1 + below(&s, 5000), 0);
      } else if (r == 7) {
        emit(OP_OPTIMIZE, d, 0, 0, 0);
      } else if (r == 8) {
        uint32_t lo = below(&s, 6) << 16 | below(&s, 65536);
        emit(OP_ADD_RANGE, d, 0, lo, 1 + below(&s, 100));
        // a range that may cross into the next block
        emit(OP_ADD_RANGE, d, 0, (below(&s, 6) << 16) + 65536 - 10, 20);
      } else {
        emit(OP_INSERT, d, 0, (uint32_t)splitmix64(&s), 0);
      }
    }
    uint32_t n = (uint32_t)(nops / 3);
    fwrite(&n, 4, 1, f);
    fwrite(ops, 4, nops, f);
  }
  fclose(f);
}

int main(int argc, char **argv) {
  if (argc == 3 && strcmp(argv[1], "inputs") == 0) {
    inputs(argv[2]);
    return 0;
  }
  if (argc == 5 && strcmp(argv[1], "scripts") == 0) {
    scripts(strtoull(argv[2], 0, 10), (uint32_t)strtoul(argv[3], 0, 10), argv[4]);
    return 0;
  }
  fprintf(stderr, "usage: gen inputs DIR | gen scripts SEED N FILE\n");
  return 2;
}
