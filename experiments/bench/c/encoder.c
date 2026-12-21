// SPDX-License-Identifier: Apache-2.0
//
// A C port of roarproof's direct encoder: see encoder.h and
// docs/design/direct-encoder.md. Pass 1 plans the file without storing
// anything per block; pass 2 allocates it once, zeroed, and writes it in one
// sweep over the blocks, recomputing each block's end and run count.
//
// Built with -O3 like the CRoaring harness. The AVX2 run count alone is
// compiled for AVX2, by `__attribute__((target("avx2")))` on that one function
// (the same as -mavx2 for it, and nothing else), and is used only if the CPU
// has AVX2.

#include "experiments/bench/c/encoder.h"

#include <stdlib.h>

#if defined(__x86_64__) || defined(__i386__)
#include <immintrin.h>
#define RP_HAVE_AVX2_PATH 1
#else
#define RP_HAVE_AVX2_PATH 0
#endif

static inline void put16(uint8_t *p, uint32_t v) {
  p[0] = (uint8_t)v;
  p[1] = (uint8_t)(v >> 8);
}

static inline void put32(uint8_t *p, uint32_t v) {
  p[0] = (uint8_t)v;
  p[1] = (uint8_t)(v >> 8);
  p[2] = (uint8_t)(v >> 16);
  p[3] = (uint8_t)(v >> 24);
}

uint32_t rp_runs_scalar(const uint32_t *ids, size_t n) {
  uint32_t breaks = 0;
  for (size_t j = 0; j + 1 < n; j++) breaks += ids[j + 1] != ids[j] + 1;
  return 1 + breaks;
}

#if RP_HAVE_AVX2_PATH
__attribute__((target("avx2"))) static uint32_t runs_avx2_body(const uint32_t *ids, size_t n) {
  uint32_t breaks = 0;
  size_t j = 0;
  const __m256i one = _mm256_set1_epi32(1);
  // Lanes j .. j + 7 against their successors j + 1 .. j + 8: reads up to
  // ids[j + 8], so the loop needs j + 8 < n.
  for (; j + 8 < n; j += 8) {
    __m256i a = _mm256_loadu_si256((const __m256i *)(ids + j));
    __m256i b = _mm256_loadu_si256((const __m256i *)(ids + j + 1));
    __m256i eq = _mm256_cmpeq_epi32(b, _mm256_add_epi32(a, one));
    int mask = _mm256_movemask_ps(_mm256_castsi256_ps(eq));
    breaks += 8 - (uint32_t)__builtin_popcount((unsigned)mask);
  }
  for (; j + 1 < n; j++) breaks += ids[j + 1] != ids[j] + 1;
  return 1 + breaks;
}
#endif

static int avx2_state = -1;

int rp_uses_avx2(void) {
  if (avx2_state < 0) {
#if RP_HAVE_AVX2_PATH
    __builtin_cpu_init();
    avx2_state = __builtin_cpu_supports("avx2") && !getenv("RP_NO_AVX2");
#else
    avx2_state = 0;
#endif
  }
  return avx2_state;
}

void rp_no_avx2(void) { avx2_state = 0; }

uint32_t rp_runs_avx2(const uint32_t *ids, size_t n) {
#if RP_HAVE_AVX2_PATH
  if (__builtin_cpu_supports("avx2")) return runs_avx2_body(ids, n);
#endif
  return rp_runs_scalar(ids, n);
}

static inline uint32_t count_runs(const uint32_t *ids, size_t n) {
#if RP_HAVE_AVX2_PATH
  if (avx2_state) return runs_avx2_body(ids, n);
#endif
  return rp_runs_scalar(ids, n);
}

// The end of the block that starts at `start`: the first index at or above
// `start + 1` whose ID is at or above the next multiple of 65,536, by binary
// search. A block holds at most 65,536 IDs, so the answer is at most
// start + 65,536.
static inline size_t block_end(const uint32_t *ids, size_t start, size_t n) {
  uint32_t key = ids[start] >> 16;
  if (key == 0xffff) return n;
  uint32_t bound = (key + 1) << 16;
  size_t lo = start + 1, hi = n - start > 65536 ? start + 65536 : n;
  while (lo < hi) {
    size_t mid = lo + (hi - lo) / 2;
    if (ids[mid] >= bound) hi = mid;
    else lo = mid + 1;
  }
  return lo;
}

// The runs of ids[s .. e): one, from two reads, if there is no gap.
static inline uint32_t block_runs(const uint32_t *ids, size_t s, size_t e) {
  if (ids[e - 1] - ids[s] == (uint32_t)(e - 1 - s)) return 1;
  return count_runs(ids + s, e - s);
}

static inline uint32_t plain_size(size_t c) { return c <= 4096 ? 2 * (uint32_t)c : 8192; }

rp_plan rp_plan_sorted(const uint32_t *ids, size_t n) {
  if (avx2_state < 0) rp_uses_avx2();
  rp_plan p = {0, 0, 0, 0, 0};
  uint64_t sum_plain = 0, b = 0;
  int any_allowed = 0;
  int64_t best = 0;
  uint32_t nb = 0, j = 0;
  for (size_t s = 0, e; s < n; s = e, nb++) {
    e = block_end(ids, s, n);
    size_t c = e - s;
    uint32_t r = block_runs(ids, s, e);
    uint32_t plain = plain_size(c), run = 2 + 4 * r;
    int allowed = r <= 2047;
    sum_plain += plain;
    if (allowed && run < plain) {
      p.any_pick = 1;
      b += run;
    } else {
      b += plain;
    }
    if (allowed) {
      int64_t d = (int64_t)run - (int64_t)plain;
      if (!any_allowed || d < best) {
        best = d;
        j = nb;
      }
      any_allowed = 1;
    }
  }
  uint64_t h0 = 8 + 8 * (uint64_t)nb;
  uint64_t h1 = 4 + (nb + 7) / 8 + 4 * (uint64_t)nb + (nb >= 4 ? 4 * (uint64_t)nb : 0);
  uint64_t t0 = h0 + sum_plain, t1 = 0;
  int option = 1;
  if (p.any_pick) t1 = h1 + b;
  else if (any_allowed) t1 = (uint64_t)((int64_t)(h1 + b) + best);
  else option = 0;
  p.blocks = nb;
  p.runs = option && t1 < t0;
  p.forced = j;
  p.total = (size_t)(p.runs ? t1 : t0);
  return p;
}

static inline void write_array(uint8_t *out, const uint32_t *ids, size_t s, size_t e) {
  for (size_t t = s; t < e; t++, out += 2) put16(out, ids[t]);
}

static inline void write_bitset(uint8_t *out, const uint32_t *ids, size_t s, size_t e) {
  // Bit low % 8 of byte low / 8: on little-endian u64 words, bit low % 64 of
  // word low / 64, the format's order.
  for (size_t t = s; t < e; t++) {
    uint32_t low = ids[t] & 0xffff;
    out[low >> 3] |= (uint8_t)(1u << (low & 7));
  }
}

static inline void write_runs(uint8_t *out, const uint32_t *ids, size_t s, size_t e, uint32_t r) {
  put16(out, r);
  out += 2;
  if (r == 1) {
    put16(out, ids[s]);
    put16(out + 2, (uint32_t)(e - 1 - s));
    return;
  }
  uint32_t first = ids[s];
  for (size_t t = s + 1; t < e; t++)
    if (ids[t] != ids[t - 1] + 1) {
      put16(out, first);
      put16(out + 2, ids[t - 1] - first);
      out += 4;
      first = ids[t];
    }
  put16(out, first);
  put16(out + 2, ids[e - 1] - first);
}

uint8_t *rp_encode_sorted(const uint32_t *ids, size_t n, size_t *len) {
  rp_plan p = rp_plan_sorted(ids, n);
  uint8_t *buf = calloc(p.total, 1);
  if (!buf) return 0;
  *len = p.total;
  uint32_t nb = p.blocks;
  uint8_t *flags = 0, *desc, *offs = 0;
  size_t pos;
  if (p.runs) {
    put32(buf, 12347u + 65536u * (nb - 1));
    flags = buf + 4;
    desc = flags + (nb + 7) / 8;
    if (nb >= 4) offs = desc + 4 * (size_t)nb;
    pos = (size_t)(desc - buf) + 4 * (size_t)nb + (nb >= 4 ? 4 * (size_t)nb : 0);
  } else {
    put32(buf, 12346u);
    put32(buf + 4, nb);
    desc = buf + 8;
    offs = desc + 4 * (size_t)nb;
    pos = 8 + 8 * (size_t)nb;
  }
  uint32_t i = 0;
  for (size_t s = 0, e; s < n; s = e, i++) {
    e = block_end(ids, s, n);
    size_t c = e - s;
    put16(desc + 4 * (size_t)i, ids[s] >> 16);
    put16(desc + 4 * (size_t)i + 2, (uint32_t)(c - 1));
    if (offs) put32(offs + 4 * (size_t)i, (uint32_t)pos);
    uint32_t plain = plain_size(c);
    if (p.runs) {
      uint32_t r = block_runs(ids, s, e);
      uint32_t run = 2 + 4 * r;
      int is_run = (r <= 2047 && run < plain) || (!p.any_pick && i == p.forced);
      if (is_run) {
        flags[i >> 3] |= (uint8_t)(1u << (i & 7));
        write_runs(buf + pos, ids, s, e, r);
        pos += run;
        continue;
      }
    }
    if (c <= 4096) write_array(buf + pos, ids, s, e);
    else write_bitset(buf + pos, ids, s, e);
    pos += plain;
  }
  return buf;
}
