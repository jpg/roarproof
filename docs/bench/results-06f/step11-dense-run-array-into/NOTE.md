<!-- SPDX-License-Identifier: Apache-2.0 -->
# Step 11 (dropped): dense runs with an array through `or_into`, `flip_into`, `clear_from`

Measured against step 9. When `dense` holds and one side is runs and the
other an array, the runs became a bitset by masks and the array's bits were
set, flipped or cleared in a copy of its words, instead of building two
bitsets and a third for the result. It was proved by the container tactic
(`bazel build //...` exited 0), but the code is **not kept**: nothing moved
beyond the noise (geometric mean 1.013 and 1.011, with rows the step does not
touch moving as much), so the dense path is rarely taken on these sets.
