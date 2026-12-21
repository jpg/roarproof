// SPDX-License-Identifier: Apache-2.0
//
// Tables from the profilers' KIND lines: per set, per class of container
// pair, per operation, our time and CRoaring's (µs per pass), then the
// largest excesses (ours minus theirs), and the excess per class over
// census-income and weather_sept_85.
//
//   tabulate_mixed OURS.txt THEIRS.txt

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX 4096
static const char *OPS[] = {"and", "and_count", "or", "xor", "andnot"};

typedef struct {
  char set[64], cls[8], op[16];
  long n;
  double us;
} row;

static int load(const char *path, row *r) {
  FILE *f = fopen(path, "r");
  if (!f) {
    perror(path);
    exit(1);
  }
  char line[512], impl[64];
  int k = 0;
  while (fgets(line, sizeof line, f) && k < MAX) {
    double med;
    if (sscanf(line, "KIND %63s %63s %7s %ld %15s %lf", impl, r[k].set, r[k].cls, &r[k].n, r[k].op, &med) == 6) {
      r[k].us = med / 1000.0;
      k++;
    }
  }
  fclose(f);
  return k;
}

static row ours[MAX], theirs[MAX];
static int no, nt;

static const row *find(const row *r, int n, const char *s, const char *c, const char *op) {
  for (int i = 0; i < n; i++)
    if (!strcmp(r[i].set, s) && !strcmp(r[i].cls, c) && !strcmp(r[i].op, op)) return &r[i];
  return 0;
}

typedef struct {
  double e, o, t;
  const char *s, *c, *op;
} ex;
static ex exs[MAX];
static int ne;

static int by_e(const void *a, const void *b) {
  double x = ((const ex *)a)->e, y = ((const ex *)b)->e;
  return x < y ? 1 : x > y ? -1 : 0;
}

int main(int argc, char **argv) {
  if (argc != 3) {
    fprintf(stderr, "usage: tabulate_mixed OURS THEIRS\n");
    return 2;
  }
  no = load(argv[1], ours);
  nt = load(argv[2], theirs);
  for (int i = 0; i < no; i++) {
    int first = 1;
    for (int j = 0; j < i; j++)
      if (!strcmp(ours[j].set, ours[i].set)) first = 0;
    if (!first) continue;
    const char *s = ours[i].set;
    printf("\n#### %s (µs per pass: ours / CRoaring default)\n\n| class | pairs |", s);
    for (int o = 0; o < 5; o++) printf(" %s |", OPS[o]);
    printf("\n|---|---|---|---|---|---|---|\n");
    double to[5] = {0}, tt[5] = {0};
    for (int k = i; k < no; k++) {
      if (strcmp(ours[k].set, s) || strcmp(ours[k].op, "and")) continue;
      const char *c = ours[k].cls;
      printf("| %s | %ld |", c, ours[k].n);
      for (int o = 0; o < 5; o++) {
        const row *a = find(ours, no, s, c, OPS[o]), *b = find(theirs, nt, s, c, OPS[o]);
        if (!a) {
          printf(" |");
          continue;
        }
        to[o] += a->us;
        if (b) {
          tt[o] += b->us;
          printf(" %.0f / %.0f |", a->us, b->us);
          exs[ne++] = (ex){a->us - b->us, a->us, b->us, a->set, a->cls, a->op};
        } else {
          printf(" %.0f / ? |", a->us);
        }
      }
      printf("\n");
    }
    printf("| sum | |");
    for (int o = 0; o < 5; o++) printf(" %.0f / %.0f |", to[o], tt[o]);
    printf("\n");
  }
  qsort(exs, (size_t)ne, sizeof(ex), by_e);
  printf("\n#### Largest excesses (ours minus CRoaring default, µs per pass)\n\n");
  printf("| set | class | op | ours | CRoaring | excess |\n|---|---|---|---|---|---|\n");
  for (int i = 0; i < ne && i < 40; i++)
    printf("| %s | %s | %s | %.0f | %.0f | %.0f |\n", exs[i].s, exs[i].c, exs[i].op, exs[i].o, exs[i].t, exs[i].e);
  printf("\n#### Excess per class over census-income and weather_sept_85, all five ops (µs)\n\n");
  printf("| class | excess |\n|---|---|\n");
  const char *seen[32];
  double sum[32];
  int ns = 0;
  for (int i = 0; i < ne; i++) {
    if (strcmp(exs[i].s, "census-income") && strcmp(exs[i].s, "weather_sept_85")) continue;
    int k = 0;
    while (k < ns && strcmp(seen[k], exs[i].c)) k++;
    if (k == ns) {
      seen[ns] = exs[i].c;
      sum[ns++] = 0;
    }
    sum[k] += exs[i].e;
  }
  for (int a = 0; a < ns; a++) {
    int best = a;
    for (int b = a + 1; b < ns; b++)
      if (sum[b] > sum[best]) best = b;
    const char *ts = seen[a];
    double tv = sum[a];
    seen[a] = seen[best];
    sum[a] = sum[best];
    seen[best] = ts;
    sum[best] = tv;
    printf("| %s | %.0f |\n", seen[a], sum[a]);
  }
  return 0;
}
