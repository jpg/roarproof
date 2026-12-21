#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Task 06h: makes the tables of docs/bench/results-06h/ from the raw runs in
# it. Run from the repository root, after `bazel build //experiments/bench:report`.
# --best keeps, for each implementation and row, the lower median of the rounds
# (two for the suites, three for loading); see README.md here.
set -euo pipefail
R=docs/bench/results-06h
REPORT=bazel-bin/experiments/bench/report

LIBS=(
  $R/croaring-avx2.txt $R/croaring-avx2-r2.txt
  $R/croaring-default.txt $R/croaring-default-r2.txt
  $R/croaring-avx2-v3.txt $R/croaring-avx2-v3-r2.txt
  $R/croaring-default-v3.txt $R/croaring-default-v3-r2.txt
  $R/roaring-rs.txt $R/roaring-rs-r2.txt
  $R/roaring-rs-v3.txt $R/roaring-rs-v3-r2.txt
  $R/go-usual.txt $R/go-usual-r2.txt $R/go-inplace.txt $R/go-inplace-r2.txt
  $R/go-v3-usual.txt $R/go-v3-usual-r2.txt $R/go-v3-inplace.txt $R/go-v3-inplace-r2.txt
  $R/c-encoder.txt $R/c-encoder-r2.txt
)
for b in croaring-avx2 croaring-default croaring-avx2-v3 croaring-default-v3 roaring-rs roaring-rs-v3 go go-v3; do
  LIBS+=($R/load-$b.txt $R/load-$b-r2.txt $R/load-$b-r3.txt)
done
OURS=($R/roarproof-a.txt $R/roarproof-b.txt $R/load-roarproof.txt $R/load-roarproof-r2.txt $R/load-roarproof-r3.txt)
AVX512=($R/roarproof-avx512-a.txt $R/roarproof-avx512-b.txt)

$REPORT --best "${OURS[@]}" "${LIBS[@]}" > $R/tables.md
$REPORT --best --overall roarproof "${OURS[@]}" "${LIBS[@]}" > $R/overall.md
$REPORT --best --rows roarproof "${OURS[@]}" "${LIBS[@]}" > $R/rows.md
$REPORT --best --pair roarproof-avx512 croaring-default "${AVX512[@]}" "${LIBS[@]}" > $R/avx512-vs-croaring-default.md
$REPORT --best --pair roarproof-avx512 roarproof "${AVX512[@]}" "${OURS[@]}" > $R/avx512-vs-roarproof.md
$REPORT --best --overall roarproof-avx512 "${AVX512[@]}" "${LIBS[@]}" > $R/overall-avx512.md
# The two roarproof rounds against each other: how much an unpinned run moves.
mkdir -p scratch
sed 's/^RESULT roarproof /RESULT roarproof-b /' $R/roarproof-b.txt > scratch/roarproof-b-relabelled.txt
$REPORT --pair roarproof roarproof-b $R/roarproof-a.txt scratch/roarproof-b-relabelled.txt > $R/roarproof-a-vs-b.md
