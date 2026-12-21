#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Prints the functions of a disassembly whose names match a pattern:
#   bazel run //experiments/kernels:show_asm -- PATTERN [ASM]
set -euo pipefail
pattern="${1:?usage: show_asm PATTERN [ASM]}"
asm="${2:-experiments/kernels/profile_kernels.asm}"
if [ "$pattern" = "--list" ]; then
  grep -E '^[0-9a-f]+ <.*>:$' "$asm" | sed -E 's/^[0-9a-f]+ //'
  exit 0
fi
awk -v pat="$pattern" '
  /^[0-9a-f]+ <.*>:$/ { show = ($0 ~ pat) }
  show { print }
' "$asm"
