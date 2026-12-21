# Using roarproof

What each function does, what it promises, and which one to pick. The examples
all come from [`experiments/examples`](../experiments/examples/src/main.rt), a
program that you can build and run:

```sh
bazel run //experiments/examples
```

roarproof is for x86-64 Linux with AVX2, and for programs written in Rattle. It's
research software, so don't use it in production.

## Which one do I want?

| You have | You want | Use |
|---|---|---|
| IDs in order, and the code can prove it | a file | [`encode_sorted`](#from-sorted-ids-to-a-file) |
| IDs that should be in order | a file | [`encode_sorted_checked`](#from-sorted-ids-to-a-file) |
| IDs in any order | a bitmap | [`RoaringBitmap::from_slice`](#a-bitmap-you-can-change) |
| two bitmaps | what they share, or how they differ | [`and`, `or`, `xor`, `andnot`](#combining) |
| two bitmaps | only the size of what they share | [`and_len`](#combining) |
| a file | to ask what's in it | [`View`](#reading-a-file) |
| a file | a bitmap to combine or change | [`RoaringBitmap::deserialize`](#reading-a-file) |

If your IDs are in order, don't build a bitmap just to save it. In our benchmarks
`encode_sorted` is 6 to 12 times faster than `from_slice`, `run_optimize` and
`serialize`, and its file is never larger.

## A bitmap you can change

```rattle
let mut paris = RoaringBitmap::new();
println!("{}", paris.insert(42)); // true: it's new
println!("{}", paris.insert(42)); // false: it was there already
paris.insert(12);
paris.insert(65543);
println!("{}", paris.remove(12)); // true: it was there

println!("{} {}", paris.len(), paris.contains(12)); // 2 false
```

| Function | What it promises |
|---|---|
| `new()` | The bitmap is empty. |
| `from_slice(ids)` | It holds exactly these IDs. They can be in any order and can repeat. |
| `insert(id)` | The new set is the old one with `id` added. Returns `true` if `id` wasn't there. |
| `remove(id)` | The new set is the old one without `id`. Returns `true` if `id` was there. |
| `contains(id)` | `true` if `id` is in the set, and `false` if it isn't. |
| `len()`, `is_empty()` | How many IDs there are, and whether there are none. |
| `max()` | The largest ID, or `None` for an empty bitmap. |
| `to_vec()` | Every ID once, in increasing order. |

An ID is any `u32`. The bitmap moves between arrays and bitsets by itself as it
grows and shrinks. A new one has no runs until you call `run_optimize`.

## Combining

```rattle
let design = RoaringBitmap::from_slice(&[7, 42, 65543]);
let paris = RoaringBitmap::from_slice(&[12, 42, 65543]);

let both = design.and(&paris); // {42, 65543}
let either = design.or(&paris); // {7, 12, 42, 65543}
let one = design.xor(&paris); // {7, 12}
let elsewhere = design.andnot(&paris); // {7}

// The size of the intersection, without building it.
println!("{}", design.and_len(&paris)); // 2
```

| Function | The result holds the IDs that are |
|---|---|
| `a.and(&b)` | in both |
| `a.or(&b)` | in either |
| `a.xor(&b)` | in exactly one |
| `a.andnot(&b)` | in `a` and not in `b` |
| `a.and_len(&b)` | in both, but it only returns how many there are |

Each one returns a new bitmap and leaves `a` and `b` as they were. There are no
in-place versions.

## Saving a bitmap

```rattle
println!("{}", b.serialized_size()); // 8208: one bitset
b.run_optimize();
println!("{}", b.serialized_size()); // 15: one run

let mut file: Vec<u8> = Vec::new();
b.serialize_into(&mut file);
```

Here `b` holds every ID from 0 to 49,999.

| Function | What it promises |
|---|---|
| `run_optimize()` | The set doesn't change. |
| `serialize()` | Returns the bitmap in the [standard Roaring format][format]. |
| `serialize_into(&mut out)` | Adds those same bytes to the end of `out`. |
| `serialized_size()` | Exactly how many bytes `serialize` returns. |

`run_optimize` changes each container to the kind that takes the least space, so
call it before you save. CRoaring, roaring-rs and Roaring for Go read these files,
and roarproof reads theirs.

## From sorted IDs to a file

`encode_sorted` writes the file straight from the IDs, without a bitmap in
between. It writes the smallest file that any valid bitmap of those IDs has. For
`{7, 42, 65543}` that's 23 bytes, where `serialize` writes 30.

The IDs have to be in increasing order, with no repeats, and **the calling code
has to prove it**. For a list that's written in the code, Rattle proves it for
you:

```rattle
encode_sorted(&[7, 42, 65543])
```

Swap two of them and the program doesn't build:

```text
goal println!encode_sorted-requires, line 93 : ⟦specs.Ascending ids.now⟧ where ids = { now = 42 ∷ (7 ∷ []); }
```

For IDs that come from somewhere else, there are two ways. The simple one is to
let roarproof check. `encode_sorted_checked` returns `None` if they're out of
order:

```rattle
match encode_sorted_checked(&[42, 7]) {
    Some(file) => println!("{} bytes", file.len()),
    None => println!("not in order"),
}
```

The other is to check them yourself and carry the proof to the call. That's worth
it when you check once and encode later:

```rattle
fn encode(ids: &[u32]) -> Option<Vec<u8>> {
    if increasing(ids) {
        Some(encode_sorted(ids))
    } else {
        None
    }
}
```

Rattle asks why the IDs are in order at the line that calls `encode_sorted`. The
answer goes in [`proofs/Lib.antt`](../experiments/examples/proofs/Lib.antt), and
says that `increasing` returned `true`:

```antt
pub encode-encode_sorted-requires {𝓁} : encode-encode_sorted-requires-goal {𝓁}
encode-encode_sorted-requires known =
    ascending_b_true known.args.ids.now (sym known.increasing.ensures.value ∙ known.if-increasing.is)
```

## Reading a file

A `View` answers questions from the file's bytes, without making a bitmap:

```rattle
match View::new(file) {
    None => println!("not a Roaring bitmap"),
    Some(view) => {
        println!("{} {}", view.len(), view.contains(42));
        let mut b = view.to_bitmap(); // now you can change it
        b.insert(43);
    }
}
```

| Function | What it promises |
|---|---|
| `View::new(bytes)` | `Some` if the bytes are a valid file, and `None` if they aren't. |
| `view.contains(id)`, `view.len()`, `view.max()` | The same answers that the bitmap in the file gives. |
| `view.to_bitmap()` | The bitmap in the file. |
| `RoaringBitmap::deserialize(bytes)` | The bitmap in the file, or `None` if it isn't valid. |
| `RoaringBitmap::validate(bytes)` | Whether it's valid. It allocates nothing. |

All of them check everything before they answer, so you can give them bytes that
you don't trust. **They're strict.** The bitmap has to fill the whole buffer: one
byte left over and the file is refused. If you keep several bitmaps in one file,
store their lengths and pass each one its own slice.

## Adding it to a project

There's no package yet. Put the three folders side by side:

```text
rattle/       upstream Rattle, at commit 3237c1496
roarproof/    this repository
your-project/
```

[indexproof](https://github.com/jpg/indexproof) is set up like this. In your
`MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    path = "../rattle/rattle",
)

local_repository = use_repo_rule("@bazel_tools//tools/build_defs/repo:local.bzl", "local_repository")

local_repository(
    name = "roarproof",
    path = "../roarproof",
)
```

In your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "your_program",
    deps = [
        "@rattle//library/std",
        "@roarproof//:roarproof",
    ],
)
```

And in `proofs/Lib.antt`, one line that lets Rattle prove the easy things, such as
array bounds, by itself:

```antt
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

On a processor with AVX-512, `//:roarproof.avx512` counts intersections faster. It
needs a matching `processor` setting, as in the
[benchmark's build file](../experiments/bench/roarproof/BUILD.bazel), and a program
built that way can crash on processors without it.

## What it doesn't do

- 64-bit IDs
- Adding, removing or counting a range of IDs in one call
- Rank and select, such as "the tenth ID" or "how many IDs are below this one"
- Changing a bitmap in place with another one
- Going through the IDs one at a time without building a list of them
- Any processor other than x86-64, or any system other than Linux

[How the proofs work](how-the-proofs-work.md) explains what "promises" means here,
and what the proofs leave out.

[format]: https://github.com/RoaringBitmap/RoaringFormatSpec#general-layout
