// SPDX-License-Identifier: Apache-2.0

//! The roarproof harness (docs/bench/PROTOCOL.md), in the Rust dialect: its
//! own arithmetic and indexing are checked at run time, and everything it
//! measures is roarproof's verified code. Same commands and output as
//! `../c/croaring_harness.c`:
//!
//!   H dense A.bin B.bin | successive SET.bin | write SET.bin | build SET.bin
//!   H run SCRIPTS OUT | read IN OUT
//!
//! Each timed line is
//!   RESULT impl workload input op per bytes allocs check rss_kb t1 .. t7
//! with each pass's time in nanoseconds; `report.py` divides by `per`.

mod sorted;

use roarproof::bitmap::RoaringBitmap;
use roarproof::encoder::encode_sorted_checked;
use std::time::Instant;
use std::vec::Vec;

const IMPL: &str = "roarproof";

fn words(bytes: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        out.push(
            (bytes[i] as u32)
                | ((bytes[i + 1] as u32) << 8)
                | ((bytes[i + 2] as u32) << 16)
                | ((bytes[i + 3] as u32) << 24),
        );
        i += 4;
    }
    out
}

fn read_words(path: &str) -> Vec<u32> {
    let bytes = std::fs::read(path).unwrap();
    words(&bytes)
}

/// The bitmaps of a set file: each one's IDs.
fn load_sets(path: &str) -> Vec<Vec<u32>> {
    let w = read_words(path);
    let count = w[0] as usize;
    let mut out = Vec::new();
    let mut p = 1;
    let mut i = 0;
    while i < count {
        let n = w[p] as usize;
        let mut v = Vec::new();
        let mut k = 0;
        while k < n {
            v.push(w[p + 1 + k]);
            k += 1;
        }
        out.push(v);
        p += 1 + n;
        i += 1;
    }
    out
}

fn base_name(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut start = 0;
    let mut end = bytes.len();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' {
            start = i + 1;
            end = bytes.len();
        }
        if bytes[i] == b'.' {
            end = i;
        }
        i += 1;
    }
    let mut s = String::new();
    let mut k = start;
    while k < end {
        s.push(bytes[k] as char);
        k += 1;
    }
    s
}

/// Peak resident memory, from /proc/self/status (VmHWM, in kB).
fn peak_rss_kb() -> u64 {
    let bytes = match std::fs::read("/proc/self/status") {
        Ok(b) => b,
        Err(_) => return 0,
    };
    let key = b"VmHWM:";
    let mut i = 0;
    while i + key.len() <= bytes.len() {
        let mut same = true;
        let mut k = 0;
        while k < key.len() {
            if bytes[i + k] != key[k] {
                same = false;
                break;
            }
            k += 1;
        }
        if same {
            let mut j = i + key.len();
            let mut v: u64 = 0;
            while j < bytes.len() && bytes[j] != b'\n' {
                if bytes[j] >= b'0' && bytes[j] <= b'9' {
                    v = v * 10 + (bytes[j] - b'0') as u64;
                }
                j += 1;
            }
            return v;
        }
        i += 1;
    }
    0
}

fn nanos(t0: &Instant) -> u64 {
    let d = Instant::now().duration_since(*t0);
    d.as_secs() * 1000000000 + d.subsec_nanos() as u64
}

fn report(workload: &str, input: &str, op: &str, per: u64, bytes: u64, check: u64, t: &[u64]) {
    let mut line = String::new();
    let mut i = 0;
    while i < t.len() {
        line.push_str(&format!(" {}", t[i]));
        i += 1;
    }
    // Rattle's allocator has no counting hook: allocations are "n/a".
    println!(
        "RESULT {} {} {} {} {} {} n/a {} {}{}",
        IMPL,
        workload,
        input,
        op,
        per,
        bytes,
        check,
        peak_rss_kb(),
        line
    );
}

fn build_all(sets: &Vec<Vec<u32>>) -> Vec<RoaringBitmap> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < sets.len() {
        let mut b = RoaringBitmap::from_slice(&sets[i]);
        b.run_optimize();
        out.push(b);
        i += 1;
    }
    out
}

const OPS: [&str; 5] = ["and", "and_count", "or", "xor", "andnot"];

fn apply(o: usize, a: &RoaringBitmap, b: &RoaringBitmap) -> RoaringBitmap {
    if o == 0 {
        a.and(b)
    } else if o == 2 {
        a.or(b)
    } else if o == 3 {
        a.xor(b)
    } else {
        a.andnot(b)
    }
}

fn dense(pa: &str, pb: &str, reps: usize) {
    let sa = load_sets(pa);
    let a = build_all(&sa);
    let b = build_all(&load_sets(pb));
    // Container pairs: the keys of A. Each pass makes 25,600 pairs.
    let mut pairs: u64 = 0;
    let mut i = 0;
    while i < sa[0].len() {
        if i == 0 || sa[0][i] >> 16 != sa[0][i - 1] >> 16 {
            pairs += 1;
        }
        i += 1;
    }
    let inner: u64 = 25600 / pairs;
    let name = base_name(pa);
    let nb = name.as_bytes();
    let hot = nb.len() >= 3 && nb[nb.len() - 3] == b'h' && nb[nb.len() - 2] == b'o' && nb[nb.len() - 1] == b't';
    let input = if hot { "hot" } else { "synthetic" };
    let mut o = 0;
    while o < 5 {
        let mut t = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut k = 0;
            while k < inner {
                if o == 1 {
                    c += a[0].and_len(&b[0]);
                } else {
                    let x = apply(o, &a[0], &b[0]);
                    c += x.len();
                }
                k += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c / inner;
            r += 1;
        }
        report("dense", input, OPS[o], inner * pairs, 0, check, &t);
        o += 1;
    }
}

fn successive(path: &str, reps: usize) {
    let b = build_all(&load_sets(path));
    let mut o = 0;
    while o < 5 {
        let mut t = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut i = 0;
            while i + 1 < b.len() {
                if o == 1 {
                    c += b[i].and_len(&b[i + 1]);
                } else {
                    let x = apply(o, &b[i], &b[i + 1]);
                    c += x.len();
                }
                i += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
            r += 1;
        }
        report("successive", &base_name(path), OPS[o], 1000, 0, check, &t);
        o += 1;
    }
}

/// Task 06e's profile of the successive workload (not part of the protocol):
/// the same passes cut into their parts. Each line is the median of `reps`
/// passes, in µs per pass:
///   and, and_len: the whole operation, as `successive` times it;
///   walk: a walk over the keys of each pair, counting equal keys;
///   pairs_and, pairs_or, pairs_xor, pairs_andnot: `Container` ops on the
///     pairs of equal keys only, with each result's `len`;
///   pairs_count: `and_len` of one-container bitmaps, one per such pair;
///   aa_and, aa_count, aa_andnot, aa_or, aa_xor: the same on the
///     array x array pairs only;
///   empty: `RoaringBitmap::new()` and its `len` per pair.
fn profile(path: &str, reps: usize) {
    let sets = load_sets(path);
    let b = build_all(&sets);
    // Each bitmap as (key, container, its values) per key, kinds as
    // run_optimize leaves them.
    let mut keys: Vec<Vec<u16>> = Vec::new();
    let mut conts: Vec<Vec<roarproof::container::Container>> = Vec::new();
    let mut lows: Vec<Vec<RoaringBitmap>> = Vec::new();
    let mut s = 0;
    while s < sets.len() {
        let ids = &sets[s];
        let mut ks: Vec<u16> = Vec::new();
        let mut cs: Vec<roarproof::container::Container> = Vec::new();
        let mut ls: Vec<RoaringBitmap> = Vec::new();
        let mut i = 0;
        while i < ids.len() {
            let k = (ids[i] >> 16) as u16;
            let mut c = roarproof::container::Container::new();
            let mut v: Vec<u32> = Vec::new();
            while i < ids.len() && (ids[i] >> 16) as u16 == k {
                c.insert((ids[i] & 0xffff) as u16);
                v.push(ids[i]);
                i += 1;
            }
            let mut one = RoaringBitmap::from_slice(&v);
            one.run_optimize();
            ks.push(k);
            cs.push(c.optimize());
            ls.push(one);
        }
        keys.push(ks);
        conts.push(cs);
        lows.push(ls);
        s += 1;
    }
    // The matched pairs: (bitmap, index in it, index in the next).
    let mut pairs: Vec<(usize, usize, usize)> = Vec::new();
    let mut s = 0;
    while s + 1 < keys.len() {
        let (x, y) = (&keys[s], &keys[s + 1]);
        let (mut i, mut j) = (0, 0);
        while i < x.len() && j < y.len() {
            if x[i] < y[j] {
                i += 1;
            } else if y[j] < x[i] {
                j += 1;
            } else {
                pairs.push((s, i, j));
                i += 1;
                j += 1;
            }
        }
        s += 1;
    }
    let name = base_name(path);
    let mut part = 0;
    while part < 14 {
        let mut t: Vec<u64> = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            if part <= 1 {
                let mut i = 0;
                while i + 1 < b.len() {
                    if part == 1 {
                        c += b[i].and_len(&b[i + 1]);
                    } else {
                        c += b[i].and(&b[i + 1]).len();
                    }
                    i += 1;
                }
            } else if part == 2 {
                let mut s = 0;
                while s + 1 < keys.len() {
                    let (x, y) = (&keys[s], &keys[s + 1]);
                    let (mut i, mut j) = (0, 0);
                    while i < x.len() && j < y.len() {
                        if x[i] < y[j] {
                            i += 1;
                        } else if y[j] < x[i] {
                            j += 1;
                        } else {
                            c += 1;
                            i += 1;
                            j += 1;
                        }
                    }
                    s += 1;
                }
            } else if part <= 6 {
                let mut p = 0;
                while p < pairs.len() {
                    let (s, i, j) = pairs[p];
                    let (x, y) = (&conts[s][i], &conts[s + 1][j]);
                    let z = if part == 3 {
                        x.and(y)
                    } else if part == 4 {
                        x.or(y)
                    } else if part == 5 {
                        x.xor(y)
                    } else {
                        x.andnot(y)
                    };
                    c += z.len() as u64;
                    p += 1;
                }
            } else if part == 7 {
                let mut p = 0;
                while p < pairs.len() {
                    let (s, i, j) = pairs[p];
                    c += lows[s][i].and_len(&lows[s + 1][j]);
                    p += 1;
                }
            } else if part <= 12 {
                let mut p = 0;
                while p < pairs.len() {
                    let (s, i, j) = pairs[p];
                    let (x, y) = (&conts[s][i], &conts[s + 1][j]);
                    if x.len() <= 4096 && y.len() <= 4096 && !x.is_run() && !y.is_run() {
                        c += if part == 8 {
                            x.and(y).len() as u64
                        } else if part == 9 {
                            lows[s][i].and_len(&lows[s + 1][j])
                        } else if part == 10 {
                            x.andnot(y).len() as u64
                        } else if part == 11 {
                            x.or(y).len() as u64
                        } else {
                            x.xor(y).len() as u64
                        };
                    }
                    p += 1;
                }
            } else {
                let mut i = 0;
                while i + 1 < b.len() {
                    c += RoaringBitmap::new().len();
                    i += 1;
                }
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
            r += 1;
        }
        t.sort();
        let names = [
            "and", "and_len", "walk", "pairs_and", "pairs_or", "pairs_xor", "pairs_andnot", "pairs_count", "aa_and",
            "aa_count",
            "aa_andnot", "aa_or", "aa_xor", "empty",
        ];
        println!("PROFILE {} {} {:.2} check {}", name, names[part], t[t.len() / 2] as f64 / 1000.0, check);
        part += 1;
    }
    println!("PAIRS {} {} matched of {} bitmap pairs", name, pairs.len(), b.len() - 1);
}

// Candidate kernels for task 06e, written here in the Rust dialect (with its
// checks) to compare shapes before proving one. Not roarproof's code.
fn k_merge(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j, mut c) = (0, 0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        if x < y {
            i += 1;
        } else if y < x {
            j += 1;
        } else {
            c += 1;
            i += 1;
            j += 1;
        }
    }
    c
}

fn k_branchfree(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j, mut c) = (0, 0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        c += (x == y) as u64;
        i += (x <= y) as usize;
        j += (y <= x) as usize;
    }
    c
}

fn k_gallop(a: &[u16], b: &[u16]) -> u64 {
    let (a, b) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let m = b.len();
    let mut j = 0;
    let mut c = 0;
    let mut i = 0;
    while i < a.len() && j < m {
        let x = a[i];
        let mut step = 1;
        let mut lo = j;
        let mut hi = j;
        while hi < m && b[hi] < x {
            lo = hi + 1;
            hi += step;
            step *= 2;
        }
        if hi > m {
            hi = m;
        }
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if b[mid] < x {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        j = lo;
        if j < m && b[j] == x {
            c += 1;
        }
        i += 1;
    }
    c
}

fn k_simd(a: &[u16], b: &[u16], emit: bool) -> u64 {
    use core::simd::prelude::*;
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j, mut c) = (0, 0, 0u64);
    let mut out: Vec<u16> = Vec::new();
    while i + 8 <= n && j + 8 <= m {
        let va = u16x8::from_slice(&a[i..]);
        let last = a[i + 7];
        let mut mask: u64 = 0;
        loop {
            let vb = u16x8::from_slice(&b[j..]);
            let e = va.simd_eq(u16x8::splat(vb[0]))
                | va.simd_eq(u16x8::splat(vb[1]))
                | va.simd_eq(u16x8::splat(vb[2]))
                | va.simd_eq(u16x8::splat(vb[3]))
                | va.simd_eq(u16x8::splat(vb[4]))
                | va.simd_eq(u16x8::splat(vb[5]))
                | va.simd_eq(u16x8::splat(vb[6]))
                | va.simd_eq(u16x8::splat(vb[7]));
            mask |= e.to_bitmask();
            let bl = b[j + 7];
            if bl <= last {
                j += 8;
            }
            if bl >= last {
                break;
            }
            if j + 8 > m {
                let mut t = j;
                while t < m {
                    mask |= va.simd_eq(u16x8::splat(b[t])).to_bitmask();
                    t += 1;
                }
                break;
            }
        }
        if emit {
            let mut k = 0;
            while mask != 0 {
                if mask & 1 != 0 {
                    out.push(a[i + k]);
                }
                mask >>= 1;
                k += 1;
            }
        } else {
            c += mask.count_ones() as u64;
        }
        i += 8;
    }
    c + k_merge(&a[i..], &b[j..]) + out.len() as u64
}

fn k_simd16(a: &[u16], b: &[u16]) -> u64 {
    use core::simd::prelude::*;
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j, mut c) = (0, 0, 0u64);
    while i + 16 <= n && j + 16 <= m {
        let va = u16x16::from_slice(&a[i..]);
        let last = a[i + 15];
        let mut mask: u64 = 0;
        loop {
            let vb = u16x16::from_slice(&b[j..]);
            let mut e = va.simd_eq(u16x16::splat(vb[0]));
            let mut k = 1;
            while k < 16 {
                e = e | va.simd_eq(u16x16::splat(vb[k]));
                k += 1;
            }
            mask |= e.to_bitmask();
            let bl = b[j + 15];
            if bl <= last {
                j += 16;
            }
            if bl >= last {
                break;
            }
            if j + 16 > m {
                let mut t = j;
                while t < m {
                    mask |= va.simd_eq(u16x16::splat(b[t])).to_bitmask();
                    t += 1;
                }
                break;
            }
        }
        c += mask.count_ones() as u64;
        i += 16;
    }
    c + k_merge(&a[i..], &b[j..])
}

// As k_simd's count, but each broadcast's mask becomes bits first and the
// bits are ORed (the shape that is easiest to prove).
fn k_simd_bits(a: &[u16], b: &[u16]) -> u64 {
    use core::simd::prelude::*;
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j, mut c) = (0, 0, 0u64);
    while i + 8 <= n && j + 8 <= m {
        let va = u16x8::from_slice(&a[i..]);
        let last = a[i + 7];
        let mut mask: u64 = 0;
        loop {
            mask |= va.simd_eq(u16x8::splat(b[j])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 1])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 2])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 3])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 4])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 5])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 6])).to_bitmask()
                | va.simd_eq(u16x8::splat(b[j + 7])).to_bitmask();
            let bl = b[j + 7];
            if bl <= last {
                j += 8;
            }
            if bl >= last {
                break;
            }
            if j + 8 > m {
                let mut t = j;
                while t < m {
                    mask |= va.simd_eq(u16x8::splat(b[t])).to_bitmask();
                    t += 1;
                }
                break;
            }
        }
        c += mask.count_ones() as u64;
        i += 8;
    }
    c + k_merge(&a[i..], &b[j..])
}

// As k_simd's count, with two range checks before each block compare: a
// block of `b` wholly below the block of `a` is passed over, and one wholly
// above it ends the block, both with no compare.
fn k_simd_skip(a: &[u16], b: &[u16]) -> u64 {
    use core::simd::prelude::*;
    let (n, m) = (a.len(), b.len());
    let (mut i, mut j, mut c) = (0, 0, 0u64);
    while i + 8 <= n && j + 8 <= m {
        let va = u16x8::from_slice(&a[i..]);
        let first = a[i];
        let last = a[i + 7];
        let mut mask: u64 = 0;
        loop {
            if b[j] > last {
                break;
            }
            let bl = b[j + 7];
            if bl >= first {
                let vb = u16x8::from_slice(&b[j..]);
                let e = va.simd_eq(u16x8::splat(vb[0]))
                    | va.simd_eq(u16x8::splat(vb[1]))
                    | va.simd_eq(u16x8::splat(vb[2]))
                    | va.simd_eq(u16x8::splat(vb[3]))
                    | va.simd_eq(u16x8::splat(vb[4]))
                    | va.simd_eq(u16x8::splat(vb[5]))
                    | va.simd_eq(u16x8::splat(vb[6]))
                    | va.simd_eq(u16x8::splat(vb[7]));
                mask |= e.to_bitmask();
            }
            if bl <= last {
                j += 8;
            }
            if bl >= last {
                break;
            }
            if j + 8 > m {
                let mut t = j;
                while t < m {
                    mask |= va.simd_eq(u16x8::splat(b[t])).to_bitmask();
                    t += 1;
                }
                break;
            }
        }
        c += mask.count_ones() as u64;
        i += 8;
    }
    c + k_merge(&a[i..], &b[j..])
}

// The merges that make a list: branchy, pushing (as merge.rt), and branch-free
// into a buffer of n + m zeros, cut to length at the end.
fn k_or_branchy(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        if x < y {
            out.push(x);
            i += 1;
        } else if y < x {
            out.push(y);
            j += 1;
        } else {
            out.push(x);
            i += 1;
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

fn k_or_branchfree(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = vec![0u16; n + m];
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        out[k] = if x <= y { x } else { y };
        k += 1;
        i += (x <= y) as usize;
        j += (y <= x) as usize;
    }
    out.truncate(k);
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

// As k_or_branchfree, but pushing (only the capacity check branches), and
// with the shape the proof can use: values through `if` expressions.
fn k_or_push(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        out.push(if x <= y { x } else { y });
        i += (x <= y) as usize;
        j += (y <= x) as usize;
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

// As k_or_push, written with `if`s only (the shape of src/merge.rt).
fn k_or_ifs(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        let x = a[i];
        let y = b[j];
        let v = if x <= y { x } else { y };
        out.push(v);
        if x <= y {
            i += 1;
        }
        if y <= x {
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

fn k_xor_ifs(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        let x = a[i];
        let y = b[j];
        let v = if x <= y { x } else { y };
        if x != y {
            out.push(v);
        }
        if x <= y {
            i += 1;
        }
        if y <= x {
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

fn k_xor_branchy(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        if x < y {
            out.push(x);
            i += 1;
        } else if y < x {
            out.push(y);
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

fn k_xor_branchfree(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = vec![0u16; n + m];
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        out[k] = if x <= y { x } else { y };
        k += (x != y) as usize;
        i += (x <= y) as usize;
        j += (y <= x) as usize;
    }
    out.truncate(k);
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out.len() as u64
}

fn k_andnot_branchy(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = Vec::with_capacity(n);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        if x < y {
            out.push(x);
            i += 1;
        } else if y < x {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
    out.len() as u64
}

fn k_andnot_branchfree(a: &[u16], b: &[u16]) -> u64 {
    let (n, m) = (a.len(), b.len());
    let mut out: Vec<u16> = vec![0u16; n];
    let (mut i, mut j, mut k) = (0, 0, 0);
    while i < n && j < m {
        let (x, y) = (a[i], b[j]);
        out[k] = x;
        k += (x < y) as usize;
        i += (x <= y) as usize;
        j += (y <= x) as usize;
    }
    out.truncate(k);
    out.extend_from_slice(&a[i..]);
    out.len() as u64
}

fn k_hybrid(a: &[u16], b: &[u16], t: usize) -> u64 {
    let (n, m) = (a.len(), b.len());
    if n * t < m || m * t < n {
        k_gallop(a, b)
    } else {
        k_simd(a, b, false)
    }
}

fn kernels(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut lows: Vec<Vec<(u16, Vec<u16>)>> = Vec::new();
    let mut s = 0;
    while s < sets.len() {
        let ids = &sets[s];
        let mut ls: Vec<(u16, Vec<u16>)> = Vec::new();
        let mut i = 0;
        while i < ids.len() {
            let k = (ids[i] >> 16) as u16;
            let mut v: Vec<u16> = Vec::new();
            while i < ids.len() && (ids[i] >> 16) as u16 == k {
                v.push((ids[i] & 0xffff) as u16);
                i += 1;
            }
            ls.push((k, v));
        }
        lows.push(ls);
        s += 1;
    }
    // Array x array pairs only: at most 4,096 values, and not runs.
    let mut pairs: Vec<(usize, usize, usize)> = Vec::new();
    let mut s = 0;
    while s + 1 < lows.len() {
        let (x, y) = (&lows[s], &lows[s + 1]);
        let (mut i, mut j) = (0, 0);
        while i < x.len() && j < y.len() {
            if x[i].0 < y[j].0 {
                i += 1;
            } else if y[j].0 < x[i].0 {
                j += 1;
            } else {
                let mut c = roarproof::container::Container::new();
                let mut d = roarproof::container::Container::new();
                let mut k = 0;
                while k < x[i].1.len() {
                    c.insert(x[i].1[k]);
                    k += 1;
                }
                k = 0;
                while k < y[j].1.len() {
                    d.insert(y[j].1[k]);
                    k += 1;
                }
                let (c, d) = (c.optimize(), d.optimize());
                if c.len() <= 4096 && d.len() <= 4096 && !c.is_run() && !d.is_run() {
                    pairs.push((s, i, j));
                }
                i += 1;
                j += 1;
            }
        }
        s += 1;
    }
    let mut p = 0;
    let mut shown = 0;
    while p < pairs.len() {
        let (s, i, j) = pairs[p];
        let (x, y) = (&lows[s][i].1, &lows[s + 1][j].1);
        let (u, v) = (k_merge(x, y), k_simd(x, y, false));
        if u != v && shown < 3 {
            println!("MISMATCH pair {} sizes {} {} merge {} simd {}", p, x.len(), y.len(), u, v);
            let mut k = 0;
            while k < x.len() {
                if k_merge(&x[k..k + 1], y) == 1 {
                    println!("  common {} at a[{}]", x[k], k);
                }
                k += 1;
            }
            shown += 1;
        }
        p += 1;
    }
    let names = [
        "merge", "branchfree", "gallop", "simd_count", "simd_and", "simd16_count", "hybrid4", "hybrid8", "hybrid16",
        "hybrid32", "hybrid64", "simd_bits_count", "or_branchy", "or_branchfree", "xor_branchy", "xor_branchfree",
        "andnot_branchy", "andnot_branchfree", "or_push", "or_ifs", "xor_ifs", "simd_skip_count",
    ];
    let name = base_name(path);
    let mut part = 0;
    while part < 22 {
        let mut t: Vec<u64> = Vec::new();
        let mut check = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c = 0;
            let mut p = 0;
            while p < pairs.len() {
                let (s, i, j) = pairs[p];
                let (x, y) = (&lows[s][i].1, &lows[s + 1][j].1);
                c += if part == 0 {
                    k_merge(x, y)
                } else if part == 1 {
                    k_branchfree(x, y)
                } else if part == 2 {
                    k_gallop(x, y)
                } else if part <= 4 {
                    k_simd(x, y, part == 4)
                } else if part == 5 {
                    k_simd16(x, y)
                } else if part <= 10 {
                    k_hybrid(x, y, 1 << (part - 4))
                } else if part == 11 {
                    k_simd_bits(x, y)
                } else if part == 12 {
                    k_or_branchy(x, y)
                } else if part == 13 {
                    k_or_branchfree(x, y)
                } else if part == 14 {
                    k_xor_branchy(x, y)
                } else if part == 15 {
                    k_xor_branchfree(x, y)
                } else if part == 16 {
                    k_andnot_branchy(x, y)
                } else if part == 17 {
                    k_andnot_branchfree(x, y)
                } else if part == 18 {
                    k_or_push(x, y)
                } else if part == 19 {
                    k_or_ifs(x, y)
                } else if part == 20 {
                    k_xor_ifs(x, y)
                } else {
                    k_simd_skip(x, y)
                };
                p += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
            r += 1;
        }
        t.sort();
        println!("KERNEL {} {} {:.2} check {}", name, names[part], t[t.len() / 2] as f64 / 1000.0, check);
        part += 1;
    }
}

fn write_wl(path: &str, reps: usize) {
    let b = build_all(&load_sets(path));
    let mut t = Vec::new();
    let mut bytes: u64 = 0;
    let mut check: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let mut out: Vec<Vec<u8>> = Vec::new();
        let t0 = Instant::now();
        let mut i = 0;
        while i < b.len() {
            let _n = b[i].serialized_size();
            out.push(b[i].serialize());
            i += 1;
        }
        let dt = nanos(&t0);
        let mut total: u64 = 0;
        check = 0;
        let mut i = 0;
        while i < out.len() {
            total += out[i].len() as u64;
            check += out[i][0] as u64;
            i += 1;
        }
        bytes = total;
        if r > 0 {
            t.push(dt);
        }
        r += 1;
    }
    report("write", &base_name(path), "serialize", 1, bytes, check, &t);
}

fn build(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut ids: u64 = 0;
    let mut i = 0;
    while i < sets.len() {
        ids += sets[i].len() as u64;
        i += 1;
    }
    let mut t = Vec::new();
    let mut bytes: u64 = 0;
    let mut check: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let mut out: Vec<Vec<u8>> = Vec::new();
        let t0 = Instant::now();
        let mut i = 0;
        while i < sets.len() {
            let mut b = RoaringBitmap::from_slice(&sets[i]);
            b.run_optimize();
            out.push(b.serialize());
            i += 1;
        }
        let dt = nanos(&t0);
        let mut total: u64 = 0;
        check = 0;
        let mut i = 0;
        while i < out.len() {
            total += out[i].len() as u64;
            check += out[i][0] as u64;
            i += 1;
        }
        bytes = total;
        if r > 0 {
            t.push(dt);
        }
        r += 1;
    }
    report("build", &base_name(path), "from_slice+run_optimize+serialize", ids, bytes, check, &t);
}

/// The total length and the check of a pass's files.
fn sizes(out: &Vec<Vec<u8>>) -> (u64, u64) {
    let mut total: u64 = 0;
    let mut check: u64 = 0;
    let mut i = 0;
    while i < out.len() {
        total += out[i].len() as u64;
        check += out[i][0] as u64;
        i += 1;
    }
    (total, check)
}

/// The build workload with `encode_sorted`: the sets go into one array, each
/// one a slice of it, which `sorted.rt` checks once and then times.
fn build_sorted(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut flat: Vec<u32> = Vec::new();
    let mut bounds: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < sets.len() {
        let s = flat.len();
        flat.extend_from_slice(&sets[i]);
        bounds.push((s, flat.len()));
        i += 1;
    }
    drop(sets);
    let (times, last) = match sorted::encode_passes(&flat, &bounds, reps) {
        Some(x) => x,
        None => panic!("a set is not strictly increasing"),
    };
    let mut t = Vec::new();
    let mut k = 0;
    while k < times.len() {
        t.push(times[k].as_secs() * 1000000000 + times[k].subsec_nanos() as u64);
        k += 1;
    }
    let (bytes, check) = sizes(&last);
    report("build", &base_name(path), "encode_sorted", flat.len() as u64, bytes, check, &t);
}

/// The build workload with `encode_sorted_checked`, which checks the order
/// itself.
fn build_checked(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut ids: u64 = 0;
    let mut i = 0;
    while i < sets.len() {
        ids += sets[i].len() as u64;
        i += 1;
    }
    let mut t = Vec::new();
    let mut bytes: u64 = 0;
    let mut check: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let mut out: Vec<Vec<u8>> = Vec::new();
        let t0 = Instant::now();
        let mut i = 0;
        while i < sets.len() {
            match encode_sorted_checked(&sets[i]) {
                Some(b) => out.push(b),
                None => panic!("a set is not strictly increasing"),
            }
            i += 1;
        }
        let dt = nanos(&t0);
        let (b, c) = sizes(&out);
        bytes = b;
        check = c;
        if r > 0 {
            t.push(dt);
        }
        r += 1;
    }
    report("build", &base_name(path), "encode_sorted_checked", ids, bytes, check, &t);
}

/// The design notes' cases (docs/design/direct-encoder.md): each one's bytes
/// from `encode_sorted_checked` and from `from_slice`, `run_optimize` and
/// `serialize`, then the time of the README's case (the IDs 0 to 65,535)
/// both ways, in ns per call.
fn examples(reps: usize) {
    let mut cases: Vec<(&str, Vec<u32>)> = Vec::new();
    let mut a = Vec::new();
    let mut k: u32 = 0;
    while k < 1023 {
        a.push(k * 65536);
        k += 1;
    }
    let mut d: u32 = 0;
    while d < 4 {
        a.push(1023 * 65536 + d);
        d += 1;
    }
    cases.push(("1023-singletons-and-4-consecutive", a));
    let mut b = Vec::new();
    let mut v: u32 = 0;
    while v < 65536 {
        b.push(v);
        v += 1;
    }
    cases.push(("0-to-65535", b));
    cases.push(("one-id", vec![7]));
    cases.push(("0-and-2", vec![0, 2]));
    cases.push(("one-id-in-two-blocks", vec![0, 65536]));
    cases.push(("one-id-in-four-blocks", vec![0, 65536, 131072, 196608]));
    cases.push(("no-ids", Vec::new()));
    let mut i = 0;
    while i < cases.len() {
        let ids = &cases[i].1;
        let ours = match encode_sorted_checked(ids) {
            Some(b) => b.len(),
            None => panic!("not strictly increasing"),
        };
        let mut bm = RoaringBitmap::from_slice(ids);
        bm.run_optimize();
        println!("EXAMPLE {} ids {} encode_sorted {} from_slice+run_optimize+serialize {}", cases[i].0, ids.len(), ours, bm.serialize().len());
        i += 1;
    }
    // The README's case, timed: `reps` calls, each way.
    let ids = &cases[1].1;
    let bounds: Vec<(usize, usize)> = vec![(0, ids.len())];
    let (times, last) = match sorted::encode_passes(ids, &bounds, reps) {
        Some(x) => x,
        None => panic!("not strictly increasing"),
    };
    let mut t = Vec::new();
    let mut q = 0;
    while q < times.len() {
        t.push(times[q].as_secs() * 1000000000 + times[q].subsec_nanos() as u64);
        q += 1;
    }
    t.sort();
    println!("TIME 0-to-65535 encode_sorted median_ns {} bytes {}", t[t.len() / 2], last[0].len());
    let mut t2 = Vec::new();
    let mut r = 0;
    while r < reps {
        let t0 = Instant::now();
        let b = encode_sorted_checked(ids);
        let dt = nanos(&t0);
        if b.is_none() {
            panic!("not strictly increasing");
        }
        t2.push(dt);
        r += 1;
    }
    t2.sort();
    println!("TIME 0-to-65535 encode_sorted_checked median_ns {}", t2[t2.len() / 2]);
    let mut t3 = Vec::new();
    let mut r = 0;
    while r < reps {
        let t0 = Instant::now();
        let mut bm = RoaringBitmap::from_slice(ids);
        bm.run_optimize();
        let s = bm.serialize();
        let dt = nanos(&t0);
        if s.len() == 0 {
            panic!("empty");
        }
        t3.push(dt);
        r += 1;
    }
    t3.sort();
    println!("TIME 0-to-65535 from_slice+run_optimize+serialize median_ns {}", t3[t3.len() / 2]);
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.push((v & 255) as u8);
    out.push(((v >> 8) & 255) as u8);
    out.push(((v >> 16) & 255) as u8);
    out.push(((v >> 24) & 255) as u8);
}

fn run_scripts(inp: &str, outp: &str) {
    let w = read_words(inp);
    let mut out: Vec<u8> = Vec::new();
    let count = w[0] as usize;
    let mut p = 1;
    let mut t = 0;
    while t < count {
        let mut pool: Vec<RoaringBitmap> = Vec::new();
        let mut k = 0;
        while k < 4 {
            pool.push(RoaringBitmap::new());
            k += 1;
        }
        let m = w[p] as usize;
        p += 1;
        let mut k = 0;
        while k < m {
            let code = w[p] & 255;
            let a = ((w[p] >> 8) & 255) as usize;
            let q = ((w[p] >> 16) & 255) as usize;
            let x = w[p + 1];
            let y = w[p + 2];
            if code == 1 {
                pool[a].insert(x);
            } else if code == 2 {
                pool[a].remove(x);
            } else if code == 3 {
                let mut v = x as u64;
                while v < (x as u64) + (y as u64) {
                    pool[a].insert(v as u32);
                    v += 1;
                }
            } else if code >= 4 && code <= 7 {
                let r = if code == 4 {
                    pool[q].and(&pool[x as usize])
                } else if code == 5 {
                    pool[q].or(&pool[x as usize])
                } else if code == 6 {
                    pool[q].xor(&pool[x as usize])
                } else {
                    pool[q].andnot(&pool[x as usize])
                };
                pool[a] = r;
            } else if code == 8 {
                let v = pool[a].to_vec();
                let mut i = 0;
                while i < v.len() && i < x as usize {
                    pool[a].remove(v[i]);
                    i += 1;
                }
            } else if code == 9 {
                pool[a].run_optimize();
            } else {
                panic!("bad op");
            }
            p += 3;
            k += 1;
        }
        let mut k = 0;
        while k < 4 {
            let bytes = pool[k].serialize();
            put_u32(&mut out, bytes.len() as u32);
            out.extend_from_slice(&bytes);
            k += 1;
        }
        t += 1;
    }
    std::fs::write(outp, out).unwrap();
}

fn read_blobs(inp: &str, outp: &str) {
    let bytes = std::fs::read(inp).unwrap();
    let mut out: Vec<u8> = Vec::new();
    let mut p = 0;
    while p + 4 <= bytes.len() {
        let len = (bytes[p] as usize)
            | ((bytes[p + 1] as usize) << 8)
            | ((bytes[p + 2] as usize) << 16)
            | ((bytes[p + 3] as usize) << 24);
        p += 4;
        let blob = &bytes[p..p + len];
        match RoaringBitmap::deserialize(blob) {
            None => put_u32(&mut out, 0xffffffff),
            Some(b) => {
                let v = b.to_vec();
                put_u32(&mut out, v.len() as u32);
                let mut i = 0;
                while i < v.len() {
                    put_u32(&mut out, v[i]);
                    i += 1;
                }
            }
        }
        p += len;
    }
    std::fs::write(outp, out).unwrap();
}

const REAL: [&str; 12] = [
    "census-income",
    "census-income_srt",
    "census1881",
    "census1881_srt",
    "dimension_003",
    "dimension_008",
    "dimension_033",
    "uscensus2000",
    "weather_sept_85",
    "weather_sept_85_srt",
    "wikileaks-noquotes",
    "wikileaks-noquotes_srt",
];
const SYNTH: [&str; 3] = ["sparse", "dense1", "runs"];

/// Every workload on every input of `dir`, in one process. `what` is all,
/// dense, successive, write or build.
fn suite(dir: &str, what: &str, reps: usize) {
    let all = what == "all";
    if all || what == "dense" {
        dense(&format!("{}/dense1.bin", dir), &format!("{}/dense2.bin", dir), reps);
        dense(&format!("{}/dense1_hot.bin", dir), &format!("{}/dense2_hot.bin", dir), reps);
    }
    if all || what == "successive" {
        let mut i = 0;
        while i < REAL.len() {
            successive(&format!("{}/{}.bin", dir, REAL[i]), reps);
            i += 1;
        }
    }
    let mut w = 0;
    while w < 2 {
        let name = if w == 1 { "build" } else { "write" };
        if all || what == name {
            let mut i = 0;
            while i < SYNTH.len() + REAL.len() {
                let input = if i < SYNTH.len() { SYNTH[i] } else { REAL[i - SYNTH.len()] };
                let path = format!("{}/{}.bin", dir, input);
                if w == 1 {
                    build(&path, reps);
                    build_sorted(&path, reps);
                    build_checked(&path, reps);
                } else {
                    write_wl(&path, reps);
                }
                i += 1;
            }
        }
        w += 1;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut n = args.len();
    // A last argument of digits is the number of timed passes (default 7).
    let mut reps: usize = 7;
    if n >= 3 && args[1] != "run" && args[1] != "read" {
        let last = args[n - 1].as_bytes();
        let mut all_digits = last.len() > 0;
        let mut v: usize = 0;
        let mut i = 0;
        while i < last.len() {
            if last[i] < b'0' || last[i] > b'9' {
                all_digits = false;
                break;
            }
            v = v * 10 + (last[i] - b'0') as usize;
            i += 1;
        }
        if all_digits && v >= 1 && v <= 64 {
            reps = v;
            n -= 1;
        }
    }
    if n == 4 && args[1] == "suite" {
        suite(&args[2], &args[3], reps);
    } else if n == 4 && args[1] == "dense" {
        dense(&args[2], &args[3], reps);
    } else if n == 3 && args[1] == "successive" {
        successive(&args[2], reps);
    } else if n >= 3 && args[1] == "profile" {
        let mut i = 2;
        while i < n {
            profile(&args[i], reps);
            i += 1;
        }
    } else if n >= 3 && args[1] == "kernels" {
        let mut i = 2;
        while i < n {
            kernels(&args[i], reps);
            i += 1;
        }
    } else if n == 3 && args[1] == "write" {
        write_wl(&args[2], reps);
    } else if n == 3 && args[1] == "build" {
        build(&args[2], reps);
        build_sorted(&args[2], reps);
        build_checked(&args[2], reps);
    } else if n == 2 && args[1] == "examples" {
        examples(1001);
    } else if n == 4 && args[1] == "run" {
        run_scripts(&args[2], &args[3]);
    } else if n == 4 && args[1] == "read" {
        read_blobs(&args[2], &args[3]);
    } else {
        println!("usage: see the head of main.rs");
        std::process::exit(2);
    }
}
