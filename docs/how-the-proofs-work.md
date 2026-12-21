# How the proofs work

This page follows one function, `and`, from the definition of a set down to a
SIMD loop. At the end, we break the loop and see what the build says. You don't
need to know Rattle or have written a proof before.

## 1. Say what a set is

Everything rests on [`specs/Model.antt`](../specs/Model.antt), which is 76 lines
long. A set is a list of numbers in increasing order, and its operations are the
simplest ones that work. Here are two of them:

```antt
contains [] _ = false
contains (x ∷ rest) y = eqb y x || contains rest y

and s t = filter (λ y. contains t y) s
```

The first says that nothing is in an empty list, and that `y` is in a list if
it's the first number or it's in the rest. The second says that the intersection
of `s` and `t` is what's left of `s` when you keep the numbers that are in `t`.

As code this would be hopeless, since it searches `t` from the start for each
number in `s`. It never runs. It's there to be read, and to be obviously right.

## 2. Say what the bytes mean

A bitmap in memory is a list of containers, and each one is an array, a bitset or
some runs. [`specs/Containers.antt`](../specs/Containers.antt) says which numbers
each kind stands for:

```antt
values (array vs) = vs
values (bitset ws) = words_values 0 ws
values (run rs) = runs_values rs
```

It also says what a well-formed container is. An array holds at most 4,096 values,
in order. A bitset has 1,024 words and holds more than 4,096 values. Runs never
touch. Every bitmap that our code builds has to come with a proof of these.

## 3. Make the promise

Now the function can say what it does. This is all of `and`'s contract:

```rattle
pub fn and(&self, other: &RoaringBitmap) -> RoaringBitmap
    ensures { specs.bitmap_values result ≡ specs.and (specs.bitmap_values self.now) (specs.bitmap_values other.now) }
```

`ensures` is what the function guarantees when it returns, and `≡` means that both
sides are the same. So the numbers that the result stands for are the intersection
of the numbers that the inputs stand for. There's no "usually" and no list of
cases that we tried.

**This is the part that you should check.** If the definitions in steps 1 and 2
say what you mean by a set, and this line says what you mean by an intersection,
you can stop reading here. The build checks the rest.

## 4. Split the work

The code under that contract is a few layers deep, and each layer has a contract
of its own. The one above relies on the promise and never looks inside.

1. [`RoaringBitmap::and`](../src/bitmap.rt) goes through the containers of both
   bitmaps and pairs up those that cover the same block.
2. [`Container::and`](../src/container.rt) looks at the two kinds and picks a
   method.
3. For two bitsets, [`BitsetStore::and`](../src/bitset.rt) calls a kernel.
4. [`and_words`](../src/kernels.rt) combines 1,024 words, four at a time, and
   counts the bits in the result.

The kernel's contract doesn't mention sets at all, only words:

```rattle
pub(crate) fn and_words(out: &mut [u64], a: &[u64], b: &[u64]) -> u32
    requires out_len { length out.old ≡ 1024 }
    requires a_len { length a.now ≡ 1024 }
    requires b_len { length b.now ≡ 1024 }
    ensures words { out.new ≡ zip_words bit_and a.now b.now }
    ensures count { result ≡ length (specs.words_values 0 out.new) }
```

`requires` is what the caller has to prove before it can call the function. In
return, each word of `out` is the bitwise AND of the words in `a` and `b`, and the
number that comes back is how many values `out` now holds.

[One lemma](../specs/Lemmas/Words.antt), `words_op`, gets from words back to sets.
If each bit of a combined word is "this bit and that bit", then the values of the
combined words are the intersection. The same lemma does `or`, `xor` and `andnot`.

## 5. Prove the loop

The kernel is fast because it hardly ever counts. Counting the bits in a word is
slow next to an AND, so it uses a trick that CRoaring uses too, called a
*carry-save adder*. This adds three vectors bit by bit, the way you'd add three
digits in a column, and gives back a sum and a carry:

```rattle
let u = a ^ b;
((a & b) | (u & c), u ^ c)
```

Strung together, seven of these turn eight vectors into one, whose bits are worth
eight each. The loop counts only that one. What's left over waits in three
vectors called `ones`, `twos` and `fours`.

It isn't obvious that this gives the right count, so it needs an argument. For a
loop, that's an *invariant*, something that's true before the first turn and stays
true after every turn. Here's the heart of
[this one](../specs/Lemmas/Kernels.antt), after `i` words:

```antt
out ≡ zip_words g (take i a) (take i b) ++ drop i out0

length (words_values 0 (zip_words g (take i a) (take i b)))
  ≡ 8 * total + 4 * length (words_values 0 fours) + 2 * length (words_values 0 twos)
    + length (words_values 0 ones)
```

The first `i` words of `out` are done and the others haven't been touched. And the
values so far are 8 for each one in `total`, 4 for each bit in `fours`, 2 for each
in `twos` and 1 for each in `ones`.

The [proof](../proofs/Kernels.antt) shows that one adder keeps the count right for
one bit, then for a 64-bit word, then for a vector, and then that a turn of the
loop keeps the invariant. After the last turn `i` is 1,024, so the invariant is
about every word, and the function returns that sum:

```rattle
(8 * total + 4 * lanes(fours) + 2 * lanes(twos) + lanes(ones)) as u32
```

## 6. Break it

What if we get that line wrong? We changed `2 * lanes(twos)` to `4 * lanes(twos)`
and ran the build. Nothing else changed, in the code or in the proof.

It failed. This is the message, shortened:

```text
error: `omega`: the goal does not follow from what it read. All of that holds, and
the goal fails, at `known.lanes-3.result` = 1, `length (words_values 0 known.args.out.new)` = 2,
`Lw known.loop-i.twos` = 1, and 0 for every other atom.
   --> proofs/Kernels.antt:391:5
```

`omega` is the step that does the arithmetic, and it has found a counterexample.
Suppose that `out` holds 2 values and that both are waiting as a single bit in
`twos`. The function would say 4.

No test ran to find that. We tried some others too:

- We made `and` keep a container that had turned out empty. Every answer would
  still have been right, but the bitmap would no longer be well formed. The build
  refused it.
- We used the wrong vector in the carry-save adder. The build refused it.
- We passed `[42, 7]` to `encode_sorted`, which needs its IDs in order. The build
  refused it, and named the call.

A refusal doesn't always mean a bug. The code can be right while the proof no
longer fits it, and then it's the proof that needs work. What never happens is the
other way round: the build doesn't accept code that nobody has proved.

## Can the proofs cheat?

A proof is a file that the build checks, so what matters is whether you can fool
the checker. Rattle doesn't let a proof leave a hole or add an assumption of its
own, and a specification can't depend on anything in `proofs/`. We don't use the
settings that turn proving off.

So you don't have to read our 22,180 lines of proofs and lemmas. Read the
contracts in [`src/`](../src/) and the definitions in [`specs/`](../specs/), and
run the build:

```sh
bazel build --define checked=off //...
```

If you use roarproof in a program of your own, build the program too. Rattle does
some of its checks only on a whole program, so a library's promises only count
once a program that uses it has passed.

## What the proofs leave out

- **Finishing.** The contracts say what's true when a function returns. A few
  functions are marked `#[total]`, which means that they're also proved to return.
  In `RoaringBitmap` those are `new`, `contains`, `len` and `is_empty`.
- **Running out.** A program can still stop because it has no memory or stack left.
- **Speed.** We measured it, and [the results](bench/RESULTS.md) are separate.
- **What Rattle rests on.** Its [threat model][trust] says what you have to trust,
  such as the proof checker and its model of the processor. It also lists the
  known holes.
- **Whether we specified the right thing.** We checked the specification against
  [the other libraries](bench/RESULTS.md#do-the-libraries-agree) and had it
  [reviewed](reports/02b-spec-review-fixes.md). The last check is you.

To use the library, see [Using roarproof](using-roarproof.md).

[trust]: https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md
