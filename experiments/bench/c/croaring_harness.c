// SPDX-License-Identifier: Apache-2.0
//
// The CRoaring harness (docs/bench/PROTOCOL.md). Built twice, against
// CRoaring with its defaults and with AVX-512 turned off.
//
//   H dense A.bin B.bin [R]  workload 1, synthetic: ops on the two dense sets
//   H successive SET.bin [R] workload 1, real data: op(B[i], B[i+1])
//   H write SET.bin [R]      workload 2: size, allocate, serialize each bitmap
//   H build SET.bin [R]      workload 3: sorted IDs to portable bytes
//   H suite DIR WHAT [R]     all of the above on every input in DIR (WHAT is
//                            all, dense, successive, write or build)
//   H run SCRIPTS OUT        cross-reading: run scripts, write each result
//   H read IN OUT            cross-reading: read each result, write its values
//   H roundtrip IN OUT       read one portable bitmap, write it back
//
// R is the number of timed passes (default 7), after one untimed warm-up.
// Each timed line is
//   RESULT impl workload input op per bytes allocs check rss_kb t1 .. tR
// with each pass's time in nanoseconds; report.py divides by `per` (or, for
// `write`, divides `bytes` by the time). `allocs` is per bitmap built (build),
// per operation (dense), or per pass.

#define _GNU_SOURCE
#include <malloc.h>
#include <sched.h>
#include <sys/resource.h>
#include <sys/utsname.h>
#include <unistd.h>

#include "experiments/bench/c/common.h"
#include "experiments/bench/croaring/roaring.h"

// Named after the build: -march=x86-64-v3 adds "-v3" (BUILD.bazel).
#ifdef __BMI2__
#define LEVEL "-v3"
#else
#define LEVEL ""
#endif
#if CROARING_COMPILER_SUPPORTS_AVX512
#define VARIANT "croaring-default" LEVEL
#else
#define VARIANT "croaring-avx2" LEVEL
#endif

static int repeats = 7;

// Counting allocator hooks.
static uint64_t allocs;
static void *c_malloc(size_t n) { allocs++; return malloc(n); }
static void *c_realloc(void *p, size_t n) { allocs++; return realloc(p, n); }
static void *c_calloc(size_t a, size_t b) { allocs++; return calloc(a, b); }
static void *c_aligned_malloc(size_t al, size_t n) {
  allocs++;
  void *p = 0;
  if (posix_memalign(&p, al, n)) return 0;
  return p;
}
static void c_free(void *p) { free(p); }

static void install_hooks(void) {
  roaring_memory_t m = {c_malloc, c_realloc, c_calloc, c_free, c_aligned_malloc, c_free};
  roaring_init_memory_hook(m);
}

static long peak_rss_kb(void) {
  struct rusage u;
  getrusage(RUSAGE_SELF, &u);
  return u.ru_maxrss;
}

static const char *base_name(const char *path) {
  const char *s = strrchr(path, '/');
  static char buf[256];
  snprintf(buf, sizeof buf, "%s", s ? s + 1 : path);
  char *dot = strrchr(buf, '.');
  if (dot) *dot = 0;
  return buf;
}

static void report(const char *impl, const char *workload, const char *input, const char *op,
                   double per, uint64_t bytes, double allocs_per, uint64_t check, const double *t) {
  printf("RESULT %s %s %s %s %.0f %llu %.3f %llu %ld", impl, workload, input, op, per,
         (unsigned long long)bytes, allocs_per, (unsigned long long)check, peak_rss_kb());
  for (int r = 0; r < repeats; r++) printf(" %.0f", t[r]);
  printf("\n");
  fflush(stdout);
}

static roaring_bitmap_t **build_all(const sets *s) {
  roaring_bitmap_t **b = malloc(sizeof(*b) * (s->count + 1));
  for (uint32_t i = 0; i < s->count; i++) {
    b[i] = roaring_bitmap_of_ptr(s->len[i], s->val[i]);
    roaring_bitmap_run_optimize(b[i]);
  }
  return b;
}

typedef roaring_bitmap_t *(*binop)(const roaring_bitmap_t *, const roaring_bitmap_t *);

static const char *op_names[] = {"and", "and_count", "or", "xor", "andnot"};
static binop ops[] = {roaring_bitmap_and, 0, roaring_bitmap_or, roaring_bitmap_xor,
                      roaring_bitmap_andnot};

// Workload 1, synthetic: each op on the two dense bitmaps, `inner` times per
// timed pass; per = inner * container pairs.
static void dense(const char *pa, const char *pb) {
  sets sa = load_sets(pa), sb = load_sets(pb);
  roaring_bitmap_t **a = build_all(&sa), **b = build_all(&sb);
  // Container pairs: the keys of A (both sets cover the same keys). The
  // number of operations per pass makes 25,600 container pairs.
  uint64_t pairs = 0;
  for (uint32_t i = 0; i < sa.len[0]; i++)
    if (i == 0 || sa.val[0][i] >> 16 != sa.val[0][i - 1] >> 16) pairs++;
  const int inner = (int)(25600 / pairs);
  const char *input = strstr(pa, "hot") ? "hot" : "synthetic";
  for (int o = 0; o < 5; o++) {
    double t[64];
    uint64_t check = 0;
    for (int r = -1; r < repeats; r++) {
      if (r == 0) allocs = 0;
      uint64_t c = 0;
      double t0 = now_ns();
      for (int k = 0; k < inner; k++) {
        if (o == 1) {
          c += roaring_bitmap_and_cardinality(a[0], b[0]);
        } else {
          roaring_bitmap_t *x = ops[o](a[0], b[0]);
          c += roaring_bitmap_get_cardinality(x);
          roaring_bitmap_free(x);
        }
      }
      double t1 = now_ns();
      if (r >= 0) t[r] = t1 - t0;
      check = c / inner;
    }
    report(VARIANT, "dense", input, op_names[o], (double)inner * (double)pairs, 0,
           (double)allocs / repeats / inner, check, t);
  }
}

// Workload 1, real data: op(B[i], B[i+1]) for every i; per = 1000 (us/pass).
static void successive(const char *path) {
  sets s = load_sets(path);
  roaring_bitmap_t **b = build_all(&s);
  for (int o = 0; o < 5; o++) {
    double t[64];
    uint64_t check = 0;
    for (int r = -1; r < repeats; r++) {
      if (r == 0) allocs = 0;
      uint64_t c = 0;
      double t0 = now_ns();
      for (uint32_t i = 0; i + 1 < s.count; i++) {
        if (o == 1) {
          c += roaring_bitmap_and_cardinality(b[i], b[i + 1]);
        } else {
          roaring_bitmap_t *x = ops[o](b[i], b[i + 1]);
          c += roaring_bitmap_get_cardinality(x);
          roaring_bitmap_free(x);
        }
      }
      double t1 = now_ns();
      if (r >= 0) t[r] = t1 - t0;
      check = c;
    }
    report(VARIANT, "successive", base_name(path), op_names[o], 1000, 0,
           (double)allocs / repeats, check, t);
  }
}

// Task 06h: the successive operations in place, op(B[i], B[i+1]) into a copy
// of B[i]. The copies are made before each pass and freed after it, outside
// the timed region; per = 1000 (us/pass).
typedef void (*inop)(roaring_bitmap_t *, const roaring_bitmap_t *);
static const char *ip_names[] = {"and", "or", "xor", "andnot"};
static inop ipops[] = {roaring_bitmap_and_inplace, roaring_bitmap_or_inplace,
                       roaring_bitmap_xor_inplace, roaring_bitmap_andnot_inplace};

static void inplace(const char *path) {
  sets s = load_sets(path);
  roaring_bitmap_t **b = build_all(&s);
  roaring_bitmap_t **c = malloc(sizeof(*c) * (s.count + 1));
  for (int o = 0; o < 4; o++) {
    double t[64];
    uint64_t check = 0, counted = 0;
    for (int r = -1; r < repeats; r++) {
      for (uint32_t i = 0; i + 1 < s.count; i++) c[i] = roaring_bitmap_copy(b[i]);
      uint64_t a0 = allocs;
      uint64_t k = 0;
      double t0 = now_ns();
      for (uint32_t i = 0; i + 1 < s.count; i++) {
        ipops[o](c[i], b[i + 1]);
        k += roaring_bitmap_get_cardinality(c[i]);
      }
      double t1 = now_ns();
      if (r >= 0) {
        t[r] = t1 - t0;
        counted += allocs - a0;
      }
      check = k;
      for (uint32_t i = 0; i + 1 < s.count; i++) roaring_bitmap_free(c[i]);
    }
    report(VARIANT, "inplace", base_name(path), ip_names[o], 1000, 0, (double)counted / repeats,
           check, t);
  }
}

// Workload 2: for every bitmap, size, allocate and serialize. Then the memcpy
// of the same bytes, with the same allocations.
static void write_wl(const char *path) {
  sets s = load_sets(path);
  roaring_bitmap_t **b = build_all(&s);
  char **out = malloc(sizeof(char *) * (s.count + 1));
  double t[64], tm[64];
  uint64_t bytes = 0, check = 0;
  for (int r = -1; r < repeats; r++) {
    if (r == 0) allocs = 0;
    uint64_t total = 0;
    double t0 = now_ns();
    for (uint32_t i = 0; i < s.count; i++) {
      size_t n = roaring_bitmap_portable_size_in_bytes(b[i]);
      out[i] = malloc(n);
      allocs++;
      total += roaring_bitmap_portable_serialize(b[i], out[i]);
    }
    double t1 = now_ns();
    bytes = total;
    check = 0;
    for (uint32_t i = 0; i < s.count; i++) {
      check += (unsigned char)out[i][0];
      free(out[i]);
    }
    if (r >= 0) t[r] = t1 - t0;
  }
  report(VARIANT, "write", base_name(path), "serialize", 1, bytes,
         (double)allocs / repeats / s.count, check, t);

  size_t *len = malloc(sizeof(size_t) * (s.count + 1));
  char **src = malloc(sizeof(char *) * (s.count + 1));
  for (uint32_t i = 0; i < s.count; i++) {
    len[i] = roaring_bitmap_portable_size_in_bytes(b[i]);
    src[i] = malloc(len[i]);
    roaring_bitmap_portable_serialize(b[i], src[i]);
  }
  for (int r = -1; r < repeats; r++) {
    double t0 = now_ns();
    for (uint32_t i = 0; i < s.count; i++) {
      out[i] = malloc(len[i]);
      memcpy(out[i], src[i], len[i]);
    }
    double t1 = now_ns();
    check = 0;
    for (uint32_t i = 0; i < s.count; i++) {
      check += (unsigned char)out[i][len[i] - 1];
      free(out[i]);
    }
    if (r >= 0) tm[r] = t1 - t0;
  }
  report("memcpy", "write", base_name(path), "memcpy", 1, bytes, 1, check, tm);
}

// The cases of docs/design/direct-encoder.md (task 06b): the bytes of each
// set built as the build workload does (of_ptr, run_optimize, portable).
static void example(const char *name, const uint32_t *ids, size_t n) {
  roaring_bitmap_t *b = roaring_bitmap_of_ptr(n, ids);
  roaring_bitmap_run_optimize(b);
  printf("EXAMPLE %s ids %zu %s %zu\n", name, n, VARIANT, roaring_bitmap_portable_size_in_bytes(b));
  roaring_bitmap_free(b);
}

static void examples(void) {
  static uint32_t a[1027], z[65536];
  for (uint32_t k = 0; k < 1023; k++) a[k] = k * 65536;
  for (uint32_t d = 0; d < 4; d++) a[1023 + d] = 1023 * 65536 + d;
  example("1023-singletons-and-4-consecutive", a, 1027);
  for (uint32_t v = 0; v < 65536; v++) z[v] = v;
  example("0-to-65535", z, 65536);
  uint32_t one[] = {7}, two[] = {0, 2}, twob[] = {0, 65536}, four[] = {0, 65536, 131072, 196608};
  example("one-id", one, 1);
  example("0-and-2", two, 2);
  example("one-id-in-two-blocks", twob, 2);
  example("one-id-in-four-blocks", four, 4);
  example("no-ids", one, 0);
}

// Workload 3: from the sorted IDs to portable bytes; per = IDs.
static void build(const char *path) {
  sets s = load_sets(path);
  char **out = malloc(sizeof(char *) * (s.count + 1));
  double t[64];
  uint64_t bytes = 0, check = 0;
  for (int r = -1; r < repeats; r++) {
    if (r == 0) allocs = 0;
    uint64_t total = 0;
    double t0 = now_ns();
    for (uint32_t i = 0; i < s.count; i++) {
      roaring_bitmap_t *b = roaring_bitmap_of_ptr(s.len[i], s.val[i]);
      roaring_bitmap_run_optimize(b);
      size_t n = roaring_bitmap_portable_size_in_bytes(b);
      out[i] = malloc(n);
      allocs++;
      total += roaring_bitmap_portable_serialize(b, out[i]);
      roaring_bitmap_free(b);
    }
    double t1 = now_ns();
    bytes = total;
    check = 0;
    for (uint32_t i = 0; i < s.count; i++) {
      check += (unsigned char)out[i][0];
      free(out[i]);
    }
    if (r >= 0) t[r] = t1 - t0;
  }
  report(VARIANT, "build", base_name(path), "of_ptr+run_optimize+serialize", (double)s.total, bytes,
         (double)allocs / repeats / s.count, check, t);
}

// Cross-reading.
static void run_scripts(const char *in, const char *outp) {
  size_t n;
  uint32_t *w = read_words(in, &n);
  FILE *f = fopen(outp, "wb");
  if (!f) die("cannot write", outp);
  size_t p = 1;
  uint32_t count = w[0];
  for (uint32_t t = 0; t < count; t++) {
    roaring_bitmap_t *pool[POOL];
    for (int k = 0; k < POOL; k++) pool[k] = roaring_bitmap_create();
    uint32_t m = w[p++];
    for (uint32_t k = 0; k < m; k++, p += 3) {
      uint32_t code = w[p] & 255, a = w[p] >> 8 & 255, q = w[p] >> 16 & 255;
      uint32_t x = w[p + 1], y = w[p + 2];
      switch (code) {
        case OP_INSERT: roaring_bitmap_add(pool[a], x); break;
        case OP_REMOVE: roaring_bitmap_remove(pool[a], x); break;
        case OP_ADD_RANGE: roaring_bitmap_add_range(pool[a], x, (uint64_t)x + y); break;
        case OP_AND: case OP_OR: case OP_XOR: case OP_ANDNOT: {
          binop f2 = code == OP_AND ? roaring_bitmap_and
                   : code == OP_OR ? roaring_bitmap_or
                   : code == OP_XOR ? roaring_bitmap_xor : roaring_bitmap_andnot;
          roaring_bitmap_t *r = f2(pool[q], pool[x]);
          roaring_bitmap_free(pool[a]);
          pool[a] = r;
          break;
        }
        case OP_REMOVE_FIRST: {
          uint64_t c = roaring_bitmap_get_cardinality(pool[a]);
          uint32_t *v = malloc(sizeof(uint32_t) * (c + 1));
          roaring_bitmap_to_uint32_array(pool[a], v);
          for (uint64_t i = 0; i < c && i < x; i++) roaring_bitmap_remove(pool[a], v[i]);
          free(v);
          break;
        }
        case OP_OPTIMIZE: roaring_bitmap_run_optimize(pool[a]); break;
        default: die("bad op", in);
      }
    }
    for (int k = 0; k < POOL; k++) {
      uint32_t len = (uint32_t)roaring_bitmap_portable_size_in_bytes(pool[k]);
      char *buf = malloc(len);
      roaring_bitmap_portable_serialize(pool[k], buf);
      fwrite(&len, 4, 1, f);
      fwrite(buf, 1, len, f);
      free(buf);
      roaring_bitmap_free(pool[k]);
    }
  }
  fclose(f);
}

static void read_blobs(const char *in, const char *outp) {
  FILE *f = fopen(in, "rb");
  if (!f) die("cannot read", in);
  FILE *o = fopen(outp, "wb");
  if (!o) die("cannot write", outp);
  uint32_t len;
  while (fread(&len, 4, 1, f) == 1) {
    char *buf = malloc(len + 1);
    if (fread(buf, 1, len, f) != len) die("truncated", in);
    roaring_bitmap_t *b = roaring_bitmap_portable_deserialize_safe(buf, len);
    const char *reason = 0;
    if (!b || !roaring_bitmap_internal_validate(b, &reason)) {
      uint32_t bad = 0xffffffffu;
      fwrite(&bad, 4, 1, o);
    } else {
      uint32_t c = (uint32_t)roaring_bitmap_get_cardinality(b);
      uint32_t *v = malloc(sizeof(uint32_t) * (c + 1));
      roaring_bitmap_to_uint32_array(b, v);
      fwrite(&c, 4, 1, o);
      fwrite(v, 4, c, o);
      free(v);
    }
    if (b) roaring_bitmap_free(b);
    free(buf);
  }
  fclose(f);
  fclose(o);
}

// Task 06g part 5: loading untrusted bytes. IN holds blobs (a u32 length,
// then the bytes) that roarproof's `serialize` wrote; each pass reads every
// one with roaring_bitmap_portable_deserialize_safe, then
// roaring_bitmap_internal_validate, and frees it. Prints
//   LOAD impl input bitmaps bytes median_ns
static void load_wl(const char *in) {
  FILE *f = fopen(in, "rb");
  if (!f) die("cannot read", in);
  size_t cap = 1024, n = 0, total = 0;
  char **bufs = malloc(sizeof(char *) * cap);
  uint32_t *lens = malloc(sizeof(uint32_t) * cap);
  uint32_t len;
  while (fread(&len, 4, 1, f) == 1) {
    if (n == cap) {
      cap *= 2;
      bufs = realloc(bufs, sizeof(char *) * cap);
      lens = realloc(lens, sizeof(uint32_t) * cap);
    }
    bufs[n] = malloc(len + 1);
    if (fread(bufs[n], 1, len, f) != len) die("truncated", in);
    lens[n] = len;
    total += len;
    n++;
  }
  fclose(f);
  double t[64];
  uint64_t sink = 0;
  for (int r = 0; r <= repeats; r++) {
    double t0 = now_ns();
    for (size_t i = 0; i < n; i++) {
      roaring_bitmap_t *b = roaring_bitmap_portable_deserialize_safe(bufs[i], lens[i]);
      const char *reason = 0;
      if (!b || !roaring_bitmap_internal_validate(b, &reason)) die("bad blob", in);
      sink += b->high_low_container.size;
      roaring_bitmap_free(b);
    }
    double dt = now_ns() - t0;
    if (r > 0) t[r - 1] = dt;
  }
  stat3 s = summarize(t, repeats);
  printf("LOAD %s %s %zu %zu %.0f sink %llu\n", VARIANT, base_name(in), n, total, s.med,
         (unsigned long long)sink);
  fflush(stdout);
}

// Task 06h: the blobs of a file that roarproof's `dump` wrote.
typedef struct {
  size_t n, total;
  char **buf;
  uint32_t *len;
} blobs;

static blobs read_blob_file(const char *in) {
  FILE *f = fopen(in, "rb");
  if (!f) die("cannot read", in);
  blobs b = {0, 0, 0, 0};
  size_t cap = 1024;
  b.buf = malloc(sizeof(char *) * cap);
  b.len = malloc(sizeof(uint32_t) * cap);
  uint32_t len;
  while (fread(&len, 4, 1, f) == 1) {
    if (b.n == cap) {
      cap *= 2;
      b.buf = realloc(b.buf, sizeof(char *) * cap);
      b.len = realloc(b.len, sizeof(uint32_t) * cap);
    }
    b.buf[b.n] = malloc(len + 1);
    if (fread(b.buf[b.n], 1, len, f) != len) die("truncated", in);
    b.len[b.n] = len;
    b.total += len;
    b.n++;
  }
  fclose(f);
  return b;
}

// The checked load: portable_deserialize_safe, then internal_validate.
static roaring_bitmap_t *load_one(const char *buf, size_t len) {
  roaring_bitmap_t *b = roaring_bitmap_portable_deserialize_safe(buf, len);
  const char *reason = 0;
  if (b && !roaring_bitmap_internal_validate(b, &reason)) {
    roaring_bitmap_free(b);
    return 0;
  }
  return b;
}

// The checked open in place: portable_deserialize_size bounds the read, then
// portable_deserialize_frozen (which copies no container), then
// internal_validate. The bytes must outlive the bitmap.
static roaring_bitmap_t *open_one(const char *buf, size_t len) {
  size_t need = roaring_bitmap_portable_deserialize_size(buf, len);
  if (need == 0 || need > len) return 0;
  roaring_bitmap_t *b = roaring_bitmap_portable_deserialize_frozen(buf);
  const char *reason = 0;
  if (b && !roaring_bitmap_internal_validate(b, &reason)) {
    roaring_bitmap_free(b);
    return 0;
  }
  return b;
}

// Task 06h: workload 4 (docs/bench/PROTOCOL.md). WHAT is all, load, open or
// use. Rows (us per pass): load and open of every blob, each freed before the
// next; load_use and open_use, on sets of two or more bitmaps: every blob
// loaded or opened and kept, then the middle two intersected, then all
// freed. check: the sum of the cardinalities (from the warm-up pass), or the
// intersection's.
static void load4(const char *in, const char *what) {
  blobs bl = read_blob_file(in);
  const char *name = base_name(in);
  char input[256];
  snprintf(input, sizeof input, "%s", name);
  int all = !strcmp(what, "all");
  for (int way = 0; way < 2; way++) {
    const char *op = way ? "open" : "load";
    if (!all && strcmp(what, op)) continue;
    double t[64];
    uint64_t check = 0, counted = 0;
    for (int r = -1; r < repeats; r++) {
      uint64_t a0 = allocs, k = 0;
      double t0 = now_ns();
      for (size_t i = 0; i < bl.n; i++) {
        roaring_bitmap_t *b = way ? open_one(bl.buf[i], bl.len[i]) : load_one(bl.buf[i], bl.len[i]);
        if (!b) die("bad blob", in);
        if (r < 0) k += roaring_bitmap_get_cardinality(b);
        roaring_bitmap_free(b);
      }
      double t1 = now_ns();
      if (r < 0) check = k;
      else {
        t[r] = t1 - t0;
        counted += allocs - a0;
      }
    }
    report(VARIANT, way ? "open" : "load", input, op, 1000, bl.total, (double)counted / repeats, check, t);
  }
  int one = !strcmp(what, "load_use") || !strcmp(what, "open_use");
  if (bl.n < 2 || !(all || one || !strcmp(what, "use"))) return;
  size_t mid = bl.n / 2 - 1;
  roaring_bitmap_t **ms = malloc(sizeof(*ms) * bl.n);
  for (int way = 0; way < 2; way++) {
    // load_use or open_use alone, so that the peak memory is that way's.
    if (one && strcmp(what, way ? "open_use" : "load_use")) continue;
    double t[64];
    uint64_t check = 0, counted = 0;
    for (int r = -1; r < repeats; r++) {
      uint64_t a0 = allocs;
      double t0 = now_ns();
      for (size_t i = 0; i < bl.n; i++) {
        ms[i] = way ? open_one(bl.buf[i], bl.len[i]) : load_one(bl.buf[i], bl.len[i]);
        if (!ms[i]) die("bad blob", in);
      }
      roaring_bitmap_t *x = roaring_bitmap_and(ms[mid], ms[mid + 1]);
      check = roaring_bitmap_get_cardinality(x);
      roaring_bitmap_free(x);
      for (size_t i = 0; i < bl.n; i++) roaring_bitmap_free(ms[i]);
      double t1 = now_ns();
      if (r >= 0) {
        t[r] = t1 - t0;
        counted += allocs - a0;
      }
    }
    report(VARIANT, "use", input, way ? "open_use" : "load_use", 1000, bl.total,
           (double)counted / repeats, check, t);
  }
}

// Task 06h: the damaged files, opened in place (open_one); output as `read`.
static void read_open(const char *in, const char *outp) {
  blobs bl = read_blob_file(in);
  FILE *o = fopen(outp, "wb");
  if (!o) die("cannot write", outp);
  for (size_t i = 0; i < bl.n; i++) {
    roaring_bitmap_t *b = open_one(bl.buf[i], bl.len[i]);
    if (!b) {
      uint32_t bad = 0xffffffffu;
      fwrite(&bad, 4, 1, o);
    } else {
      uint32_t c = (uint32_t)roaring_bitmap_get_cardinality(b);
      uint32_t *v = malloc(sizeof(uint32_t) * (c + 1));
      roaring_bitmap_to_uint32_array(b, v);
      fwrite(&c, 4, 1, o);
      fwrite(v, 4, c, o);
      free(v);
      roaring_bitmap_free(b);
    }
  }
  fclose(o);
}

// Reads one portable bitmap and writes it back, run-optimized as written.
static void roundtrip(const char *in, const char *outp) {
  size_t n;
  FILE *f = fopen(in, "rb");
  if (!f) die("cannot read", in);
  char *buf = malloc(1 << 24);
  n = fread(buf, 1, 1 << 24, f);
  fclose(f);
  roaring_bitmap_t *b = roaring_bitmap_portable_deserialize_safe(buf, n);
  if (!b) die("cannot deserialize", in);
  size_t m = roaring_bitmap_portable_size_in_bytes(b);
  char *out = malloc(m);
  roaring_bitmap_portable_serialize(b, out);
  FILE *o = fopen(outp, "wb");
  if (!o) die("cannot write", outp);
  fwrite(out, 1, m, o);
  fclose(o);
  fprintf(stderr, "%s: %llu values, %zu bytes in, %zu bytes out\n", in,
          (unsigned long long)roaring_bitmap_get_cardinality(b), n, m);
}

static const char *REAL[] = {
    "census-income", "census-income_srt", "census1881", "census1881_srt",
    "dimension_003", "dimension_008", "dimension_033", "uscensus2000",
    "weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes", "wikileaks-noquotes_srt", 0};
static const char *SYNTH[] = {"sparse", "dense1", "runs", 0};

// The container kinds of each input after run_optimize (CRoaring's own
// statistics), to explain the tables: STATS name bitmaps containers
// arrays bitsets runs values array_values bitset_values run_values.
static void stats_one(const char *path) {
  sets s = load_sets(path);
  roaring_bitmap_t **b = build_all(&s);
  uint64_t n[8] = {0};
  for (uint32_t i = 0; i < s.count; i++) {
    roaring_statistics_t st;
    roaring_bitmap_statistics(b[i], &st);
    n[0] += st.n_containers;
    n[1] += st.n_array_containers;
    n[2] += st.n_bitset_containers;
    n[3] += st.n_run_containers;
    n[4] += st.cardinality;
    n[5] += st.n_values_array_containers;
    n[6] += st.n_values_bitset_containers;
    n[7] += st.n_values_run_containers;
    roaring_bitmap_free(b[i]);
  }
  printf("STATS %s %u", base_name(path), s.count);
  for (int k = 0; k < 8; k++) printf(" %llu", (unsigned long long)n[k]);
  printf("\n");
}

static void stats(const char *dir) {
  char a[4096];
  for (int k = 0; k < 2; k++)
    for (int i = 0; (k ? REAL : SYNTH)[i]; i++) {
      snprintf(a, sizeof a, "%s/%s.bin", dir, (k ? REAL : SYNTH)[i]);
      stats_one(a);
    }
}

// Every workload on every input, in one process: WHAT is all, dense,
// successive, write or build.
static void suite(const char *dir, const char *what) {
  char a[4096], b[4096];
  int all = !strcmp(what, "all");
  if (all || !strcmp(what, "dense")) {
    snprintf(a, sizeof a, "%s/dense1.bin", dir);
    snprintf(b, sizeof b, "%s/dense2.bin", dir);
    dense(a, b);
    snprintf(a, sizeof a, "%s/dense1_hot.bin", dir);
    snprintf(b, sizeof b, "%s/dense2_hot.bin", dir);
    dense(a, b);
  }
  if (all || !strcmp(what, "successive"))
    for (int i = 0; REAL[i]; i++) {
      snprintf(a, sizeof a, "%s/%s.bin", dir, REAL[i]);
      successive(a);
    }
  if (all || !strcmp(what, "inplace"))
    for (int i = 0; REAL[i]; i++) {
      snprintf(a, sizeof a, "%s/%s.bin", dir, REAL[i]);
      inplace(a);
    }
  for (int w = 0; w < 2; w++) {
    const char *name = w ? "build" : "write";
    if (!all && strcmp(what, name)) continue;
    for (int k = 0; k < 2; k++)
      for (int i = 0; (k ? REAL : SYNTH)[i]; i++) {
        snprintf(a, sizeof a, "%s/%s.bin", dir, (k ? REAL : SYNTH)[i]);
        if (w) build(a); else write_wl(a);
      }
  }
}

int main(int argc, char **argv) {
  // Timing runs use one core, as `taskset -c 2` would (BENCH_CPU overrides;
  // -1 leaves it). The cross-reading modes are not timed, and run anywhere.
  const char *cpu = getenv("BENCH_CPU");
  int c = cpu ? atoi(cpu) : 2;
  int timed = argc > 1 && strcmp(argv[1], "run") && strcmp(argv[1], "read") &&
              strcmp(argv[1], "roundtrip");
  if (c >= 0 && timed) {
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(c, &set);
    if (sched_setaffinity(0, sizeof set, &set)) die("sched_setaffinity failed", 0);
  }
  // `keepmem` first: glibc keeps freed memory instead of returning it to the
  // system (a diagnostic, not part of the protocol's runs).
  if (argc > 1 && !strcmp(argv[1], "keepmem")) {
    mallopt(M_TRIM_THRESHOLD, 1 << 30);
    mallopt(M_MMAP_THRESHOLD, 1 << 30);
    mallopt(M_TOP_PAD, 64 << 20);
    fprintf(stderr, "keepmem: trim and mmap thresholds 1 GiB\n");
    argv++;
    argc--;
  }
  if (argc > 1 && !strcmp(argv[1], "machine")) {
    // The CPU model and the kernel, for the report.
    FILE *f = fopen("/proc/cpuinfo", "r");
    char line[512];
    while (f && fgets(line, sizeof line, f))
      if (!strncmp(line, "model name", 10) || !strncmp(line, "flags", 5)) {
        fputs(line, stdout);
        if (line[0] == 'f') break;
      }
    if (f) fclose(f);
    struct utsname u;
    if (!uname(&u)) printf("kernel: %s %s %s\n", u.sysname, u.release, u.machine);
    printf("online CPUs: %ld\n", sysconf(_SC_NPROCESSORS_ONLN));
    return 0;
  }
  install_hooks();
  fprintf(stderr, "%s: croaring_hardware_support() = %d (1 AVX2, 2 AVX-512, 3 both)\n", VARIANT,
          croaring_hardware_support());
  if (argc >= 3 && argc <= 5) {
    const char *last = argv[argc - 1];
    if (strspn(last, "0123456789") == strlen(last) && strcmp(argv[1], "run") &&
        strcmp(argv[1], "read")) {
      repeats = atoi(last);
      if (repeats < 1 || repeats > 64) die("repeats must be 1 to 64", last);
      argc--;
    }
  }
  if (argc == 4 && !strcmp(argv[1], "suite")) suite(argv[2], argv[3]);
  else if (argc == 4 && !strcmp(argv[1], "dense")) dense(argv[2], argv[3]);
  else if (argc == 3 && !strcmp(argv[1], "successive")) successive(argv[2]);
  else if (argc == 3 && !strcmp(argv[1], "inplace")) inplace(argv[2]);
  else if (argc >= 4 && !strcmp(argv[1], "load4"))
    for (int i = 3; i < argc; i++) load4(argv[i], argv[2]);
  else if (argc == 4 && !strcmp(argv[1], "readopen")) read_open(argv[2], argv[3]);
  else if (argc == 3 && !strcmp(argv[1], "write")) write_wl(argv[2]);
  else if (argc == 3 && !strcmp(argv[1], "build")) build(argv[2]);
  else if (argc == 3 && !strcmp(argv[1], "stats")) stats(argv[2]);
  else if (argc >= 3 && !strcmp(argv[1], "load"))
    for (int i = 2; i < argc; i++) load_wl(argv[i]);
  else if (argc == 2 && !strcmp(argv[1], "examples")) examples();
  else if (argc == 4 && !strcmp(argv[1], "run")) run_scripts(argv[2], argv[3]);
  else if (argc == 4 && !strcmp(argv[1], "read")) read_blobs(argv[2], argv[3]);
  else if (argc == 4 && !strcmp(argv[1], "roundtrip")) roundtrip(argv[2], argv[3]);
  else {
    fprintf(stderr, "usage: see the head of croaring_harness.c\n");
    return 2;
  }
  return 0;
}
