// SPDX-License-Identifier: Apache-2.0
//
// Task 06h: damaged portable files, to record what each library's checked
// reader accepts (docs/bench/PROTOCOL.md, workload 4).
//
//   damage gen OUT.blobs        writes the cases as blobs ([u32 length][bytes])
//                               and prints their names, one per line
//   damage table NAME=FILE ...  reads each reader's output ([u32 count][values],
//                               or 0xFFFFFFFF for a refusal; `read` and
//                               `readopen` write it) and prints a Markdown
//                               table: "no" for a refusal, else the number of
//                               values it returned
//
// Every case is written byte by byte here, from the format's definition
// (https://github.com/RoaringBitmap/RoaringFormatSpec), with no library. The
// first three are valid, as controls.

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
  unsigned char b[1 << 16];
  size_t n;
} buf;

static void u16(buf *x, uint32_t v) {
  x->b[x->n++] = v & 255;
  x->b[x->n++] = v >> 8 & 255;
}
static void u32(buf *x, uint32_t v) {
  u16(x, v & 0xffff);
  u16(x, v >> 16);
}
static void u8(buf *x, uint32_t v) { x->b[x->n++] = v & 255; }

// No-run format (cookie 12346): count, then (key, card - 1) per container,
// then an offset per container, then the containers.
static void norun_head(buf *x, int count) {
  u32(x, 12346);
  u32(x, (uint32_t)count);
}

// An array bitmap of one container (key 0) holding v[0..n), with the card
// field set to `card` (normally n) and the offset to `off` (normally 16).
static void one_array(buf *x, const uint16_t *v, int n, int card, uint32_t off) {
  norun_head(x, 1);
  u16(x, 0);
  u16(x, (uint32_t)(card - 1));
  u32(x, off);
  for (int i = 0; i < n; i++) u16(x, v[i]);
}

// Run format, one container (key 0), no offset header (fewer than four
// containers): cookie 12347 | (count - 1) << 16, the run flags, (key, card - 1),
// then the runs: their count, then (start, length - 1) pairs.
static void one_run(buf *x, const uint16_t *runs, int nruns, int card) {
  u16(x, 12347);
  u16(x, 0);
  u8(x, 1);
  u16(x, 0);
  u16(x, (uint32_t)(card - 1));
  u16(x, (uint32_t)nruns);
  for (int i = 0; i < 2 * nruns; i++) u16(x, runs[i]);
}

// A bitset container (key 0) with every third value of [0, 3 * 4500) set,
// 4,500 values, and the card field `card`.
static void one_bitset(buf *x, int card) {
  norun_head(x, 1);
  u16(x, 0);
  u16(x, (uint32_t)(card - 1));
  u32(x, 16);
  uint64_t w[1024] = {0};
  for (uint32_t v = 0; v < 3 * 4500; v += 3) w[v / 64] |= 1ull << (v % 64);
  for (int i = 0; i < 1024; i++) {
    u32(x, (uint32_t)w[i]);
    u32(x, (uint32_t)(w[i] >> 32));
  }
}

// Two array containers with keys k0, k1, values {1, 2} each.
static void two_arrays(buf *x, int k0, int k1) {
  norun_head(x, 2);
  u16(x, (uint32_t)k0);
  u16(x, 1);
  u16(x, (uint32_t)k1);
  u16(x, 1);
  u32(x, 24);
  u32(x, 28);
  u16(x, 1);
  u16(x, 2);
  u16(x, 1);
  u16(x, 2);
}

static FILE *out;
static void emit(const char *name, const buf *x) {
  uint32_t n = (uint32_t)x->n;
  fwrite(&n, 4, 1, out);
  fwrite(x->b, 1, x->n, out);
  printf("%s\n", name);
}

static int gen(const char *path) {
  out = fopen(path, "wb");
  if (!out) return 1;
  static buf x;
  const uint16_t v159[] = {1, 5, 9}, v951[] = {9, 5, 1}, v155[] = {1, 5, 5};
#define CASE(name, body) \
  do {                   \
    x.n = 0;             \
    body;                \
    emit(name, &x);      \
  } while (0)
  // Controls.
  CASE("ok-array {1,5,9}", one_array(&x, v159, 3, 3, 16));
  CASE("ok-run [0,10)", ({ const uint16_t r[] = {0, 9}; one_run(&x, r, 1, 10); }));
  CASE("ok-bitset 4500 values", one_bitset(&x, 4500));
  // Truncated.
  CASE("truncated: last byte cut", ({ one_array(&x, v159, 3, 3, 16); x.n -= 1; }));
  CASE("truncated: header only (6 bytes)", ({ one_array(&x, v159, 3, 3, 16); x.n = 6; }));
  CASE("truncated: empty file", ({ x.n = 0; }));
  CASE("truncated: bitset cut by 8 bytes", ({ one_bitset(&x, 4500); x.n -= 8; }));
  CASE("truncated: run cut in a pair", ({ const uint16_t r[] = {0, 9}; one_run(&x, r, 1, 10); x.n -= 2; }));
  // A wrong count.
  CASE("count: container count 2, one container", ({ one_array(&x, v159, 3, 3, 16); x.b[4] = 2; }));
  CASE("count: array card 2, 3 values follow", one_array(&x, v159, 3, 2, 16));
  CASE("count: array card 4, 3 values follow", one_array(&x, v159, 3, 4, 16));
  CASE("count: bitset card 5000, 4500 bits set", one_bitset(&x, 5000));
  CASE("count: run card 5, runs hold 10", ({ const uint16_t r[] = {0, 9}; one_run(&x, r, 1, 5); }));
  CASE("count: zero runs, card 1", ({ one_run(&x, 0, 0, 1); }));
  // Unsorted or repeated values.
  CASE("unsorted: array {9,5,1}", one_array(&x, v951, 3, 3, 16));
  CASE("repeated: array {1,5,5}", one_array(&x, v155, 3, 3, 16));
  CASE("unsorted: keys 2, 1", two_arrays(&x, 2, 1));
  CASE("repeated: keys 1, 1", two_arrays(&x, 1, 1));
  CASE("unsorted: runs [100,101) then [10,11)", ({ const uint16_t r[] = {100, 0, 10, 0}; one_run(&x, r, 2, 2); }));
  CASE("overlap: runs [0,10) and [5,7)", ({ const uint16_t r[] = {0, 9, 5, 1}; one_run(&x, r, 2, 12); }));
  CASE("adjacent: runs [0,5) and [5,10)", ({ const uint16_t r[] = {0, 4, 5, 4}; one_run(&x, r, 2, 10); }));
  CASE("past 65535: run [65530,65541)", ({ const uint16_t r[] = {65530, 10}; one_run(&x, r, 1, 11); }));
  // Trailing bytes.
  CASE("trailing: 1 byte", ({ one_array(&x, v159, 3, 3, 16); u8(&x, 0); }));
  CASE("trailing: 4 zero bytes", ({ one_array(&x, v159, 3, 3, 16); u32(&x, 0); }));
  CASE("trailing: a second bitmap", ({ one_array(&x, v159, 3, 3, 16); one_array(&x, v159, 3, 3, 16); }));
  // Other headers.
  CASE("offset: 20 instead of 16", one_array(&x, v159, 3, 3, 20));
  CASE("offset: 0", one_array(&x, v159, 3, 3, 0));
  CASE("cookie: 12345", ({ one_array(&x, v159, 3, 3, 16); x.b[0] = 12345 & 255; }));
  fclose(out);
  return 0;
}

static int table(int argc, char **argv) {
  int nr = argc - 2;
  FILE *f[32];
  printf("| Case |");
  for (int i = 0; i < nr; i++) {
    char *eq = strchr(argv[2 + i], '=');
    if (!eq) return 2;
    *eq = 0;
    printf(" %s |", argv[2 + i]);
    f[i] = fopen(eq + 1, "rb");
    if (!f[i]) {
      fprintf(stderr, "cannot read %s\n", eq + 1);
      return 1;
    }
  }
  printf("\n|---|");
  for (int i = 0; i < nr; i++) printf("---|");
  printf("\n");
  char name[256];
  while (fgets(name, sizeof name, stdin)) {
    name[strcspn(name, "\n")] = 0;
    printf("| %s |", name);
    for (int i = 0; i < nr; i++) {
      uint32_t n;
      if (fread(&n, 4, 1, f[i]) != 1) {
        printf(" (missing) |");
        continue;
      }
      if (n == 0xffffffffu) {
        printf(" no |");
        continue;
      }
      uint32_t first = 0, last = 0, v;
      for (uint32_t k = 0; k < n; k++) {
        if (fread(&v, 4, 1, f[i]) != 1) return 1;
        if (k == 0) first = v;
        last = v;
      }
      if (n) printf(" yes: %u values, %u..%u |", n, first, last);
      else printf(" yes: empty |");
    }
    printf("\n");
  }
  return 0;
}

int main(int argc, char **argv) {
  if (argc == 3 && !strcmp(argv[1], "gen")) return gen(argv[2]);
  if (argc >= 3 && !strcmp(argv[1], "table")) return table(argc, argv);
  fprintf(stderr, "usage: damage gen OUT.blobs | damage table NAME=FILE ... < names\n");
  return 2;
}
