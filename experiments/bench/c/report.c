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
  char impl[32], workload[16], input[32], op[48], allocs[16];
  double per, bytes, check, rss, med, min, max;
  int n;
} row;

static row rows[4096];
static int nrows;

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
    if (!strcmp(tok[0], "roarproof") && !strncmp(tok[3], "encode_sorted", 13))
      snprintf(r.impl, sizeof r.impl, "roarproof-%s", tok[3]);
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
                              "c-encoder", "c-encoder-scalar", "croaring-avx2", "croaring-default", "roaring-rs", "go",
                              "croaring-avx2-v3", "croaring-default-v3", "roaring-rs-v3", "go-v3",
                              "memcpy", 0};

// The direct encoder (task 06b), in Rattle or in C: its files are the planned
// ones, never larger than another writer's.
static int is_planned(const char *impl) {
  return !strncmp(impl, "roarproof-encode_sorted", 23) || !strncmp(impl, "c-encoder", 9);
}

// Another project's library, as opposed to ours or memcpy.
static int is_library(const char *impl) {
  return strcmp(impl, "memcpy") && strncmp(impl, "roarproof", 9) && strncmp(impl, "c-encoder", 9);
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
static void checks(void) {
  int compared = 0, bad = 0;
  for (int j = 0; j < nrows; j++) {
    row *a = &rows[j];
    for (int k = 0; k < j; k++) {
      row *b = &rows[k];
      if (strcmp(a->workload, b->workload) || strcmp(a->input, b->input)) continue;
      int counted = !strcmp(a->workload, "dense") || !strcmp(a->workload, "successive");
      if (counted && strcmp(a->op, b->op)) continue;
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

int main(int argc, char **argv) {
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
  wl_table("write");
  wl_table("build");
  return 0;
}
