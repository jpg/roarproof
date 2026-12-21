<!-- SPDX-License-Identifier: Apache-2.0 -->
# Step 10a (dropped): `BitsetStore::to_vec` clears the lowest bit by `w & (w - 1)`

Measured against step 9. It was proved (`bazel build //...` exited 0), but
the code is **not kept**: no row moved beyond the noise (geometric mean 0.998
and 1.005). `bb-and-split.txt` shows why: the cost of listing an `and` result
is about one step per word, not the shift chain per value. See the report,
"Dropped".
