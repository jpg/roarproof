// SPDX-License-Identifier: Apache-2.0
//
// Tests of the C port of the direct encoder (encoder.c), checked against
// CRoaring's validating reader:
//
//   encoder_test             the design's examples and boundaries, random sets,
//                            and the AVX2 run count against the scalar one
//   encoder_test sizes DIR   per input in DIR: decode-check every bitmap, and
//                            compare the total bytes with CRoaring's
//                            run_optimize + portable_serialize
//
// Exits 1 on the first failure.

#include <inttypes.h>

#include "experiments/bench/c/common.h"
#include "experiments/bench/c/encoder.h"
#include "experiments/bench/croaring/roaring.h"

static int failures;

// A growable list of IDs.
typedef struct {
  uint32_t *v;
  size_t n, cap;
} ids_t;

static void push(ids_t *a, uint32_t x) {
  if (a->n == a->cap) {
    a->cap = a->cap ? 2 * a->cap : 64;
    a->v = realloc(a->v, a->cap * sizeof(uint32_t));
  }
  a->v[a->n++] = x;
}

// Decodes with CRoaring and compares the values with the input; checks that
// the reader consumes exactly `len` bytes.
static int decodes_to(const uint8_t *buf, size_t len, const uint32_t *ids, size_t n) {
  size_t used = roaring_bitmap_portable_deserialize_size((const char *)buf, len);
  if (used != len) return 0;
  roaring_bitmap_t *b = roaring_bitmap_portable_deserialize_safe((const char *)buf, len);
  if (!b) return 0;
  const char *reason = 0;
  int ok = roaring_bitmap_internal_validate(b, &reason) &&
           roaring_bitmap_get_cardinality(b) == (uint64_t)n;
  if (ok && n) {
    uint32_t *v = malloc(n * sizeof(uint32_t));
    roaring_bitmap_to_uint32_array(b, v);
    ok = !memcmp(v, ids, n * sizeof(uint32_t));
    free(v);
  }
  roaring_bitmap_free(b);
  return ok;
}

static size_t croaring_size(const uint32_t *ids, size_t n) {
  roaring_bitmap_t *b = roaring_bitmap_of_ptr(n, ids);
  roaring_bitmap_run_optimize(b);
  size_t s = roaring_bitmap_portable_size_in_bytes(b);
  roaring_bitmap_free(b);
  return s;
}

// Encodes, decode-checks, checks the plan's length, compares with CRoaring's
// size (ours must never be larger), and with `want` unless it is 0.
static size_t check(const char *name, const ids_t *a, size_t want) {
  size_t len = 0;
  uint8_t *buf = rp_encode_sorted(a->v, a->n, &len);
  rp_plan p = rp_plan_sorted(a->v, a->n);
  size_t cr = croaring_size(a->v, a->n);
  int ok = buf && len == p.total && decodes_to(buf, len, a->v, a->n) && len <= cr &&
           (!want || len == want);
  if (name)
    printf("%-44s %s  %zu bytes (want %zu, CRoaring %zu), %u blocks, %s cookie\n", name,
           ok ? "ok  " : "FAIL", len, want, cr, p.blocks, p.runs ? "run" : "no-run");
  if (!ok) {
    failures++;
    if (!name) printf("FAIL on a random set of %zu IDs: %zu bytes, CRoaring %zu\n", a->n, len, cr);
  }
  free(buf);
  return len;
}

// The flags byte and the first container's kind, for the boundary cases.
static int is_run_container(const ids_t *a, uint32_t i) {
  size_t len;
  uint8_t *buf = rp_encode_sorted(a->v, a->n, &len);
  int r = (buf[0] | buf[1] << 8) == 12347 ? (buf[4 + i / 8] >> (i % 8)) & 1 : 0;
  free(buf);
  return r;
}

static void expect(const char *what, int got, int want) {
  printf("%-44s %s  (%d, want %d)\n", what, got == want ? "ok  " : "FAIL", got, want);
  if (got != want) failures++;
}

static void unit(void) {
  ids_t a = {0};
  // The design's table.
  a.n = 0;
  for (uint32_t k = 0; k < 1023; k++) push(&a, k << 16);
  for (uint32_t x = 0; x < 4; x++) push(&a, (1023u << 16) + x);
  check("1,023 single IDs + one block of 4 in a row", &a, 10254);
  a.n = 0;
  for (uint32_t x = 0; x < 65536; x++) push(&a, x);
  check("IDs 0 .. 65,535", &a, 15);
  a.n = 0;
  push(&a, 12345);
  check("one ID", &a, 15);
  a.n = 0;
  push(&a, 0);
  push(&a, 2);
  check("{0, 2}", &a, 19);
  a.n = 0;
  push(&a, 7);
  push(&a, 70000);
  check("one ID in each of two blocks", &a, 21);
  a.n = 0;
  for (uint32_t k = 0; k < 4; k++) push(&a, k << 16 | 5);
  check("one ID in each of four blocks", &a, 48);
  a.n = 0;
  check("no IDs", &a, 8);

  // Boundaries.
  a.n = 0;
  push(&a, 65535);
  push(&a, 65536);
  check("{65,535, 65,536}: two blocks", &a, 21);
  expect("  ... flags: one run container", is_run_container(&a, 0) + is_run_container(&a, 1), 1);
  a.n = 0;
  push(&a, 4294967295u);
  check("{2^32 - 1}", &a, 15);
  a.n = 0;
  push(&a, 4294967294u);
  push(&a, 4294967295u);
  check("{2^32 - 2, 2^32 - 1}", &a, 15);
  a.n = 0;
  for (uint32_t x = 0; x < 4096; x++) push(&a, 2 * x);  // c = 4,096, r = 4,096
  check("c = 4,096 (even IDs): array", &a, 8 + 8 + 8192);
  a.n = 0;
  for (uint32_t x = 0; x < 4097; x++) push(&a, 2 * x);  // bitset
  check("c = 4,097 (even IDs): bitset", &a, 8 + 8 + 8192);
  a.n = 0;
  for (uint32_t x = 0; x < 4096; x++) push(&a, 3 * (x / 2) + x % 2);  // 2,048 runs of 2
  check("c = 4,096, r = 2,048: array", &a, 8 + 8 + 8192);
  a.n = 0;
  for (uint32_t x = 0; x < 4097; x++) push(&a, 3 * (x / 2) + x % 2);  // r = 2,049
  check("c = 4,097, r = 2,049: bitset", &a, 16 + 8192);
  a.n = 0;
  // r = 2,047 runs of 3 (c = 6,141): runs, 2 + 4 * 2047 = 8,190 < 8,192.
  for (uint32_t x = 0; x < 2047; x++)
    for (uint32_t y = 0; y < 3; y++) push(&a, 4 * x + y);
  check("c = 6,141, r = 2,047: runs", &a, 4 + 1 + 4 + 8190);
  a.n = 0;
  // r = 2,048 (c = 6,144): runs not allowed, so a bitset, no-run cookie.
  for (uint32_t x = 0; x < 2048; x++)
    for (uint32_t y = 0; y < 3; y++) push(&a, 4 * x + y);
  check("c = 6,144, r = 2,048: bitset", &a, 16 + 8192);
  // r = 2,047 with c = 2,047 * 2: array 8,188 vs runs 8,190, but the run
  // header saves 7: runs win as the forced block.
  a.n = 0;
  for (uint32_t x = 0; x < 2047; x++)
    for (uint32_t y = 0; y < 2; y++) push(&a, 3 * x + y);
  check("c = 4,094, r = 2,047: forced run (9 + 8,190)", &a, 9 + 8190);
  a.n = 0;
  for (uint32_t x = 0; x < 2048; x++)
    for (uint32_t y = 0; y < 2; y++) push(&a, 3 * x + y);
  check("c = 4,096, r = 2,048: array (16 + 8,192)", &a, 16 + 8192);
  // n = 3 and 4 (the offset header), 32 and 33 (the flag bytes), with one ID
  // per block: one block is forced to runs, 4 bytes more than its array.
  for (uint32_t nb = 3; nb <= 33; nb++) {
    if (nb != 3 && nb != 4 && nb != 32 && nb != 33) continue;
    a.n = 0;
    for (uint32_t k = 0; k < nb; k++) push(&a, k << 16 | 9);
    size_t t0 = 8 + 8 * nb + 2 * nb;
    size_t t1 = 4 + (nb + 7) / 8 + 4 * nb + (nb >= 4 ? 4 * nb : 0) + 2 * nb + 4;
    char name[64];
    snprintf(name, sizeof name, "n = %u, one ID per block", nb);
    check(name, &a, t1 < t0 ? t1 : t0);
    // And with four IDs in a row per block (array 8, runs 6), so every block
    // is smaller as runs.
    a.n = 0;
    for (uint32_t k = 0; k < nb; k++)
      for (uint32_t y = 0; y < 4; y++) push(&a, k << 16 | (100 + y));
    t0 = 8 + 8 * nb + 8 * nb;
    t1 = 4 + (nb + 7) / 8 + 4 * nb + (nb >= 4 ? 4 * nb : 0) + 6 * nb;
    snprintf(name, sizeof name, "n = %u, four in a row per block", nb);
    check(name, &a, t1 < t0 ? t1 : t0);
    if (nb == 33) {
      int all = 1;
      for (uint32_t k = 0; k < nb; k++) all &= is_run_container(&a, k);
      expect("  ... all 33 flag bits set", all, 1);
    }
  }
  // Ties: the first block minimizing run - plain is the forced one. Two
  // blocks of one ID each: block 0 is forced.
  a.n = 0;
  push(&a, 1);
  push(&a, 1u << 16 | 1);
  expect("tie: the first block is the forced one", is_run_container(&a, 0), 1);
  // {0, 2, 4} (array 6, runs 14): T0 = 22 beats T1 = 9 + 14 = 23.
  a.n = 0;
  for (uint32_t x = 0; x < 3; x++) push(&a, 2 * x);
  check("{0, 2, 4}: no-run (22 vs 23)", &a, 22);
  // T0 wins ties: nine blocks of two IDs in a row (array 4, runs 6). H0 = 80,
  // H1 = 4 + 2 + 36 + 36 = 78, so T0 = 80 + 36 = 116 = T1 = 78 + 36 + 2.
  a.n = 0;
  for (uint32_t k = 0; k < 9; k++) {
    push(&a, k << 16 | 40);
    push(&a, k << 16 | 41);
  }
  check("tie T0 = T1 = 116 (9 blocks of 2 in a row)", &a, 116);
  expect("  ... T0 wins: no-run cookie", rp_plan_sorted(a.v, a.n).runs, 0);
  free(a.v);
}

// Random sets: mixtures of runs, sparse and dense blocks; and the two run
// counts compared on random slices.
static void random_sets(void) {
  uint64_t seed = 20261220;
  ids_t a = {0};
  for (int t = 0; t < 3000; t++) {
    a.n = 0;
    uint32_t nb = (uint32_t)(splitmix64(&seed) % 40);
    uint32_t key = (uint32_t)(splitmix64(&seed) % 4);
    for (uint32_t b = 0; b < nb && key < 65536; b++, key += 1 + (uint32_t)(splitmix64(&seed) % 3)) {
      uint32_t kind = (uint32_t)(splitmix64(&seed) % 5);
      uint32_t x = (uint32_t)(splitmix64(&seed) % 64);
      while (x < 65536) {
        push(&a, key << 16 | x);
        uint64_t z = splitmix64(&seed);
        x += kind == 0 ? 1 + (uint32_t)(z % 2000)          // sparse
           : kind == 1 ? 1 + (uint32_t)(z % 12)            // dense
           : kind == 2 ? (z % 64 ? 1 : 1 + (uint32_t)(z >> 8) % 300)  // runs
           : kind == 3 ? (z % 3 ? 1 : 2)                   // many short runs
                       : 1 + (uint32_t)(z % 40000);         // one or two
        if (kind == 4 && (z >> 20) % 2) break;
      }
    }
    if (t % 7 == 0 && a.n) a.n = 1 + (size_t)(splitmix64(&seed) % a.n);  // cut short
    check(0, &a, 0);
  }
  printf("%-44s %s\n", "3,000 random sets: decode, plan, <= CRoaring", failures ? "FAIL" : "ok");
  int bad = 0;
  for (int t = 0; t < 20000; t++) {
    size_t n = 1 + (size_t)(splitmix64(&seed) % 70);
    uint32_t *v = malloc((n + 1) * sizeof(uint32_t));
    uint32_t x = (uint32_t)splitmix64(&seed);
    for (size_t i = 0; i < n; i++) {
      v[i] = x;
      x += 1 + (splitmix64(&seed) % 4 == 0);  // also wraps around 2^32
    }
    if (rp_runs_scalar(v, n) != rp_runs_avx2(v, n)) bad++;
    free(v);
  }
  printf("%-44s %s  (AVX2 in use: %d)\n", "20,000 slices: AVX2 run count = scalar", bad ? "FAIL" : "ok  ",
         rp_uses_avx2());
  failures += bad;
  free(a.v);
}

static const char *INPUTS[] = {"sparse", "dense1", "runs", "census-income", "census-income_srt",
                               "census1881", "census1881_srt", "dimension_003", "dimension_008",
                               "dimension_033", "uscensus2000", "weather_sept_85",
                               "weather_sept_85_srt", "wikileaks-noquotes",
                               "wikileaks-noquotes_srt", 0};

// Per input: decode-check every bitmap, then the totals against CRoaring.
static void sizes(const char *dir) {
  printf("# input bitmaps croaring_bytes encoder_bytes diff identical smaller saved larger"
         " | savings: bytes x bitmaps\n");
  for (int d = 0; INPUTS[d]; d++) {
    char path[4096];
    snprintf(path, sizeof path, "%s/%s.bin", dir, INPUTS[d]);
    sets s = load_sets(path);
    uint64_t cr_total = 0, our_total = 0, smaller = 0, larger = 0, saved = 0, same = 0;
    uint64_t hist[64] = {0};  // savings 1 .. 63 bytes; 0 holds more
    for (uint32_t i = 0; i < s.count; i++) {
      size_t len;
      uint8_t *buf = rp_encode_sorted(s.val[i], s.len[i], &len);
      if (!decodes_to(buf, len, s.val[i], s.len[i])) {
        printf("FAIL: %s bitmap %u does not decode to its IDs\n", INPUTS[d], i);
        failures++;
      }
      roaring_bitmap_t *b = roaring_bitmap_of_ptr(s.len[i], s.val[i]);
      roaring_bitmap_run_optimize(b);
      size_t m = roaring_bitmap_portable_size_in_bytes(b);
      char *cb = malloc(m);
      roaring_bitmap_portable_serialize(b, cb);
      roaring_bitmap_free(b);
      cr_total += m;
      our_total += len;
      if (len == m && !memcmp(buf, cb, m)) same++;
      if (len < m) {
        smaller++;
        saved += m - len;
        hist[m - len < 64 ? m - len : 0]++;
      }
      if (len > m) larger++;
      free(cb);
      free(buf);
    }
    printf("%s %u %" PRIu64 " %" PRIu64 " %+" PRId64 " %" PRIu64 " %" PRIu64 " %" PRIu64
           " %" PRIu64 " |",
           INPUTS[d], s.count, cr_total, our_total, (int64_t)our_total - (int64_t)cr_total, same,
           smaller, saved, larger);
    for (int k = 1; k < 64; k++)
      if (hist[k]) printf(" %dx%" PRIu64, k, hist[k]);
    if (hist[0]) printf(" >63x%" PRIu64, hist[0]);
    printf("\n");
    if (larger) failures++;
    free(s.words);
    free(s.len);
    free(s.val);
  }
}

int main(int argc, char **argv) {
  if (argc == 3 && !strcmp(argv[1], "sizes")) sizes(argv[2]);
  else if (argc == 1) {
    unit();
    random_sets();
  } else {
    fprintf(stderr, "usage: encoder_test [sizes DIR]\n");
    return 2;
  }
  printf("%s: %d failures\n", failures ? "FAILED" : "PASSED", failures);
  return failures ? 1 : 0;
}
