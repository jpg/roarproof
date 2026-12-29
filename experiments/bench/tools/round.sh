#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Times every implementation, one after the other, for the tables of
# docs/bench/RESULTS.md (docs/bench/PROTOCOL.md says what is timed). From the
# repository root, on a machine with nothing else running, after
# `bazel build //experiments/bench:bench`:
#
#   experiments/bench/tools/round.sh OUT [ROUNDS]
#
# In each round every build runs the suite and the loading once, each in a
# process of its own on CPU 2, and each round starts with another build, so that
# a slow spell doesn't fall on the same one. OUT/<build>-r<round>.txt and
# OUT/load-<build>-r<round>.txt are for `report --best`.
#
# Then one round of what the tables leave out, in OUT/extra: the C and Rust
# libraries with glibc told to keep the memory that they free, and the Go
# libraries with their collector on.
set -euo pipefail

out="${1:?usage: round.sh OUT [ROUNDS]}"
rounds="${2:-5}"
bin="${BENCH_BIN:-bazel-bin/experiments/bench}"
data="$bin/data"
blobs="$out/blobs"
mkdir -p "$out/extra" "$blobs"

declare -A harness=(
  [roarproof]=$bin/roarproof/bench_roarproof
  [croaring-avx2]=$bin/bench_croaring_avx2
  [croaring-default]=$bin/bench_croaring_default
  [croaring-avx2-v3]=$bin/bench_croaring_avx2_v3
  [croaring-default-v3]=$bin/bench_croaring_default_v3
  [roaring-rs]=$bin/rust/bench_roaring_rs
  [roaring-rs-v3]=$bin/rust/bench_roaring_rs_v3
  [goaring]=$bin/goaring/bench_goaring_/bench_goaring
  [goaring-v3]=$bin/goaring/bench_goaring_v3
  [go]=$bin/go/bench_go_/bench_go
  [go-v3]=$bin/go/bench_go_v3
  [c-encoder]=$bin/bench_c_encoder
)
order=(roarproof croaring-avx2 goaring roaring-rs croaring-default go croaring-avx2-v3
  goaring-v3 roaring-rs-v3 croaring-default-v3 go-v3 c-encoder)
for b in "${order[@]}"; do
  [ -x "${harness[$b]}" ] || { echo "no harness for $b at ${harness[$b]}"; exit 1; }
done

synthetic=(sparse dense1 runs)
real=(census-income census-income_srt census1881 census1881_srt dimension_003 dimension_008
  dimension_033 uscensus2000 weather_sept_85 weather_sept_85_srt wikileaks-noquotes
  wikileaks-noquotes_srt)
sets=("${synthetic[@]/%/.bin}" "${real[@]/%/.bin}")
files=("${synthetic[@]/%/.blobs}" "${real[@]/%/.blobs}")

{
  date -u
  uname -sr
  grep -m1 'model name' /proc/cpuinfo
  ldd --version | sed -n 1p # head would close the pipe early, and pipefail stop us
  sha256sum "$data"/*.bin
} > "$out/machine.txt"

# What every library loads: the bytes that roarproof's serialize writes.
"${harness[roarproof]}" dump "$blobs" "${sets[@]/#/$data/}"

time_one() { # BUILD OUTPUT LOAD-OUTPUT
  local h="${harness[$1]}"
  if [ "$1" = c-encoder ]; then
    taskset -c 2 "$h" suite "$data" build 7 > "$2"
    return
  fi
  taskset -c 2 "$h" suite "$data" all 7 > "$2"
  taskset -c 2 "$h" load4 all "${files[@]/#/$blobs/}" > "$3" # 7 passes, the default
}

for ((r = 1; r <= rounds; r++)); do
  for ((i = 0; i < ${#order[@]}; i++)); do
    b="${order[$(((i + (r - 1) * 5) % ${#order[@]}))]}"
    echo "$(date -u +%H:%M:%S) round $r: $b"
    time_one "$b" "$out/$b-r$r.txt" "$out/load-$b-r$r.txt"
  done
done

for b in croaring-avx2 croaring-default croaring-avx2-v3 croaring-default-v3 roaring-rs roaring-rs-v3; do
  echo "$(date -u +%H:%M:%S) glibc keeps its memory: $b"
  GLIBC_TUNABLES=glibc.malloc.trim_threshold=1073741824:glibc.malloc.mmap_threshold=33554432 \
    time_one "$b" "$out/extra/keep-$b.txt" "$out/extra/keep-load-$b.txt"
done
for b in goaring goaring-v3 go go-v3; do
  echo "$(date -u +%H:%M:%S) collector on: $b"
  BENCH_GC=1 time_one "$b" "$out/extra/gc-$b.txt" "$out/extra/gc-load-$b.txt"
done
rm -r "$blobs"
echo "$(date -u +%H:%M:%S) done"
