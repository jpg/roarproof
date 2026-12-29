// SPDX-License-Identifier: Apache-2.0

// The harness of the legacy Go library, RoaringBitmap/roaring, which its rows
// call `go` (docs/bench/PROTOCOL.md). Same commands and
// output as ../c/croaring_harness.c. Allocations are the change in
// runtime.MemStats.Mallocs with the collector off; it collects between timed
// passes, outside the timed region. It pins all its threads to CPU 2.
package main

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"os"
	"runtime"
	"runtime/debug"
	"sort"
	"strconv"
	"strings"
	"syscall"
	"time"
	"unsafe"

	"github.com/RoaringBitmap/roaring/v2"
)

// level is "-v3" in the GOAMD64=v3 build (x_defs in BUILD.bazel).
var level string

var impl = "go" + level

func readWords(path string) []uint32 {
	b, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	w := make([]uint32, len(b)/4)
	for i := range w {
		w[i] = binary.LittleEndian.Uint32(b[4*i:])
	}
	return w
}

func loadSets(path string) [][]uint32 {
	w := readWords(path)
	var out [][]uint32
	p := 1
	for i := uint32(0); i < w[0]; i++ {
		n := int(w[p])
		out = append(out, w[p+1:p+1+n])
		p += 1 + n
	}
	return out
}

func baseName(path string) string {
	b := path[strings.LastIndex(path, "/")+1:]
	return strings.TrimSuffix(b, ".bin")
}

func peakRSSkB() int64 {
	var u syscall.Rusage
	syscall.Getrusage(syscall.RUSAGE_SELF, &u)
	return u.Maxrss
}

func mallocs() uint64 {
	var m runtime.MemStats
	runtime.ReadMemStats(&m)
	return m.Mallocs
}

func report(w, input, op string, per float64, nbytes uint64, allocs float64, check uint64, t []int64) {
	var s []string
	for _, x := range t {
		s = append(s, strconv.FormatInt(x, 10))
	}
	fmt.Printf("RESULT %s %s %s %s %.0f %d %.3f %d %d %s\n", impl, w, input, op, per, nbytes, allocs, check,
		peakRSSkB(), strings.Join(s, " "))
}

func buildOne(v []uint32) *roaring.Bitmap {
	b := roaring.New()
	b.AddMany(v)
	b.RunOptimize()
	return b
}

func buildAll(sets [][]uint32) []*roaring.Bitmap {
	out := make([]*roaring.Bitmap, len(sets))
	for i, v := range sets {
		out[i] = buildOne(v)
	}
	return out
}

var opNames = []string{"and", "and_count", "or", "xor", "andnot"}

func apply(o int, a, b *roaring.Bitmap) *roaring.Bitmap {
	switch o {
	case 0:
		return roaring.And(a, b)
	case 2:
		return roaring.Or(a, b)
	case 3:
		return roaring.Xor(a, b)
	default:
		return roaring.AndNot(a, b)
	}
}

func dense(pa, pb string, reps int) {
	sa := loadSets(pa)
	a := buildAll(sa)
	b := buildAll(loadSets(pb))
	// Container pairs: the keys of A. Each pass makes 25,600 pairs.
	pairs := 0
	for i, v := range sa[0] {
		if i == 0 || v>>16 != sa[0][i-1]>>16 {
			pairs++
		}
	}
	inner := 25600 / pairs
	input := "synthetic"
	if strings.Contains(pa, "hot") {
		input = "hot"
	}
	for o := 0; o < 5; o++ {
		var t []int64
		var check, a0, total uint64
		for r := 0; r <= reps; r++ {
			runtime.GC()
			m0 := mallocs()
			t0 := time.Now()
			var c uint64
			for k := 0; k < inner; k++ {
				if o == 1 {
					c += a[0].AndCardinality(b[0])
				} else {
					c += apply(o, a[0], b[0]).GetCardinality()
				}
			}
			dt := time.Since(t0).Nanoseconds()
			if r > 0 {
				t = append(t, dt)
				total += mallocs() - m0
			}
			check = c / uint64(inner)
		}
		_ = a0
		report("dense", input, opNames[o], float64(inner*pairs), 0, float64(total)/float64(reps)/float64(inner), check, t)
	}
}

func successive(path string, reps int) {
	b := buildAll(loadSets(path))
	for o := 0; o < 5; o++ {
		var t []int64
		var check, total uint64
		for r := 0; r <= reps; r++ {
			runtime.GC()
			m0 := mallocs()
			t0 := time.Now()
			var c uint64
			for i := 0; i+1 < len(b); i++ {
				if o == 1 {
					c += b[i].AndCardinality(b[i+1])
				} else {
					c += apply(o, b[i], b[i+1]).GetCardinality()
				}
			}
			dt := time.Since(t0).Nanoseconds()
			if r > 0 {
				t = append(t, dt)
				total += mallocs() - m0
			}
			check = c
		}
		report("successive", baseName(path), opNames[o], 1000, 0, float64(total)/float64(reps), check, t)
	}
}

// inplace (task 06h): the successive operations through the methods that
// change their receiver (And, Or, Xor, AndNot), on clones of B[i] made before
// each pass, outside the timed region.
func inplace(path string, reps int) {
	b := buildAll(loadSets(path))
	n := len(b) - 1
	if n < 0 {
		n = 0
	}
	c := make([]*roaring.Bitmap, n)
	// The argument is a clone too: in v2.34.0 the in-place Xor can change its
	// argument (task 06h report; `xorcheck` shows it), which would change B
	// for the pairs and passes after it. v2.36.0 and later don't.
	d := make([]*roaring.Bitmap, n)
	for o, name := range []string{"and", "or", "xor", "andnot"} {
		var t []int64
		var check, total uint64
		for r := 0; r <= reps; r++ {
			for i := 0; i < n; i++ {
				c[i] = b[i].Clone()
				d[i] = b[i+1].Clone()
			}
			runtime.GC()
			m0 := mallocs()
			t0 := time.Now()
			var k uint64
			for i := 0; i < n; i++ {
				switch o {
				case 0:
					c[i].And(d[i])
				case 1:
					c[i].Or(d[i])
				case 2:
					c[i].Xor(d[i])
				default:
					c[i].AndNot(d[i])
				}
				k += c[i].GetCardinality()
			}
			dt := time.Since(t0).Nanoseconds()
			if r > 0 {
				t = append(t, dt)
				total += mallocs() - m0
			}
			check = k
			for i := range c {
				c[i] = nil
				d[i] = nil
			}
		}
		report("inplace", baseName(path), name, 1000, 0, float64(total)/float64(reps), check, t)
	}
}

// xorCheck (task 06h): the in-place Xor against roarproof's spec of xor,
// computed from the values, for every successive pair; prints each pair
// where they differ, and whether only the cardinality is wrong.
func xorCheck(path string) {
	sets := loadSets(path)
	b := buildAll(sets)
	bad := 0
	for i := 0; i+1 < len(b); i++ {
		want := roaring.Xor(b[i], b[i+1])
		// From the values alone: the symmetric difference of two sorted lists.
		x, y := sets[i], sets[i+1]
		var ref []uint32
		p, q := 0, 0
		for p < len(x) || q < len(y) {
			switch {
			case q == len(y) || (p < len(x) && x[p] < y[q]):
				ref = append(ref, x[p])
				p++
			case p == len(x) || y[q] < x[p]:
				ref = append(ref, y[q])
				q++
			default:
				p++
				q++
			}
		}
		// Fresh bitmaps for this pair, so that no earlier pair can have
		// changed them.
		fa, fb := buildOne(x), buildOne(y)
		want = roaring.Xor(fa, fb)
		got := fa.Clone()
		got.Xor(fb)
		arr := got.ToArray()
		same := len(arr) == len(ref)
		for k := 0; same && k < len(arr); k++ {
			same = arr[k] == ref[k]
		}
		// Are the operand and the bitmap that was cloned still what they were?
		argOK := fb.GetCardinality() == uint64(len(y)) && fb.Equals(buildOne(y))
		srcOK := fa.Equals(buildOne(x))
		if !same || got.GetCardinality() != uint64(len(ref)) || want.GetCardinality() != uint64(len(ref)) || !argOK || !srcOK {
			bad++
			if bad <= 3 {
				fmt.Printf("pair %d: values %d, Xor %d, in-place %d (values equal %v); argument unchanged %v, cloned-from unchanged %v; argument now %d, was %d\n",
					i, len(ref), want.GetCardinality(), got.GetCardinality(), same, argOK, srcOK, fb.GetCardinality(), len(y))
			}
		}
	}
	fmt.Printf("%s: %d of %d pairs differ\n", baseName(path), bad, len(b)-1)
	// The other in-place methods: does any change its argument?
	for o, name := range []string{"And", "Or", "Xor", "AndNot"} {
		changed := 0
		for i := 0; i+1 < len(sets); i++ {
			fa, fb := buildOne(sets[i]), buildOne(sets[i+1])
			switch o {
			case 0:
				fa.And(fb)
			case 1:
				fa.Or(fb)
			case 2:
				fa.Xor(fb)
			default:
				fa.AndNot(fb)
			}
			if !fb.Equals(buildOne(sets[i+1])) {
				changed++
			}
		}
		fmt.Printf("%s: in-place %s changed its argument in %d of %d pairs\n", baseName(path), name, changed, len(sets)-1)
	}
}

func writeWl(path string, reps int) {
	b := buildAll(loadSets(path))
	var t []int64
	var nbytes, check, total uint64
	out := make([][]byte, len(b))
	for r := 0; r <= reps; r++ {
		for i := range out {
			out[i] = nil
		}
		runtime.GC()
		m0 := mallocs()
		t0 := time.Now()
		for i, x := range b {
			buf, err := x.ToBytes()
			if err != nil {
				panic(err)
			}
			out[i] = buf
		}
		dt := time.Since(t0).Nanoseconds()
		m1 := mallocs()
		nbytes, check = 0, 0
		for _, v := range out {
			nbytes += uint64(len(v))
			check += uint64(v[0])
		}
		if r > 0 {
			t = append(t, dt)
			total += m1 - m0
		}
	}
	report("write", baseName(path), "serialize", 1, nbytes, float64(total)/float64(reps)/float64(len(b)), check, t)
}

func build(path string, reps int) {
	sets := loadSets(path)
	var ids uint64
	for _, v := range sets {
		ids += uint64(len(v))
	}
	var t []int64
	var nbytes, check, total uint64
	out := make([][]byte, len(sets))
	for r := 0; r <= reps; r++ {
		for i := range out {
			out[i] = nil
		}
		runtime.GC()
		m0 := mallocs()
		t0 := time.Now()
		for i, v := range sets {
			x := buildOne(v)
			buf, err := x.ToBytes()
			if err != nil {
				panic(err)
			}
			out[i] = buf
		}
		dt := time.Since(t0).Nanoseconds()
		m1 := mallocs()
		nbytes, check = 0, 0
		for _, v := range out {
			nbytes += uint64(len(v))
			check += uint64(v[0])
		}
		if r > 0 {
			t = append(t, dt)
			total += m1 - m0
		}
	}
	report("build", baseName(path), "AddMany+RunOptimize+ToBytes", float64(ids), nbytes,
		float64(total)/float64(reps)/float64(len(sets)), check, t)
}

var real = []string{
	"census-income", "census-income_srt", "census1881", "census1881_srt",
	"dimension_003", "dimension_008", "dimension_033", "uscensus2000",
	"weather_sept_85", "weather_sept_85_srt", "wikileaks-noquotes", "wikileaks-noquotes_srt",
}
var synth = []string{"sparse", "dense1", "runs"}

func suite(dir, what string, reps int) {
	all := what == "all"
	if all || what == "dense" {
		dense(dir+"/dense1.bin", dir+"/dense2.bin", reps)
		dense(dir+"/dense1_hot.bin", dir+"/dense2_hot.bin", reps)
	}
	if all || what == "successive" {
		for _, n := range real {
			successive(dir+"/"+n+".bin", reps)
		}
	}
	if all || what == "inplace" {
		for _, n := range real {
			inplace(dir+"/"+n+".bin", reps)
		}
	}
	for _, w := range []string{"write", "build"} {
		if !all && what != w {
			continue
		}
		for _, n := range append(append([]string{}, synth...), real...) {
			p := dir + "/" + n + ".bin"
			if w == "build" {
				build(p, reps)
			} else {
				writeWl(p, reps)
			}
		}
	}
}

func runScripts(in, outp string) {
	w := readWords(in)
	var out bytes.Buffer
	p := 1
	for t := uint32(0); t < w[0]; t++ {
		pool := []*roaring.Bitmap{roaring.New(), roaring.New(), roaring.New(), roaring.New()}
		m := int(w[p])
		p++
		for k := 0; k < m; k++ {
			code := w[p] & 255
			a := w[p] >> 8 & 255
			q := w[p] >> 16 & 255
			x, y := w[p+1], w[p+2]
			switch code {
			case 1:
				pool[a].Add(x)
			case 2:
				pool[a].Remove(x)
			case 3:
				pool[a].AddRange(uint64(x), uint64(x)+uint64(y))
			case 4:
				pool[a] = roaring.And(pool[q], pool[x])
			case 5:
				pool[a] = roaring.Or(pool[q], pool[x])
			case 6:
				pool[a] = roaring.Xor(pool[q], pool[x])
			case 7:
				pool[a] = roaring.AndNot(pool[q], pool[x])
			case 8:
				v := pool[a].ToArray()
				for i := 0; i < len(v) && i < int(x); i++ {
					pool[a].Remove(v[i])
				}
			case 9:
				pool[a].RunOptimize()
			default:
				panic("bad op")
			}
			p += 3
		}
		for _, b := range pool {
			buf, err := b.ToBytes()
			if err != nil {
				panic(err)
			}
			binary.Write(&out, binary.LittleEndian, uint32(len(buf)))
			out.Write(buf)
		}
	}
	if err := os.WriteFile(outp, out.Bytes(), 0o644); err != nil {
		panic(err)
	}
}

// loadOne is the checked load: ReadFrom, then Validate. A panic counts as a
// refusal, and is reported on stderr (task 06h).
func loadOne(blob []byte) (b *roaring.Bitmap, err error) {
	defer func() {
		if e := recover(); e != nil {
			fmt.Fprintf(os.Stderr, "ReadFrom panicked: %v\n", e)
			b, err = nil, fmt.Errorf("panic: %v", e)
		}
	}()
	b = roaring.New()
	if _, err = b.ReadFrom(bytes.NewReader(blob)); err == nil {
		err = b.Validate()
	}
	return
}

// openOne is the checked open in place: FromBuffer, which copies no
// container, then Validate. The bytes must outlive the bitmap.
func openOne(blob []byte) (b *roaring.Bitmap, err error) {
	defer func() {
		if e := recover(); e != nil {
			fmt.Fprintf(os.Stderr, "FromBuffer panicked: %v\n", e)
			b, err = nil, fmt.Errorf("panic: %v", e)
		}
	}()
	b = roaring.New()
	if _, err = b.FromBuffer(blob); err == nil {
		err = b.Validate()
	}
	return
}

func readBlobFile(in string) ([][]byte, int) {
	data, err := os.ReadFile(in)
	if err != nil {
		panic(err)
	}
	var blobs [][]byte
	total := 0
	for p := 0; p+4 <= len(data); {
		n := int(binary.LittleEndian.Uint32(data[p:]))
		p += 4
		blobs = append(blobs, data[p:p+n])
		total += n
		p += n
	}
	return blobs, total
}

// load4 (task 06h): workload 4 (docs/bench/PROTOCOL.md). Rows, us per pass:
// load (loadOne) and open (openOne) of every blob; and, on sets of two or more
// bitmaps, load_use and open_use: every blob read and kept, then the middle
// two intersected. The collector is off in the pass and runs between passes.
func load4(in, what string, reps int) {
	blobs, total := readBlobFile(in)
	name := strings.TrimSuffix(in[strings.LastIndex(in, "/")+1:], ".blobs")
	all := what == "all"
	for way, op := range []string{"load", "open"} {
		if !all && what != op {
			continue
		}
		f := loadOne
		if way == 1 {
			f = openOne
		}
		var t []int64
		var check, counted uint64
		for r := 0; r <= reps; r++ {
			runtime.GC()
			m0 := mallocs()
			t0 := time.Now()
			var k uint64
			for _, blob := range blobs {
				b, err := f(blob)
				if err != nil {
					panic(err)
				}
				if r == 0 {
					k += b.GetCardinality()
				}
			}
			dt := time.Since(t0).Nanoseconds()
			if r == 0 {
				check = k
			} else {
				t = append(t, dt)
				counted += mallocs() - m0
			}
		}
		report(op, name, op, 1000, uint64(total), float64(counted)/float64(reps), check, t)
	}
	one := what == "load_use" || what == "open_use"
	if len(blobs) < 2 || !(all || one || what == "use") {
		return
	}
	mid := len(blobs)/2 - 1
	ms := make([]*roaring.Bitmap, len(blobs))
	for way, op := range []string{"load_use", "open_use"} {
		// load_use or open_use alone, so that the peak memory is that way's.
		if one && what != op {
			continue
		}
		f := loadOne
		if way == 1 {
			f = openOne
		}
		var t []int64
		var check, counted uint64
		for r := 0; r <= reps; r++ {
			for i := range ms {
				ms[i] = nil
			}
			runtime.GC()
			m0 := mallocs()
			t0 := time.Now()
			for i, blob := range blobs {
				b, err := f(blob)
				if err != nil {
					panic(err)
				}
				ms[i] = b
			}
			x := roaring.And(ms[mid], ms[mid+1])
			check = x.GetCardinality()
			dt := time.Since(t0).Nanoseconds()
			if r > 0 {
				t = append(t, dt)
				counted += mallocs() - m0
			}
		}
		report("use", name, op, 1000, uint64(total), float64(counted)/float64(reps), check, t)
	}
}

// readOpen (task 06h): the damaged files through openOne; output as read.
func readOpen(in, outp string) {
	blobs, _ := readBlobFile(in)
	var out bytes.Buffer
	for _, blob := range blobs {
		b, err := openOne(blob)
		if err != nil {
			binary.Write(&out, binary.LittleEndian, uint32(0xffffffff))
		} else {
			v := b.ToArray()
			binary.Write(&out, binary.LittleEndian, uint32(len(v)))
			binary.Write(&out, binary.LittleEndian, v)
		}
	}
	if err := os.WriteFile(outp, out.Bytes(), 0o644); err != nil {
		panic(err)
	}
}

func readBlobs(in, outp string) {
	data, err := os.ReadFile(in)
	if err != nil {
		panic(err)
	}
	var out bytes.Buffer
	for p := 0; p+4 <= len(data); {
		n := int(binary.LittleEndian.Uint32(data[p:]))
		p += 4
		b, err := loadOne(data[p : p+n])
		if err != nil {
			binary.Write(&out, binary.LittleEndian, uint32(0xffffffff))
		} else {
			v := b.ToArray()
			binary.Write(&out, binary.LittleEndian, uint32(len(v)))
			binary.Write(&out, binary.LittleEndian, v)
		}
		p += n
	}
	if err := os.WriteFile(outp, out.Bytes(), 0o644); err != nil {
		panic(err)
	}
}

// loadWl (task 06g part 5): loading untrusted bytes. in holds blobs (a u32
// length, then the bytes) that roarproof's serialize wrote; each pass reads
// every one with ReadFrom, then Validate. Prints
// LOAD impl input bitmaps bytes median_ns.
func loadWl(in string, reps int) {
	data, err := os.ReadFile(in)
	if err != nil {
		panic(err)
	}
	var blobs [][]byte
	total := 0
	for p := 0; p+4 <= len(data); {
		n := int(binary.LittleEndian.Uint32(data[p:]))
		p += 4
		blobs = append(blobs, data[p:p+n])
		total += n
		p += n
	}
	var t []int64
	sink := 0
	for r := 0; r <= reps; r++ {
		runtime.GC()
		t0 := time.Now()
		for _, blob := range blobs {
			b := roaring.New()
			if _, err := b.ReadFrom(bytes.NewReader(blob)); err != nil {
				panic(err)
			}
			if err := b.Validate(); err != nil {
				panic(err)
			}
			sink += int(b.GetSizeInBytes() & 1)
		}
		dt := time.Since(t0).Nanoseconds()
		if r > 0 {
			t = append(t, dt)
		}
	}
	sort.Slice(t, func(i, j int) bool { return t[i] < t[j] })
	fmt.Printf("LOAD %s %s %d %d %d sink %d\n", impl, baseName(in), len(blobs), total, t[len(t)/2], sink)
}

// pin sets every thread's affinity to one CPU; threads made later inherit it.
func pin(cpu int) {
	mask := uint64(1) << uint(cpu)
	tasks, err := os.ReadDir("/proc/self/task")
	if err != nil {
		panic(err)
	}
	for _, t := range tasks {
		tid, _ := strconv.Atoi(t.Name())
		_, _, e := syscall.RawSyscall(syscall.SYS_SCHED_SETAFFINITY, uintptr(tid), 8, uintptr(unsafe.Pointer(&mask)))
		if e != 0 {
			panic(e)
		}
	}
}

func main() {
	runtime.GOMAXPROCS(1)
	args := os.Args
	if len(args) > 1 && args[1] != "run" && args[1] != "read" && args[1] != "roundtrip" {
		pin(2)
	}
	// The collector stays off in a timed pass, unless BENCH_GC is set.
	if os.Getenv("BENCH_GC") == "" {
		debug.SetGCPercent(-1)
	} else {
		impl += "-gc"
	}
	reps := 7
	if len(args) >= 3 && args[1] != "run" && args[1] != "read" {
		if r, err := strconv.Atoi(args[len(args)-1]); err == nil {
			reps = r
			args = args[:len(args)-1]
		}
	}
	switch {
	case len(args) == 4 && args[1] == "suite":
		suite(args[2], args[3], reps)
	case len(args) == 4 && args[1] == "dense":
		dense(args[2], args[3], reps)
	case len(args) == 3 && args[1] == "successive":
		successive(args[2], reps)
	case len(args) == 3 && args[1] == "write":
		writeWl(args[2], reps)
	case len(args) == 3 && args[1] == "build":
		build(args[2], reps)
	case len(args) >= 3 && args[1] == "load":
		for _, x := range args[2:] {
			loadWl(x, reps)
		}
	case len(args) >= 4 && args[1] == "load4":
		for _, x := range args[3:] {
			load4(x, args[2], reps)
		}
	case len(args) >= 3 && args[1] == "xorcheck":
		for _, x := range args[2:] {
			xorCheck(x)
		}
	case len(args) == 3 && args[1] == "inplace":
		inplace(args[2], reps)
	case len(args) == 4 && args[1] == "readopen":
		readOpen(args[2], args[3])
	case len(args) == 4 && args[1] == "run":
		runScripts(args[2], args[3])
	case len(args) == 4 && args[1] == "read":
		readBlobs(args[2], args[3])
	case len(args) == 4 && args[1] == "roundtrip":
		data, err := os.ReadFile(args[2])
		if err != nil {
			panic(err)
		}
		b := roaring.New()
		if _, err := b.ReadFrom(bytes.NewReader(data)); err != nil {
			panic(err)
		}
		buf, err := b.ToBytes()
		if err != nil {
			panic(err)
		}
		if err := os.WriteFile(args[3], buf, 0o644); err != nil {
			panic(err)
		}
	default:
		fmt.Fprintln(os.Stderr, "usage: see ../c/croaring_harness.c")
		os.Exit(2)
	}
}
