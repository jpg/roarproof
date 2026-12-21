<!-- SPDX-License-Identifier: Apache-2.0 -->
# Step 10b (dropped): `BitsetStore::to_vec` writes at `k` of a zeroed output

On top of step 10a, measured against step 9. It was proved (`bazel build
//...` exited 0), but the code is **not kept**: the geometric mean went up
(1.022, 1.023), with `or` at 1.04 to 1.07. Zeroing an output of the store's
whole count (up to 128 KiB) costs more than the pushes it saves when a big
bitset is listed for a merge. See the report, "Dropped".
