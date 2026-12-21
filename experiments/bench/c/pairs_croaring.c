// SPDX-License-Identifier: Apache-2.0
//
// A profiling aid for task 06e (not part of the protocol): CRoaring's time on
// just the array x array container pairs of the successive workload, to set
// beside the `aa_*` parts of roarproof's `profile` mode.
//
//   pairs_croaring SET.bin...
//
// Containers are classified as in pairs.c. Each array x array pair becomes two
// one-container bitmaps (array containers, as roaring_bitmap_of_ptr makes
// them), and the time per pass of and (with the free of its result), its
// count, and andnot (with the free) over all of them is printed.

#include "experiments/bench/c/common.h"
#include "experiments/bench/croaring/roaring.h"

static void one(const char *path) {
  sets s = load_sets(path);
  uint32_t cap = 200000, aa = 0;
  roaring_bitmap_t **xa = malloc(sizeof(void *) * cap), **xb = malloc(sizeof(void *) * cap);
  uint32_t *buf = malloc(4 * 65536 * 2);
  for (uint32_t i = 0; i + 1 < s.count; i++) {
    const uint32_t *x = s.val[i], *y = s.val[i + 1];
    uint32_t nx = s.len[i], ny = s.len[i + 1], p = 0, q = 0;
    while (p < nx && q < ny) {
      uint32_t kx = x[p] >> 16, ky = y[q] >> 16;
      uint32_t pe = p, qe = q;
      while (pe < nx && (x[pe] >> 16) == kx) pe++;
      while (qe < ny && (y[qe] >> 16) == ky) qe++;
      if (kx < ky) { p = pe; continue; }
      if (ky < kx) { q = qe; continue; }
      uint32_t runs_x = 0, runs_y = 0;
      for (uint32_t t = p; t < pe; t++) if (t == p || x[t] != x[t - 1] + 1) runs_x++;
      for (uint32_t t = q; t < qe; t++) if (t == q || y[t] != y[t - 1] + 1) runs_y++;
      uint32_t cx = pe - p, cy = qe - q;
      int arr_x = cx <= 4096 && !(2 + 4 * runs_x < 2 * cx);
      int arr_y = cy <= 4096 && !(2 + 4 * runs_y < 2 * cy);
      if (arr_x && arr_y && aa < cap) {
        for (uint32_t t = 0; t < cx; t++) buf[t] = x[p + t] & 0xFFFF;
        xa[aa] = roaring_bitmap_of_ptr(cx, buf);
        for (uint32_t t = 0; t < cy; t++) buf[t] = y[q + t] & 0xFFFF;
        xb[aa] = roaring_bitmap_of_ptr(cy, buf);
        aa++;
      }
      p = pe;
      q = qe;
    }
  }
  double t[3] = {0};
  uint64_t sink = 0;
  for (int rep = 0; rep < 8; rep++) {
    double t0 = now_ns();
    for (uint32_t k = 0; k < aa; k++) {
      roaring_bitmap_t *r = roaring_bitmap_and(xa[k], xb[k]);
      sink += roaring_bitmap_get_cardinality(r);
      roaring_bitmap_free(r);
    }
    double t1 = now_ns();
    for (uint32_t k = 0; k < aa; k++) sink += roaring_bitmap_and_cardinality(xa[k], xb[k]);
    double t2 = now_ns();
    for (uint32_t k = 0; k < aa; k++) {
      roaring_bitmap_t *r = roaring_bitmap_andnot(xa[k], xb[k]);
      sink += roaring_bitmap_get_cardinality(r);
      roaring_bitmap_free(r);
    }
    double t3 = now_ns();
    if (rep) { t[0] += t1 - t0; t[1] += t2 - t1; t[2] += t3 - t2; }
  }
  printf("CROARING_AA %s pairs %u and %.2f count %.2f andnot %.2f (%llu)\n", path, aa, t[0] / 7e3, t[1] / 7e3,
         t[2] / 7e3, (unsigned long long)(sink & 1));
}

int main(int argc, char **argv) {
  for (int i = 1; i < argc; i++) one(argv[i]);
  return 0;
}
