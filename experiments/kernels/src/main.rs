// SPDX-License-Identifier: Apache-2.0

//! Task 06c, Part 1: where the time of a bitset-with-bitset operation goes.
//! In the Rust dialect, so each piece is timed alone with the same compiler
//! (Rattle, O3, x86-64-v3) as the library. The library's own calls are timed
//! beside the pieces.
//!
//!   profile_kernels [R]
//!   profile_kernels R synthetic   (task 06f: 256 distinct pairs, out of L2)
//!
//! Two pairs of 1,024 random words (each bit set with probability 1/2, as in
//! the protocol's dense input). Each line: the piece, then the median, min
//! and max over R passes of ns per container pair (each pass does 25,600).

use roarproof::bitset::BitsetStore;
use core::simd::prelude::*;
use std::time::Instant;
use std::vec::Vec;

const INNER: u64 = 25600;

fn splitmix(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn random_words(seed: u64) -> [u64; 1024] {
    let mut s = seed;
    let mut w = [0u64; 1024];
    let mut i = 0;
    while i < 1024 {
        w[i] = splitmix(&mut s);
        i += 1;
    }
    w
}

fn nanos(t0: &Instant) -> u64 {
    let d = Instant::now().duration_since(*t0);
    d.as_secs() * 1000000000 + d.subsec_nanos() as u64
}

fn line(name: &str, t: &mut Vec<u64>, check: u64) {
    // Insertion sort; t is short.
    let mut i = 1;
    while i < t.len() {
        let mut j = i;
        while j > 0 && t[j - 1] > t[j] {
            let x = t[j];
            t[j] = t[j - 1];
            t[j - 1] = x;
            j -= 1;
        }
        i += 1;
    }
    let n = t.len();
    let per = |x: u64| (x as f64) / (INNER as f64);
    println!(
        "PROFILE {:<28} {:>8.1} [{:.1}-{:.1}] ns/pair check {}",
        name,
        per(t[n / 2]),
        per(t[0]),
        per(t[n - 1]),
        check
    );
}

// ---- The pieces. Each reads two arrays of 1,024 words.

/// Loads only: both inputs read, folded with xor.
fn loads(a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut x = 0u64;
    for i in 0..1024 {
        x ^= a[i] ^ b[i];
    }
    x
}

/// The AND, stored by index into an output that already exists.
fn and_store(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) {
    for i in 0..1024 {
        out[i] = a[i] & b[i];
    }
}

/// The AND and its count, nothing stored (`and_len`).
fn and_count(a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut c = 0u64;
    for i in 0..1024 {
        c += (a[i] & b[i]).count_ones() as u64;
    }
    c
}

/// The count of one array alone.
fn count_only(a: &[u64; 1024]) -> u64 {
    let mut c = 0u64;
    for i in 0..1024 {
        c += a[i].count_ones() as u64;
    }
    c
}

/// The AND, its count and a store by index, in one pass.
fn and_count_store(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut c = 0u64;
    for i in 0..1024 {
        let w = a[i] & b[i];
        c += w.count_ones() as u64;
        out[i] = w;
    }
    c
}

/// The AND pushed into a new `Vec` (reserved once), no count.
fn and_push(a: &[u64; 1024], b: &[u64; 1024]) -> Vec<u64> {
    let mut v = Vec::new();
    v.reserve_exact(1024);
    for i in 0..1024 {
        v.push(a[i] & b[i]);
    }
    v
}

/// The AND and its count pushed into a new `Vec` (as the library's loop).
fn and_count_push(a: &[u64; 1024], b: &[u64; 1024]) -> (Vec<u64>, u64) {
    let mut v = Vec::new();
    v.reserve_exact(1024);
    let mut c = 0u64;
    for i in 0..1024 {
        let w = a[i] & b[i];
        c += w.count_ones() as u64;
        v.push(w);
    }
    (v, c)
}

/// A zeroed `Vec` of 1,024 words, then the AND, count and store by index.
fn and_count_zeroed(a: &[u64; 1024], b: &[u64; 1024]) -> (Vec<u64>, u64) {
    let mut v = vec![0u64; 1024];
    let mut c = 0u64;
    for i in 0..1024 {
        let w = a[i] & b[i];
        c += w.count_ones() as u64;
        v[i] = w;
    }
    (v, c)
}

/// `Simd<u64, 4>`: the AND and a vector store, the count from each lane.
fn simd_and_count_lanes(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut c = 0u64;
    let mut i = 0;
    while i < 1024 {
        let w = u64x4::from_slice(&a[i..]) & u64x4::from_slice(&b[i..]);
        w.copy_to_slice(&mut out[i..]);
        c += (w[0].count_ones() + w[1].count_ones() + w[2].count_ones() + w[3].count_ones()) as u64;
        i += 4;
    }
    c
}

/// `Simd<u64, 4>`: the AND and a vector store, then the count of the stored words.
fn simd_and_then_count(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut i = 0;
    while i < 1024 {
        let w = u64x4::from_slice(&a[i..]) & u64x4::from_slice(&b[i..]);
        w.copy_to_slice(&mut out[i..]);
        i += 4;
    }
    count_only(out)
}

fn csa(h: &mut u64x4, l: &mut u64x4, a: u64x4, b: u64x4, c: u64x4) {
    let u = a ^ b;
    *h = (a & b) | (u & c);
    *l = u ^ c;
}

fn lanes(v: u64x4) -> u64 {
    (v[0].count_ones() + v[1].count_ones() + v[2].count_ones() + v[3].count_ones()) as u64
}

/// `Simd<u64, 4>`: the AND, a vector store and a Harley-Seal count (16
/// vectors to a block), with a scalar count of each block's sixteens.
fn simd_and_harley_seal(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut fours, mut eights) = (z, z, z, z);
    let (mut twos_a, mut twos_b, mut fours_a, mut fours_b, mut eights_a, mut eights_b, mut sixteens) =
        (z, z, z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let v = [
            ld(out, a, b, i),
            ld(out, a, b, i + 4),
            ld(out, a, b, i + 8),
            ld(out, a, b, i + 12),
            ld(out, a, b, i + 16),
            ld(out, a, b, i + 20),
            ld(out, a, b, i + 24),
            ld(out, a, b, i + 28),
            ld(out, a, b, i + 32),
            ld(out, a, b, i + 36),
            ld(out, a, b, i + 40),
            ld(out, a, b, i + 44),
            ld(out, a, b, i + 48),
            ld(out, a, b, i + 52),
            ld(out, a, b, i + 56),
            ld(out, a, b, i + 60),
        ];
        let o = ones;
        csa(&mut twos_a, &mut ones, o, v[0], v[1]);
        let o = ones;
        csa(&mut twos_b, &mut ones, o, v[2], v[3]);
        let t = twos;
        csa(&mut fours_a, &mut twos, t, twos_a, twos_b);
        let o = ones;
        csa(&mut twos_a, &mut ones, o, v[4], v[5]);
        let o = ones;
        csa(&mut twos_b, &mut ones, o, v[6], v[7]);
        let t = twos;
        csa(&mut fours_b, &mut twos, t, twos_a, twos_b);
        let f = fours;
        csa(&mut eights_a, &mut fours, f, fours_a, fours_b);
        let o = ones;
        csa(&mut twos_a, &mut ones, o, v[8], v[9]);
        let o = ones;
        csa(&mut twos_b, &mut ones, o, v[10], v[11]);
        let t = twos;
        csa(&mut fours_a, &mut twos, t, twos_a, twos_b);
        let o = ones;
        csa(&mut twos_a, &mut ones, o, v[12], v[13]);
        let o = ones;
        csa(&mut twos_b, &mut ones, o, v[14], v[15]);
        let t = twos;
        csa(&mut fours_b, &mut twos, t, twos_a, twos_b);
        let f = fours;
        csa(&mut eights_b, &mut fours, f, fours_a, fours_b);
        let e = eights;
        csa(&mut sixteens, &mut eights, e, eights_a, eights_b);
        total += lanes(sixteens);
        i += 64;
    }
    16 * total + 8 * lanes(eights) + 4 * lanes(fours) + 2 * lanes(twos) + lanes(ones)
}

fn ld(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024], i: usize) -> u64x4 {
    let w = u64x4::from_slice(&a[i..]) & u64x4::from_slice(&b[i..]);
    w.copy_to_slice(&mut out[i..]);
    w
}

/// Four vectors a step: ones and twos carried, the fours counted by `popcnt`.
fn simd_and_csa4(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut ta, mut tb, mut fours) = (z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let v0 = ld(out, a, b, i);
        let v1 = ld(out, a, b, i + 4);
        let v2 = ld(out, a, b, i + 8);
        let v3 = ld(out, a, b, i + 12);
        let o = ones;
        csa(&mut ta, &mut ones, o, v0, v1);
        let o = ones;
        csa(&mut tb, &mut ones, o, v2, v3);
        let t = twos;
        csa(&mut fours, &mut twos, t, ta, tb);
        total += lanes(fours);
        i += 16;
    }
    4 * total + 2 * lanes(twos) + lanes(ones)
}

/// Eight vectors a step: ones, twos and fours carried, the eights counted.
fn simd_and_csa8(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut fours, mut ta, mut tb, mut fa, mut fb, mut eights) = (z, z, z, z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let v0 = ld(out, a, b, i);
        let v1 = ld(out, a, b, i + 4);
        let v2 = ld(out, a, b, i + 8);
        let v3 = ld(out, a, b, i + 12);
        let v4 = ld(out, a, b, i + 16);
        let v5 = ld(out, a, b, i + 20);
        let v6 = ld(out, a, b, i + 24);
        let v7 = ld(out, a, b, i + 28);
        let o = ones;
        csa(&mut ta, &mut ones, o, v0, v1);
        let o = ones;
        csa(&mut tb, &mut ones, o, v2, v3);
        let t = twos;
        csa(&mut fa, &mut twos, t, ta, tb);
        let o = ones;
        csa(&mut ta, &mut ones, o, v4, v5);
        let o = ones;
        csa(&mut tb, &mut ones, o, v6, v7);
        let t = twos;
        csa(&mut fb, &mut twos, t, ta, tb);
        let f = fours;
        csa(&mut eights, &mut fours, f, fa, fb);
        total += lanes(eights);
        i += 32;
    }
    8 * total + 4 * lanes(fours) + 2 * lanes(twos) + lanes(ones)
}

fn ld2(a: &[u64; 1024], b: &[u64; 1024], i: usize) -> u64x4 {
    u64x4::from_slice(&a[i..]) & u64x4::from_slice(&b[i..])
}

fn ld1(a: &[u64; 1024], i: usize) -> u64x4 {
    u64x4::from_slice(&a[i..])
}

/// The CSA-of-8 count of `a & b`, nothing stored (`and_len`).
fn simd_and_count_csa8(a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut fours, mut ta, mut tb, mut fa, mut fb, mut eights) = (z, z, z, z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let o = ones;
        csa(&mut ta, &mut ones, o, ld2(a, b, i), ld2(a, b, i + 4));
        let o = ones;
        csa(&mut tb, &mut ones, o, ld2(a, b, i + 8), ld2(a, b, i + 12));
        let t = twos;
        csa(&mut fa, &mut twos, t, ta, tb);
        let o = ones;
        csa(&mut ta, &mut ones, o, ld2(a, b, i + 16), ld2(a, b, i + 20));
        let o = ones;
        csa(&mut tb, &mut ones, o, ld2(a, b, i + 24), ld2(a, b, i + 28));
        let t = twos;
        csa(&mut fb, &mut twos, t, ta, tb);
        let f = fours;
        csa(&mut eights, &mut fours, f, fa, fb);
        total += lanes(eights);
        i += 32;
    }
    8 * total + 4 * lanes(fours) + 2 * lanes(twos) + lanes(ones)
}

/// The CSA-of-8 count of one array.
fn simd_count_csa8(a: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut fours, mut ta, mut tb, mut fa, mut fb, mut eights) = (z, z, z, z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let o = ones;
        csa(&mut ta, &mut ones, o, ld1(a, i), ld1(a, i + 4));
        let o = ones;
        csa(&mut tb, &mut ones, o, ld1(a, i + 8), ld1(a, i + 12));
        let t = twos;
        csa(&mut fa, &mut twos, t, ta, tb);
        let o = ones;
        csa(&mut ta, &mut ones, o, ld1(a, i + 16), ld1(a, i + 20));
        let o = ones;
        csa(&mut tb, &mut ones, o, ld1(a, i + 24), ld1(a, i + 28));
        let t = twos;
        csa(&mut fb, &mut twos, t, ta, tb);
        let f = fours;
        csa(&mut eights, &mut fours, f, fa, fb);
        total += lanes(eights);
        i += 32;
    }
    8 * total + 4 * lanes(fours) + 2 * lanes(twos) + lanes(ones)
}

/// Two passes: the AND stored with `Simd`, then the CSA-of-8 count of the output.
fn simd_and_then_csa8(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut i = 0;
    while i < 1024 {
        let w = u64x4::from_slice(&a[i..]) & u64x4::from_slice(&b[i..]);
        w.copy_to_slice(&mut out[i..]);
        i += 4;
    }
    simd_count_csa8(out)
}

/// The simplest carry-save step: two vectors at a time folded into ones and
/// twos, the twos counted by scalar `popcnt` each step.
fn simd_and_csa2(out: &mut [u64; 1024], a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut ones = u64x4::splat(0);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let x = u64x4::from_slice(&a[i..]) & u64x4::from_slice(&b[i..]);
        let y = u64x4::from_slice(&a[i + 4..]) & u64x4::from_slice(&b[i + 4..]);
        x.copy_to_slice(&mut out[i..]);
        y.copy_to_slice(&mut out[i + 4..]);
        let u = ones ^ x;
        let twos = (ones & x) | (u & y);
        ones = u ^ y;
        total += lanes(twos);
        i += 8;
    }
    2 * total + lanes(ones)
}

/// The allocation alone: a `Vec` of 1,024 words reserved and dropped.
fn alloc_only() -> usize {
    let mut v: Vec<u64> = Vec::new();
    v.reserve_exact(1024);
    v.push(1);
    v.len()
}

/// The bitset store of these words, one value at a time.
fn store_of(w: &[u64; 1024]) -> BitsetStore {
    let mut s = BitsetStore::new();
    let mut x: u32 = 0;
    while x < 65536 {
        if (w[(x / 64) as usize] >> (x % 64)) & 1 == 1 {
            s.insert(x as u16);
        }
        x += 1;
    }
    s
}

/// Task 06f: `Simd` loads and AND, each lane counted by `popcnt`, no CSA.
fn simd_and_count_lanes_only(a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let mut c = 0u64;
    let mut i = 0;
    while i < 1024 {
        c += lanes(ld2(a, b, i));
        i += 4;
    }
    c
}

/// Task 06f: the CSA of 4 vectors, nothing stored.
fn simd_and_count_csa4(a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut ta, mut tb, mut fours) = (z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 1024 {
        let o = ones;
        csa(&mut ta, &mut ones, o, ld2(a, b, i), ld2(a, b, i + 4));
        let o = ones;
        csa(&mut tb, &mut ones, o, ld2(a, b, i + 8), ld2(a, b, i + 12));
        let t = twos;
        csa(&mut fours, &mut twos, t, ta, tb);
        total += lanes(fours);
        i += 16;
    }
    4 * total + 2 * lanes(twos) + lanes(ones)
}

/// Task 06f: the CSA of 8 over the two halves of the arrays at once (two
/// streams per input, two trees), nothing stored.
fn simd_and_count_csa8_split(a: &[u64; 1024], b: &[u64; 1024]) -> u64 {
    let z = u64x4::splat(0);
    let (mut ones, mut twos, mut ta, mut tb, mut fours) = (z, z, z, z, z);
    let (mut ones2, mut twos2, mut ta2, mut tb2, mut fours2) = (z, z, z, z, z);
    let mut total = 0u64;
    let mut i = 0;
    while i < 512 {
        let o = ones;
        csa(&mut ta, &mut ones, o, ld2(a, b, i), ld2(a, b, i + 4));
        let o = ones2;
        csa(&mut ta2, &mut ones2, o, ld2(a, b, i + 512), ld2(a, b, i + 516));
        let o = ones;
        csa(&mut tb, &mut ones, o, ld2(a, b, i + 8), ld2(a, b, i + 12));
        let o = ones2;
        csa(&mut tb2, &mut ones2, o, ld2(a, b, i + 520), ld2(a, b, i + 524));
        let t = twos;
        csa(&mut fours, &mut twos, t, ta, tb);
        let t = twos2;
        csa(&mut fours2, &mut twos2, t, ta2, tb2);
        total += lanes(fours) + lanes(fours2);
        i += 16;
    }
    4 * total + 2 * (lanes(twos) + lanes(twos2)) + lanes(ones) + lanes(ones2)
}

/// Task 06f: the same pieces over 256 pairs of distinct inputs, as the
/// protocol's synthetic row (4 MiB of inputs, so out of L2). Each line is ns
/// per pair, over 100 passes over the 256 pairs.
fn synthetic(reps: usize) {
    let n = 256;
    let mut a: Vec<Box<[u64; 1024]>> = Vec::new();
    let mut b: Vec<Box<[u64; 1024]>> = Vec::new();
    let mut sa: Vec<BitsetStore> = Vec::new();
    let mut sb: Vec<BitsetStore> = Vec::new();
    let mut k = 0;
    while k < n {
        a.push(Box::new(random_words(1000 + k as u64)));
        b.push(Box::new(random_words(5000 + k as u64)));
        sa.push(store_of(&a[k]));
        sb.push(store_of(&b[k]));
        k += 1;
    }
    let mut k = 0;
    while k < 4 {
        let pa = &a[k][0] as *const u64 as usize;
        let pb = &b[k][0] as *const u64 as usize;
        let v: Vec<u64> = vec![0u64; 1024];
        let ps = &v[0] as *const u64 as usize;
        println!("ALIGN a {} b {} vec {}", pa % 64, pb % 64, ps % 64);
        k += 1;
    }
    let mut outs: Vec<Box<[u64; 1024]>> = Vec::new();
    let mut k = 0;
    while k < n {
        outs.push(Box::new([0u64; 1024]));
        k += 1;
    }
    let names = [
        "S loads (xor-fold a, b)",
        "S scalar and+count (06a)",
        "S simd and, CSA8, no store",
        "S simd CSA8, one array",
        "S and+count+push (06a and)",
        "S BitsetStore::and (lib)",
        "S zeroed Vec + simd CSA8",
        "S simd CSA8 into reused out",
        "S zeroed Vec alone",
        "S scalar and+count, reused",
        "S simd and+store, reused",
        "S reserve+push, no count",
        "S simd and, lane popcnt",
        "S simd and, CSA4, no store",
        "S simd and, CSA4 x2 halves",
        "L BitsetStore::and, kept",
        "L and+count+push, kept",
        "L zeroed + simd CSA4, kept",
        "L zeroed + simd lanes, kept",
        "L zeroed + simd CSA8, kept",
    ];
    let mut piece = 0;
    while piece < names.len() {
        let mut t = Vec::new();
        let mut check = 0u64;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c = 0u64;
            let mut pass = 0;
            while pass < 100 {
                if piece >= 15 {
                    // As the bitmap-level `and` does: all 256 results live
                    // until the pass ends.
                    let mut kept: Vec<Vec<u64>> = Vec::new();
                    let mut kept_s: Vec<BitsetStore> = Vec::new();
                    let mut k = 0;
                    while k < n {
                        if piece == 15 {
                            let x = sa[k].and(&sb[k]);
                            c = c.wrapping_add(x.len() as u64);
                            kept_s.push(x);
                        } else if piece == 16 {
                            let (v, s) = and_count_push(&a[k], &b[k]);
                            c = c.wrapping_add(s);
                            kept.push(v);
                        } else {
                            let mut v: Vec<u64> = vec![0u64; 1024];
                            let s = {
                                let arr: &mut [u64; 1024] = (&mut v[..]).try_into().unwrap();
                                if piece == 17 {
                                    simd_and_csa4(arr, &a[k], &b[k])
                                } else if piece == 18 {
                                    simd_and_count_lanes(arr, &a[k], &b[k])
                                } else {
                                    simd_and_csa8(arr, &a[k], &b[k])
                                }
                            };
                            c = c.wrapping_add(s);
                            kept.push(v);
                        }
                        k += 1;
                    }
                    pass += 1;
                    continue;
                }
                let mut k = 0;
                while k < n {
                    c = c.wrapping_add(match piece {
                        0 => loads(&a[k], &b[k]),
                        1 => and_count(&a[k], &b[k]),
                        2 => simd_and_count_csa8(&a[k], &b[k]),
                        3 => simd_count_csa8(&a[k]),
                        4 => and_count_push(&a[k], &b[k]).1,
                        5 => sa[k].and(&sb[k]).len() as u64,
                        6 => {
                            let mut v = Box::new([0u64; 1024]);
                            simd_and_csa8(&mut v, &a[k], &b[k])
                        }
                        7 => simd_and_csa8(&mut outs[k], &a[k], &b[k]),
                        8 => {
                            let v: Vec<u64> = vec![0u64; 1024];
                            v[k % 1024]
                        }
                        9 => and_count_store(&mut outs[k], &a[k], &b[k]),
                        10 => {
                            and_store(&mut outs[k], &a[k], &b[k]);
                            outs[k][k % 1024]
                        }
                        11 => and_push(&a[k], &b[k])[k % 1024],
                        12 => simd_and_count_lanes_only(&a[k], &b[k]),
                        13 => simd_and_count_csa4(&a[k], &b[k]),
                        _ => simd_and_count_csa8_split(&a[k], &b[k]),
                    });
                    k += 1;
                }
                pass += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                // 100 passes of 256 pairs: INNER pairs, as `line` divides.
                t.push(dt);
            }
            check = c;
            r += 1;
        }
        line(names[piece], &mut t, check);
        piece += 1;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut reps: usize = 7;
    if args.len() >= 2 {
        reps = args[1].parse().unwrap();
    }
    if args.len() == 3 {
        synthetic(reps);
        return;
    }
    // On the heap, each in its own allocation, as a bitset store's words are.
    let a = Box::new(random_words(1));
    let b = Box::new(random_words(2));
    let sa = store_of(&a);
    let sb = store_of(&b);
    let mut out = Box::new([0u64; 1024]);

    let mut piece = 0;
    while piece < 23 {
        let mut t = Vec::new();
        let mut check = 0u64;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c = 0u64;
            let mut k = 0;
            while k < INNER {
                // Vary an input a little, so no pass can be hoisted.
                let bb = if k % 2 == 0 { &b } else { &a };
                let sbb = if k % 2 == 0 { &sb } else { &sa };
                c = c.wrapping_add(match piece {
                    0 => loads(&a, bb),
                    1 => {
                        and_store(&mut out, &a, bb);
                        out[k as usize % 1024]
                    }
                    2 => and_count(&a, bb),
                    3 => count_only(bb),
                    4 => and_count_store(&mut out, &a, bb),
                    5 => and_push(&a, bb)[k as usize % 1024],
                    6 => and_count_push(&a, bb).1,
                    7 => alloc_only() as u64,
                    8 => sa.and(sbb).len() as u64,
                    9 => sa.or(sbb).len() as u64,
                    10 => sa.xor(sbb).len() as u64,
                    11 => sa.andnot(sbb).len() as u64,
                    12 => sbb.len() as u64,
                    13 => and_count_zeroed(&a, bb).1,
                    14 => simd_and_count_lanes(&mut out, &a, bb),
                    15 => simd_and_then_count(&mut out, &a, bb),
                    16 => simd_and_harley_seal(&mut out, &a, bb),
                    17 => simd_and_csa2(&mut out, &a, bb),
                    18 => simd_and_csa4(&mut out, &a, bb),
                    19 => simd_and_csa8(&mut out, &a, bb),
                    20 => simd_and_count_csa8(&a, bb),
                    21 => simd_count_csa8(bb),
                    _ => simd_and_then_csa8(&mut out, &a, bb),
                });
                k += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
            r += 1;
        }
        let name = match piece {
            0 => "loads (xor-fold a, b)",
            1 => "and, store by index",
            2 => "and + count (no store)",
            3 => "count of one array",
            4 => "and + count + store by index",
            5 => "and + push (reserved Vec)",
            6 => "and + count + push",
            7 => "allocate 8 KiB Vec",
            8 => "BitsetStore::and",
            9 => "BitsetStore::or",
            10 => "BitsetStore::xor",
            11 => "BitsetStore::andnot",
            12 => "loop overhead (len)",
            13 => "zeroed Vec + and+count+index",
            14 => "simd and+store, lane popcnt",
            15 => "simd and+store, then count",
            16 => "simd and+store, Harley-Seal",
            17 => "simd and+store, CSA of 2",
            18 => "simd and+store, CSA of 4",
            19 => "simd and+store, CSA of 8",
            20 => "simd and, CSA of 8, no store",
            21 => "simd CSA of 8, one array",
            _ => "simd and+store, then CSA8",
        };
        line(name, &mut t, check);
        piece += 1;
    }
}
