#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Prints the SHA-256 of every benchmark input, as the report records them:
#   bazel run //experiments/bench:hash_inputs
set -euo pipefail
for f in "$@"; do
  sha256sum "$f" | sed 's|  .*/|  |'
done
