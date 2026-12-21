// SPDX-License-Identifier: Apache-2.0

//! The roaring-rs harness (docs/bench/PROTOCOL.md). Same commands and output
//! as ../c/croaring_harness.c. Allocations are counted by a counting global
//! allocator; it pins itself to CPU 2 (BENCH_CPU overrides, -1 leaves it).

use roaring::RoaringBitmap;
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

struct Counting;
static ALLOCS: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn allocs() -> u64 {
    ALLOCS.load(Ordering::Relaxed)
}

unsafe extern "C" {
    fn sched_setaffinity(pid: i32, size: usize, mask: *const u64) -> i32;
}

// Named after the level the crates were built for (see levels.bzl).
#[cfg(not(target_feature = "bmi2"))]
const IMPL: &str = "roaring-rs";
#[cfg(target_feature = "bmi2")]
const IMPL: &str = "roaring-rs-v3";

fn read_words(path: &str) -> Vec<u32> {
    let b = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

fn load_sets(path: &str) -> Vec<Vec<u32>> {
    let w = read_words(path);
    let mut out = Vec::new();
    let mut p = 1;
    for _ in 0..w[0] {
        let n = w[p] as usize;
        out.push(w[p + 1..p + 1 + n].to_vec());
        p += 1 + n;
    }
    out
}

fn base_name(path: &str) -> String {
    let b = path.rsplit('/').next().unwrap();
    b.strip_suffix(".bin").unwrap_or(b).to_string()
}

fn peak_rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    for line in s.lines() {
        if let Some(v) = line.strip_prefix("VmHWM:") {
            return v.trim().trim_end_matches("kB").trim().parse().unwrap_or(0);
        }
    }
    0
}

fn report(w: &str, input: &str, op: &str, per: f64, bytes: u64, allocs: f64, check: u64, t: &[u64]) {
    let times: Vec<String> = t.iter().map(|x| x.to_string()).collect();
    println!(
        "RESULT {IMPL} {w} {input} {op} {per:.0} {bytes} {allocs:.3} {check} {} {}",
        peak_rss_kb(),
        times.join(" ")
    );
    std::io::stdout().flush().unwrap();
}

fn ns(t0: Instant) -> u64 {
    t0.elapsed().as_nanos() as u64
}

fn build_one(v: &[u32]) -> RoaringBitmap {
    let mut b = RoaringBitmap::from_sorted_iter(v.iter().copied()).unwrap();
    b.optimize();
    b
}

fn build_all(sets: &[Vec<u32>]) -> Vec<RoaringBitmap> {
    sets.iter().map(|v| build_one(v)).collect()
}

const OPS: [&str; 5] = ["and", "and_count", "or", "xor", "andnot"];

fn apply(o: usize, a: &RoaringBitmap, b: &RoaringBitmap) -> RoaringBitmap {
    match o {
        0 => a & b,
        2 => a | b,
        3 => a ^ b,
        _ => a - b,
    }
}

fn dense(pa: &str, pb: &str, reps: usize) {
    let sa = load_sets(pa);
    let a = build_all(&sa);
    let b = build_all(&load_sets(pb));
    // Container pairs: the keys of A. Each pass makes 25,600 pairs.
    let mut keys: Vec<u32> = sa[0].iter().map(|v| v >> 16).collect();
    keys.dedup();
    let pairs = keys.len() as f64;
    let inner = 25600 / keys.len() as u64;
    let input = if pa.contains("hot") { "hot" } else { "synthetic" };
    for o in 0..5 {
        let mut t = Vec::new();
        let mut check = 0;
        let mut a0 = 0;
        for r in 0..=reps {
            if r == 1 {
                a0 = allocs();
            }
            let t0 = Instant::now();
            let mut c = 0u64;
            for _ in 0..inner {
                if o == 1 {
                    c += a[0].intersection_len(&b[0]);
                } else {
                    c += apply(o, &a[0], &b[0]).len();
                }
            }
            let dt = ns(t0);
            if r > 0 {
                t.push(dt);
            }
            check = c / inner;
        }
        let al = (allocs() - a0) as f64 / reps as f64 / inner as f64;
        report("dense", input, OPS[o], inner as f64 * pairs, 0, al, check, &t);
    }
}

fn successive(path: &str, reps: usize) {
    let b = build_all(&load_sets(path));
    for o in 0..5 {
        let mut t = Vec::new();
        let mut check = 0;
        let mut a0 = 0;
        for r in 0..=reps {
            if r == 1 {
                a0 = allocs();
            }
            let t0 = Instant::now();
            let mut c = 0u64;
            for i in 0..b.len().saturating_sub(1) {
                if o == 1 {
                    c += b[i].intersection_len(&b[i + 1]);
                } else {
                    c += apply(o, &b[i], &b[i + 1]).len();
                }
            }
            let dt = ns(t0);
            if r > 0 {
                t.push(dt);
            }
            check = c;
        }
        let al = (allocs() - a0) as f64 / reps as f64;
        report("successive", &base_name(path), OPS[o], 1000.0, 0, al, check, &t);
    }
}

/// Task 06h: the successive operations in place (`&=`, `|=`, `^=`, `-=`) on
/// clones of B[i], made before each pass and dropped after it, outside the
/// timed region.
fn inplace(path: &str, reps: usize) {
    let b = build_all(&load_sets(path));
    let n = b.len().saturating_sub(1);
    for (o, name) in ["and", "or", "xor", "andnot"].iter().enumerate() {
        let mut t = Vec::new();
        let mut check = 0;
        let mut counted = 0;
        for r in 0..=reps {
            let mut c: Vec<RoaringBitmap> = b[..n].to_vec();
            let a0 = allocs();
            let t0 = Instant::now();
            let mut k = 0u64;
            for i in 0..n {
                match o {
                    0 => c[i] &= &b[i + 1],
                    1 => c[i] |= &b[i + 1],
                    2 => c[i] ^= &b[i + 1],
                    _ => c[i] -= &b[i + 1],
                }
                k += c[i].len();
            }
            let dt = ns(t0);
            if r > 0 {
                t.push(dt);
                counted += allocs() - a0;
            }
            check = k;
            drop(c);
        }
        report("inplace", &base_name(path), name, 1000.0, 0, counted as f64 / reps as f64, check, &t);
    }
}

fn write_wl(path: &str, reps: usize) {
    let b = build_all(&load_sets(path));
    let mut t = Vec::new();
    let (mut bytes, mut check, mut a0) = (0u64, 0u64, 0u64);
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(b.len());
    for r in 0..=reps {
        out.clear();
        if r == 1 {
            a0 = allocs();
        }
        let t0 = Instant::now();
        for x in &b {
            let mut buf = Vec::with_capacity(x.serialized_size());
            x.serialize_into(&mut buf).unwrap();
            out.push(buf);
        }
        let dt = ns(t0);
        bytes = out.iter().map(|v| v.len() as u64).sum();
        check = out.iter().map(|v| v[0] as u64).sum();
        if r > 0 {
            t.push(dt);
        }
    }
    let al = (allocs() - a0) as f64 / reps as f64 / b.len() as f64;
    report("write", &base_name(path), "serialize", 1.0, bytes, al, check, &t);
}

fn build(path: &str, reps: usize) {
    let sets = load_sets(path);
    let ids: u64 = sets.iter().map(|v| v.len() as u64).sum();
    let mut t = Vec::new();
    let (mut bytes, mut check, mut a0) = (0u64, 0u64, 0u64);
    let mut out: Vec<Vec<u8>> = Vec::with_capacity(sets.len());
    for r in 0..=reps {
        out.clear();
        if r == 1 {
            a0 = allocs();
        }
        let t0 = Instant::now();
        for v in &sets {
            let x = build_one(v);
            let mut buf = Vec::with_capacity(x.serialized_size());
            x.serialize_into(&mut buf).unwrap();
            out.push(buf);
        }
        let dt = ns(t0);
        bytes = out.iter().map(|v| v.len() as u64).sum();
        check = out.iter().map(|v| v[0] as u64).sum();
        if r > 0 {
            t.push(dt);
        }
    }
    let al = (allocs() - a0) as f64 / reps as f64 / sets.len() as f64;
    report("build", &base_name(path), "from_sorted_iter+optimize+serialize", ids as f64, bytes, al, check, &t);
}

const REAL: [&str; 12] = [
    "census-income", "census-income_srt", "census1881", "census1881_srt",
    "dimension_003", "dimension_008", "dimension_033", "uscensus2000",
    "weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes", "wikileaks-noquotes_srt",
];
const SYNTH: [&str; 3] = ["sparse", "dense1", "runs"];

fn suite(dir: &str, what: &str, reps: usize) {
    let all = what == "all";
    if all || what == "dense" {
        dense(&format!("{dir}/dense1.bin"), &format!("{dir}/dense2.bin"), reps);
        dense(&format!("{dir}/dense1_hot.bin"), &format!("{dir}/dense2_hot.bin"), reps);
    }
    if all || what == "successive" {
        for n in REAL {
            successive(&format!("{dir}/{n}.bin"), reps);
        }
    }
    if all || what == "inplace" {
        for n in REAL {
            inplace(&format!("{dir}/{n}.bin"), reps);
        }
    }
    for w in ["write", "build"] {
        if all || what == w {
            for n in SYNTH.iter().chain(REAL.iter()) {
                let p = format!("{dir}/{n}.bin");
                if w == "build" { build(&p, reps) } else { write_wl(&p, reps) }
            }
        }
    }
}

fn run_scripts(inp: &str, outp: &str) {
    let w = read_words(inp);
    let mut out: Vec<u8> = Vec::new();
    let mut p = 1;
    for _ in 0..w[0] {
        let mut pool: Vec<RoaringBitmap> = (0..4).map(|_| RoaringBitmap::new()).collect();
        let m = w[p] as usize;
        p += 1;
        for _ in 0..m {
            let code = w[p] & 255;
            let a = (w[p] >> 8 & 255) as usize;
            let q = (w[p] >> 16 & 255) as usize;
            let (x, y) = (w[p + 1], w[p + 2]);
            match code {
                1 => {
                    pool[a].insert(x);
                }
                2 => {
                    pool[a].remove(x);
                }
                3 => {
                    pool[a].insert_range(x..=x + (y - 1));
                }
                4..=7 => {
                    let r = match code {
                        4 => &pool[q] & &pool[x as usize],
                        5 => &pool[q] | &pool[x as usize],
                        6 => &pool[q] ^ &pool[x as usize],
                        _ => &pool[q] - &pool[x as usize],
                    };
                    pool[a] = r;
                }
                8 => {
                    let v: Vec<u32> = pool[a].iter().take(x as usize).collect();
                    for e in v {
                        pool[a].remove(e);
                    }
                }
                9 => {
                    pool[a].optimize();
                }
                _ => panic!("bad op {code}"),
            }
            p += 3;
        }
        for b in &pool {
            let mut buf = Vec::new();
            b.serialize_into(&mut buf).unwrap();
            out.extend_from_slice(&(buf.len() as u32).to_le_bytes());
            out.extend_from_slice(&buf);
        }
    }
    std::fs::write(outp, out).unwrap();
}

fn read_blobs(inp: &str, outp: &str) {
    let bytes = std::fs::read(inp).unwrap();
    let mut out: Vec<u8> = Vec::new();
    let mut p = 0;
    while p + 4 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
        p += 4;
        // A panic on damaged bytes counts as a refusal (task 06h).
        let blob = &bytes[p..p + len];
        match std::panic::catch_unwind(|| RoaringBitmap::deserialize_from(blob)).unwrap_or_else(|_| {
            eprintln!("deserialize_from panicked on blob at byte {p}");
            Err(std::io::Error::other("panic"))
        }) {
            Err(_) => out.extend_from_slice(&0xffffffffu32.to_le_bytes()),
            Ok(b) => {
                out.extend_from_slice(&(b.len() as u32).to_le_bytes());
                for v in b.iter() {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        p += len;
    }
    std::fs::write(outp, out).unwrap();
}

/// Task 06g part 5: loading untrusted bytes. `inp` holds blobs (a u32
/// length, then the bytes) that roarproof's `serialize` wrote; each pass reads
/// every one with `deserialize_from`, the checked reader. Prints
/// `LOAD impl input bitmaps bytes median_ns`.
fn load_wl(inp: &str, reps: usize) {
    let bytes = std::fs::read(inp).unwrap();
    let mut blobs: Vec<Vec<u8>> = Vec::new();
    let mut total = 0;
    let mut p = 0;
    while p + 4 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
        p += 4;
        blobs.push(bytes[p..p + len].to_vec());
        total += len;
        p += len;
    }
    let mut t = Vec::new();
    let mut sink: u64 = 0;
    for r in 0..=reps {
        let t0 = Instant::now();
        for b in &blobs {
            let m = RoaringBitmap::deserialize_from(&b[..]).unwrap();
            sink += m.is_empty() as u64;
        }
        let dt = ns(t0);
        if r > 0 {
            t.push(dt);
        }
    }
    t.sort();
    println!("LOAD {IMPL} {} {} {} {} sink {}", base_name(inp), blobs.len(), total, t[t.len() / 2], sink);
}

fn read_blob_file(inp: &str) -> Vec<Vec<u8>> {
    let bytes = std::fs::read(inp).unwrap();
    let mut blobs = Vec::new();
    let mut p = 0;
    while p + 4 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
        p += 4;
        blobs.push(bytes[p..p + len].to_vec());
        p += len;
    }
    blobs
}

/// Task 06h: workload 4 (docs/bench/PROTOCOL.md). roaring-rs has no read in
/// place, so its rows are `load` (`deserialize_from` of every blob, each
/// dropped before the next) and, on sets of two or more bitmaps, `load_use`
/// (every blob read and kept, the middle two intersected, all dropped).
fn load4(inp: &str, what: &str, reps: usize) {
    let blobs = read_blob_file(inp);
    let total: u64 = blobs.iter().map(|b| b.len() as u64).sum();
    let name = inp.rsplit('/').next().unwrap();
    let name = name.strip_suffix(".blobs").unwrap_or(name);
    let all = what == "all";
    if all || what == "load" {
        let mut t = Vec::new();
        let (mut check, mut counted) = (0u64, 0u64);
        for r in 0..=reps {
            let a0 = allocs();
            let t0 = Instant::now();
            let mut k = 0u64;
            for b in &blobs {
                let m = RoaringBitmap::deserialize_from(&b[..]).unwrap();
                if r == 0 {
                    k += m.len();
                }
                drop(m);
            }
            let dt = ns(t0);
            if r == 0 {
                check = k;
            } else {
                t.push(dt);
                counted += allocs() - a0;
            }
        }
        report("load", name, "load", 1000.0, total, counted as f64 / reps as f64, check, &t);
    }
    if (all || what == "use" || what == "load_use") && blobs.len() >= 2 {
        let mid = blobs.len() / 2 - 1;
        let mut t = Vec::new();
        let (mut check, mut counted) = (0u64, 0u64);
        for r in 0..=reps {
            let a0 = allocs();
            let t0 = Instant::now();
            let ms: Vec<RoaringBitmap> =
                blobs.iter().map(|b| RoaringBitmap::deserialize_from(&b[..]).unwrap()).collect();
            let x = &ms[mid] & &ms[mid + 1];
            check = x.len();
            drop(x);
            drop(ms);
            let dt = ns(t0);
            if r > 0 {
                t.push(dt);
                counted += allocs() - a0;
            }
        }
        report("use", name, "load_use", 1000.0, total, counted as f64 / reps as f64, check, &t);
    }
}

fn main() {
    let cpu: i64 = std::env::var("BENCH_CPU").ok().and_then(|s| s.parse().ok()).unwrap_or(2);
    let mode = std::env::args().nth(1).unwrap_or_default();
    let timed = !["run", "read", "roundtrip"].contains(&mode.as_str());
    if cpu >= 0 && timed {
        let mask: u64 = 1 << cpu;
        if unsafe { sched_setaffinity(0, 8, &mask) } != 0 {
            panic!("sched_setaffinity failed");
        }
    }
    eprintln!("{IMPL}: fearless_simd Level::new() = {:?}", fearless_simd::Level::new());
    let mut args: Vec<String> = std::env::args().collect();
    let mut reps = 7;
    if args.len() >= 3 && args[1] != "run" && args[1] != "read" {
        if let Ok(r) = args[args.len() - 1].parse::<usize>() {
            reps = r;
            args.pop();
        }
    }
    let a: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    match a.as_slice() {
        [_, "suite", d, w] => suite(d, w, reps),
        [_, "dense", x, y] => dense(x, y, reps),
        [_, "successive", x] => successive(x, reps),
        [_, "write", x] => write_wl(x, reps),
        [_, "build", x] => build(x, reps),
        [_, "load", xs @ ..] => xs.iter().for_each(|x| load_wl(x, reps)),
        [_, "load4", w, xs @ ..] => xs.iter().for_each(|x| load4(x, w, reps)),
        [_, "inplace", x] => inplace(x, reps),
        [_, "run", x, y] => run_scripts(x, y),
        [_, "read", x, y] => read_blobs(x, y),
        [_, "roundtrip", x, y] => {
            let b = RoaringBitmap::deserialize_from(&std::fs::read(x).unwrap()[..]).unwrap();
            let mut buf = Vec::new();
            b.serialize_into(&mut buf).unwrap();
            std::fs::write(y, buf).unwrap();
        }
        _ => {
            eprintln!("usage: see ../c/croaring_harness.c");
            std::process::exit(2);
        }
    }
}
