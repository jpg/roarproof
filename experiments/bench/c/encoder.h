// SPDX-License-Identifier: Apache-2.0
//
// A C port of roarproof's direct encoder (task 06b,
// docs/design/direct-encoder.md): strictly increasing u32 IDs straight to the
// smallest portable Roaring file that writers may produce, in two passes and
// one allocation. Its output is meant to equal the Rattle encoder's byte for
// byte, ties included.

#ifndef ROARPROOF_BENCH_ENCODER_H
#define ROARPROOF_BENCH_ENCODER_H

#include <stddef.h>
#include <stdint.h>

// The plan of pass 1.
typedef struct {
  size_t total;      // bytes of the file
  uint32_t blocks;   // n, the number of containers
  int runs;          // 1: the run cookie
  int any_pick;      // some block is smaller as runs
  uint32_t forced;   // with runs and no pick: the block made a run container
} rp_plan;

// Pass 1 alone: the plan and the total length. `ids` strictly increasing.
rp_plan rp_plan_sorted(const uint32_t *ids, size_t n);

// Both passes: a calloc'd buffer of *len bytes (free it with free()), or 0 if
// calloc fails. `ids` must be strictly increasing; this is not checked.
uint8_t *rp_encode_sorted(const uint32_t *ids, size_t n, size_t *len);

// The number of maximal runs of consecutive values in ids[0..n), n >= 1, with
// the scalar loop or the AVX2 one (which falls back to the scalar loop if the
// CPU lacks AVX2). Exposed for the tests.
uint32_t rp_runs_scalar(const uint32_t *ids, size_t n);
uint32_t rp_runs_avx2(const uint32_t *ids, size_t n);

// 1 if the encoder counts runs with AVX2 (the CPU has it, and RP_NO_AVX2 is
// not set in the environment at the first call).
int rp_uses_avx2(void);
// From now on, count runs with the scalar loop (as RP_NO_AVX2=1 does).
void rp_no_avx2(void);

#endif
