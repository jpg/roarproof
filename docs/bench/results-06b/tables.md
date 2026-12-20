
Result checks: 540 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|

Allocations per operation: checks (cardinalities):.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|

Allocations per operation: checks (cardinalities):.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof ÷ fastest |
|---|---|
| census-income | — |
| census-income_srt | — |
| census1881 | — |
| census1881_srt | — |
| dimension_003 | — |
| dimension_008 | — |
| dimension_033 | — |
| uscensus2000 | — |
| weather_sept_85 | — |
| weather_sept_85_srt | — |
| wikileaks-noquotes | — |
| wikileaks-noquotes_srt | — |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof ÷ fastest |
|---|---|
| census-income | — |
| census-income_srt | — |
| census1881 | — |
| census1881_srt | — |
| dimension_003 | — |
| dimension_008 | — |
| dimension_033 | — |
| uscensus2000 | — |
| weather_sept_85 | — |
| weather_sept_85_srt | — |
| wikileaks-noquotes | — |
| wikileaks-noquotes_srt | — |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof ÷ fastest |
|---|---|
| census-income | — |
| census-income_srt | — |
| census1881 | — |
| census1881_srt | — |
| dimension_003 | — |
| dimension_008 | — |
| dimension_033 | — |
| uscensus2000 | — |
| weather_sept_85 | — |
| weather_sept_85_srt | — |
| wikileaks-noquotes | — |
| wikileaks-noquotes_srt | — |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof ÷ fastest |
|---|---|
| census-income | — |
| census-income_srt | — |
| census1881 | — |
| census1881_srt | — |
| dimension_003 | — |
| dimension_008 | — |
| dimension_033 | — |
| uscensus2000 | — |
| weather_sept_85 | — |
| weather_sept_85_srt | — |
| wikileaks-noquotes | — |
| wikileaks-noquotes_srt | — |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof ÷ fastest |
|---|---|
| census-income | — |
| census-income_srt | — |
| census1881 | — |
| census1881_srt | — |
| dimension_003 | — |
| dimension_008 | — |
| dimension_033 | — |
| uscensus2000 | — |
| weather_sept_85 | — |
| weather_sept_85_srt | — |
| wikileaks-noquotes | — |
| wikileaks-noquotes_srt | — |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|

#### 3. Building an index (ns per ID)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 5.91 [5.89–5.93] | 6.00 [5.96–6.30] | 8.03 [8.02–8.05] | 7.70 [7.67–7.73] |
| roarproof-encode_sorted | 1.47 [1.46–1.54] | 0.863 [0.853–1.353] | 0.833 [0.814–0.859] | 0.821 [0.800–0.926] |
| roarproof-encode_sorted_checked | 1.74 [1.73–1.75] | 1.13 [1.12–1.14] | 1.24 [1.23–1.26] | 1.07 [1.06–1.15] |
| c-encoder | 0.837 [0.830–0.848] | 0.834 [0.820–1.373] | 0.854 [0.853–0.876] | 0.573 [0.560–0.638] |
| c-encoder-scalar | 0.847 [0.831–0.849] | 0.841 [0.833–1.452] | 1.08 [1.07–1.10] | 0.595 [0.586–0.686] |
| croaring-avx2 | 3.90 [3.78–3.93] | 5.47 [5.46–5.96] | 3.79 [3.78–3.82] | 4.10 [4.06–4.14] |
| croaring-default | 3.86 [3.78–3.89] | 5.52 [5.46–5.98] | 3.79 [3.77–3.80] | 4.12 [4.08–4.15] |
| roaring-rs | 3.03 [3.02–3.10] | 5.92 [5.82–5.99] | 3.11 [3.10–3.12] | 3.54 [3.49–3.61] |
| go | 3.22 [3.20–3.35] | 5.95 [5.88–6.06] | 3.25 [3.24–3.29] | 3.69 [3.67–3.78] |
| roarproof ÷ fastest library | 1.95× slower | 1.10× slower | 2.58× slower | 2.17× slower |
| roarproof-encode_sorted ÷ fastest library | 2.06× faster | 6.34× faster | 3.73× faster | 4.31× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 1.75× faster | 4.83× faster | 2.51× faster | 3.31× faster |
| c-encoder ÷ fastest library | 3.62× faster | 6.56× faster | 3.64× faster | 6.18× faster |
| c-encoder-scalar ÷ fastest library | 3.58× faster | 6.51× faster | 2.87× faster | 5.95× faster |
| roarproof-encode_sorted ÷ c-encoder | 1.76× | 1.03× | 0.97× | 1.43× |
| roarproof-encode_sorted ÷ c-encoder-scalar | 1.74× | 1.03× | 0.77× | 1.38× |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 111 |
| sparse | roarproof-encode_sorted | 20501214 | +0 | n/a | 137 |
| sparse | roarproof-encode_sorted_checked | 20501214 | +0 | n/a | 139 |
| sparse | c-encoder | 20501214 | +0 | 1.000 | 59 |
| sparse | c-encoder-scalar | 20501214 | +0 | 1.000 | 59 |
| sparse | croaring-avx2 | 20501214 | +0 | 703546.000 | 88 |
| sparse | croaring-default | 20501214 | +0 | 703546.000 | 88 |
| sparse | roaring-rs | 20501214 | +0 | 457203.286 | 95 |
| sparse | go | 20501214 | +0 | 522804.000 | 180 |
| dense1 | roarproof | 2099208 | +0 | n/a | 139 |
| dense1 | roarproof-encode_sorted | 2099208 | +0 | n/a | 139 |
| dense1 | roarproof-encode_sorted_checked | 2099208 | +0 | n/a | 139 |
| dense1 | c-encoder | 2099208 | +0 | 1.000 | 59 |
| dense1 | c-encoder-scalar | 2099208 | +0 | 1.000 | 59 |
| dense1 | croaring-avx2 | 2099208 | +0 | 5898.000 | 120 |
| dense1 | croaring-default | 2099208 | +0 | 5898.000 | 120 |
| dense1 | roaring-rs | 2099208 | +0 | 3336.286 | 95 |
| dense1 | go | 2099208 | +0 | 4131.143 | 244 |
| runs | roarproof | 279716 | +0 | n/a | 300 |
| runs | roarproof-encode_sorted | 279716 | +0 | n/a | 300 |
| runs | roarproof-encode_sorted_checked | 279716 | +0 | n/a | 300 |
| runs | c-encoder | 279716 | +0 | 1.000 | 149 |
| runs | c-encoder-scalar | 279716 | +0 | 1.000 | 149 |
| runs | croaring-avx2 | 279716 | +0 | 25612.000 | 248 |
| runs | croaring-default | 279716 | +0 | 25612.000 | 248 |
| runs | roaring-rs | 279716 | +0 | 19103.286 | 272 |
| runs | go | 279716 | +0 | 19496.000 | 328 |
| census-income | roarproof | 2246711 | +89 | n/a | 300 |
| census-income | roarproof-encode_sorted | 2246622 | +0 | n/a | 300 |
| census-income | roarproof-encode_sorted_checked | 2246622 | +0 | n/a | 300 |
| census-income | c-encoder | 2246622 | +0 | 1.000 | 149 |
| census-income | c-encoder-scalar | 2246622 | +0 | 1.000 | 149 |
| census-income | croaring-avx2 | 2246711 | +89 | 60.370 | 275 |
| census-income | croaring-default | 2246711 | +89 | 60.370 | 274 |
| census-income | roaring-rs | 2246711 | +89 | 36.286 | 272 |
| census-income | go | 2246711 | +89 | 51.425 | 328 |
| census-income_srt | roarproof | 455805 | +131 | n/a | 300 |
| census-income_srt | roarproof-encode_sorted | 455674 | +0 | n/a | 300 |
| census-income_srt | roarproof-encode_sorted_checked | 455674 | +0 | n/a | 300 |
| census-income_srt | c-encoder | 455674 | +0 | 1.000 | 149 |
| census-income_srt | c-encoder-scalar | 455674 | +0 | 1.000 | 149 |
| census-income_srt | croaring-avx2 | 455805 | +131 | 59.555 | 298 |
| census-income_srt | croaring-default | 455805 | +131 | 59.555 | 298 |
| census-income_srt | roaring-rs | 455805 | +131 | 41.051 | 272 |
| census-income_srt | go | 455805 | +131 | 53.010 | 328 |
| census1881 | roarproof | 1891964 | +387 | n/a | 300 |
| census1881 | roarproof-encode_sorted | 1891577 | +0 | n/a | 300 |
| census1881 | roarproof-encode_sorted_checked | 1891577 | +0 | n/a | 300 |
| census1881 | c-encoder | 1891577 | +0 | 1.000 | 149 |
| census1881 | c-encoder-scalar | 1891577 | +0 | 1.000 | 149 |
| census1881 | croaring-avx2 | 1891964 | +387 | 85.435 | 298 |
| census1881 | croaring-default | 1891964 | +387 | 85.435 | 298 |
| census1881 | roaring-rs | 1891964 | +387 | 51.271 | 272 |
| census1881 | go | 1891964 | +387 | 68.400 | 328 |
| census1881_srt | roarproof | 184033 | +447 | n/a | 300 |
| census1881_srt | roarproof-encode_sorted | 183586 | +0 | n/a | 300 |
| census1881_srt | roarproof-encode_sorted_checked | 183586 | +0 | n/a | 300 |
| census1881_srt | c-encoder | 183586 | +0 | 1.000 | 149 |
| census1881_srt | c-encoder-scalar | 183586 | +0 | 1.000 | 149 |
| census1881_srt | croaring-avx2 | 184033 | +447 | 93.750 | 298 |
| census1881_srt | croaring-default | 184033 | +447 | 93.750 | 298 |
| census1881_srt | roaring-rs | 184033 | +447 | 54.556 | 272 |
| census1881_srt | go | 184033 | +447 | 88.395 | 328 |
| dimension_003 | roarproof | 268633 | +23359 | n/a | 300 |
| dimension_003 | roarproof-encode_sorted | 245274 | +0 | n/a | 300 |
| dimension_003 | roarproof-encode_sorted_checked | 245274 | +0 | n/a | 300 |
| dimension_003 | c-encoder | 245274 | +0 | 1.000 | 149 |
| dimension_003 | c-encoder-scalar | 245274 | +0 | 1.000 | 149 |
| dimension_003 | croaring-avx2 | 268633 | +23359 | 11.380 | 298 |
| dimension_003 | croaring-default | 268633 | +23359 | 11.380 | 298 |
| dimension_003 | roaring-rs | 268633 | +23359 | 7.114 | 272 |
| dimension_003 | go | 268633 | +23359 | 14.110 | 328 |
| dimension_008 | roarproof | 114002 | +10602 | n/a | 300 |
| dimension_008 | roarproof-encode_sorted | 103400 | +0 | n/a | 300 |
| dimension_008 | roarproof-encode_sorted_checked | 103400 | +0 | n/a | 300 |
| dimension_008 | c-encoder | 103400 | +0 | 1.000 | 149 |
| dimension_008 | c-encoder-scalar | 103400 | +0 | 1.000 | 149 |
| dimension_008 | croaring-avx2 | 114002 | +10602 | 12.160 | 306 |
| dimension_008 | croaring-default | 114002 | +10602 | 12.160 | 305 |
| dimension_008 | roaring-rs | 114002 | +10602 | 7.512 | 272 |
| dimension_008 | go | 114002 | +10602 | 15.677 | 328 |
| dimension_033 | roarproof | 72865 | +109 | n/a | 300 |
| dimension_033 | roarproof-encode_sorted | 72756 | +0 | n/a | 300 |
| dimension_033 | roarproof-encode_sorted_checked | 72756 | +0 | n/a | 300 |
| dimension_033 | c-encoder | 72756 | +0 | 1.000 | 149 |
| dimension_033 | c-encoder-scalar | 72756 | +0 | 1.000 | 149 |
| dimension_033 | croaring-avx2 | 72865 | +109 | 155.676 | 320 |
| dimension_033 | croaring-default | 72865 | +109 | 155.676 | 320 |
| dimension_033 | roaring-rs | 72865 | +109 | 97.539 | 272 |
| dimension_033 | go | 72865 | +109 | 133.162 | 328 |
| uscensus2000 | roarproof | 31308 | +704 | n/a | 300 |
| uscensus2000 | roarproof-encode_sorted | 30604 | +0 | n/a | 300 |
| uscensus2000 | roarproof-encode_sorted_checked | 30604 | +0 | n/a | 300 |
| uscensus2000 | c-encoder | 30604 | +0 | 1.000 | 149 |
| uscensus2000 | c-encoder-scalar | 30604 | +0 | 1.000 | 149 |
| uscensus2000 | croaring-avx2 | 31308 | +704 | 35.080 | 320 |
| uscensus2000 | croaring-default | 31308 | +704 | 35.080 | 320 |
| uscensus2000 | roaring-rs | 31308 | +704 | 16.586 | 272 |
| uscensus2000 | go | 31308 | +704 | 34.955 | 328 |
| weather_sept_85 | roarproof | 8656773 | +7 | n/a | 300 |
| weather_sept_85 | roarproof-encode_sorted | 8656766 | +0 | n/a | 300 |
| weather_sept_85 | roarproof-encode_sorted_checked | 8656766 | +0 | n/a | 300 |
| weather_sept_85 | c-encoder | 8656766 | +0 | 1.000 | 149 |
| weather_sept_85 | c-encoder-scalar | 8656766 | +0 | 1.000 | 149 |
| weather_sept_85 | croaring-avx2 | 8656773 | +7 | 211.070 | 369 |
| weather_sept_85 | croaring-default | 8656773 | +7 | 211.070 | 369 |
| weather_sept_85 | roaring-rs | 8656773 | +7 | 122.156 | 272 |
| weather_sept_85 | go | 8656773 | +7 | 159.665 | 328 |
| weather_sept_85_srt | roarproof | 684777 | +15 | n/a | 300 |
| weather_sept_85_srt | roarproof-encode_sorted | 684762 | +0 | n/a | 300 |
| weather_sept_85_srt | roarproof-encode_sorted_checked | 684762 | +0 | n/a | 300 |
| weather_sept_85_srt | c-encoder | 684762 | +0 | 1.000 | 149 |
| weather_sept_85_srt | c-encoder-scalar | 684762 | +0 | 1.000 | 149 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +15 | 165.380 | 431 |
| weather_sept_85_srt | croaring-default | 684777 | +15 | 165.380 | 431 |
| weather_sept_85_srt | roaring-rs | 684777 | +15 | 112.996 | 272 |
| weather_sept_85_srt | go | 684777 | +15 | 137.385 | 328 |
| wikileaks-noquotes | roarproof | 202770 | +196 | n/a | 300 |
| wikileaks-noquotes | roarproof-encode_sorted | 202574 | +0 | n/a | 300 |
| wikileaks-noquotes | roarproof-encode_sorted_checked | 202574 | +0 | n/a | 300 |
| wikileaks-noquotes | c-encoder | 202574 | +0 | 1.000 | 149 |
| wikileaks-noquotes | c-encoder-scalar | 202574 | +0 | 1.000 | 149 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +196 | 102.650 | 431 |
| wikileaks-noquotes | croaring-default | 202770 | +196 | 102.650 | 431 |
| wikileaks-noquotes | roaring-rs | 202770 | +196 | 77.916 | 272 |
| wikileaks-noquotes | go | 202770 | +196 | 96.935 | 328 |
| wikileaks-noquotes_srt | roarproof | 58726 | +229 | n/a | 300 |
| wikileaks-noquotes_srt | roarproof-encode_sorted | 58497 | +0 | n/a | 300 |
| wikileaks-noquotes_srt | roarproof-encode_sorted_checked | 58497 | +0 | n/a | 300 |
| wikileaks-noquotes_srt | c-encoder | 58497 | +0 | 1.000 | 149 |
| wikileaks-noquotes_srt | c-encoder-scalar | 58497 | +0 | 1.000 | 149 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +229 | 78.030 | 431 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +229 | 78.030 | 431 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +229 | 49.086 | 272 |
| wikileaks-noquotes_srt | go | 58726 | +229 | 75.795 | 328 |
