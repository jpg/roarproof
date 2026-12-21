// SPDX-License-Identifier: Apache-2.0
//
// The harness of the C port of the direct encoder (encoder.c), for workload 3
// of docs/bench/PROTOCOL.md (building an index), with the CLI of the other
// harnesses:
//
//   H build SET.bin [R]       sorted IDs to portable bytes, each bitmap
//   H suite DIR build [R]     the same on every input in DIR (`all` = `build`)
//   H dump SET.bin OUT        writes each bitmap's file as [u32 length][bytes],
//                             as `run` does, for `report --blobs`
//
// R is the number of timed passes (default 7), after one untimed warm-up.
// Each timed line is
//   RESULT c-encoder build input encode_sorted per bytes allocs check rss_kb t1 .. tR
// as croaring_harness.c's build workload writes it: per = IDs, bytes = total
// output, allocs = allocations per bitmap (one: the output), check = the sum
// of every output's first byte. Set RP_NO_AVX2=1, or put `scalar` before the
// command (`H scalar suite DIR build`), to count runs with the scalar loop;
// `scalar` also names the lines `c-encoder-scalar`.

#define _GNU_SOURCE
#include <sched.h>
#include <sys/resource.h>
#include <unistd.h>

#include "experiments/bench/c/common.h"
#include "experiments/bench/c/encoder.h"

static const char *IMPL = "c-encoder";

static int repeats = 7;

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

static void report(const char *input, double per, uint64_t bytes, double allocs_per,
                   uint64_t check, const double *t) {
  printf("RESULT %s build %s encode_sorted %.0f %llu %.3f %llu %ld", IMPL, input, per,
         (unsigned long long)bytes, allocs_per, (unsigned long long)check, peak_rss_kb());
  for (int r = 0; r < repeats; r++) printf(" %.0f", t[r]);
  printf("\n");
  fflush(stdout);
}

static void build(const char *path) {
  sets s = load_sets(path);
  uint8_t **out = malloc(sizeof(uint8_t *) * (s.count + 1));
  double t[64];
  uint64_t bytes = 0, check = 0, allocs = 0;
  for (int r = -1; r < repeats; r++) {
    if (r == 0) allocs = 0;
    uint64_t total = 0;
    double t0 = now_ns();
    for (uint32_t i = 0; i < s.count; i++) {
      size_t n;
      out[i] = rp_encode_sorted(s.val[i], s.len[i], &n);
      allocs++;
      total += n;
    }
    double t1 = now_ns();
    bytes = total;
    check = 0;
    for (uint32_t i = 0; i < s.count; i++) {
      if (!out[i]) die("out of memory in", path);
      check += out[i][0];
      free(out[i]);
    }
    if (r >= 0) t[r] = t1 - t0;
  }
  report(base_name(path), (double)s.total, bytes, (double)allocs / repeats / s.count, check, t);
  free(out);
  free(s.words);
  free(s.len);
  free(s.val);
}

static void dump(const char *path, const char *outp) {
  sets s = load_sets(path);
  FILE *f = fopen(outp, "wb");
  if (!f) die("cannot write", outp);
  for (uint32_t i = 0; i < s.count; i++) {
    size_t n;
    uint8_t *buf = rp_encode_sorted(s.val[i], s.len[i], &n);
    if (!buf) die("out of memory in", path);
    uint32_t len = (uint32_t)n;
    fwrite(&len, 4, 1, f);
    fwrite(buf, 1, n, f);
    free(buf);
  }
  fclose(f);
}

static const char *REAL[] = {
    "census-income", "census-income_srt", "census1881", "census1881_srt",
    "dimension_003", "dimension_008", "dimension_033", "uscensus2000",
    "weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes", "wikileaks-noquotes_srt", 0};
static const char *SYNTH[] = {"sparse", "dense1", "runs", 0};

static void suite(const char *dir, const char *what) {
  if (strcmp(what, "all") && strcmp(what, "build")) die("only the build workload:", what);
  char a[4096];
  for (int k = 0; k < 2; k++)
    for (int i = 0; (k ? REAL : SYNTH)[i]; i++) {
      snprintf(a, sizeof a, "%s/%s.bin", dir, (k ? REAL : SYNTH)[i]);
      build(a);
    }
}

int main(int argc, char **argv) {
  if (argc > 1 && !strcmp(argv[1], "scalar")) {
    rp_no_avx2();
    IMPL = "c-encoder-scalar";
    argv++;
    argc--;
  }
  // Timing runs use one core, as `taskset -c 2` would (BENCH_CPU overrides;
  // -1 leaves it), like the CRoaring harness.
  const char *cpu = getenv("BENCH_CPU");
  int c = cpu ? atoi(cpu) : 2;
  int timed = argc > 1 && strcmp(argv[1], "dump");
  if (c >= 0 && timed) {
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(c, &set);
    if (sched_setaffinity(0, sizeof set, &set)) die("sched_setaffinity failed", 0);
  }
  fprintf(stderr, "%s: AVX2 run count %s\n", IMPL, rp_uses_avx2() ? "on" : "off");
  if (argc >= 3 && argc <= 5 && strcmp(argv[1], "dump")) {
    const char *last = argv[argc - 1];
    if (strspn(last, "0123456789") == strlen(last)) {
      repeats = atoi(last);
      if (repeats < 1 || repeats > 64) die("repeats must be 1 to 64", last);
      argc--;
    }
  }
  if (argc == 4 && !strcmp(argv[1], "suite")) suite(argv[2], argv[3]);
  else if (argc == 3 && !strcmp(argv[1], "build")) build(argv[2]);
  else if (argc == 4 && !strcmp(argv[1], "dump")) dump(argv[2], argv[3]);
  else {
    fprintf(stderr, "usage: see the head of encoder_harness.c\n");
    return 2;
  }
  return 0;
}
