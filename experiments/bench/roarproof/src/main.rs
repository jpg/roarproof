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
fn profile_pairs(path: &str, reps: usize) {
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

/// Task 06g: decoders of 1,024 words, to compare loop shapes before proving
/// one (unproved, in the Rust dialect). 0: shift past the lowest bit; 1:
/// clear it (`w & (w - 1)`); 2: clear it, writing into a buffer by index.
fn decode_proto(words: &[u64], shape: usize, out: &mut Vec<u16>) {
    out.clear();
    let mut i = 0;
    if shape == 2 {
        out.resize(65536, 0);
        let mut n = 0;
        while i < 1024 {
            let mut w = words[i];
            while w != 0 {
                out[n] = (i as u32 * 64 + w.trailing_zeros()) as u16;
                n += 1;
                w = w & (w - 1);
            }
            i += 1;
        }
        out.truncate(n);
        return;
    }
    while i < 1024 {
        let mut w = words[i];
        if shape == 0 {
            let mut base = i as u32 * 64;
            while w != 0 {
                let t = w.trailing_zeros();
                out.push((base + t) as u16);
                w = (w >> t) >> 1;
                base += t + 1;
            }
        } else {
            while w != 0 {
                out.push((i as u32 * 64 + w.trailing_zeros()) as u16);
                w = w & (w - 1);
            }
        }
        i += 1;
    }
}

/// `decodebench SET...`: each decoder on the words of every bitset x bitset
/// `and` of the successive pairs, ns per value.
fn decodebench(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut inputs: Vec<Vec<u64>> = Vec::new();
    let mut s = 0;
    while s + 1 < sets.len() {
        // Words of each key of both bitmaps, then AND per key.
        let (a, b) = (&sets[s], &sets[s + 1]);
        let mut wa: Vec<(u16, Vec<u64>, usize)> = Vec::new();
        let mut i = 0;
        while i < a.len() {
            let k = (a[i] >> 16) as u16;
            let mut w = vec![0u64; 1024];
            let mut c = 0;
            while i < a.len() && (a[i] >> 16) as u16 == k {
                let l = (a[i] & 0xffff) as usize;
                w[l / 64] |= 1u64 << (l % 64);
                c += 1;
                i += 1;
            }
            wa.push((k, w, c));
        }
        let mut j = 0;
        while j < b.len() {
            let k = (b[j] >> 16) as u16;
            let mut w = vec![0u64; 1024];
            let mut c = 0;
            while j < b.len() && (b[j] >> 16) as u16 == k {
                let l = (b[j] & 0xffff) as usize;
                w[l / 64] |= 1u64 << (l % 64);
                c += 1;
                j += 1;
            }
            let mut p = 0;
            while p < wa.len() {
                if wa[p].0 == k && wa[p].2 > 4096 && c > 4096 {
                    let mut x = vec![0u64; 1024];
                    let mut q = 0;
                    while q < 1024 {
                        x[q] = wa[p].1[q] & w[q];
                        q += 1;
                    }
                    inputs.push(x);
                }
                p += 1;
            }
        }
        s += 1;
    }
    // Only the results of at most 4,096 values: those that are decoded.
    let mut kept: Vec<Vec<u64>> = Vec::new();
    let mut k = 0;
    while k < inputs.len() {
        let mut c = 0;
        let mut q = 0;
        while q < 1024 {
            c += inputs[k][q].count_ones();
            q += 1;
        }
        if c <= 4096 {
            kept.push(inputs[k].clone());
        }
        k += 1;
    }
    let inputs = kept;
    let mut out: Vec<u16> = Vec::new();
    let mut shape = 0;
    while shape < 3 {
        let mut t: Vec<u64> = Vec::new();
        let mut total: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut k = 0;
            while k < inputs.len() {
                decode_proto(&inputs[k], shape, &mut out);
                c += out.len() as u64;
                k += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            total = c;
            r += 1;
        }
        t.sort();
        let med = t[t.len() / 2];
        println!("DECODE {} shape {} {} words-sets {} values {:.2} ns/value", base_name(path), shape, inputs.len(), total, med as f64 / total.max(1) as f64);
        shape += 1;
    }
    // The library's own decoder on the same words, through a bitset store.
    let mut stores: Vec<roarproof::bitset::BitsetStore> = Vec::new();
    let mut k = 0;
    while k < inputs.len() {
        let mut bs = roarproof::bitset::BitsetStore::new();
        let mut q = 0;
        while q < 65536 {
            if inputs[k][q / 64] >> (q % 64) & 1 == 1 {
                bs.insert(q as u16);
            }
            q += 1;
        }
        stores.push(bs);
        k += 1;
    }
    let mut t: Vec<u64> = Vec::new();
    let mut total: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let t0 = Instant::now();
        let mut c: u64 = 0;
        let mut k = 0;
        while k < stores.len() {
            c += stores[k].to_array().len() as u64;
            k += 1;
        }
        let dt = nanos(&t0);
        if r > 0 {
            t.push(dt);
        }
        total = c;
        r += 1;
    }
    t.sort();
    println!("DECODE {} library to_array {} values {:.2} ns/value", base_name(path), total, t[t.len() / 2] as f64 / total.max(1) as f64);
}

/// Task 06g: the first index from `i` on whose key is at least `k`, by
/// galloping (1, 2, 4, ...), then a binary search (unproved prototype).
fn advance_until(x: &[u16], k: u16, i: usize) -> usize {
    let n = x.len();
    let mut lo = i;
    if lo >= n || x[lo] >= k {
        return lo;
    }
    let mut step = 1;
    let mut hi = lo + step;
    while hi < n && x[hi] < k {
        lo = hi;
        step *= 2;
        hi = lo + step;
    }
    if hi > n {
        hi = n;
    }
    // x[lo] < k, and x[hi] >= k or hi = n.
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if x[mid] < k {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    hi
}

/// `walkbench SET...`: the key walk of `and` over successive pairs, step by
/// step and by galloping, µs per pass, and the matches found.
fn walkbench(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut keys: Vec<Vec<u16>> = Vec::new();
    let mut s = 0;
    while s < sets.len() {
        let mut ks: Vec<u16> = Vec::new();
        let mut i = 0;
        while i < sets[s].len() {
            let k = (sets[s][i] >> 16) as u16;
            if ks.len() == 0 || ks[ks.len() - 1] != k {
                ks.push(k);
            }
            i += 1;
        }
        keys.push(ks);
        s += 1;
    }
    let mut shape = 0;
    while shape < 3 {
        let mut t: Vec<u64> = Vec::new();
        let mut check = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut s = 0;
            while s + 1 < keys.len() {
                let (x, y) = (&keys[s], &keys[s + 1]);
                let (mut i, mut j) = (0, 0);
                while i < x.len() && j < y.len() {
                    if x[i] < y[j] {
                        i = if shape == 0 { i + 1 } else if shape == 1 { advance_until(x, y[j], i + 1) } else if x[i + 1..].len() > 0 && x[i + 1] >= y[j] { i + 1 } else { advance_until(x, y[j], i + 1) };
                    } else if y[j] < x[i] {
                        j = if shape == 0 { j + 1 } else if shape == 1 { advance_until(y, x[i], j + 1) } else if y[j + 1..].len() > 0 && y[j + 1] >= x[i] { j + 1 } else { advance_until(y, x[i], j + 1) };
                    } else {
                        c += 1;
                        i += 1;
                        j += 1;
                    }
                }
                s += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
            r += 1;
        }
        t.sort();
        println!("WALK {} shape {} {:.2} us matches {}", base_name(path), shape, t[t.len() / 2] as f64 / 1000.0, check);
        shape += 1;
    }
}

/// A container's kind as the harness can see it: 0 array, 1 bitset, 2 runs.
fn kind_of(c: &roarproof::container::Container) -> usize {
    if c.is_run() {
        2
    } else if c.len() > 4096 {
        1
    } else {
        0
    }
}

/// Task 06g's profile of the successive workload (not part of the protocol):
/// where `and`, `or`, `xor` and `andnot` spend their time. Each line is the
/// median of `reps` passes, in µs per pass over all successive pairs:
///   op OP: the whole operation, as `successive` times it;
///   walk: the walk over the keys alone;
///   copy OP K: `Container::copy` of every container that OP copies whole
///     (its key is on one side only), K = array, bitset or run;
///   pair OP KK: the `Container` op on the matched pairs of kinds KK
///     (a array, b bitset, r run), with each result's `len`;
///   decode OP: `BitsetStore::to_array` of the results of OP on bitset x
///     bitset pairs that leave at most 4,096 values, built beforehand;
///   alloc bb: `BitsetStore::new()` once per bitset x bitset pair.
fn profile_ops(path: &str, reps: usize) {
    use roarproof::bitset::BitsetStore;
    use roarproof::container::Container;
    let sets = load_sets(path);
    let b = build_all(&sets);
    let mut keys: Vec<Vec<u16>> = Vec::new();
    let mut conts: Vec<Vec<Container>> = Vec::new();
    let mut s = 0;
    while s < sets.len() {
        let ids = &sets[s];
        let mut ks: Vec<u16> = Vec::new();
        let mut cs: Vec<Container> = Vec::new();
        let mut i = 0;
        while i < ids.len() {
            let k = (ids[i] >> 16) as u16;
            let mut c = Container::new();
            while i < ids.len() && (ids[i] >> 16) as u16 == k {
                c.insert((ids[i] & 0xffff) as u16);
                i += 1;
            }
            ks.push(k);
            cs.push(c.optimize());
        }
        keys.push(ks);
        conts.push(cs);
        s += 1;
    }
    // Matched pairs (bitmap, i, j); unmatched (bitmap, index, left side?).
    let mut pairs: Vec<(usize, usize, usize)> = Vec::new();
    let mut lone: Vec<(usize, usize, bool)> = Vec::new();
    let mut s = 0;
    while s + 1 < keys.len() {
        let (x, y) = (&keys[s], &keys[s + 1]);
        let (mut i, mut j) = (0, 0);
        while i < x.len() || j < y.len() {
            if j == y.len() || (i < x.len() && x[i] < y[j]) {
                lone.push((s, i, true));
                i += 1;
            } else if i == x.len() || y[j] < x[i] {
                lone.push((s + 1, j, false));
                j += 1;
            } else {
                pairs.push((s, i, j));
                i += 1;
                j += 1;
            }
        }
        s += 1;
    }
    let opnames = ["and", "or", "xor", "andnot"];
    let kn = ["a", "b", "r"];
    let kname = ["array", "bitset", "run"];
    // Results of bb pairs with at most 4,096 values, as bitset stores.
    let mut small: Vec<Vec<BitsetStore>> = Vec::new();
    let mut nbb = 0;
    let mut o = 0;
    while o < 4 {
        let mut v: Vec<BitsetStore> = Vec::new();
        let mut p = 0;
        while p < pairs.len() {
            let (s, i, j) = pairs[p];
            let (x, y) = (&conts[s][i], &conts[s + 1][j]);
            if kind_of(x) == 1 && kind_of(y) == 1 {
                if o == 0 {
                    nbb += 1;
                }
                let z = if o == 0 { x.and(y) } else if o == 1 { x.or(y) } else if o == 2 { x.xor(y) } else { x.andnot(y) };
                if z.len() <= 4096 {
                    let mut bs = BitsetStore::new();
                    let vals = z.to_vec();
                    let mut k = 0;
                    while k < vals.len() {
                        bs.insert(vals[k]);
                        k += 1;
                    }
                    v.push(bs);
                }
            }
            p += 1;
        }
        small.push(v);
        o += 1;
    }
    let name = base_name(path);
    // Parts: 0..4 ops, 4 walk, 5..17 copies (4 ops x 3 kinds), 17..53 pairs
    // (4 ops x 9 classes), 53..57 decode, 57 alloc.
    let mut part = 0;
    while part < 58 {
        let mut t: Vec<u64> = Vec::new();
        let mut check: u64 = 0;
        let mut items: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut n: u64 = 0;
            if part < 4 {
                let mut i = 0;
                while i + 1 < b.len() {
                    let x = if part == 0 { b[i].and(&b[i + 1]) } else { apply(part + 1, &b[i], &b[i + 1]) };
                    c += x.len();
                    i += 1;
                }
            } else if part == 4 {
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
            } else if part < 17 {
                let op = (part - 5) / 3;
                let k = (part - 5) % 3;
                let mut p = 0;
                while p < lone.len() {
                    let (s, i, left) = lone[p];
                    let wanted = op == 1 || op == 2 || (op == 3 && left);
                    if wanted && kind_of(&conts[s][i]) == k {
                        c += conts[s][i].copy().len() as u64;
                        n += 1;
                    }
                    p += 1;
                }
            } else if part < 53 {
                let op = (part - 17) / 9;
                let cls = (part - 17) % 9;
                let mut p = 0;
                while p < pairs.len() {
                    let (s, i, j) = pairs[p];
                    let (x, y) = (&conts[s][i], &conts[s + 1][j]);
                    if kind_of(x) * 3 + kind_of(y) == cls {
                        let z = if op == 0 { x.and(y) } else if op == 1 { x.or(y) } else if op == 2 { x.xor(y) } else { x.andnot(y) };
                        c += z.len() as u64;
                        n += 1;
                    }
                    p += 1;
                }
            } else if part < 57 {
                let v = &small[part - 53];
                let mut k = 0;
                while k < v.len() {
                    c += v[k].to_array().len() as u64;
                    n += 1;
                    k += 1;
                }
            } else {
                let mut k = 0;
                while k < nbb {
                    c += BitsetStore::new().len() as u64;
                    n += 1;
                    k += 1;
                }
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
            items = n;
            r += 1;
        }
        t.sort();
        let label = if part < 4 {
            format!("op {}", opnames[part])
        } else if part == 4 {
            "walk -".to_string()
        } else if part < 17 {
            format!("copy {} {}", opnames[(part - 5) / 3], kname[(part - 5) % 3])
        } else if part < 53 {
            let cls = (part - 17) % 9;
            format!("pair {} {}{}", opnames[(part - 17) / 9], kn[cls / 3], kn[cls % 3])
        } else if part < 57 {
            format!("decode {} -", opnames[part - 53])
        } else {
            "alloc bb".to_string()
        };
        println!("PROF {} {} {:.2} n {} check {}", name, label, t[t.len() / 2] as f64 / 1000.0, items, check);
        part += 1;
    }
    println!("PAIRS {} {} matched, {} lone, {} bb, of {} bitmap pairs", name, pairs.len(), lone.len(), nbb, b.len() - 1);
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

/// Task 06g: where the writing workload's time goes. ns per pass over every
/// bitmap of one input: `serialized_size` alone, `serialize` alone, and
/// `serialize_into` one buffer that is cleared and reused.
fn write_prof(path: &str, reps: usize) {
    let b = build_all(&load_sets(path));
    let mut t_size = Vec::new();
    let mut t_ser = Vec::new();
    let mut t_into = Vec::new();
    let mut sink: u64 = 0;
    let mut buf: Vec<u8> = Vec::new();
    let mut r = 0;
    while r <= reps {
        let t0 = Instant::now();
        let mut i = 0;
        while i < b.len() {
            sink += b[i].serialized_size() as u64;
            i += 1;
        }
        t_size.push(nanos(&t0));
        let mut out: Vec<Vec<u8>> = Vec::new();
        let t0 = Instant::now();
        let mut i = 0;
        while i < b.len() {
            out.push(b[i].serialize());
            i += 1;
        }
        t_ser.push(nanos(&t0));
        sink += out.len() as u64;
        drop(out);
        let t0 = Instant::now();
        let mut i = 0;
        while i < b.len() {
            buf.clear();
            b[i].serialize_into(&mut buf);
            sink += buf.len() as u64;
            i += 1;
        }
        t_into.push(nanos(&t0));
        r += 1;
    }
    println!(
        "WPROF {} bitmaps {} serialized_size_ns {} serialize_ns {} serialize_into_reused_ns {} sink {}",
        base_name(path),
        b.len(),
        median(t_size),
        median(t_ser),
        median(t_into),
        sink
    );
}

/// Task 06g part 5: loading the bytes that `serialize` wrote for one input
/// of the writing workload. ns per pass over every bitmap of the input, for
/// `deserialize`, `View::new`, and `validate`; a mismatch with the bitmaps
/// written is reported.
fn load_wl(path: &str, reps: usize) {
    use roarproof::view::View;
    let b = build_all(&load_sets(path));
    let mut blobs: Vec<Vec<u8>> = Vec::new();
    let mut total: u64 = 0;
    let mut i = 0;
    while i < b.len() {
        let s = b[i].serialize();
        total += s.len() as u64;
        blobs.push(s);
        i += 1;
    }
    let mut t_de = Vec::new();
    let mut t_view = Vec::new();
    let mut t_val = Vec::new();
    let mut t_view_one = Vec::new();
    let mut sink: u64 = 0;
    let mut r = 0;
    while r <= reps {
        // Each bitmap is freed inside the timed pass, as the C and Rust
        // harnesses do.
        let t0 = Instant::now();
        let mut i = 0;
        while i < blobs.len() {
            let m = RoaringBitmap::deserialize(&blobs[i]).unwrap();
            sink += m.is_empty() as u64;
            drop(m);
            i += 1;
        }
        t_de.push(nanos(&t0));
        if r == 0 {
            let mut i = 0;
            while i < blobs.len() {
                let m = RoaringBitmap::deserialize(&blobs[i]).unwrap();
                if m.len() != b[i].len() || m.to_vec() != b[i].to_vec() {
                    println!("MISMATCH load {} {}", base_name(path), i);
                }
                i += 1;
            }
        }

        let t0 = Instant::now();
        let mut vs: Vec<View> = Vec::new();
        let mut i = 0;
        while i < blobs.len() {
            vs.push(View::new(&blobs[i]).unwrap());
            i += 1;
        }
        t_view.push(nanos(&t0));
        sink += vs.len() as u64;
        drop(vs);

        // Open all, then use one: view all and decode the middle one.
        let t0 = Instant::now();
        let mut vs: Vec<View> = Vec::new();
        let mut i = 0;
        while i < blobs.len() {
            vs.push(View::new(&blobs[i]).unwrap());
            i += 1;
        }
        let one = vs[vs.len() / 2].to_bitmap();
        t_view_one.push(nanos(&t0));
        sink += one.len();
        drop(vs);

        let t0 = Instant::now();
        let mut i = 0;
        while i < blobs.len() {
            if RoaringBitmap::validate(&blobs[i]) {
                sink += 1;
            }
            i += 1;
        }
        t_val.push(nanos(&t0));
        r += 1;
    }
    println!(
        "LOAD {} bitmaps {} bytes {} deserialize_ns {} view_ns {} validate_ns {} view_all_decode_one_ns {} sink {}",
        base_name(path),
        blobs.len(),
        total,
        median(t_de),
        median(t_view),
        median(t_val),
        median(t_view_one),
        sink
    );
}

/// The blobs of a file that `dump` wrote: a u32 length, then the bytes.
fn read_blob_file(inp: &str) -> Vec<Vec<u8>> {
    let bytes = std::fs::read(inp).unwrap();
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut p = 0;
    while p + 4 <= bytes.len() {
        let len = (bytes[p] as usize)
            | ((bytes[p + 1] as usize) << 8)
            | ((bytes[p + 2] as usize) << 16)
            | ((bytes[p + 3] as usize) << 24);
        p += 4;
        out.push(bytes[p..p + len].to_vec());
        p += len;
    }
    out
}

/// Task 06h: workload 4, loading a file (docs/bench/PROTOCOL.md), on the
/// blobs that `dump` wrote. `what` is all, load, open or use. RESULT rows,
/// µs per pass:
///   load: `deserialize` of every blob, each freed before the next;
///   open: `View::new` of every blob, each dropped before the next;
///   load_use, open_use (sets of two or more bitmaps): every blob loaded or
///     opened and kept, then the middle two intersected, then all freed.
/// `check` is the sum of the cardinalities (load, open; from the untimed
/// warm-up pass) or the intersection's (the use rows).
fn load_rows(inp: &str, what: &str, reps: usize) {
    use roarproof::view::View;
    let blobs = read_blob_file(inp);
    let name = base_name(inp);
    let mut total: u64 = 0;
    let mut i = 0;
    while i < blobs.len() {
        total += blobs[i].len() as u64;
        i += 1;
    }
    let all = what == "all";
    if all || what == "load" {
        let mut t = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut i = 0;
            while i < blobs.len() {
                let m = RoaringBitmap::deserialize(&blobs[i]).unwrap();
                if r == 0 {
                    c += m.len();
                }
                drop(m);
                i += 1;
            }
            let dt = nanos(&t0);
            if r == 0 {
                check = c;
            } else {
                t.push(dt);
            }
            r += 1;
        }
        report("load", &name, "load", 1000, total, check, &t);
    }
    if all || what == "open" {
        let mut t = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut c: u64 = 0;
            let mut i = 0;
            while i < blobs.len() {
                let v = View::new(&blobs[i]).unwrap();
                if r == 0 {
                    c += v.len();
                }
                drop(v);
                i += 1;
            }
            let dt = nanos(&t0);
            if r == 0 {
                check = c;
            } else {
                t.push(dt);
            }
            r += 1;
        }
        report("open", &name, "open", 1000, total, check, &t);
    }
    if (all || what == "use" || what == "load_use") && blobs.len() >= 2 {
        let mid = blobs.len() / 2 - 1;
        let mut t = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut ms: Vec<RoaringBitmap> = Vec::new();
            let mut i = 0;
            while i < blobs.len() {
                ms.push(RoaringBitmap::deserialize(&blobs[i]).unwrap());
                i += 1;
            }
            let x = ms[mid].and(&ms[mid + 1]);
            check = x.len();
            drop(x);
            drop(ms);
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            r += 1;
        }
        report("use", &name, "load_use", 1000, total, check, &t);
    }
    if (all || what == "use" || what == "open_use") && blobs.len() >= 2 {
        let mid = blobs.len() / 2 - 1;
        let mut t = Vec::new();
        let mut check: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut vs: Vec<View> = Vec::new();
            let mut i = 0;
            while i < blobs.len() {
                vs.push(View::new(&blobs[i]).unwrap());
                i += 1;
            }
            let a = vs[mid].to_bitmap();
            let b = vs[mid + 1].to_bitmap();
            let x = a.and(&b);
            check = x.len();
            drop(x);
            drop(a);
            drop(b);
            drop(vs);
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            r += 1;
        }
        report("use", &name, "open_use", 1000, total, check, &t);
    }
}

/// Task 06h: the damaged files, read in place. Like `read`, but through
/// `View::new`: writes `[u32 count][values]`, or 0xFFFFFFFF if refused.
fn read_open(inp: &str, outp: &str) {
    use roarproof::view::View;
    let blobs = read_blob_file(inp);
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < blobs.len() {
        match View::new(&blobs[i]) {
            None => put_u32(&mut out, 0xffffffff),
            Some(v) => {
                let b = v.to_bitmap();
                let vals = b.to_vec();
                put_u32(&mut out, vals.len() as u32);
                let mut k = 0;
                while k < vals.len() {
                    put_u32(&mut out, vals[k]);
                    k += 1;
                }
            }
        }
        i += 1;
    }
    std::fs::write(outp, out).unwrap();
}

/// Task 06g part 5.5: `contains` read in place. For each bitmap of one
/// input, 64 of its values and the 64 values one past them (mostly misses);
/// ns per pass over every probe, through `View::contains` on the serialized
/// bytes and through `RoaringBitmap::contains`. A disagreement is reported.
fn probe_wl(path: &str, reps: usize) {
    use roarproof::view::View;
    let b = build_all(&load_sets(path));
    let mut blobs: Vec<Vec<u8>> = Vec::new();
    let mut probes: Vec<Vec<u32>> = Vec::new();
    let mut n_probes: u64 = 0;
    let mut i = 0;
    while i < b.len() {
        blobs.push(b[i].serialize());
        let vals = b[i].to_vec();
        let mut ps: Vec<u32> = Vec::new();
        if !vals.is_empty() {
            let step = if vals.len() > 64 { vals.len() / 64 } else { 1 };
            let mut j = 0;
            while j < vals.len() {
                ps.push(vals[j]);
                ps.push(vals[j].wrapping_add(1));
                j += step;
            }
        }
        n_probes += ps.len() as u64;
        probes.push(ps);
        i += 1;
    }
    let mut vs: Vec<View> = Vec::new();
    let mut i = 0;
    while i < blobs.len() {
        vs.push(View::new(&blobs[i]).unwrap());
        i += 1;
    }
    let mut t_view = Vec::new();
    let mut t_bm = Vec::new();
    let mut sink: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let t0 = Instant::now();
        let mut hits_v: u64 = 0;
        let mut i = 0;
        while i < vs.len() {
            for &x in probes[i].iter() {
                if vs[i].contains(x) {
                    hits_v += 1;
                }
            }
            i += 1;
        }
        t_view.push(nanos(&t0));
        let t0 = Instant::now();
        let mut hits_b: u64 = 0;
        let mut i = 0;
        while i < b.len() {
            for &x in probes[i].iter() {
                if b[i].contains(x) {
                    hits_b += 1;
                }
            }
            i += 1;
        }
        t_bm.push(nanos(&t0));
        if hits_v != hits_b {
            println!("MISMATCH probe {} {} {}", base_name(path), hits_v, hits_b);
        }
        sink += hits_v;
        r += 1;
    }
    println!(
        "PROBE {} bitmaps {} probes {} view_contains_ns {} bitmap_contains_ns {} sink {}",
        base_name(path),
        blobs.len(),
        n_probes,
        median(t_view),
        median(t_bm),
        sink
    );
}

/// Task 06g part 5: writes `outdir/NAME.blobs`, the bytes that `serialize`
/// writes for each bitmap of one input (a u32 length, then the bytes), for
/// the other libraries' `load` modes.
fn dump_blobs(path: &str, outdir: &str) {
    let b = build_all(&load_sets(path));
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let s = b[i].serialize();
        put_u32(&mut out, s.len() as u32);
        out.extend_from_slice(&s);
        i += 1;
    }
    std::fs::create_dir_all(outdir).unwrap();
    std::fs::write(format!("{}/{}.blobs", outdir, base_name(path)), out).unwrap();
}

/// The median of the passes after the first.
fn median(mut t: Vec<u64>) -> u64 {
    t.remove(0);
    t.sort();
    t[t.len() / 2]
}

/// Task 06d's profile of writing: per input, the median time (ns per pass
/// over every bitmap) of `serialized_size` alone, of `serialize` alone, and of
/// the container bodies alone, each kind on its own: every container of the
/// input, built by `insert` and `optimize` as `run_optimize` does, written by
/// `Container::write_to` into one buffer reserved beforehand.
fn profile(path: &str, reps: usize) {
    use roarproof::container::Container;
    let sets = load_sets(path);
    let b = build_all(&sets);
    // Every container, by kind: 0 array, 1 bitset, 2 run.
    let mut kinds: Vec<Vec<Container>> = vec![Vec::new(), Vec::new(), Vec::new()];
    let mut i = 0;
    while i < sets.len() {
        let ids = &sets[i];
        let mut s = 0;
        while s < ids.len() {
            let k = ids[s] >> 16;
            let mut c = Container::new();
            let mut j = s;
            while j < ids.len() && ids[j] >> 16 == k {
                c.insert((ids[j] & 0xffff) as u16);
                j += 1;
            }
            let c = c.optimize();
            let kind = if c.is_run() { 2 } else if c.len() > 4096 { 1 } else { 0 };
            kinds[kind].push(c);
            s = j;
        }
        i += 1;
    }
    let mut t_size = Vec::new();
    let mut t_ser = Vec::new();
    let mut sink: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let t0 = Instant::now();
        let mut i = 0;
        while i < b.len() {
            sink += b[i].serialized_size() as u64;
            i += 1;
        }
        t_size.push(nanos(&t0));
        let mut out: Vec<Vec<u8>> = Vec::new();
        let t0 = Instant::now();
        let mut i = 0;
        while i < b.len() {
            out.push(b[i].serialize());
            i += 1;
        }
        t_ser.push(nanos(&t0));
        sink += out.len() as u64;
        r += 1;
    }
    let mut line = format!(
        "PROFILE {} bitmaps {} serialized_size_ns {} serialize_ns {}",
        base_name(path),
        b.len(),
        median(t_size),
        median(t_ser)
    );
    let names = ["array", "bitset", "run"];
    let mut k = 0;
    while k < 3 {
        let cs = &kinds[k];
        let mut total = 0;
        let mut i = 0;
        while i < cs.len() {
            total += cs[i].byte_len();
            i += 1;
        }
        let mut t = Vec::new();
        let mut r = 0;
        while r <= reps {
            let mut out: Vec<u8> = Vec::new();
            out.reserve_exact(total);
            let t0 = Instant::now();
            let mut i = 0;
            while i < cs.len() {
                cs[i].write_to(&mut out);
                i += 1;
            }
            t.push(nanos(&t0));
            sink += out.len() as u64;
            r += 1;
        }
        // The same into one buffer, reused: no page is new.
        let mut t2 = Vec::new();
        let mut out: Vec<u8> = Vec::new();
        out.reserve_exact(total);
        let mut r = 0;
        while r <= reps {
            out.truncate(0);
            let t0 = Instant::now();
            let mut i = 0;
            while i < cs.len() {
                cs[i].write_to(&mut out);
                i += 1;
            }
            t2.push(nanos(&t0));
            sink += out.len() as u64;
            r += 1;
        }
        // `len` of each, as the descriptive header asks for it.
        let mut t3 = Vec::new();
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut i = 0;
            while i < cs.len() {
                sink += cs[i].len() as u64;
                i += 1;
            }
            t3.push(nanos(&t0));
            r += 1;
        }
        line.push_str(&format!(
            " {} {} bytes {} write_to_ns {} reused_ns {} len_ns {}",
            names[k],
            cs.len(),
            total,
            median(t),
            median(t2),
            median(t3)
        ));
        k += 1;
    }
    println!("{} sink {}", line, sink);
}

/// Task 06d: ways to append 256 bitsets' words as bytes, timed in this
/// (unproved) harness before one is proved in the library. ns per pass.
fn copybench(reps: usize) {
    use core::simd::ToBytes;
    use core::simd::prelude::*;
    let mut sets: Vec<Vec<u64>> = Vec::new();
    let mut x: u64 = 0x9e3779b97f4a7c15;
    let mut s = 0;
    while s < 256 {
        let mut w = Vec::new();
        let mut i = 0;
        while i < 1024 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            w.push(x);
            i += 1;
        }
        sets.push(w);
        s += 1;
    }
    let total = 256 * 8192;
    let mut v = 0;
    while v < 6 {
        let mut t = Vec::new();
        let mut sink: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let mut out: Vec<u8> = Vec::new();
            out.reserve_exact(total);
            let t0 = Instant::now();
            let mut s = 0;
            while s < 256 {
                let words = &sets[s];
                if v == 0 {
                    // One vector, one extend.
                    let mut i = 0;
                    while i + 8 <= 1024 {
                        let b = Simd::<u64, 8>::from_slice(&words[i..]).to_le_bytes();
                        out.extend_from_bytes(b.as_array().as_slice());
                        i += 8;
                    }
                } else if v == 1 {
                    // Eight vectors into a stack buffer, one extend.
                    let mut i = 0;
                    while i < 1024 {
                        let mut buf = [0u8; 512];
                        let mut k = 0;
                        while k < 8 {
                            let b = Simd::<u64, 8>::from_slice(&words[i + 8 * k..]).to_le_bytes();
                            b.copy_to_slice(&mut buf[64 * k..]);
                            k += 1;
                        }
                        out.extend_from_bytes(&buf);
                        i += 64;
                    }
                } else if v == 2 {
                    // Grow by zeros, then store each vector in place.
                    let start = out.len();
                    out.resize(start + 8192, 0);
                    let mut i = 0;
                    while i < 1024 {
                        let b = Simd::<u64, 8>::from_slice(&words[i..]).to_le_bytes();
                        b.copy_to_slice(&mut out[start + 8 * i..]);
                        i += 8;
                    }
                } else if v == 5 {
                    // Grow by copies of zero, then store each vector in place.
                    let start = out.len();
                    out.extend_with_copies(0, 8192);
                    let mut i = 0;
                    while i < 1024 {
                        let b = Simd::<u64, 8>::from_slice(&words[i..]).to_le_bytes();
                        b.copy_to_slice(&mut out[start + 8 * i..]);
                        i += 8;
                    }
                } else if v == 3 {
                    // A word at a time.
                    let mut i = 0;
                    while i < 1024 {
                        out.extend_from_bytes(&words[i].to_le_bytes());
                        i += 1;
                    }
                } else if v == 4 {
                    // The whole bitset into a stack buffer, one extend.
                    let mut buf = [0u8; 8192];
                    let mut i = 0;
                    while i < 1024 {
                        let b = Simd::<u64, 8>::from_slice(&words[i..]).to_le_bytes();
                        b.copy_to_slice(&mut buf[8 * i..]);
                        i += 8;
                    }
                    out.extend_from_bytes(&buf);
                }
                s += 1;
            }
            t.push(nanos(&t0));
            sink += out.len() as u64 + out[12345] as u64;
            r += 1;
        }
        println!("COPY variant {} ns {} sink {}", v, median(t), sink);
        v += 1;
    }
}

/// The same for run pairs (1,024 containers of 66 pairs) and array values
/// (65,536 arrays of 152 values).
fn copybench_runs(reps: usize) {
    use core::simd::ToBytes;
    use core::simd::prelude::*;
    let mut runs: Vec<Vec<(u16, u16)>> = Vec::new();
    let mut c = 0;
    while c < 1024 {
        let mut v = Vec::new();
        let mut k = 0;
        while k < 66 {
            v.push(((k * 900 + c) as u16, (k * 7 + 3) as u16));
            k += 1;
        }
        runs.push(v);
        c += 1;
    }
    let mut arrays: Vec<Vec<u16>> = Vec::new();
    let mut c = 0;
    while c < 65536 {
        let mut v = Vec::new();
        let mut k = 0;
        while k < 152 {
            v.push((k * 431 + c % 400) as u16);
            k += 1;
        }
        arrays.push(v);
        c += 1;
    }
    let mut v = 0;
    while v < 9 {
        let mut t = Vec::new();
        let mut sink: u64 = 0;
        let mut r = 0;
        while r <= reps {
            let mut out: Vec<u8> = Vec::new();
            out.reserve_exact(if v < 4 || v == 7 { 1024 * 66 * 4 } else { 65536 * 304 });
            let t0 = Instant::now();
            if v < 4 || v == 7 {
                let mut c = 0;
                while c < 1024 {
                    let ps = &runs[c];
                    let n = ps.len();
                    if v == 0 {
                        // Gather 16 pairs, one extend; the rest by pushes.
                        let mut i = 0;
                        while n - i >= 16 {
                            let mut buf = [0u16; 32];
                            let mut j = 0;
                            while j < 16 {
                                let (s, l) = ps[i + j];
                                buf[2 * j] = s;
                                buf[2 * j + 1] = l;
                                j += 1;
                            }
                            out.extend_from_bytes(Simd::from_array(buf).to_le_bytes().as_array());
                            i += 16;
                        }
                        while i < n {
                            let (s, l) = ps[i];
                            out.push(s as u8);
                            out.push((s >> 8) as u8);
                            out.push(l as u8);
                            out.push((l >> 8) as u8);
                            i += 1;
                        }
                    } else if v == 1 {
                        // In place: zeros, then 16 gathered pairs stored at once.
                        let start = out.len();
                        out.extend_with_copies(0, 4 * n);
                        let mut i = 0;
                        while n - i >= 16 {
                            let mut buf = [0u16; 32];
                            let mut j = 0;
                            while j < 16 {
                                let (s, l) = ps[i + j];
                                buf[2 * j] = s;
                                buf[2 * j + 1] = l;
                                j += 1;
                            }
                            Simd::from_array(buf).to_le_bytes().copy_to_slice(&mut out[start + 4 * i..]);
                            i += 16;
                        }
                        while i < n {
                            let (s, l) = ps[i];
                            let p = start + 4 * i;
                            out[p] = s as u8;
                            out[p + 1] = (s >> 8) as u8;
                            out[p + 2] = l as u8;
                            out[p + 3] = (l >> 8) as u8;
                            i += 1;
                        }
                    } else if v == 2 {
                        // In place, four byte stores a pair.
                        let start = out.len();
                        out.extend_with_copies(0, 4 * n);
                        let mut i = 0;
                        while i < n {
                            let (s, l) = ps[i];
                            let p = start + 4 * i;
                            out[p] = s as u8;
                            out[p + 1] = (s >> 8) as u8;
                            out[p + 2] = l as u8;
                            out[p + 3] = (l >> 8) as u8;
                            i += 1;
                        }
                    } else if v == 7 {
                        // A u32 a pair, gathered 16 at a time, one extend.
                        let mut i = 0;
                        while n - i >= 16 {
                            let mut buf = [0u32; 16];
                            let mut j = 0;
                            while j < 16 {
                                let (s, l) = ps[i + j];
                                buf[j] = (s as u32) | ((l as u32) << 16);
                                j += 1;
                            }
                            out.extend_from_bytes(Simd::from_array(buf).to_le_bytes().as_array());
                            i += 16;
                        }
                        let mut buf = [0u32; 16];
                        let r = n - i;
                        let mut j = 0;
                        while j < r {
                            let (s, l) = ps[i + j];
                            buf[j] = (s as u32) | ((l as u32) << 16);
                            j += 1;
                        }
                        out.extend_from_bytes(&Simd::from_array(buf).to_le_bytes().as_array()[..4 * r]);
                    } else {
                        // A u32 a pair, gathered 16 at a time, stored in place.
                        let start = out.len();
                        out.extend_with_copies(0, 4 * n);
                        let mut i = 0;
                        while n - i >= 16 {
                            let mut buf = [0u32; 16];
                            let mut j = 0;
                            while j < 16 {
                                let (s, l) = ps[i + j];
                                buf[j] = (s as u32) | ((l as u32) << 16);
                                j += 1;
                            }
                            Simd::from_array(buf).to_le_bytes().copy_to_slice(&mut out[start + 4 * i..]);
                            i += 16;
                        }
                        while i < n {
                            let (s, l) = ps[i];
                            let p = start + 4 * i;
                            out[p] = s as u8;
                            out[p + 1] = (s >> 8) as u8;
                            out[p + 2] = l as u8;
                            out[p + 3] = (l >> 8) as u8;
                            i += 1;
                        }
                    }
                    c += 1;
                }
            } else {
                let mut c = 0;
                while c < 65536 {
                    let vs = &arrays[c];
                    let n = vs.len();
                    if v == 4 {
                        // 32 values, one extend; the rest by pushes.
                        let mut i = 0;
                        while i + 32 <= n {
                            out.extend_from_bytes(Simd::<u16, 32>::from_slice(&vs[i..]).to_le_bytes().as_array());
                            i += 32;
                        }
                        while i < n {
                            out.push(vs[i] as u8);
                            out.push((vs[i] >> 8) as u8);
                            i += 1;
                        }
                    } else if v == 8 {
                        // 32 values, one extend; the rest loaded with zeros after, one extend.
                        let mut i = 0;
                        while n - i >= 32 {
                            out.extend_from_bytes(Simd::<u16, 32>::from_slice(&vs[i..]).to_le_bytes().as_array());
                            i += 32;
                        }
                        let r = n - i;
                        let b = Simd::<u16, 32>::load_or(&vs[i..], Simd::splat(0)).to_le_bytes();
                        out.extend_from_bytes(&b.as_array()[..2 * r]);
                    } else if v == 5 {
                        // In place: zeros, then 32 values stored at once, the rest by bytes.
                        let start = out.len();
                        out.extend_with_copies(0, 2 * n);
                        let mut i = 0;
                        while n - i >= 32 {
                            Simd::<u16, 32>::from_slice(&vs[i..]).to_le_bytes().copy_to_slice(&mut out[start + 2 * i..]);
                            i += 32;
                        }
                        while i < n {
                            out[start + 2 * i] = vs[i] as u8;
                            out[start + 2 * i + 1] = (vs[i] >> 8) as u8;
                            i += 1;
                        }
                    } else {
                        // In place, the last block overlapping the one before.
                        let start = out.len();
                        out.extend_with_copies(0, 2 * n);
                        let mut i = 0;
                        while n - i >= 32 {
                            Simd::<u16, 32>::from_slice(&vs[i..]).to_le_bytes().copy_to_slice(&mut out[start + 2 * i..]);
                            i += 32;
                        }
                        if n >= 32 && i < n {
                            let j = n - 32;
                            Simd::<u16, 32>::from_slice(&vs[j..]).to_le_bytes().copy_to_slice(&mut out[start + 2 * j..]);
                        } else {
                            while i < n {
                                out[start + 2 * i] = vs[i] as u8;
                                out[start + 2 * i + 1] = (vs[i] >> 8) as u8;
                                i += 1;
                            }
                        }
                    }
                    c += 1;
                }
            }
            t.push(nanos(&t0));
            sink += out.len() as u64 + out[1234] as u64;
            r += 1;
        }
        println!("COPY {} variant {} ns {} sink {}", if v < 4 || v == 7 { "runs" } else { "arrays" }, v, median(t), sink);
        v += 1;
    }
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

/// Task 06d part 3: the encoder's bitset blocks (more than 4,096 IDs with
/// one key), each half on its own. ns per pass over every such block of the
/// input: the store as `write_block` filled it before (insert, then
/// write_to); the words built per ID; the words built per word with a local
/// accumulator; and `put_words` of built words.
fn wordbench(path: &str, reps: usize) {
    let sets = load_sets(path);
    let mut blocks: Vec<(usize, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < sets.len() {
        let ids = &sets[i];
        let mut s = 0;
        while s < ids.len() {
            let k = ids[s] >> 16;
            let mut j = s;
            while j < ids.len() && ids[j] >> 16 == k {
                j += 1;
            }
            if j - s > 4096 {
                blocks.push((i, s, j));
            }
            s = j;
        }
        i += 1;
    }
    let mut t_store = Vec::new();
    let mut t_id = Vec::new();
    let mut t_word = Vec::new();
    let mut t_put = Vec::new();
    let mut t_free = Vec::new();
    let mut sink: u64 = 0;
    let mut r = 0;
    while r <= reps {
        let mut out: Vec<u8> = Vec::new();
        out.reserve_exact(8192 * blocks.len());
        let t0 = Instant::now();
        let mut b = 0;
        while b < blocks.len() {
            let (i, s, j) = blocks[b];
            let mut st = roarproof::bitset::BitsetStore::new();
            let mut t = s;
            while t < j {
                st.insert((sets[i][t] % 65536) as u16);
                t += 1;
            }
            st.write_to(&mut out);
            b += 1;
        }
        t_store.push(nanos(&t0));
        sink += out.len() as u64;

        let mut all: Vec<[u64; 1024]> = Vec::new();
        all.reserve_exact(blocks.len());
        let t0 = Instant::now();
        let mut b = 0;
        while b < blocks.len() {
            let (i, s, j) = blocks[b];
            let mut words = [0u64; 1024];
            let mut t = s;
            while t < j {
                let low = sets[i][t] % 65536;
                let k = (low / 64) as usize;
                words[k] = words[k] | (1u64 << (low % 64));
                t += 1;
            }
            all.push(words);
            b += 1;
        }
        t_id.push(nanos(&t0));
        sink += all.len() as u64;

        let mut all2: Vec<[u64; 1024]> = Vec::new();
        all2.reserve_exact(blocks.len());
        let t0 = Instant::now();
        let mut b = 0;
        while b < blocks.len() {
            let (i, s, j) = blocks[b];
            let mut words = [0u64; 1024];
            let mut cur = ((sets[i][s] % 65536) / 64) as usize;
            let mut acc: u64 = 0;
            let mut t = s;
            while t < j {
                let low = sets[i][t] % 65536;
                let k = (low / 64) as usize;
                if k != cur {
                    words[cur] = acc;
                    cur = k;
                    acc = 0;
                }
                acc = acc | (1u64 << (low % 64));
                t += 1;
            }
            words[cur] = acc;
            all2.push(words);
            b += 1;
        }
        t_word.push(nanos(&t0));
        sink += all2.len() as u64;
        if all2 != all {
            println!("MISMATCH words {}", base_name(path));
        }

        // Per word, no branch: the word so far is stored at each ID.
        let mut all3: Vec<[u64; 1024]> = Vec::new();
        all3.reserve_exact(blocks.len());
        let t0 = Instant::now();
        let mut b = 0;
        while b < blocks.len() {
            let (i, s, j) = blocks[b];
            let mut words = [0u64; 1024];
            let mut cur: usize = 0;
            let mut acc: u64 = 0;
            let mut t = s;
            while t < j {
                let low = sets[i][t] % 65536;
                let k = (low / 64) as usize;
                let keep = if k == cur { acc } else { 0 };
                acc = keep | (1u64 << (low % 64));
                cur = k;
                words[k] = acc;
                t += 1;
            }
            all3.push(words);
            b += 1;
        }
        t_free.push(nanos(&t0));
        sink += all3.len() as u64;
        if all3 != all {
            println!("MISMATCH words3 {}", base_name(path));
        }

        let mut out2: Vec<u8> = Vec::new();
        out2.reserve_exact(8192 * blocks.len());
        let t0 = Instant::now();
        let mut b = 0;
        while b < all.len() {
            roarproof::serial::put_words(&mut out2, &all[b]);
            b += 1;
        }
        t_put.push(nanos(&t0));
        sink += out2.len() as u64;
        if out2 != out {
            println!("MISMATCH {}", base_name(path));
        }
        r += 1;
    }
    println!(
        "WORDS {} blocks {} store_ns {} per_id_ns {} per_word_ns {} per_word_nobranch_ns {} put_words_ns {} sink {}",
        base_name(path),
        blocks.len(),
        median(t_store),
        median(t_id),
        median(t_word),
        median(t_free),
        median(t_put),
        sink
    );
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
    } else if n >= 3 && args[1] == "profile-pairs" {
        let mut i = 2;
        while i < n {
            profile_pairs(&args[i], reps);
            i += 1;
        }
    } else if n >= 4 && args[1] == "dump" {
        let mut i = 3;
        while i < n {
            dump_blobs(&args[i], &args[2]);
            i += 1;
        }
    } else if n >= 3 && args[1] == "load" {
        let mut i = 2;
        while i < n {
            load_wl(&args[i], reps);
            i += 1;
        }
    } else if n >= 4 && args[1] == "load4" {
        let mut i = 3;
        while i < n {
            load_rows(&args[i], &args[2], reps);
            i += 1;
        }
    } else if n == 4 && args[1] == "readopen" {
        read_open(&args[2], &args[3]);
    } else if n >= 3 && args[1] == "writeprof" {
        let mut i = 2;
        while i < n {
            write_prof(&args[i], reps);
            i += 1;
        }
    } else if n >= 3 && args[1] == "probe" {
        let mut i = 2;
        while i < n {
            probe_wl(&args[i], reps);
            i += 1;
        }
    } else if n >= 3 && args[1] == "walkbench" {
        let mut i = 2;
        while i < n {
            walkbench(&args[i], reps);
            i += 1;
        }
    } else if n >= 3 && args[1] == "decodebench" {
        let mut i = 2;
        while i < n {
            decodebench(&args[i], reps);
            i += 1;
        }
    } else if n >= 3 && args[1] == "profile-ops" {
        let mut i = 2;
        while i < n {
            profile_ops(&args[i], reps);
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
    } else if n == 3 && args[1] == "profile" {
        let mut i = 0;
        while i < SYNTH.len() + REAL.len() {
            let input = if i < SYNTH.len() { SYNTH[i] } else { REAL[i - SYNTH.len()] };
            profile(&format!("{}/{}.bin", args[2], input), reps);
            i += 1;
        }
    } else if n == 3 && args[1] == "wordbench" {
        let mut i = 0;
        while i < SYNTH.len() + REAL.len() {
            let input = if i < SYNTH.len() { SYNTH[i] } else { REAL[i - SYNTH.len()] };
            wordbench(&format!("{}/{}.bin", args[2], input), reps);
            i += 1;
        }
    } else if n == 2 && args[1] == "copybench" {
        copybench(reps);
        copybench_runs(reps);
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
