<!-- SPDX-License-Identifier: Apache-2.0 -->
# Step 10a (dropped): `BitsetStore::to_vec` clears the lowest bit by `w & (w - 1)`

Measured against step 9. It was proved (`bazel build //...` exited 0), but
the code is **not kept**: no row moved beyond the noise (geometric mean 0.998
and 1.005). `bb-and-split.txt` shows why: the cost of listing an `and` result
is about one step per word, not the shift chain per value. See the report,
"Dropped".

The loop body was:

```
while w != 0 {
    let t = w.trailing_zeros();
    out.push((i as u32 * 64 + t) as u16);
    w = w & (w - 1);
}
```

Its `loop-w` invariant (proofs/Invariants.antt) was:

```
loop-w = λ now. (now.w < 2 ^ 64)
    × (now.out ++ word_values (64 * now.i) now.w 64 ≡ words_values 0 (take (now.i + 1) now.fields_of-self.words));
```

The lemmas it took, in proofs/ToVec.antt beside `wv_skip`, `wv_in` and
`tz_below`, with imports from `native.Bits` (`bit_and-le_left`,
`bit_and-two-pow`, `bit_and_comm`, `bit_or-add-bit_and`,
`bit_or-bit_and_distrib_left`, `bit_or-zero`, `eq_of_test_bit-eq`,
`test_bit`, `test_bit-bit_and`, `test_bit-mul-two-pow`,
`test_bit-two-pow-sub-one`, `zero-test_bit`) and `native.Bool`
(`leb-eq-false_iff`, `ltb-eq-false_iff`). They are kept here for whoever
lists a bitset next:

```
-- A word with `t` zeros at the bottom, then a one, then `q` above them.
low_form : (w t : ℕ) → w % 2 ^ t ≡ 0 → w / 2 ^ t % 2 ≡ 1 → w ≡ 2 ^ suc t * (w / 2 ^ t / 2) + 2 ^ t
low_form w t z o =
    let m = w / 2 ^ t in
    let a1 : w % 2 ^ t + 2 ^ t * m ≡ w = mod-add-div w (2 ^ t) in
    let a2 : m % 2 + 2 * (m / 2) ≡ m = mod-add-div m 2 in
    let p : 2 ^ suc t ≡ 2 * 2 ^ t = pow-succ' 2 t in
    grind only (a1, a2, z, o, p)

and_false : (b : Bool) → (b && false) ≡ false
and_false true = refl
and_false false = refl

-- Bits that do not meet add as they or.
add_or : (a b : ℕ) → bit_and a b ≡ 0 → a + b ≡ bit_or a b
add_or a b h = let e = bit_or-add-bit_and a b in omega only (e, h)

sub_one : (x p : ℕ) → 0 < p → (x + p) - 1 ≡ x + (p - 1)
sub_one x p h = omega only (h)

-- `w & (w - 1)` clears the lowest set bit of `w`.
clear_low : (q t : ℕ) → bit_and (2 ^ suc t * q + 2 ^ t) ((2 ^ suc t * q + 2 ^ t) - 1) ≡ 2 ^ suc t * q
clear_low q t =
    let A = q * 2 ^ suc t in
    let P = 2 ^ t in
    let M = 2 ^ t - 1 in
    let X = 2 ^ suc t * q in
    let cA : X ≡ A = grind in
    let lowA : test_bit A t ≡ false =
        test_bit-mul-two-pow (suc t) q t ∙ ap (λ c. c && test_bit q (t - suc t)) ((leb-eq-false_iff (suc t) t).1 (omega)) in
    let dP : bit_and A P ≡ 0 = bit_and-two-pow t A ∙ ap (λ c. cond c P 0) lowA in
    let dM : bit_and A M ≡ 0 = eq_of_test_bit-eq (bit_and A M) 0 (λ i.
        let c : (i < suc t) ⊎ (suc t ≤ i) = omega in
        let r : ((leb (suc t) i && test_bit q (i - suc t)) && test_bit M i) ≡ false = elim c [
              inl h ↦ ap (λ b. (b && test_bit q (i - suc t)) && test_bit M i) ((leb-eq-false_iff (suc t) i).1 h)
            | inr h ↦
                ap (λ b. (leb (suc t) i && test_bit q (i - suc t)) && b)
                  (test_bit-two-pow-sub-one t i ∙ (ltb-eq-false_iff i t).1 (omega only (h)))
                ∙ and_false (leb (suc t) i && test_bit q (i - suc t))
            ] in
        test_bit-bit_and A M i ∙ ap (λ b. b && test_bit M i) (test_bit-mul-two-pow (suc t) q i) ∙ r
        ∙ sym (zero-test_bit i)) in
    let pm : bit_and P M ≡ 0 =
        bit_and_comm P M ∙ bit_and-two-pow t M
        ∙ ap (λ c. cond c P 0) (test_bit-two-pow-sub-one t t ∙ (ltb-eq-false_iff t t).1 (omega)) in
    let eW : X + P ≡ bit_or A P = ap (λ x. x + P) cA ∙ add_or A P dP in
    let eW1 : (X + P) - 1 ≡ bit_or A M = sub_one X P (two-pow-pos t) ∙ ap (λ x. x + M) cA ∙ add_or A M dM in
    ap (λ x. bit_and x ((X + P) - 1)) eW ∙ ap (λ y. bit_and (bit_or A P) y) eW1
    ∙ sym (bit_or-bit_and_distrib_left A P M) ∙ ap (λ x. bit_or A x) pm ∙ bit_or-zero A ∙ sym cA

-- One step of the inner loop: the lowest set bit `t` is listed, and the word
-- with it cleared lists the rest.
word_step : (base w t w2 : ℕ) → w % 2 ^ t ≡ 0 → w / 2 ^ t % 2 ≡ 1 → t < 64 → w2 ≡ bit_and w (w - 1)
    → word_values base w 64 ≡ [ base + t ] ++ word_values base w2 64
word_step base w t w2 zeros odd below hw =
    let q = w / 2 ^ t / 2 in
    let e2 : w2 ≡ 2 ^ suc t * q = hw ∙ ap (λ x. bit_and x (x - 1)) (low_form w t zeros odd) ∙ clear_low q t in
    let k = 64 - suc t in
    let e1 : 64 - t ≡ suc k = omega only (below) in
    let e3 : base + suc t ≡ suc (base + t) = omega in
    let z2 : w2 % 2 ^ suc t ≡ 0 = ap (λ x. x % 2 ^ suc t) e2 ∙ mul-mod_right (2 ^ suc t) q in
    let d2 : w2 / 2 ^ suc t ≡ q = ap (λ x. x / 2 ^ suc t) e2 ∙ mul-div_right q {m = 2 ^ suc t} (two-pow-pos (suc t)) in
    let tail : word_values base w2 64 ≡ word_values (suc (base + t)) q k =
        wv_skip base w2 (suc t) 64 z2 (omega only (below))
        ∙ ap (λ c. word_values c (w2 / 2 ^ suc t) k) e3
        ∙ ap (λ x. word_values (suc (base + t)) x k) d2 in
    wv_skip base w t 64 zeros (omega only (below))
    ∙ ap (word_values (base + t) (w / 2 ^ t)) e1
    ∙ wv_in (base + t) (w / 2 ^ t) k odd
    ∙ ap (λ L. [ base + t ] ++ L) (sym tail)
```
