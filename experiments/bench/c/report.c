// SPDX-License-Identifier: Apache-2.0
//
// Makes the benchmark tables (Markdown) from the harnesses' RESULT lines:
//
//   report FILE...
//
// A RESULT line is
//   RESULT impl workload input op per bytes allocs check rss_kb t1 .. tR
// with times in nanoseconds per pass. A later line for the same impl,
// workload, input and op replaces an earlier one. Each cell is the median of
// the passes, then [min–max].

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
  char impl[48], workload[16], input[32], op[48], allocs[16];
  double per, bytes, check, rss, med, min, max;
  int n;
} row;

static row rows[8192];
static int nrows;
static int best_mode;

static int cmpd(const void *a, const void *b) {
  double x = *(const double *)a, y = *(const double *)b;
  return x < y ? -1 : x > y;
}

static void parse(const char *path) {
  FILE *f = fopen(path, "r");
  if (!f) {
    fprintf(stderr, "cannot read %s\n", path);
    exit(1);
  }
  char line[8192];
  while (fgets(line, sizeof line, f)) {
    if (strncmp(line, "RESULT ", 7)) continue;
    row r;
    memset(&r, 0, sizeof r);
    char *tok[80];
    int nt = 0;
    for (char *s = strtok(line + 7, " \n"); s && nt < 80; s = strtok(0, " \n")) tok[nt++] = s;
    if (nt < 10) continue;
    snprintf(r.impl, sizeof r.impl, "%s", tok[0]);
    // roarproof's build has three ops; the direct encoder's two get rows of
    // their own.
    if (!strncmp(tok[0], "roarproof", 9) && !strncmp(tok[3], "encode_sorted", 13))
      snprintf(r.impl, sizeof r.impl, "%s-%s", tok[0], tok[3]);
    // So has Goaring's: sorted IDs straight to a file, and through a bitmap.
    if (!strncmp(tok[0], "goaring", 7) && !strncmp(tok[3], "FromSorted", 10))
      snprintf(r.impl, sizeof r.impl, "%s-FromSorted", tok[0]);
    snprintf(r.workload, sizeof r.workload, "%s", tok[1]);
    snprintf(r.input, sizeof r.input, "%s", tok[2]);
    snprintf(r.op, sizeof r.op, "%s", tok[3]);
    r.per = atof(tok[4]);
    r.bytes = atof(tok[5]);
    snprintf(r.allocs, sizeof r.allocs, "%s", tok[6]);
    r.check = atof(tok[7]);
    r.rss = atof(tok[8]);
    double t[64];
    int k = 0;
    for (int i = 9; i < nt && k < 64; i++) t[k++] = atof(tok[i]);
    qsort(t, (size_t)k, sizeof(double), cmpd);
    r.n = k;
    r.med = k % 2 ? t[k / 2] : (t[k / 2 - 1] + t[k / 2]) / 2;
    r.min = t[0];
    r.max = t[k - 1];
    int j;
    for (j = 0; j < nrows; j++)
      if (!strcmp(rows[j].impl, r.impl) && !strcmp(rows[j].workload, r.workload) &&
          !strcmp(rows[j].input, r.input) && !strcmp(rows[j].op, r.op))
        break;
    // With --best (task 06h), the row with the lower median wins, so that
    // rounds run in separate processes give each implementation its best.
    if (best_mode && j < nrows && rows[j].med <= r.med) continue;
    rows[j] = r;
    if (j == nrows) nrows++;
  }
  fclose(f);
}

static row *find(const char *impl, const char *w, const char *input, const char *op) {
  for (int j = 0; j < nrows; j++)
    if (!strcmp(rows[j].impl, impl) && !strcmp(rows[j].workload, w) &&
        !strcmp(rows[j].input, input) && (!op || !strcmp(rows[j].op, op)))
      return &rows[j];
  return 0;
}

static const char *IMPLS[] = {"roarproof", "roarproof-encode_sorted", "roarproof-encode_sorted_checked",
                              "roarproof-avx512", "roarproof-avx512-encode_sorted",
                              "c-encoder", "c-encoder-scalar", "croaring-avx2", "croaring-default", "roaring-rs", "goaring",
                              "goaring-FromSorted", "go", "croaring-avx2-v3", "croaring-default-v3",
                              "roaring-rs-v3", "goaring-v3", "goaring-v3-FromSorted", "go-v3",
                              "memcpy", 0};

// The direct encoder (task 06b), in Rattle or in C: its files are the planned
// ones, never larger than another writer's.
static int is_planned(const char *impl) {
  return (!strncmp(impl, "roarproof", 9) && strstr(impl, "encode_sorted")) || !strncmp(impl, "c-encoder", 9);
}

// Another project's library, as opposed to ours or memcpy, by the calls that
// the protocol counts: each library builds in one way, so Goaring's second one
// is only reported.
static int is_library(const char *impl) {
  return strcmp(impl, "memcpy") && strncmp(impl, "roarproof", 9) && strncmp(impl, "c-encoder", 9) &&
         !strstr(impl, "-FromSorted");
}
static const char *OPS[] = {"and", "and_count", "or", "xor", "andnot", 0};
static const char *SYNTH[] = {"sparse", "dense1", "runs", 0};
static const char *REAL[] = {"census-income", "census-income_srt", "census1881", "census1881_srt",
                             "dimension_003", "dimension_008", "dimension_033", "uscensus2000",
                             "weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes",
                             "wikileaks-noquotes_srt", 0};

static void cell(double med, double lo, double hi) {
  if (isnan(med)) {
    printf(" — |");
    return;
  }
  int prec = med >= 100 ? 0 : med >= 10 ? 1 : med >= 1 ? 2 : 3;
  printf(" %.*f [%.*f–%.*f] |", prec, med, prec, lo, prec, hi);
}

// Workload 1, synthetic: ns per container pair. `synthetic` is the protocol's
// 256 pairs (6 MiB touched per operation); `hot` is the first pair alone,
// which stays in the cache.
static void dense_table(const char *which) {
  printf("\n#### 1. Dense intersections, %s (ns per container pair)\n\n",
         strcmp(which, "hot") ? "synthetic, 256 pairs" : "one pair, in the cache (`hot`)");
  printf("| Implementation | and | and count | or | xor | andnot |\n|---|---|---|---|---|---|\n");
  double best[5];
  for (int o = 0; o < 5; o++) best[o] = INFINITY;
  for (int i = 0; IMPLS[i]; i++)
    for (int o = 0; OPS[o]; o++) {
      row *r = find(IMPLS[i], "dense", which, OPS[o]);
      if (r && r->med / r->per < best[o]) best[o] = r->med / r->per;
    }
  for (int i = 0; IMPLS[i]; i++) {
    if (!find(IMPLS[i], "dense", which, 0)) continue;
    printf("| %s |", IMPLS[i]);
    for (int o = 0; OPS[o]; o++) {
      row *r = find(IMPLS[i], "dense", which, OPS[o]);
      if (r) cell(r->med / r->per, r->min / r->per, r->max / r->per);
      else cell(NAN, 0, 0);
    }
    printf("\n");
  }
  row *r = find("roarproof", "dense", which, "and");
  if (r) {
    printf("| roarproof ÷ fastest |");
    for (int o = 0; OPS[o]; o++) {
      row *q = find("roarproof", "dense", which, OPS[o]);
      if (q) printf(" %.2f× |", q->med / q->per / best[o]);
      else printf(" — |");
    }
    printf("\n");
  }
  printf("\nAllocations per operation:");
  for (int i = 0; IMPLS[i]; i++) {
    row *q = find(IMPLS[i], "dense", which, "and");
    if (q) printf(" %s %s;", IMPLS[i], q->allocs);
  }
  printf(" checks (cardinalities):");
  for (int o = 0; OPS[o]; o++) {
    row *q = find("croaring-avx2", "dense", which, OPS[o]);
    if (q) printf(" %s %.0f", OPS[o], q->check);
  }
  printf(".\n");
}

// Workload 1, real data: microseconds per pass of op(B[i], B[i+1]).
static void successive_table(void) {
  for (int o = 0; OPS[o]; o++) {
    printf("\n#### 1. Successive `%s` on real data (µs per pass; all container kinds)\n\n", OPS[o]);
    printf("| Data set |");
    for (int i = 0; IMPLS[i]; i++)
      if (find(IMPLS[i], "successive", "census1881", 0)) printf(" %s |", IMPLS[i]);
    printf(" roarproof ÷ fastest |\n|---|");
    for (int i = 0; IMPLS[i]; i++)
      if (find(IMPLS[i], "successive", "census1881", 0)) printf("---|");
    printf("---|\n");
    for (int d = 0; REAL[d]; d++) {
      printf("| %s |", REAL[d]);
      double best = INFINITY, ours = NAN;
      for (int i = 0; IMPLS[i]; i++) {
        if (!find(IMPLS[i], "successive", "census1881", 0)) continue;
        row *r = find(IMPLS[i], "successive", REAL[d], OPS[o]);
        if (!r) {
          cell(NAN, 0, 0);
          continue;
        }
        cell(r->med / 1000, r->min / 1000, r->max / 1000);
        if (r->med < best) best = r->med;
        if (!strcmp(IMPLS[i], "roarproof")) ours = r->med;
      }
      if (isnan(ours)) printf(" — |\n");
      else printf(" %.2f× |\n", ours / best);
    }
  }
}

static const char **INPUTS_W[] = {SYNTH, REAL};

// Workloads 2 and 3: per input, plus "real data" totals over the 12 sets.
static double value(const char *impl, const char *w, const char *input, int which) {
  // which: 0 median, 1 min, 2 max. Write: GB/s. Build: ns per ID.
  if (!strcmp(input, "real")) {
    double t = 0, b = 0, per = 0;
    for (int d = 0; REAL[d]; d++) {
      row *r = find(impl, w, REAL[d], 0);
      if (!r) return NAN;
      t += which == 0 ? r->med : which == 1 ? r->min : r->max;
      b += r->bytes;
      per += r->per;
    }
    return !strcmp(w, "write") ? b / t : t / per;
  }
  row *r = find(impl, w, input, 0);
  if (!r) return NAN;
  double t = which == 0 ? r->med : which == 1 ? r->min : r->max;
  return !strcmp(w, "write") ? r->bytes / t : t / r->per;
}

static void wl_table(const char *w) {
  int write = !strcmp(w, "write");
  printf("\n#### %s\n\n", write ? "2. Writing an existing bitmap (output GB/s)"
                                : "3. Building an index (ns per ID)");
  const char *cols[] = {"dense1", "sparse", "runs", "real", 0};
  const char *names[] = {"bitset-heavy (dense1)", "array-heavy (sparse)", "run-heavy (runs)",
                         "real data (12 sets)"};
  printf("| Implementation |");
  for (int c = 0; cols[c]; c++) printf(" %s |", names[c]);
  printf("\n|---|---|---|---|---|\n");
  for (int i = 0; IMPLS[i]; i++) {
    if (!find(IMPLS[i], w, "dense1", 0)) continue;
    printf("| %s |", IMPLS[i]);
    for (int c = 0; cols[c]; c++)
      cell(value(IMPLS[i], w, cols[c], 0), value(IMPLS[i], w, cols[c], write ? 2 : 1),
           value(IMPLS[i], w, cols[c], write ? 1 : 2));
    printf("\n");
  }
  // Each of ours against the fastest library; the Rattle encoder against its
  // C port.
  const char *ours_names[] = {"roarproof", "roarproof-encode_sorted", "roarproof-encode_sorted_checked",
                              "c-encoder", "c-encoder-scalar", 0};
  for (int o = 0; ours_names[o]; o++) {
    if (!find(ours_names[o], w, "dense1", 0)) continue;
    printf("| %s ÷ fastest library |", ours_names[o]);
    for (int c = 0; cols[c]; c++) {
      double best = write ? 0 : INFINITY;
      for (int i = 0; IMPLS[i]; i++) {
        if (!is_library(IMPLS[i])) continue;
        double v = value(IMPLS[i], w, cols[c], 0);
        if (isnan(v)) continue;
        if (write ? v > best : v < best) best = v;
      }
      double ours = value(ours_names[o], w, cols[c], 0);
      double ratio = write ? best / ours : ours / best;
      if (isnan(ours)) printf(" — |");
      else if (ratio >= 1) printf(" %.2f× slower |", ratio);
      else printf(" %.2f× faster |", 1 / ratio);
    }
    printf("\n");
  }
  const char *ports[] = {"c-encoder", "c-encoder-scalar", 0};
  for (int p = 0; ports[p]; p++) {
    if (!find("roarproof-encode_sorted", w, "dense1", 0) || !find(ports[p], w, "dense1", 0)) continue;
    printf("| roarproof-encode_sorted ÷ %s |", ports[p]);
    for (int c = 0; cols[c]; c++) {
      double ratio = value("roarproof-encode_sorted", w, cols[c], 0) / value(ports[p], w, cols[c], 0);
      if (isnan(ratio)) printf(" — |");
      else printf(" %.2f× |", ratio);
    }
    printf("\n");
  }

  // Bytes, allocations and peak memory, per input.
  printf("\nOutput bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):\n\n");
  printf("| Input | Implementation | bytes | excess | allocations | peak RSS |\n|---|---|---|---|---|---|\n");
  for (int k = 0; k < 2; k++)
    for (int d = 0; INPUTS_W[k][d]; d++) {
      double smallest = INFINITY;
      for (int i = 0; IMPLS[i]; i++) {
        row *r = find(IMPLS[i], w, INPUTS_W[k][d], 0);
        if (r && strcmp(IMPLS[i], "memcpy") && r->bytes < smallest) smallest = r->bytes;
      }
      for (int i = 0; IMPLS[i]; i++) {
        row *r = find(IMPLS[i], w, INPUTS_W[k][d], 0);
        if (!r || !strcmp(IMPLS[i], "memcpy")) continue;
        printf("| %s | %s | %.0f | %+.0f | %s | %.0f |\n", INPUTS_W[k][d], IMPLS[i], r->bytes,
               r->bytes - smallest, r->allocs, r->rss / 1024);
      }
    }
}

// The results are used: every implementation must report the same check (a
// cardinality, or a sum of cardinalities) for each operation, and the same
// output size for each write and build, except that the direct encoder's
// planned files may be smaller than another writer's (never larger).
// Task 06h: rows whose checks are compared with each other. The in-place
// operations' with the usual ones (by op); a load's with an open's (the sum
// of the cardinalities, whatever the op).
static const char *family(const char *w) {
  if (!strcmp(w, "inplace") || !strcmp(w, "reuse")) return "successive";
  if (!strcmp(w, "open")) return "load";
  return w;
}

static void checks(void) {
  int compared = 0, bad = 0;
  for (int j = 0; j < nrows; j++) {
    row *a = &rows[j];
    for (int k = 0; k < j; k++) {
      row *b = &rows[k];
      if (strcmp(family(a->workload), family(b->workload)) || strcmp(a->input, b->input)) continue;
      int byop = !strcmp(a->workload, "dense") || !strcmp(family(a->workload), "successive");
      int counted = byop || !strcmp(family(a->workload), "load") || !strcmp(a->workload, "use");
      if (byop && strcmp(a->op, b->op)) continue;
      if (!counted && (!strcmp(a->impl, "memcpy") || !strcmp(b->impl, "memcpy"))) continue;
      compared++;
      double x = counted ? a->check : a->bytes, y = counted ? b->check : b->bytes;
      int pa = !counted && is_planned(a->impl), pb = !counted && is_planned(b->impl);
      int wrong = pa == pb ? x != y : pa ? x > y : y > x;
      if (wrong) {
        bad++;
        printf("MISMATCH %s %s %s: %s %.0f, %s %.0f\n", a->workload, a->input, a->op, a->impl, x,
               b->impl, y);
      }
    }
  }
  printf("\nResult checks: %d pairs of implementations compared, %d mismatches.\n", compared, bad);
}

// `report --values FILE`: how many results a `read` wrote, how many it
// refused, and how many values in all.
static int values_summary(const char *path) {
  FILE *f = fopen(path, "rb");
  if (!f) return 1;
  unsigned n;
  unsigned long long results = 0, refused = 0, values = 0, empty = 0;
  while (fread(&n, 4, 1, f) == 1) {
    results++;
    if (n == 0xffffffffu) {
      refused++;
      continue;
    }
    if (n == 0) empty++;
    values += n;
    if (fseek(f, 4L * n, SEEK_CUR)) return 1;
  }
  fclose(f);
  printf("%s: %llu results, %llu refused, %llu empty, %llu values\n", path, results, refused, empty,
         values);
  return 0;
}

// `report --blobs A B`: how many of two writers' results are byte for byte
// the same, and their total sizes.
static int blobs_compare(const char *pa, const char *pb) {
  FILE *a = fopen(pa, "rb"), *b = fopen(pb, "rb");
  if (!a || !b) return 1;
  unsigned la, lb;
  unsigned long long n = 0, same = 0, sa = 0, sb = 0, smaller_a = 0, smaller_b = 0;
  static char x[1 << 20], y[1 << 20];
  while (fread(&la, 4, 1, a) == 1 && fread(&lb, 4, 1, b) == 1) {
    if (la > sizeof x || lb > sizeof y) return 1;
    if (fread(x, 1, la, a) != la || fread(y, 1, lb, b) != lb) return 1;
    n++;
    sa += la;
    sb += lb;
    if (la == lb && !memcmp(x, y, la)) same++;
    if (la < lb) smaller_a++;
    if (lb < la) smaller_b++;
  }
  printf("%s vs %s: %llu results, %llu byte for byte the same; %llu vs %llu bytes; "
         "smaller in the first %llu times, in the second %llu times\n",
         pa, pb, n, same, sa, sb, smaller_a, smaller_b);
  return 0;
}

// `report --ratios WORKLOAD OURS FILE...` (task 06d): for each of the 15
// inputs of workload 2 or 3, the median time of implementation OURS (µs per
// pass for write, ns per ID for build), the fastest library build's, and their
// ratio; then the geometric mean of the ratios, as the protocol's overall
// number counts them (times, not GB/s). For build, also against the C port.
static void ratio_row(const char *w, const char *ours, const char *input, const char *against,
                      double *logsum, int *n) {
  row *o = find(ours, w, input, 0);
  if (!o) return;
  double scale = !strcmp(w, "write") ? 1000 : o->per;
  double best = INFINITY;
  const char *bi = "—";
  for (int i = 0; IMPLS[i]; i++) {
    if (against ? strcmp(IMPLS[i], against) : !is_library(IMPLS[i])) continue;
    row *r = find(IMPLS[i], w, input, 0);
    if (r && r->med / scale < best) {
      best = r->med / scale;
      bi = IMPLS[i];
    }
  }
  printf("| %s |", input);
  cell(o->med / scale, o->min / scale, o->max / scale);
  if (isinf(best)) {
    printf(" — | — | — |\n");
    return;
  }
  double ratio = o->med / scale / best;
  printf(" %s | %.4g | %.3f |\n", bi, best, ratio);
  *logsum += log(ratio);
  (*n)++;
}

static int ratios(const char *w, const char *ours, const char *against) {
  printf("\n%s against %s, workload %s (%s)\n\n", ours, against ? against : "the fastest library build", w,
         !strcmp(w, "write") ? "µs per pass" : "ns per ID");
  printf("| Input | %s | fastest | its time | ratio |\n|---|---|---|---|---|\n", ours);
  double logsum = 0;
  int n = 0;
  for (int k = 0; k < 2; k++)
    for (int d = 0; INPUTS_W[k][d]; d++) ratio_row(w, ours, INPUTS_W[k][d], against, &logsum, &n);
  if (n) printf("\nGeometric mean of the ratio over %d inputs: %.3f\n", n, exp(logsum / n));
  return 0;
}

// `report --compare BEFORE AFTER [LIBRARY FILE...]` (task 06g): roarproof's
// median in two runs of the suite, row by row, with after ÷ before, and,
// given the libraries' files, after ÷ the fastest library build. Then the
// geometric means of both, per workload and over all rows. For build, the
// row is `encode_sorted`.
static double lib_best(const row *o) {
  double best = INFINITY;
  for (int j = 0; j < nrows; j++) {
    const row *r = &rows[j];
    if (!is_library(r->impl) || !strncmp(r->impl, "B:", 2) || strcmp(r->workload, o->workload) || strcmp(r->input, o->input)) continue;
    if (strcmp(o->workload, "build") && strcmp(r->op, o->op)) continue;
    if (r->med / r->per < best) best = r->med / r->per;
  }
  return best;
}

static int compare(int argc, char **argv) {
  parse(argv[2]);
  for (int j = 0; j < nrows; j++) {
    char buf[32];
    snprintf(buf, sizeof buf, "B:%s", rows[j].impl);
    snprintf(rows[j].impl, sizeof rows[j].impl, "%s", buf);
  }
  for (int i = 3; i < argc; i++) parse(argv[i]);
  const char *W[] = {"dense", "successive", "write", "build", 0};
  double all_ab = 0, all_lib = 0;
  int n_ab = 0, n_lib = 0;
  printf("| workload | input | op | before | after | after ÷ before | after ÷ fastest library |\n");
  printf("|---|---|---|---|---|---|---|\n");
  for (int w = 0; W[w]; w++) {
    double s_ab = 0, s_lib = 0;
    int c_ab = 0, c_lib = 0;
    for (int j = 0; j < nrows; j++) {
      row *b = &rows[j];
      if (strncmp(b->impl, "B:", 2) || strcmp(b->workload, W[w])) continue;
      const char *ours = b->impl + 2;
      if (!strcmp(W[w], "build") ? strcmp(ours, "roarproof-encode_sorted") : strcmp(ours, "roarproof")) continue;
      row *a = find(ours, b->workload, b->input, b->op);
      if (!a) continue;
      double ab = a->med / b->med;
      double best = lib_best(a);
      printf("| %s | %s | %s | %.4g | %.4g | %.3f |", W[w], b->input, b->op, b->med / b->per, a->med / a->per, ab);
      s_ab += log(ab);
      c_ab++;
      if (!isinf(best)) {
        double lr = a->med / a->per / best;
        printf(" %.3f |\n", lr);
        s_lib += log(lr);
        c_lib++;
      } else {
        printf(" — |\n");
      }
    }
    if (c_ab) printf("\n%s: after ÷ before geomean %.3f over %d rows", W[w], exp(s_ab / c_ab), c_ab);
    if (c_lib) printf("; after ÷ fastest library geomean %.3f over %d", exp(s_lib / c_lib), c_lib);
    if (c_ab) printf("\n\n");
    all_ab += s_ab;
    n_ab += c_ab;
    all_lib += s_lib;
    n_lib += c_lib;
  }
  if (n_ab) printf("All: after ÷ before geomean %.3f over %d rows", exp(all_ab / n_ab), n_ab);
  if (n_lib) printf("; after ÷ fastest library geomean %.3f over %d", exp(all_lib / n_lib), n_lib);
  printf("\n");
  return 0;
}

// ---- Task 06h: in place, loading, and the overall number. ----

static const char *OPS4[] = {"and", "or", "xor", "andnot", 0};

// Successive operations in place: each library's in-place time beside
// roarproof's usual one (it has no in-place calls).
static void inplace_table(void) {
  if (!find("croaring-avx2", "inplace", "census1881", 0) && !find("go", "inplace", "census1881", 0)) return;
  for (int o = 0; OPS4[o]; o++) {
    printf("\n#### 1. Successive `%s` in place (µs per pass; roarproof's usual call)\n\n", OPS4[o]);
    printf("| Data set | roarproof |");
    for (int i = 0; IMPLS[i]; i++)
      if (find(IMPLS[i], "inplace", "census1881", 0)) printf(" %s |", IMPLS[i]);
    printf(" roarproof ÷ fastest in place | roarproof ÷ fastest of either |\n|---|---|");
    for (int i = 0; IMPLS[i]; i++)
      if (find(IMPLS[i], "inplace", "census1881", 0)) printf("---|");
    printf("---|---|\n");
    for (int d = 0; REAL[d]; d++) {
      row *ours = find("roarproof", "successive", REAL[d], OPS4[o]);
      printf("| %s |", REAL[d]);
      if (ours) cell(ours->med / 1000, ours->min / 1000, ours->max / 1000);
      else cell(NAN, 0, 0);
      double best_ip = INFINITY, best = INFINITY;
      for (int i = 0; IMPLS[i]; i++) {
        if (!find(IMPLS[i], "inplace", "census1881", 0)) continue;
        row *r = find(IMPLS[i], "inplace", REAL[d], OPS4[o]);
        if (!r) {
          cell(NAN, 0, 0);
          continue;
        }
        cell(r->med / 1000, r->min / 1000, r->max / 1000);
        if (r->med < best_ip) best_ip = r->med;
        row *u = find(IMPLS[i], "successive", REAL[d], OPS4[o]);
        double m = u && u->med < r->med ? u->med : r->med;
        if (m < best) best = m;
      }
      if (!ours) printf(" — | — |\n");
      else printf(" %.2f× | %.2f× |\n", ours->med / best_ip, ours->med / best);
    }
  }
}

// Loading (workload 4): `load` rows, `open` rows (roaring-rs, which has no
// open, shows its load, marked *), and the `use` rows.
static void load_tables(void) {
  if (!find("roarproof", "load", "census1881", 0)) return;
  const char *W[] = {"load", "open", 0};
  for (int w = 0; W[w]; w++) {
    printf("\n#### 4. %s (µs per pass over every bitmap of the input)\n\n",
           w ? "Opening a file in place (not counted)" : "Loading a file, checked, copying");
    printf("| Input | bytes |");
    for (int i = 0; IMPLS[i]; i++)
      if (find(IMPLS[i], "load", "census1881", 0)) printf(" %s |", IMPLS[i]);
    printf(" roarproof ÷ fastest |\n|---|---|");
    for (int i = 0; IMPLS[i]; i++)
      if (find(IMPLS[i], "load", "census1881", 0)) printf("---|");
    printf("---|\n");
    for (int k = 0; k < 2; k++)
      for (int d = 0; INPUTS_W[k][d]; d++) {
        const char *in = INPUTS_W[k][d];
        row *ours = find("roarproof", W[w], in, 0);
        printf("| %s | %.0f |", in, ours ? ours->bytes : NAN);
        double best = INFINITY;
        for (int i = 0; IMPLS[i]; i++) {
          if (!find(IMPLS[i], "load", "census1881", 0)) continue;
          row *r = find(IMPLS[i], W[w], in, 0);
          int star = 0;
          if (!r && w) {
            r = find(IMPLS[i], "load", in, 0);
            star = 1;
          }
          if (!r) {
            cell(NAN, 0, 0);
            continue;
          }
          printf(" %s%.*f [%.*f–%.*f] |", star ? "*" : "", r->med >= 100000 ? 0 : 1, r->med / 1000,
                 r->min >= 100000 ? 0 : 1, r->min / 1000, r->max >= 100000 ? 0 : 1, r->max / 1000);
          if (is_library(IMPLS[i]) && r->med < best) best = r->med;
        }
        if (ours) printf(" %.2f× |\n", ours->med / best);
        else printf(" — |\n");
      }
  }
  printf("\n#### 4. Open many, use one: every bitmap read, then the middle two intersected (µs per pass)\n\n");
  printf("| Set | way |");
  for (int i = 0; IMPLS[i]; i++)
    if (find(IMPLS[i], "use", "census1881", 0)) printf(" %s |", IMPLS[i]);
  printf("\n|---|---|");
  for (int i = 0; IMPLS[i]; i++)
    if (find(IMPLS[i], "use", "census1881", 0)) printf("---|");
  printf("\n");
  const char *U[] = {"load_use", "open_use", 0};
  for (int d = 0; REAL[d]; d++)
    for (int u = 0; U[u]; u++) {
      printf("| %s | %s |", REAL[d], U[u]);
      for (int i = 0; IMPLS[i]; i++) {
        if (!find(IMPLS[i], "use", "census1881", 0)) continue;
        row *r = find(IMPLS[i], "use", REAL[d], U[u]);
        if (r) cell(r->med / 1000, r->min / 1000, r->max / 1000);
        else cell(NAN, 0, 0);
      }
      printf("\n");
    }
}

// Does library build `impl` belong to `against`? NULL: any library build;
// "=NAME": that build only; else a family prefix ("croaring", "roaring-rs",
// "goaring", "go" for the legacy Go library), which takes in its -v3 build and,
// for CRoaring, both builds.
static const char *op_filter;  // overall(): only rows of this op, if set

static int belongs(const char *impl, const char *against) {
  if (!is_library(impl) || !strncmp(impl, "B:", 2)) return 0;
  if (!against) return 1;
  if (against[0] == '=') return !strcmp(impl, against + 1);
  size_t n = strlen(against);
  return !strncmp(impl, against, n) && (impl[n] == 0 || impl[n] == '-');
}

// The protocol's overall number over the comparisons of the workloads in
// `ws` (dense counts its synthetic and hot rows): the geometric mean of our
// median over the fastest library build's that `against` allows. With
// `inplace`, the successive rows take each library's faster call, usual or in
// place. `ours` is roarproof's impl (build: OURS-encode_sorted).
static double overall(const char *ours, const char **ws, const char *against, int inplace, int *n, int *wins) {
  double s = 0;
  *n = 0;
  *wins = 0;
  char ours_build[64];
  snprintf(ours_build, sizeof ours_build, "%s-encode_sorted", ours);
  for (int j = 0; j < nrows; j++) {
    row *o = &rows[j];
    int in = 0;
    for (int w = 0; ws[w]; w++)
      if (!strcmp(o->workload, ws[w])) in = 1;
    if (!in) continue;
    if (op_filter && strcmp(o->op, op_filter)) continue;
    int build = !strcmp(o->workload, "build");
    if (strcmp(o->impl, build ? ours_build : ours)) continue;
    if (!strcmp(o->workload, "dense") && strcmp(o->input, "synthetic") && strcmp(o->input, "hot")) continue;
    int byop = !strcmp(o->workload, "dense") || !strcmp(o->workload, "successive");
    double best = INFINITY;
    for (int k = 0; k < nrows; k++) {
      row *r = &rows[k];
      if (!belongs(r->impl, against) || strcmp(r->input, o->input)) continue;
      int same = !strcmp(r->workload, o->workload);
      int ip = inplace && !strcmp(o->workload, "successive") && !strcmp(r->workload, "inplace");
      if (!same && !ip) continue;
      if (byop && strcmp(r->op, o->op)) continue;
      // A result that disagrees with ours can't count (task 06h).
      if ((byop || !strcmp(o->workload, "load")) && r->check != o->check) continue;
      if (r->med / r->per < best) best = r->med / r->per;
    }
    if (isinf(best)) continue;
    double ratio = o->med / o->per / best;
    s += log(ratio);
    (*n)++;
    if (ratio < 1) (*wins)++;
  }
  return *n ? exp(s / *n) : NAN;
}

static int overall_tables(const char *ours) {
  checks();
  const char *dense_w[] = {"dense", 0}, *succ[] = {"successive", 0}, *wr[] = {"write", 0},
             *bu[] = {"build", 0}, *lo[] = {"load", 0},
             *all100[] = {"dense", "successive", "write", "build", 0},
             *all115[] = {"dense", "successive", "write", "build", "load", 0};
  struct {
    const char *name, **ws;
    int ip;
  } sets[] = {{"dense (synthetic and hot)", dense_w, 0}, {"successive (real data)", succ, 0},
              {"successive, with in place", succ, 1}, {"write", wr, 0}, {"build (encode_sorted)", bu, 0},
              {"load", lo, 0}, {"**all 100**", all100, 0}, {"**all 100, with in place**", all100, 1},
              {"**all 115 (with load)**", all115, 0}, {"**all 115, with in place**", all115, 1}};
  const char *against[] = {0, "croaring", "roaring-rs", "goaring", "go", "=croaring-avx2",
                           "=croaring-default", "=croaring-avx2-v3", "=croaring-default-v3", "=roaring-rs",
                           "=roaring-rs-v3", "=goaring", "=goaring-v3", "=go", "=go-v3"};
  int na = sizeof against / sizeof *against;
  printf("\n#### Overall: geometric mean of %s's median ÷ the library's (below 1: faster)\n\n", ours);
  printf("| Comparisons | n | wins | ÷ fastest |");
  for (int a = 1; a < na; a++) printf(" ÷ %s |", against[a][0] == '=' ? against[a] + 1 : against[a]);
  printf("\n|---|---|---|---|");
  for (int a = 1; a < na; a++) printf("---|");
  printf("\n");
  for (size_t s = 0; s < sizeof sets / sizeof *sets; s++) {
    int n, wins;
    double g = overall(ours, sets[s].ws, 0, sets[s].ip, &n, &wins);
    if (!n) continue;
    printf("| %s | %d | %d | %.3f |", sets[s].name, n, wins, g);
    for (int a = 1; a < na; a++) {
      int n2, w2;
      double h = overall(ours, sets[s].ws, against[a], sets[s].ip, &n2, &w2);
      if (n2) printf(" %.3f |", h);
      else printf(" — |");
    }
    printf("\n");
  }
  // The successive rows by operation, usual calls and with in place.
  printf("\nSuccessive operations on the 12 real sets, by operation:\n\n");
  printf("| op | ÷ fastest | wins | ÷ fastest, with in place | wins | ÷ croaring | ÷ roaring-rs | ÷ goaring | ÷ go |\n");
  printf("|---|---|---|---|---|---|---|---|---|\n");
  for (int o = 0; OPS[o]; o++) {
    op_filter = OPS[o];
    int n, w, n2, w2, n3, w3;
    double g = overall(ours, succ, 0, 0, &n, &w), h = overall(ours, succ, 0, 1, &n2, &w2);
    printf("| %s | %.3f | %d/%d | %.3f | %d/%d |", OPS[o], g, w, n, h, w2, n2);
    const char *fam[] = {"croaring", "roaring-rs", "goaring", "go"};
    for (int f = 0; f < 4; f++) {
      double r = overall(ours, succ, fam[f], 0, &n3, &w3);
      if (n3) printf(" %.3f |", r);
      else printf(" — |");
    }
    printf("\n");
  }
  op_filter = 0;
  return 0;
}

// `report --rows OURS FILE...`: every comparison of the overall number, one
// per line, with the fastest library build and the ratio (usual calls).
static int rows_table(const char *ours) {
  const char *ws[] = {"dense", "successive", "write", "build", "load", 0};
  char ours_build[64];
  snprintf(ours_build, sizeof ours_build, "%s-encode_sorted", ours);
  printf("| workload | input | op | ours | fastest | its time | ratio | fastest with in place | ratio |\n");
  printf("|---|---|---|---|---|---|---|---|---|\n");
  for (int w = 0; ws[w]; w++)
    for (int j = 0; j < nrows; j++) {
      row *o = &rows[j];
      int build = !strcmp(ws[w], "build");
      if (strcmp(o->workload, ws[w]) || strcmp(o->impl, build ? ours_build : ours)) continue;
      if (!strcmp(o->workload, "dense") && strcmp(o->input, "synthetic") && strcmp(o->input, "hot")) continue;
      int byop = !strcmp(o->workload, "dense") || !strcmp(o->workload, "successive");
      double best = INFINITY, best2 = INFINITY;
      const char *bi = "—", *bi2 = "—";
      for (int k = 0; k < nrows; k++) {
        row *r = &rows[k];
        if (!belongs(r->impl, 0) || strcmp(r->input, o->input)) continue;
        int same = !strcmp(r->workload, o->workload);
        int ip = !strcmp(o->workload, "successive") && !strcmp(r->workload, "inplace");
        if (!same && !ip) continue;
        if (byop && strcmp(r->op, o->op)) continue;
        if ((byop || !strcmp(o->workload, "load")) && r->check != o->check) continue;
        double v = r->med / r->per;
        if (same && v < best) {
          best = v;
          bi = r->impl;
        }
        if (v < best2) {
          best2 = v;
          bi2 = ip ? r->impl : r->impl;
          if (ip) {
            static char b[64];
            snprintf(b, sizeof b, "%s (in place)", r->impl);
            bi2 = b;
          }
        }
      }
      printf("| %s | %s | %s | %.4g | %s | %.4g | %.3f | %s | %.3f |\n", o->workload, o->input, o->op,
             o->med / o->per, bi, best, o->med / o->per / best, bi2, o->med / o->per / best2);
    }
  return 0;
}

// `report --pair A B FILE...`: A's median ÷ B's, row by row where both have
// it (for build, A's encode_sorted row), with geometric means per workload.
static int pair_table(const char *a, const char *b) {
  const char *ws[] = {"dense", "successive", "write", "build", "load", 0};
  char a_build[64];
  snprintf(a_build, sizeof a_build, "%s-encode_sorted", a);
  printf("| workload | input | op | %s | %s | ratio |\n|---|---|---|---|---|---|\n", a, b);
  for (int w = 0; ws[w]; w++) {
    double s = 0;
    int n = 0;
    for (int j = 0; j < nrows; j++) {
      row *o = &rows[j];
      int build = !strcmp(ws[w], "build");
      if (strcmp(o->workload, ws[w]) || strcmp(o->impl, build ? a_build : a)) continue;
      int byop = !strcmp(o->workload, "dense") || !strcmp(o->workload, "successive");
      char b_build[64];
      snprintf(b_build, sizeof b_build, "%s-encode_sorted", b);
      const char *bi = build && !strncmp(b, "roarproof", 9) ? b_build : b;
      row *r = find(bi, o->workload, o->input, byop ? o->op : 0);
      if (!r) continue;
      double ratio = o->med / o->per / (r->med / r->per);
      printf("| %s | %s | %s | %.4g | %.4g | %.3f |\n", o->workload, o->input, o->op, o->med / o->per,
             r->med / r->per, ratio);
      s += log(ratio);
      n++;
    }
    if (n) printf("| **%s** | geomean over %d | | | | **%.3f** |\n", ws[w], n, exp(s / n));
  }
  return 0;
}

// `report --reuse-gain FILE...`: what writing over an earlier result saves
// Goaring, the one library that can: per operation, the geometric mean over the 12
// sets of its time that way ÷ its usual time, and roarproof's ÷ its time that way.
static double best_of(const char *fam, const char *w, const char *in, const char *op);
static int reuse_gain(void) {
  printf("| op | goaring, over an old result ÷ usual | roarproof ÷ goaring, over an old result |\n|---|---|---|\n");
  for (int o = 0; OPS4[o]; o++) {
    double s = 0, t = 0;
    int n = 0;
    for (int d = 0; REAL[d]; d++) {
      double re = best_of("goaring", "reuse", REAL[d], OPS4[o]);
      double us = best_of("goaring", "successive", REAL[d], OPS4[o]);
      row *ours = find("roarproof", "successive", REAL[d], OPS4[o]);
      if (isinf(re) || isinf(us) || !ours) continue;
      s += log(re / us);
      t += log(ours->med / re);
      n++;
    }
    if (n) printf("| %s | %.3f | %.3f |\n", OPS4[o], exp(s / n), exp(t / n));
  }
  return 0;
}

// `report --inplace-gain FILE...`: per operation, the geometric mean over the
// 12 sets of the fastest in-place time ÷ the fastest usual time, over every
// library build, and per library (each at its faster build): what an
// in-place call saves the libraries that have one.
static double best_of(const char *fam, const char *w, const char *in, const char *op) {
  double best = INFINITY;
  for (int j = 0; j < nrows; j++) {
    row *r = &rows[j];
    if (!belongs(r->impl, fam) || strcmp(r->workload, w) || strcmp(r->input, in) || strcmp(r->op, op)) continue;
    if (r->med < best) best = r->med;
  }
  return best;
}

static int inplace_gain(void) {
  const char *fams[] = {0, "croaring", "roaring-rs", "goaring", "go"};
  printf("| op | all builds | croaring | roaring-rs | goaring | go |\n|---|---|---|---|---|---|\n");
  for (int o = 0; OPS4[o]; o++) {
    printf("| %s |", OPS4[o]);
    for (int f = 0; f < 5; f++) {
      double s = 0;
      int n = 0;
      for (int d = 0; REAL[d]; d++) {
        double ip = best_of(fams[f], "inplace", REAL[d], OPS4[o]);
        double us = best_of(fams[f], "successive", REAL[d], OPS4[o]);
        if (isinf(ip) || isinf(us)) continue;
        s += log(ip / us);
        n++;
      }
      if (n) printf(" %.3f |", exp(s / n));
      else printf(" — |");
    }
    printf("\n");
  }
  return 0;
}

int main(int argc, char **argv) {
  if (argc >= 2 && !strcmp(argv[1], "--best")) {
    best_mode = 1;
    argv++;
    argc--;
  }
  if (argc >= 3 && !strcmp(argv[1], "--inplace-gain")) {
    for (int i = 2; i < argc; i++) parse(argv[i]);
    return inplace_gain();
  }
  if (argc >= 3 && !strcmp(argv[1], "--reuse-gain")) {
    for (int i = 2; i < argc; i++) parse(argv[i]);
    return reuse_gain();
  }
  if (argc >= 4 && !strcmp(argv[1], "--overall")) {
    for (int i = 3; i < argc; i++) parse(argv[i]);
    return overall_tables(argv[2]);
  }
  if (argc >= 4 && !strcmp(argv[1], "--rows")) {
    for (int i = 3; i < argc; i++) parse(argv[i]);
    return rows_table(argv[2]);
  }
  if (argc >= 5 && !strcmp(argv[1], "--pair")) {
    for (int i = 4; i < argc; i++) parse(argv[i]);
    return pair_table(argv[2], argv[3]);
  }
  if (argc >= 4 && !strcmp(argv[1], "--compare")) return compare(argc, argv);
  if (argc == 3 && !strcmp(argv[1], "--values")) return values_summary(argv[2]);
  if (argc == 4 && !strcmp(argv[1], "--blobs")) return blobs_compare(argv[2], argv[3]);
  if (argc >= 4 && !strcmp(argv[1], "--ratios")) {
    for (int i = 4; i < argc; i++) parse(argv[i]);
    checks();
    ratios(argv[2], argv[3], 0);
    if (!strcmp(argv[2], "build") && find("c-encoder", "build", "dense1", 0)) ratios(argv[2], argv[3], "c-encoder");
    return 0;
  }
  for (int i = 1; i < argc; i++) parse(argv[i]);
  checks();
  printf("Medians, with [min–max] over the timed passes.\n");
  dense_table("synthetic");
  dense_table("hot");
  successive_table();
  inplace_table();
  wl_table("write");
  wl_table("build");
  load_tables();
  return 0;
}
