// SPDX-License-Identifier: Apache-2.0

// The Goaring harness (docs/bench/PROTOCOL.md): ../go/main.go with Goaring's
// calls in RoaringBitmap/roaring's place, and the same commands, output and
// timing. The collector is off in a timed pass and runs between passes.
package main

import (
	"encoding/binary"
	"fmt"
	"os"
	"runtime"
	"runtime/debug"
	"slices"
	"strconv"
	"strings"
	"syscall"
	"time"
	"unsafe"

	"github.com/jpg/goaring"
)

// level is "-v3" in the GOAMD64=v3 build (x_defs in BUILD.bazel).
var level string

var impl = "goaring" + level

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

func buildAll(sets [][]uint32) []*goaring.Bitmap {
	out := make([]*goaring.Bitmap, len(sets))
	for i, v := range sets {
		out[i] = buildOne(v)
	}
	return out
}

func buildOne(v []uint32) *goaring.Bitmap {
	b, err := goaring.FromSorted(v) // it always picks runs where they are smaller
	if err != nil {
		panic(err)
	}
	return b
}

var opNames = []string{"and", "and_count", "or", "xor", "andnot"}

// apply runs operation o into dst, or into a new bitmap if dst is nil.
func apply(o int, dst, a, b *goaring.Bitmap) *goaring.Bitmap {
	switch o {
	case 0:
		return goaring.And(dst, a, b)
	case 2:
		return goaring.Or(dst, a, b)
	case 3:
		return goaring.Xor(dst, a, b)
	default:
		return goaring.AndNot(dst, a, b)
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
					c += goaring.AndCount(a[0], b[0])
				} else {
					c += apply(o, nil, a[0], b[0]).Count()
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
	successiveInto("successive", path, b, nil, reps)
}

// reuse is successive with every result written over the one before, which is how
// Goaring avoids new memory. Neither operand changes. The other libraries have no
// such call, so the overall number doesn't count these rows.
func reuse(path string, reps int) {
	b := buildAll(loadSets(path))
	successiveInto("reuse", path, b, new(goaring.Bitmap), reps)
}

func successiveInto(workload, path string, b []*goaring.Bitmap, dst *goaring.Bitmap, reps int) {
	for o := 0; o < 5; o++ {
		if o == 1 && dst != nil {
			continue // a count makes no bitmap
		}
		var t []int64
		var check, total uint64
		for r := 0; r <= reps; r++ {
			runtime.GC()
			m0 := mallocs()
			t0 := time.Now()
			var c uint64
			for i := 0; i+1 < len(b); i++ {
				if o == 1 {
					c += goaring.AndCount(b[i], b[i+1])
				} else {
					c += apply(o, dst, b[i], b[i+1]).Count()
				}
			}
			dt := time.Since(t0).Nanoseconds()
			if r > 0 {
				t = append(t, dt)
				total += mallocs() - m0
			}
			check = c
		}
		report(workload, baseName(path), opNames[o], 1000, 0, float64(total)/float64(reps), check, t)
	}
}

// inplace: the successive operations with the first operand as the destination,
// on clones of B[i] made before each pass, outside the timed region.
func inplace(path string, reps int) {
	b := buildAll(loadSets(path))
	n := len(b) - 1
	if n < 0 {
		n = 0
	}
	c := make([]*goaring.Bitmap, n)
	// Goaring never writes to the argument. It is a clone because RoaringBitmap/roaring's
	// harness needs one, so that both work on memory laid out alike.
	d := make([]*goaring.Bitmap, n)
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
					goaring.And(c[i], c[i], d[i])
				case 1:
					goaring.Or(c[i], c[i], d[i])
				case 2:
					goaring.Xor(c[i], c[i], d[i])
				default:
					goaring.AndNot(c[i], c[i], d[i])
				}
				k += c[i].Count()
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
			buf, err := x.MarshalBinary()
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

// build times both ways from sorted IDs to a file. The first is the one that the
// overall number counts.
func build(path string, reps int) {
	sets := loadSets(path)
	buildWith("AppendSorted", path, sets, reps, func(v []uint32) ([]byte, error) {
		return goaring.AppendSorted(nil, v)
	})
	buildWith("FromSorted+MarshalBinary", path, sets, reps, func(v []uint32) ([]byte, error) {
		return buildOne(v).MarshalBinary()
	})
}

func buildWith(op, path string, sets [][]uint32, reps int, one func([]uint32) ([]byte, error)) {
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
			buf, err := one(v)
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
	report("build", baseName(path), op, float64(ids), nbytes,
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
	if all || what == "reuse" {
		for _, n := range real {
			reuse(dir+"/"+n+".bin", reps)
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

// entry is one bitmap of a script's pool. Single values change in a Builder and
// set operations need a Bitmap, so it holds whichever the last operation left.
type entry struct {
	set     *goaring.Bitmap
	builder *goaring.Builder
}

func (e *entry) bitmap() *goaring.Bitmap {
	if e.builder != nil {
		e.set, e.builder = e.builder.Bitmap(nil), nil
	}
	return e.set
}

func (e *entry) edit() *goaring.Builder {
	if e.builder == nil {
		e.builder = goaring.NewBuilder(e.set)
	}
	return e.builder
}

func runScripts(in, outp string) {
	w := readWords(in)
	var out []byte
	p := 1
	for t := uint32(0); t < w[0]; t++ {
		pool := make([]entry, 4)
		for i := range pool {
			pool[i].set = new(goaring.Bitmap)
		}
		m := int(w[p])
		p++
		for k := 0; k < m; k++ {
			code := w[p] & 255
			a := w[p] >> 8 & 255
			q := w[p] >> 16 & 255
			x, y := w[p+1], w[p+2]
			switch code {
			case 1:
				pool[a].edit().Add(x)
			case 2:
				pool[a].edit().Remove(x)
			case 3:
				pool[a].edit().AddRange(uint64(x), uint64(x)+uint64(y))
			case 4:
				pool[a] = entry{set: goaring.And(nil, pool[q].bitmap(), pool[x].bitmap())}
			case 5:
				pool[a] = entry{set: goaring.Or(nil, pool[q].bitmap(), pool[x].bitmap())}
			case 6:
				pool[a] = entry{set: goaring.Xor(nil, pool[q].bitmap(), pool[x].bitmap())}
			case 7:
				pool[a] = entry{set: goaring.AndNot(nil, pool[q].bitmap(), pool[x].bitmap())}
			case 8:
				v := slices.Collect(pool[a].bitmap().All())
				d := pool[a].edit()
				for i := 0; i < len(v) && i < int(x); i++ {
					d.Remove(v[i])
				}
			case 9:
				// Goaring has no call to run-optimize. Clone gives every
				// container its smallest layout.
				pool[a].set = pool[a].bitmap().Clone()
			default:
				panic("bad op")
			}
			p += 3
		}
		for i := range pool {
			buf, err := pool[i].bitmap().MarshalBinary()
			if err != nil {
				panic(err)
			}
			out = binary.LittleEndian.AppendUint32(out, uint32(len(buf)))
			out = append(out, buf...)
		}
	}
	if err := os.WriteFile(outp, out, 0o644); err != nil {
		panic(err)
	}
}

// loadOne is the checked load, which copies the values.
func loadOne(blob []byte) (*goaring.Bitmap, error) {
	b := new(goaring.Bitmap)
	return b, b.UnmarshalBinary(blob)
}

// openOne is the checked open in place. The bytes must outlive the bitmap.
func openOne(blob []byte) (*goaring.Bitmap, error) { return goaring.Open(blob) }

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

// load4: workload 4 (docs/bench/PROTOCOL.md). Rows, us per pass:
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
					k += b.Count()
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
	ms := make([]*goaring.Bitmap, len(blobs))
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
			x := goaring.And(nil, ms[mid], ms[mid+1])
			check = x.Count()
			dt := time.Since(t0).Nanoseconds()
			if r > 0 {
				t = append(t, dt)
				counted += mallocs() - m0
			}
		}
		report("use", name, op, 1000, uint64(total), float64(counted)/float64(reps), check, t)
	}
}

// readBlobs writes what a reader makes of every blob: its values, or 0xffffffff
// if the reader refuses it.
func readBlobs(in, outp string, read func([]byte) (*goaring.Bitmap, error)) {
	blobs, _ := readBlobFile(in)
	var out []byte
	for _, blob := range blobs {
		b, err := read(blob)
		if err != nil {
			out = binary.LittleEndian.AppendUint32(out, 0xffffffff)
			continue
		}
		out = binary.LittleEndian.AppendUint32(out, uint32(b.Count()))
		for v := range b.All() {
			out = binary.LittleEndian.AppendUint32(out, v)
		}
	}
	if err := os.WriteFile(outp, out, 0o644); err != nil {
		panic(err)
	}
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
	case len(args) >= 4 && args[1] == "load4":
		for _, x := range args[3:] {
			load4(x, args[2], reps)
		}
	case len(args) == 3 && args[1] == "inplace":
		inplace(args[2], reps)
	case len(args) == 4 && args[1] == "readopen":
		readBlobs(args[2], args[3], openOne)
	case len(args) == 4 && args[1] == "run":
		runScripts(args[2], args[3])
	case len(args) == 4 && args[1] == "read":
		readBlobs(args[2], args[3], loadOne)
	case len(args) == 4 && args[1] == "roundtrip":
		data, err := os.ReadFile(args[2])
		if err != nil {
			panic(err)
		}
		b, err := loadOne(data)
		if err != nil {
			panic(err)
		}
		buf, err := b.MarshalBinary()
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
