#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Makes the tables here from the raw runs in raw/. Run from the repository
# root, after `bazel build //experiments/bench:report`. --best keeps, for each
# build and row, the lowest median of the five rounds.
set -euo pipefail
R=docs/bench/results-goaring
REPORT="${REPORT:-bazel-bin/experiments/bench/report}"
RAW=("$R"/raw/*.txt)

$REPORT --best "${RAW[@]}" > $R/tables.md
$REPORT --best --overall roarproof "${RAW[@]}" > $R/overall.md
$REPORT --best --rows roarproof "${RAW[@]}" > $R/rows.md
$REPORT --best --ratios build roarproof-encode_sorted "${RAW[@]}" > $R/ratios-build.md
$REPORT --best --ratios write roarproof "${RAW[@]}" > $R/ratios-write.md
$REPORT --best --inplace-gain "${RAW[@]}" > $R/inplace-gain.md
$REPORT --best --reuse-gain "${RAW[@]}" > $R/reuse-gain.md
# With one more round in extra/, for what the tables leave out: the C and Rust
# libraries with glibc told to keep the memory they free, and the Go libraries
# with their collector on.
python3 -I experiments/bench/tools/results_tables.py $R/raw $R/extra > $R/results-tables.md
