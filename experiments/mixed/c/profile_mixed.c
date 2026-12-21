// SPDX-License-Identifier: Apache-2.0
//
// Task 06f, part 1: the CRoaring side of ../src/main.rs, same method and same
// output lines:
//
//   profile_mixed_croaring_default R SET.bin...
//   KIND impl set class pairs op ns_median ns_min ns_max check
//
// The class is our kind rule (runs if strictly smaller, else array up to
// 4,096, else bitset). A line `KINDMISMATCH n` counts the containers whose
// CRoaring typecode differs from it.

#define _GNU_SOURCE
#include <sched.h>

#include "experiments/bench/c/common.h"
#include "experiments/bench/croaring/roaring.h"

#if CROARING_COMPILER_SUPPORTS_AVX512
#define VARIANT "croaring-default"
#else
#define VARIANT "croaring-avx2"
#endif

static const char *base_name(const char *path) {
  const char *s = strrchr(path, '/');
  static char buf[256];
  snprintf(buf, sizeof buf, "%s", s ? s + 1 : path);
  char *dot = strrchr(buf, '.');
  if (dot) *dot = 0;
  return buf;
}

static int kind(const uint32_t *v, uint32_t n) {
  uint32_t runs = 0;
  for (uint32_t i = 0; i < n; i++)
    if (i == 0 || v[i - 1] + 1 != v[i]) runs++;
  uint32_t other = n <= 4096 ? 2 * n : 8192;
  if (runs <= 2047 && 2 + 4 * runs < other) return 2;
  return n <= 4096 ? 0 : 1;
}

static roaring_bitmap_t *one(const uint32_t *v, uint32_t n) {
  roaring_bitmap_t *b = roaring_bitmap_of_ptr(n, v);
  roaring_bitmap_run_optimize(b);
  return b;
}

static const char *KINDS[] = {"A", "B", "R", "-"};
static const char *OPS[] = {"and", "and_count", "or", "xor", "andnot"};

typedef struct {
  roaring_bitmap_t **a, **b;
  size_t n, cap;
} class_t;

static void add(class_t *c, roaring_bitmap_t *x, roaring_bitmap_t *y) {
  if (c->n == c->cap) {
    c->cap = c->cap ? 2 * c->cap : 64;
    c->a = realloc(c->a, sizeof(*c->a) * c->cap);
    c->b = realloc(c->b, sizeof(*c->b) * c->cap);
  }
  c->a[c->n] = x;
  c->b[c->n] = y;
  c->n++;
}

static long mismatches;

static void check_kind(roaring_bitmap_t *b, int k) {
  if (b->high_low_container.size != 1) return;
  uint8_t t = b->high_low_container.typecodes[0];
  int ours = k == 0 ? 2 : k == 1 ? 1 : 3;  // ARRAY 2, BITSET 1, RUN 3
  if (t != ours) mismatches++;
}

static void profile(const char *path, int reps) {
  mismatches = 0;
  sets s = load_sets(path);
  const char *name = base_name(path);
  class_t cl[16] = {{0}};
  roaring_bitmap_t *e = roaring_bitmap_create();
  for (uint32_t i = 0; i + 1 < s.count; i++) {
    const uint32_t *a = s.val[i], *b = s.val[i + 1];
    uint32_t na = s.len[i], nb = s.len[i + 1], p = 0, q = 0;
    while (p < na || q < nb) {
      uint32_t ka = p < na ? a[p] >> 16 : 0x10000, kb = q < nb ? b[q] >> 16 : 0x10000;
      uint32_t pe = p, qe = q;
      while (pe < na && a[pe] >> 16 == ka) pe++;
      while (qe < nb && b[qe] >> 16 == kb) qe++;
      if (ka < kb) {
        int k = kind(a + p, pe - p);
        roaring_bitmap_t *x = one(a + p, pe - p);
        check_kind(x, k);
        add(&cl[4 * k + 3], x, e);
        p = pe;
      } else if (kb < ka) {
        int k = kind(b + q, qe - q);
        roaring_bitmap_t *y = one(b + q, qe - q);
        check_kind(y, k);
        add(&cl[12 + k], e, y);
        q = qe;
      } else {
        int x1 = kind(a + p, pe - p), y1 = kind(b + q, qe - q);
        roaring_bitmap_t *x = one(a + p, pe - p), *y = one(b + q, qe - q);
        check_kind(x, x1);
        check_kind(y, y1);
        add(&cl[4 * x1 + y1], x, y);
        p = pe;
        q = qe;
      }
    }
  }
  double *t = malloc(sizeof(double) * (size_t)(reps + 1));
  for (int c = 0; c < 15; c++) {
    if (!cl[c].n) continue;
    for (int o = 0; o < 5; o++) {
      uint64_t check = 0;
      for (int r = 0; r <= reps; r++) {
        double t0 = now_ns();
        uint64_t sum = 0;
        for (size_t k = 0; k < cl[c].n; k++) {
          roaring_bitmap_t *x = cl[c].a[k], *y = cl[c].b[k], *z = 0;
          switch (o) {
            case 0: z = roaring_bitmap_and(x, y); break;
            case 1: sum += roaring_bitmap_and_cardinality(x, y); break;
            case 2: z = roaring_bitmap_or(x, y); break;
            case 3: z = roaring_bitmap_xor(x, y); break;
            case 4: z = roaring_bitmap_andnot(x, y); break;
          }
          if (z) {
            sum += roaring_bitmap_get_cardinality(z);
            roaring_bitmap_free(z);
          }
        }
        double dt = now_ns() - t0;
        if (r > 0) t[r - 1] = dt;
        check = sum;
      }
      stat3 st = summarize(t, reps);
      printf("KIND %s %s %s%s %zu %s %.0f %.0f %.0f %llu\n", VARIANT, name, KINDS[c / 4], KINDS[c % 4],
             cl[c].n, OPS[o], st.med, st.min, st.max, (unsigned long long)check);
    }
  }
  printf("KINDMISMATCH %s %ld\n", name, mismatches);
  fflush(stdout);
}

int main(int argc, char **argv) {
  if (argc < 3) die("usage: profile_mixed_croaring R SET.bin...", "");
  int reps = atoi(argv[1]);
  cpu_set_t cs;
  CPU_ZERO(&cs);
  CPU_SET(2, &cs);
  sched_setaffinity(0, sizeof cs, &cs);
  for (int k = 2; k < argc; k++) profile(argv[k], reps);
  return 0;
}
