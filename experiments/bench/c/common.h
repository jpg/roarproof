// SPDX-License-Identifier: Apache-2.0
//
// Shared by the C harnesses: the seeded generator, set files and scripts,
// timing. The same definitions are written out in the Rust, Go and Rattle
// harnesses; docs/bench/FORMATS.md describes them.

#ifndef ROARPROOF_BENCH_COMMON_H
#define ROARPROOF_BENCH_COMMON_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static inline uint64_t splitmix64(uint64_t *s) {
  uint64_t z = (*s += 0x9e3779b97f4a7c15ull);
  z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ull;
  z = (z ^ (z >> 27)) * 0x94d049bb133111ebull;
  return z ^ (z >> 31);
}

static inline void die(const char *what, const char *arg) {
  fprintf(stderr, "error: %s %s\n", what, arg ? arg : "");
  exit(1);
}

// Script ops: three u32 words each, [code | p << 8 | q << 16] [x] [y].
enum {
  OP_INSERT = 1,      // insert x into p
  OP_REMOVE = 2,      // remove x from p
  OP_ADD_RANGE = 3,   // insert x, x + 1, ..., x + y - 1 into p
  OP_AND = 4,         // p = q and x  (x a pool index)
  OP_OR = 5,          // p = q or x
  OP_XOR = 6,         // p = q xor x
  OP_ANDNOT = 7,      // p = q andnot x
  OP_REMOVE_FIRST = 8,  // remove the x smallest values of p (all, if fewer)
  OP_OPTIMIZE = 9,    // run-optimize p
};
#define POOL 4

// A set file loaded whole: count bitmaps, the i-th has len[i] values at val[i].
typedef struct {
  uint32_t count;
  uint32_t *len;
  const uint32_t **val;
  uint32_t *words;
  uint64_t total;
} sets;

static inline uint32_t *read_words(const char *path, size_t *n) {
  FILE *f = fopen(path, "rb");
  if (!f) die("cannot read", path);
  fseek(f, 0, SEEK_END);
  long size = ftell(f);
  fseek(f, 0, SEEK_SET);
  uint32_t *w = malloc((size_t)size + 4);
  if ((long)fread(w, 1, (size_t)size, f) != size) die("short read", path);
  fclose(f);
  *n = (size_t)size / 4;
  return w;
}

static inline sets load_sets(const char *path) {
  sets s;
  size_t n;
  s.words = read_words(path, &n);
  s.count = s.words[0];
  s.len = malloc(sizeof(uint32_t) * (s.count + 1));
  s.val = malloc(sizeof(uint32_t *) * (s.count + 1));
  s.total = 0;
  size_t p = 1;
  for (uint32_t i = 0; i < s.count; i++) {
    s.len[i] = s.words[p];
    s.val[i] = s.words + p + 1;
    s.total += s.len[i];
    p += 1 + (size_t)s.len[i];
    if (p > n) die("truncated set file", path);
  }
  return s;
}

static inline double now_ns(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return (double)t.tv_sec * 1e9 + (double)t.tv_nsec;
}

static int cmp_double(const void *a, const void *b) {
  double x = *(const double *)a, y = *(const double *)b;
  return x < y ? -1 : x > y;
}

// Median, minimum and maximum of r runs.
typedef struct {
  double med, min, max;
} stat3;

static inline stat3 summarize(double *t, int r) {
  qsort(t, (size_t)r, sizeof(double), cmp_double);
  stat3 s = {t[r / 2], t[0], t[r - 1]};
  return s;
}

#endif
