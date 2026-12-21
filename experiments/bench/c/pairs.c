// SPDX-License-Identifier: Apache-2.0
//
// A profiling aid for task 06e (not part of the protocol): what pairs of
// containers the successive workload meets, and how long plain C kernels take
// on its array x array pairs.
//
//   pairs SET.bin...
//
// Containers are classified as run_optimize leaves them: run if runs are
// smaller, else array up to 4,096 values, else bitset. For each set it prints
// the bitmap pairs, the keys walked, the matched pairs by kinds, and for
// array x array the size ratio buckets, the values in and out, and the time
// per pass of a branchy scalar intersection, its count, and a galloping
// intersection, over just those pairs.

#include "experiments/bench/c/common.h"

typedef struct {
  uint16_t key;
  int kind;  // 0 array, 1 bitset, 2 run
  uint32_t n;
  uint16_t *v;
} cont;

typedef struct {
  int n;
  cont *c;
} bm;

static bm split(const uint32_t *ids, uint32_t n) {
  bm b = {0, malloc(sizeof(cont) * (n + 1))};
  uint32_t i = 0;
  while (i < n) {
    uint16_t k = ids[i] >> 16;
    uint32_t j = i;
    while (j < n && (ids[j] >> 16) == k) j++;
    cont c = {k, 0, j - i, malloc(2 * (j - i))};
    uint32_t runs = 0;
    for (uint32_t t = i; t < j; t++) {
      c.v[t - i] = ids[t] & 0xFFFF;
      if (t == i || ids[t] != ids[t - 1] + 1) runs++;
    }
    uint32_t sz = c.n <= 4096 ? 2 * c.n : 8192;
    c.kind = c.n <= 4096 ? 0 : 1;
    if (2 + 4 * runs < sz) c.kind = 2;
    b.c[b.n++] = c;
    i = j;
  }
  return b;
}

static size_t and_scalar(const uint16_t *a, size_t n, const uint16_t *b, size_t m, uint16_t *out) {
  size_t i = 0, j = 0, k = 0;
  while (i < n && j < m) {
    if (a[i] < b[j]) i++;
    else if (b[j] < a[i]) j++;
    else { out[k++] = a[i]; i++; j++; }
  }
  return k;
}

static size_t and_count(const uint16_t *a, size_t n, const uint16_t *b, size_t m) {
  size_t i = 0, j = 0, k = 0;
  while (i < n && j < m) {
    if (a[i] < b[j]) i++;
    else if (b[j] < a[i]) j++;
    else { k++; i++; j++; }
  }
  return k;
}

static size_t gallop(const uint16_t *b, size_t lo, size_t m, uint16_t x) {
  size_t step = 1, hi = lo;
  while (hi < m && b[hi] < x) { lo = hi + 1; hi += step; step *= 2; }
  if (hi > m) hi = m;
  while (lo < hi) {
    size_t mid = lo + (hi - lo) / 2;
    if (b[mid] < x) lo = mid + 1; else hi = mid;
  }
  return lo;
}

static size_t and_gallop(const uint16_t *a, size_t n, const uint16_t *b, size_t m, uint16_t *out) {
  if (n > m) { const uint16_t *t = a; a = b; b = t; size_t u = n; n = m; m = u; }
  size_t j = 0, k = 0;
  for (size_t i = 0; i < n && j < m; i++) {
    j = gallop(b, j, m, a[i]);
    if (j < m && b[j] == a[i]) out[k++] = a[i];
  }
  return k;
}

static void one(const char *path) {
  sets s = load_sets(path);
  bm *b = malloc(sizeof(bm) * s.count);
  for (uint32_t i = 0; i < s.count; i++) b[i] = split(s.val[i], s.len[i]);
  uint64_t kinds[3][3] = {{0}};
  uint64_t keys = 0, aa = 0, vin = 0, vout = 0, ratio[4] = {0};
  // The array x array pairs, for timing.
  const uint16_t **pa = malloc(sizeof(void *) * 200000), **pb = malloc(sizeof(void *) * 200000);
  uint32_t *na = malloc(4 * 200000), *nb = malloc(4 * 200000);
  for (uint32_t i = 0; i + 1 < s.count; i++) {
    bm x = b[i], y = b[i + 1];
    keys += x.n + y.n;
    int p = 0, q = 0;
    while (p < x.n && q < y.n) {
      if (x.c[p].key < y.c[q].key) p++;
      else if (y.c[q].key < x.c[p].key) q++;
      else {
        cont c = x.c[p], d = y.c[q];
        kinds[c.kind][d.kind]++;
        if (c.kind == 0 && d.kind == 0) {
          uint32_t sm = c.n < d.n ? c.n : d.n, lg = c.n < d.n ? d.n : c.n;
          double r = (double)lg / (sm ? sm : 1);
          ratio[r < 2 ? 0 : r < 8 ? 1 : r < 64 ? 2 : 3]++;
          vin += c.n + d.n;
          pa[aa] = c.v; na[aa] = c.n; pb[aa] = d.v; nb[aa] = d.n;
          aa++;
        }
        p++; q++;
      }
    }
  }
  static uint16_t out[8192];
  double t[3] = {0};
  uint64_t sink = 0;
  for (int rep = 0; rep < 8; rep++) {
    double t0 = now_ns();
    for (uint64_t k = 0; k < aa; k++) sink += and_scalar(pa[k], na[k], pb[k], nb[k], out);
    double t1 = now_ns();
    for (uint64_t k = 0; k < aa; k++) sink += and_count(pa[k], na[k], pb[k], nb[k]);
    double t2 = now_ns();
    for (uint64_t k = 0; k < aa; k++) sink += and_gallop(pa[k], na[k], pb[k], nb[k], out);
    double t3 = now_ns();
    if (rep) { t[0] += t1 - t0; t[1] += t2 - t1; t[2] += t3 - t2; }
  }
  for (uint64_t k = 0; k < aa; k++) vout += and_count(pa[k], na[k], pb[k], nb[k]);
  const char *names[3] = {"array", "bitset", "run"};
  printf("== %s: %u bitmaps, %llu keys walked\n", path, s.count, (unsigned long long)keys);
  for (int u = 0; u < 3; u++)
    for (int v = 0; v < 3; v++)
      if (kinds[u][v]) printf("  %s x %s: %llu\n", names[u], names[v], (unsigned long long)kinds[u][v]);
  printf("  array x array: %llu pairs, %llu values in, %llu common; ratio <2 %llu, <8 %llu, <64 %llu, >=64 %llu\n",
         (unsigned long long)aa, (unsigned long long)vin, (unsigned long long)vout,
         (unsigned long long)ratio[0], (unsigned long long)ratio[1], (unsigned long long)ratio[2],
         (unsigned long long)ratio[3]);
  printf("  C kernels on those pairs, us per pass: and %.2f, count %.2f, gallop and %.2f (%llu)\n",
         t[0] / 7e3, t[1] / 7e3, t[2] / 7e3, (unsigned long long)(sink & 1));
}

int main(int argc, char **argv) {
  for (int i = 1; i < argc; i++) one(argv[i]);
  return 0;
}
