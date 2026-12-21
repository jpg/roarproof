// SPDX-License-Identifier: Apache-2.0
//
// Before and after, for task 06f's steps: the successive workload's RESULT
// lines of two roarproof runs, beside the fastest of the libraries' runs.
//
//   compare_steps OLD.txt NEW.txt LIB.txt...
//
// Prints, per data set and operation: the old and new medians (µs per pass),
// new ÷ old, the fastest library's median and name, and new ÷ fastest. Then
// the geometric means of new ÷ old and new ÷ fastest, over all rows and over
// census-income and weather_sept_85.

#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX 2048

typedef struct {
  char impl[64], input[64], op[32];
  double med;
} row;

static int cmpd(const void *a, const void *b) {
  double x = *(const double *)a, y = *(const double *)b;
  return x < y ? -1 : x > y;
}

static int load(const char *path, row *r, int k) {
  FILE *f = fopen(path, "r");
  if (!f) {
    perror(path);
    exit(1);
  }
  char line[8192];
  while (fgets(line, sizeof line, f) && k < MAX) {
    char wl[32], per[32], bytes[32], allocs[32], check[32], rss[32];
    int off = 0;
    if (sscanf(line, "RESULT %63s %31s %63s %31s %31s %31s %31s %31s %31s %n", r[k].impl, wl, r[k].input, r[k].op,
               per, bytes, allocs, check, rss, &off) < 9 || strcmp(wl, "successive"))
      continue;
    double t[64];
    int n = 0, used;
    const char *p = line + off;
    while (n < 64 && sscanf(p, "%lf%n", &t[n], &used) == 1) {
      p += used;
      n++;
    }
    if (!n) continue;
    qsort(t, (size_t)n, sizeof(double), cmpd);
    r[k].med = t[n / 2] / 1000.0;
    k++;
  }
  fclose(f);
  return k;
}

static row olds[MAX], news[MAX], libs[MAX];

int main(int argc, char **argv) {
  if (argc < 3) {
    fprintf(stderr, "usage: compare_steps OLD NEW LIB...\n");
    return 2;
  }
  int no = load(argv[1], olds, 0), nn = load(argv[2], news, 0), nl = 0;
  for (int a = 3; a < argc; a++) nl = load(argv[a], libs, nl);
  printf("| Data set | op | before | after | after ÷ before | fastest library | after ÷ fastest |\n");
  printf("|---|---|---|---|---|---|---|\n");
  double s1 = 0, s2 = 0, t1 = 0, t2 = 0;
  int c = 0, ct = 0;
  for (int i = 0; i < nn; i++) {
    const row *o = 0, *best = 0;
    for (int j = 0; j < no; j++)
      if (!strcmp(olds[j].input, news[i].input) && !strcmp(olds[j].op, news[i].op)) o = &olds[j];
    for (int j = 0; j < nl; j++)
      if (!strcmp(libs[j].input, news[i].input) && !strcmp(libs[j].op, news[i].op) &&
          (!best || libs[j].med < best->med))
        best = &libs[j];
    if (!o) continue;
    double r1 = news[i].med / o->med;
    printf("| %s | %s | %.1f | %.1f | %.2f |", news[i].input, news[i].op, o->med, news[i].med, r1);
    s1 += log(r1);
    c++;
    int target = !strcmp(news[i].input, "census-income") || !strcmp(news[i].input, "weather_sept_85");
    if (target) t1 += log(r1);
    if (best) {
      double r2 = news[i].med / best->med;
      printf(" %.1f (%s) | %.2f |\n", best->med, best->impl, r2);
      s2 += log(r2);
      if (target) {
        t2 += log(r2);
        ct++;
      }
    } else {
      printf(" | |\n");
    }
  }
  if (c) printf("\nGeometric mean over %d rows: after ÷ before %.3f, after ÷ fastest %.3f.\n", c, exp(s1 / c), exp(s2 / c));
  if (ct)
    printf("Over census-income and weather_sept_85 (%d rows): after ÷ before %.3f, after ÷ fastest %.3f.\n", ct,
           exp(t1 / ct), exp(t2 / ct));
  return 0;
}
