// SPDX-License-Identifier: Apache-2.0

//! Task 06f, part 1: where the successive workload's time goes, per pair of
//! container kinds. In the Rust dialect, like `experiments/bench/roarproof`;
//! everything it times is roarproof's verified code.
//!
//!   profile_mixed R SET.bin...
//!
//! For every successive pair of bitmaps of the set and every key of either,
//! the key's two containers (or one, if the other bitmap lacks the key) are
//! classed by kind: `A` array, `B` bitset, `R` runs, `-` absent. Each pair of
//! containers becomes two one-key bitmaps (`from_slice`, `run_optimize`), and
//! each class's pairs are timed together, per operation: one untimed pass,
//! then `R` timed passes, median. The kind is the one `run_optimize` picks:
//! runs if their size is strictly smaller, else an array up to 4,096 values,
//! else a bitset. Output lines:
//!
//!   KIND impl set class pairs op ns_median ns_min ns_max
//!
//! `../c/profile_mixed.c` prints the same lines for CRoaring.

use roarproof::bitmap::RoaringBitmap;
use roarproof::bitset::BitsetStore;
use std::time::Instant;
use std::vec::Vec;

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

fn load_sets(path: &str) -> Vec<Vec<u32>> {
    let bytes = std::fs::read(path).unwrap();
    let w = words(&bytes);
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

fn nanos(t0: &Instant) -> u64 {
    let d = Instant::now().duration_since(*t0);
    d.as_secs() * 1000000000 + d.subsec_nanos() as u64
}

/// One key's values of one bitmap: (key, values).
struct Block {
    key: u32,
    vals: Vec<u32>,
}

fn blocks(v: &Vec<u32>) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let key = v[i] >> 16;
        let mut vals = Vec::new();
        while i < v.len() && v[i] >> 16 == key {
            vals.push(v[i]);
            i += 1;
        }
        out.push(Block { key, vals });
    }
    out
}

/// 0 array, 1 bitset, 2 runs: the kind `run_optimize` picks.
fn kind(vals: &Vec<u32>) -> usize {
    let n = vals.len();
    let mut runs = 0;
    let mut i = 0;
    while i < n {
        if i == 0 || vals[i - 1] + 1 != vals[i] {
            runs += 1;
        }
        i += 1;
    }
    let other = if n <= 4096 { 2 * n } else { 8192 };
    if runs <= 2047 && 2 + 4 * runs < other {
        return 2;
    }
    if n <= 4096 {
        0
    } else {
        1
    }
}

const KINDS: [&str; 4] = ["A", "B", "R", "-"];
const OPS: [&str; 5] = ["and", "and_count", "or", "xor", "andnot"];

fn one(vals: &Vec<u32>) -> RoaringBitmap {
    let mut b = RoaringBitmap::from_slice(vals);
    b.run_optimize();
    b
}

fn median(t: &mut Vec<u64>) -> (u64, u64, u64) {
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
    (t[t.len() / 2], t[0], t[t.len() - 1])
}

fn profile(path: &str, reps: usize) {
    let sets = load_sets(path);
    let name = base_name(path);
    let empty = Vec::new();
    // Per class (4 × 4, index 4 * ka + kb): the pairs of one-key bitmaps.
    let mut lhs: Vec<Vec<RoaringBitmap>> = Vec::new();
    let mut rhs: Vec<Vec<RoaringBitmap>> = Vec::new();
    let mut c = 0;
    while c < 16 {
        lhs.push(Vec::new());
        rhs.push(Vec::new());
        c += 1;
    }
    let mut i = 0;
    while i + 1 < sets.len() {
        let a = blocks(&sets[i]);
        let b = blocks(&sets[i + 1]);
        let mut p = 0;
        let mut q = 0;
        while p < a.len() || q < b.len() {
            if q >= b.len() || (p < a.len() && a[p].key < b[q].key) {
                let k = kind(&a[p].vals);
                lhs[4 * k + 3].push(one(&a[p].vals));
                rhs[4 * k + 3].push(one(&empty));
                p += 1;
            } else if p >= a.len() || b[q].key < a[p].key {
                let k = kind(&b[q].vals);
                lhs[12 + k].push(one(&empty));
                rhs[12 + k].push(one(&b[q].vals));
                q += 1;
            } else {
                let ka = kind(&a[p].vals);
                let kb = kind(&b[q].vals);
                lhs[4 * ka + kb].push(one(&a[p].vals));
                rhs[4 * ka + kb].push(one(&b[q].vals));
                p += 1;
                q += 1;
            }
        }
        i += 1;
    }
    let mut c = 0;
    while c < 15 {
        let n = lhs[c].len();
        if n > 0 {
            let mut o = 0;
            while o < 5 {
                let mut t = Vec::new();
                let mut check: u64 = 0;
                let mut r = 0;
                while r <= reps {
                    let t0 = Instant::now();
                    let mut s: u64 = 0;
                    let mut k = 0;
                    while k < n {
                        let x = &lhs[c][k];
                        let y = &rhs[c][k];
                        if o == 1 {
                            s += x.and_len(y);
                        } else if o == 0 {
                            s += x.and(y).len();
                        } else if o == 2 {
                            s += x.or(y).len();
                        } else if o == 3 {
                            s += x.xor(y).len();
                        } else {
                            s += x.andnot(y).len();
                        }
                        k += 1;
                    }
                    let dt = nanos(&t0);
                    if r > 0 {
                        t.push(dt);
                    }
                    check = s;
                    r += 1;
                }
                let (m, lo, hi) = median(&mut t);
                println!(
                    "KIND roarproof {} {}{} {} {} {} {} {} {}",
                    name, KINDS[c / 4], KINDS[c % 4], n, OPS[o], m, lo, hi, check
                );
                o += 1;
            }
        }
        c += 1;
    }
}

/// Task 06f: two bitsets' `and`, taken apart. For every key where both
/// successive bitmaps hold a bitset, the two bitset stores are built
/// directly, and these are timed over all such pairs (median of `R`):
/// `and` alone, `and` then `to_array` when the result fits an array, and
/// `or`. Output lines: `BB set pairs small total what ns_median`, where
/// `small` is how many results fit an array and `total` their values.
fn bb(path: &str, reps: usize) {
    let sets = load_sets(path);
    let name = base_name(path);
    let mut xs: Vec<BitsetStore> = Vec::new();
    let mut ys: Vec<BitsetStore> = Vec::new();
    let mut i = 0;
    while i + 1 < sets.len() {
        let a = blocks(&sets[i]);
        let b = blocks(&sets[i + 1]);
        let mut p = 0;
        let mut q = 0;
        while p < a.len() && q < b.len() {
            if a[p].key < b[q].key {
                p += 1;
            } else if b[q].key < a[p].key {
                q += 1;
            } else {
                if kind(&a[p].vals) == 1 && kind(&b[q].vals) == 1 {
                    let mut x = BitsetStore::new();
                    let mut k = 0;
                    while k < a[p].vals.len() {
                        x.insert((a[p].vals[k] & 65535) as u16);
                        k += 1;
                    }
                    let mut y = BitsetStore::new();
                    let mut k = 0;
                    while k < b[q].vals.len() {
                        y.insert((b[q].vals[k] & 65535) as u16);
                        k += 1;
                    }
                    xs.push(x);
                    ys.push(y);
                }
                p += 1;
                q += 1;
            }
        }
        i += 1;
    }
    let n = xs.len();
    let mut small = 0;
    let mut total = 0;
    let mut k = 0;
    while k < n {
        let c = xs[k].and(&ys[k]).len();
        if c <= 4096 {
            small += 1;
            total += c;
        }
        k += 1;
    }
    let mut o = 0;
    while o < 3 {
        let mut t = Vec::new();
        let mut r = 0;
        while r <= reps {
            let t0 = Instant::now();
            let mut s: usize = 0;
            let mut k = 0;
            while k < n {
                if o == 0 {
                    s += xs[k].and(&ys[k]).len();
                } else if o == 1 {
                    let z = xs[k].and(&ys[k]);
                    if z.len() <= 4096 {
                        s += z.to_array().len();
                    } else {
                        s += z.len();
                    }
                } else {
                    s += xs[k].or(&ys[k]).len();
                }
                k += 1;
            }
            let dt = nanos(&t0);
            if r > 0 {
                t.push(dt);
            }
            if s == 1 {
                println!("");
            }
            r += 1;
        }
        let (m, _, _) = median(&mut t);
        let what = if o == 0 { "and" } else if o == 1 { "and+to_array" } else { "or" };
        println!("BB {} {} {} {} {} {}", name, n, small, total, what, m);
        o += 1;
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("usage: profile_mixed [bb] R SET.bin...");
        std::process::exit(2);
    }
    let mut at = 1;
    let split = args[1].as_bytes() == b"bb";
    if split {
        at = 2;
    }
    let first = args[at].as_bytes();
    let mut reps: usize = 0;
    let mut i = 0;
    while i < first.len() {
        reps = reps * 10 + (first[i] - b'0') as usize;
        i += 1;
    }
    let mut k = at + 1;
    while k < args.len() {
        if split {
            bb(&args[k], reps);
        } else {
            profile(&args[k], reps);
        }
        k += 1;
    }
}
