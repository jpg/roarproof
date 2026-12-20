# The direct encoder: design notes for task 06b

`encode_sorted` turns strictly increasing `u32` IDs into the portable format
in two passes, without building a bitmap, and writes the smallest valid file.
These notes fix the size model, the plan, the algorithm and the proof plan, so
that task 06b starts from settled arithmetic. Every number below was checked
with a short script against the format spec's layout.

## The size model

For a bitmap of `n` containers:

| Part | No-run cookie (12346) | Run cookie (12347) |
|---|---|---|
| Cookie | 4 + 4 (the count) | 4 (the count is in the cookie) |
| Run flags | — | `(n + 7) / 8` |
| Descriptive header | `4 × n` | `4 × n` |
| Offset header | `4 × n` | `4 × n` if `n ≥ 4`, else none |
| **Header in all** | **`8 + 8n`** | **`4 + (n + 7) / 8 + 4n`, plus `4n` if `n ≥ 4`** |

A block of `c` values in `r` maximal runs costs:

- as an array or a bitset, which `ContainerOk` decides by `c`: `2c` if
  `c ≤ 4096`, else 8,192;
- as a run container: `2 + 4r`, allowed only with `r ≤ 2047`, since the
  result must be in `WriterForm`.

## The plan: the smallest file

The block boundaries are fixed by the IDs. What can be chosen is, for each
block, whether it is a run container, and the cookie follows: the writer uses
the run cookie exactly when some container is a run container. So:

- **Without runs:** `T₀ = 8 + 8n + Σ size(c_i)`.
- **With runs:** the run cookie's header, plus, for each block, the smaller of
  its two sizes. If no block is smaller as runs, the cheapest block to turn into
  runs still has to be one: add `min_i (2 + 4r_i − size(c_i))` over the blocks
  with `r_i ≤ 2047`. Call the total `T₁`.
- **Choose** `min(T₀, T₁)`, and `T₀` on a tie.

The second bullet's last sentence matters. Without it the plan misses files
that are smaller only because the run cookie's header is smaller: it has no
offset header below four containers, and no count word. Picking the smallest
container per block fails in both directions:

| IDs | Greedy (no-run) | Smallest | How |
|---|---|---|---|
| 1,023 blocks of one ID, one block of 4 consecutive | 10,254 | 10,254 | runs would cost 10,376, so none (the README's example: +122) |
| 0 to 65,535 | 8,208 | **15** | one run: 9 bytes of headers and 6 of run |
| one ID | 18 | **15** | a run container of one run, though it is 4 bytes larger than the array |
| two IDs in one block, not adjacent (0 and 2) | 20 | **19** | two runs (10 bytes) beat the array (4) because the header shrinks by 7 |
| one ID in each of two blocks | 28 | **21** | one of the two blocks becomes a run container |
| one ID in each of four blocks | 48 | 48 | at four containers the run cookie needs offsets, and the saving is gone |
| no IDs | 8 | 8 | the spec asks for the no-run cookie here |

The libraries choose per container (CRoaring's `run_optimize` keeps an array
of one value as an array), so they write 18 bytes for a single ID where the
smallest file is 15. For an index with many tiny posting lists, that's worth
showing in the benchmark's bytes column.

## The contract

```rattle
pub fn encode_sorted(ids: &[u32]) -> Vec<u8>
    requires { specs.Ascending ids.now }
```

- **exact:** there is a `bm` with `BitmapOk bm`, `WriterForm bm`,
  `bitmap_values bm ≡ ids.now` and `result ≡ specs.encode bm`.
- **smallest:** for every `bm′` with `BitmapOk bm′` and `bitmap_values bm′ ≡
  ids.now`, `length result ≤ length (specs.encode bm′)`.

`smallest` compares with `specs.encode`, not `specs.write`. `encode`
normalizes run containers of more than 2,047 runs, so its outputs are exactly
the writes of `WriterForm` bitmaps. Compared with `write`, the claim would be
false: for one block of more than 4,096 values in exactly 2,048 runs, a run
container of 8,194 bytes with the run cookie beats a bitset of 8,192 with the
no-run cookie by 5 bytes. That file is valid, but it isn't one that writers may
produce, and our encoder must stay in `WriterForm`.

`encode_sorted_checked(ids: &[u32]) -> Option<Vec<u8>>`: `None` exactly when
`ids` isn't strictly increasing; otherwise `Some` of `encode_sorted`'s result.

## The algorithm

**Pass 1, the plan.** For each block, in order:

1. Find where it ends: the first ID at or above the next multiple of 65,536. A
   binary search finds it without reading the IDs in between.
2. Its count `c` is the length of its slice.
3. Its run count `r`:
   - **No gap:** if `last − first + 1 = c`, then `r = 1`, from two reads (a
     lemma: strictly increasing, with that span, means consecutive).
   - Otherwise, `r = 1 +` the number of `j` in the slice with `ids[j + 1] ≠
     ids[j] + 1`. This scan is where AVX2 can help: eight IDs against their
     predecessors at a time.
4. Its two sizes, as above.

Then `T₀`, `T₁`, the choice, every container's kind and offset, and the total
length.

**Pass 2, the write.** Allocate the total once, zero-filled, and write by
index: the cookie, the flags, the descriptive header (key, `c − 1`), the
offsets, and each container in its place.

- An array: the low 16 bits of each ID, little-endian.
- A bitset: set bit `low % 8` of byte `low / 8` of its 8,192 bytes. On
  little-endian words this is the format's bit order.
- Runs: the count, then `(start, length − 1)` per run, from a second scan of
  the block.

Every write is an index into the buffer, so "every write fits" is the index
obligations, and each container's bytes sit exactly between its offset and the
next one.

## The proof plan

New spec definitions (in a new file), all computable so that the examples
above check by `refl`:

- `blocks : List ℕ → List (ℕ × List ℕ)`: the IDs split by key;
- `maximal_runs : List ℕ → List (ℕ × ℕ)`: a sorted block's runs, as
  `(start, length − 1)`;
- `planned : List ℕ → Bitmap`: the bitmap that the plan writes;
- the size functions, and the closed form `length (specs.write bm)` for both
  cookies.

Lemmas:

- `planned` is `BitmapOk` and `WriterForm`, and `bitmap_values (planned ids) ≡
  ids` when `Ascending ids`;
- `maximal_runs` is `RunsOk`, with `runs_values (maximal_runs b) ≡ b` and
  `length (maximal_runs b) ≡ run_count b` (task 03's `run_count`);
- the no-gap lemma, and the gap count for `r`;
- **optimality:** `length (write (planned ids)) ≤ length (encode bm′)` for
  every `bm′` as in the contract. The argument: `bm′`'s keys and values per key
  are fixed, so `bm′` differs from `planned ids` only in which blocks are runs,
  and the closed form plus the case split on the cookie gives the minimum.

What already exists: `run_count` and `run_count_runs` (task 03), `to_bitset`
and the `normalize` lemmas (task 02b), `EncodeIsExact` (task 05), which turns
`result ≡ encode (planned ids)` into a decoding guarantee.

## Tests to keep

Each row of the table above, by `refl` on the spec and as a run of the code,
and these boundaries:

- the IDs 65,535 and 65,536: two blocks, each one run;
- the ID `2^32 − 1`: key 65,535;
- `c` of 4,096 and 4,097, and `r` of 2,047 and 2,048;
- `n` of 3 and 4 (the offset header) and of 32 and 33 (the flag bytes).

## The C port

The same two passes and the same tie rule, so that its output is byte for byte
ours on every input. The benchmark checks that before it times anything.
