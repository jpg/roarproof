#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Timed builds for agents, who may not run /usr/bin/time or taskset directly.
#
#   infra/scripts/measure.sh warm  TARGET   # warm cache (make your one-line edit first)
#   infra/scripts/measure.sh cold  TARGET   # bazel clean --expunge first
#   infra/scripts/measure.sh warm6 TARGET   # warm, 6 CPUs and 6 jobs (Lambda-like)
#   infra/scripts/measure.sh cold6 TARGET   # cold, 6 CPUs and 6 jobs
#
# Prints /usr/bin/time -v's figures (peak memory, wall clock) and Bazel's own
# elapsed line. TARGET is a Bazel pattern such as //experiments/hello/...
set -euo pipefail

mode="${1:?usage: measure.sh warm|cold|warm6|cold6 TARGET}"
target="${2:?usage: measure.sh warm|cold|warm6|cold6 TARGET}"
case "$target" in //*) ;; *) echo "TARGET must start with //"; exit 2 ;; esac

cd "$(dirname "$0")/../.."
cpus=()
jobs=()
case "$mode" in
  warm | cold) ;;
  warm6 | cold6) cpus=(taskset -c 0-5); jobs=(--jobs=6) ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac
case "$mode" in cold*) bazel clean --expunge ;; esac

out="$(mktemp)"
set +e
/usr/bin/time -v -o "$out" "${cpus[@]}" bazel build "${jobs[@]}" "$target" 2>&1 \
  | grep -E '^(INFO: Elapsed|ERROR)' 
status=${PIPESTATUS[0]}
set -e
grep -E 'Elapsed \(wall clock\)|Maximum resident set size|Exit status' "$out"
rm -f "$out"
exit "$status"
