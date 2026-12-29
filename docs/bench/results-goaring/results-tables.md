## How many times as fast is roarproof?

| Workload | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring | roarproof ÷ the fastest | roarproof wins |
|---|---|---|---|---|---|---|
| build (15) | 6.27× | 6.31× | 1.02× | 6.51× | 0.98 | 9 of 15 |
| load (15) | 1.25× | 1.58× | 0.74× | 2.74× | 1.39 | 0 of 15 |
| successive (60) | 1.22× | 1.68× | 0.98× | 2.53× | 1.11 | 27 of 60 |
| dense (10) | 0.88× | 1.65× | 1.50× | 1.93× | 1.14 | 5 of 10 |
| write (15) | 0.83× | 1.26× | 0.91× | 3.13× | 1.29 | 3 of 15 |
| all (115) | 1.40× | 1.91× | 0.98× | 2.91× | 1.15 | 44 of 115 |

## The same with each library against the best of all the others

| Implementation | ÷ the best of the others | wins of 115 | ÷ roarproof |
|---|---|---|---|
| roarproof | 1.15 | 44 | 1.00 |
| CRoaring | 1.73 | 23 | 1.40 |
| roaring-rs | 2.42 | 2 | 1.91 |
| Goaring | 1.12 | 46 | 0.98 |
| RoaringBitmap/roaring | 3.69 | 0 | 2.91 |

## 1. Dense, ns per pair of containers: 256 pairs, then one pair in the cache

### synthetic

| Build | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | **877** | 546 | **871** | **869** | **876** |
| croaring-avx2 | 961 | 524 | 886 | 883 | 883 |
| croaring-default | 2,731 | **475** | 2,665 | 2,660 | 2,660 |
| croaring-avx2-v3 | 962 | 524 | 884 | 885 | 885 |
| croaring-default-v3 | 2,758 | 479 | 2,688 | 2,700 | 2,705 |
| roaring-rs | 2,645 | 687 | 2,657 | 2,641 | 2,646 |
| roaring-rs-v3 | 2,267 | 484 | 2,265 | 2,272 | 2,272 |
| goaring | 995 | 478 | 996 | 998 | 989 |
| goaring-v3 | 1,017 | 478 | 1,021 | 1,010 | 1,013 |
| go | 1,535 | 488 | 1,318 | 1,537 | 1,575 |
| go-v3 | 1,520 | 490 | 1,320 | 1,534 | 1,558 |

### hot

| Build | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | **252** | 189 | 251 | 252 | 252 |
| croaring-avx2 | 374 | 161 | 313 | 313 | 312 |
| croaring-default | 269 | **59.8** | **235** | **235** | **235** |
| croaring-avx2-v3 | 374 | 160 | 311 | 312 | 315 |
| croaring-default-v3 | 268 | 61.8 | 241 | 238 | 238 |
| roaring-rs | 773 | 682 | 771 | 771 | 770 |
| roaring-rs-v3 | 339 | 216 | 339 | 339 | 338 |
| goaring | 800 | 65.4 | 829 | 838 | 808 |
| goaring-v3 | 833 | 65.2 | 848 | 833 | 829 |
| go | 1,090 | 65.1 | 1,021 | 1,069 | 1,075 |
| go-v3 | 1,060 | 62.1 | 997 | 1,053 | 1,059 |

## 1. Real data, successive operations: roarproof ÷ the fastest library

| Operation | ÷ fastest library | faster on | ÷ fastest, in-place calls allowed | faster on | ÷ CRoaring | ÷ roaring-rs | ÷ Goaring | ÷ RoaringBitmap/roaring |
|---|---|---|---|---|---|---|---|---|
| and | 0.97 | 7 of 12 | 1.00 | 7 of 12 | 0.81 | 0.69 | 0.92 | 0.51 |
| and_count | 1.26 | 4 of 12 | 1.26 | 4 of 12 | 1.13 | 0.66 | 1.08 | 0.51 |
| or | 1.16 | 5 of 12 | 1.21 | 5 of 12 | 0.76 | 0.61 | 1.07 | 0.49 |
| xor | 1.10 | 5 of 12 | 1.13 | 5 of 12 | 0.74 | 0.46 | 1.05 | 0.22 |
| andnot | 1.07 | 6 of 12 | 1.91 | 0 of 12 | 0.71 | 0.58 | 0.99 | 0.34 |
| all 60 | 1.11 | 27 of 60 | 1.27 | 21 of 60 | 0.82 | 0.60 | 1.02 | 0.39 |

### By set: roarproof ÷ each library, over the five operations, and the fastest library

| Set | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring | roarproof ÷ the fastest, by operation |
|---|---|---|---|---|---|
| census-income | 1.84 | 1.15 | 2.07 | 0.64 | and Goaring 2.16, and_count Goaring 1.98, or CRoaring 2.53, xor Goaring 2.16, andnot Goaring 1.82 |
| census-income_srt | 1.25 | 0.40 | 1.34 | 0.59 | and Goaring 1.34, and_count Goaring 1.26, or Goaring 1.43, xor CRoaring 1.32, andnot Goaring 1.40 |
| census1881 | 0.61 | 0.57 | 0.84 | 0.54 | and Goaring 1.18, and_count CRoaring 2.92, or Goaring 0.53, xor Goaring 0.53, andnot roaring-rs 0.70 |
| census1881_srt | 0.58 | 0.47 | 0.80 | 0.29 | and CRoaring 0.63, and_count CRoaring 1.14, or Goaring 0.89, xor Goaring 0.90, andnot Goaring 0.86 |
| dimension_003 | 0.49 | 0.67 | 0.51 | 0.32 | and roaring-rs 0.59, and_count CRoaring 0.96, or roaring-rs 0.74, xor roaring-rs 0.70, andnot roaring-rs 0.67 |
| dimension_008 | 0.53 | 0.69 | 0.53 | 0.21 | and roaring-rs 0.57, and_count CRoaring 0.88, or roaring-rs 0.79, xor roaring-rs 0.63, andnot roaring-rs 0.72 |
| dimension_033 | 0.69 | 0.56 | 0.89 | 0.30 | and Goaring 0.70, and_count CRoaring 0.75, or Goaring 1.04, xor Goaring 1.06, andnot Goaring 0.96 |
| uscensus2000 | 0.50 | 0.40 | 1.05 | 0.44 | and RoaringBitmap/roaring 0.96, and_count CRoaring 1.01, or Goaring 1.32, xor Goaring 1.37, andnot Goaring 1.17 |
| weather_sept_85 | 1.96 | 1.31 | 2.65 | 0.61 | and Goaring 2.92, and_count Goaring 2.89, or CRoaring 3.02, xor Goaring 2.85, andnot Goaring 1.85 |
| weather_sept_85_srt | 1.02 | 0.49 | 1.23 | 0.47 | and Goaring 1.16, and_count Goaring 1.09, or Goaring 1.34, xor Goaring 1.28, andnot Goaring 1.30 |
| wikileaks-noquotes | 0.90 | 0.58 | 1.06 | 0.36 | and Goaring 0.84, and_count Goaring 0.84, or Goaring 1.27, xor Goaring 1.24, andnot Goaring 1.19 |
| wikileaks-noquotes_srt | 0.66 | 0.42 | 0.77 | 0.26 | and Goaring 0.52, and_count CRoaring 1.14, or Goaring 0.88, xor Goaring 0.83, andnot Goaring 0.94 |

## 2. Writing, GB/s

| Build | bitset-heavy | array-heavy | run-heavy | real data |
|---|---|---|---|---|
| roarproof | 14.2 | 8.61 | 6.27 | 7.28 |
| croaring-avx2 | 16.2 | 8.21 | 11.6 | 7.83 |
| croaring-default | 16.2 | 8.25 | 10.7 | 7.70 |
| croaring-avx2-v3 | **16.3** | 8.17 | **12.2** | **7.88** |
| croaring-default-v3 | 16.0 | 8.26 | 10.4 | 7.75 |
| roaring-rs | 15.2 | 9.13 | 2.47 | 6.16 |
| roaring-rs-v3 | 15.2 | 9.06 | 2.75 | 6.13 |
| goaring | 11.9 | **12.2** | 9.49 | 7.66 |
| goaring-v3 | 11.6 | 12.2 | 9.46 | 7.63 |
| go | 3.50 | 2.07 | 1.40 | 2.80 |
| go-v3 | 3.55 | 2.16 | 1.38 | 2.80 |

memcpy: 17.4, 16.6, 51.4, 14.6 

## 3. Building, ns per ID

| Way | sparse | dense | run-heavy | real data | allocations | bytes: dense, sparse, runs, real |
|---|---|---|---|---|---|---|
| roarproof encode_sorted | 0.885 | **0.762** | 1.04 | 0.652 | n/a / n/a / n/a | 2,099,208 / 20,501,214 / 279,716 / 14,832,092 |
| roarproof encode_sorted_checked | 1.14 | 1.02 | 1.50 | 0.910 | n/a / n/a / n/a | 2,099,208 / 20,501,214 / 279,716 / 14,832,092 |
| roarproof from_slice+run_optimize+serialize | 5.54 | 5.69 | 8.50 | 7.66 | n/a / n/a / n/a | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| c-encoder | 0.931 | 0.845 | 1.05 | **0.607** | 1.000 / 1.000 / 1.000 | 2,099,208 / 20,501,214 / 279,716 / 14,832,092 |
| croaring-avx2 | 5.62 | 3.87 | 3.84 | 4.09 | 703546.000 / 5898.000 / 25612.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| croaring-default | 5.65 | 3.91 | 3.83 | 4.13 | 703546.000 / 5898.000 / 25612.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| croaring-avx2-v3 | 5.63 | 3.08 | 3.19 | 3.59 | 703546.000 / 5898.000 / 25612.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| croaring-default-v3 | 5.58 | 3.14 | 3.23 | 3.60 | 703546.000 / 5898.000 / 25612.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| roaring-rs | 5.63 | 3.16 | 3.20 | 3.67 | 457203.286 / 3336.286 / 19103.286 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| roaring-rs-v3 | 5.85 | 3.48 | 3.55 | 3.92 | 457203.286 / 3336.286 / 19103.286 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| goaring | **0.692** | 1.00 | 0.599 | 0.628 | 3.000 / 3.000 / 3.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| goaring-v3 | 0.697 | 0.992 | 0.599 | 0.626 | 3.000 / 3.000 / 3.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| go | 6.15 | 3.32 | 3.32 | 3.72 | 522804.000 / 4131.000 / 19496.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| go-v3 | 6.12 | 3.30 | 3.31 | 3.73 | 522804.000 / 4131.000 / 19496.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| goaring FromSorted+MarshalBinary | 1.27 | 1.07 | 0.459 | 0.656 | 6.000 / 6.000 / 6.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |
| goaring-v3 FromSorted+MarshalBinary | 1.11 | 1.08 | **0.450** | 0.650 | 6.000 / 6.000 / 6.000 | 2,099,208 / 20,501,214 / 279,716 / 14,868,367 |

## 4. Loading, copying, µs per input

| Input | roarproof | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring |
|---|---|---|---|---|---|
| sparse | 5,110 | 7,095 | 10,266 | **3,601** | 7,877 |
| dense1 | 192 | 210 | **180** | 194 | 240 |
| runs | 65.0 | 126 | 101 | **35.4** | 375 |
| census-income | 223 | **155** | 413 | 199 | 465 |
| census-income_srt | 93.2 | 104 | 163 | **53.5** | 499 |
| census1881 | 355 | 239 | 784 | **179** | 524 |
| census1881_srt | 79.2 | 138 | 158 | **56.5** | 289 |
| dimension_003 | 1,077 | 1,062 | 1,073 | **961** | 2,685 |
| dimension_008 | 406 | 452 | 467 | **362** | 1,018 |
| dimension_033 | 62.8 | 109 | 101 | **51.1** | 213 |
| uscensus2000 | 44.7 | 106 | 100 | **43.1** | 117 |
| weather_sept_85 | 1,028 | 753 | 2,010 | **735** | 1,648 |
| weather_sept_85_srt | 175 | 243 | 300 | **103** | 902 |
| wikileaks-noquotes | 96.4 | 138 | 132 | **63.4** | 376 |
| wikileaks-noquotes_srt | 55.0 | 91.6 | 68.9 | **45.7** | 170 |

roarproof ÷ CRoaring: 0.799, faster on 11 of 15
roarproof ÷ roaring-rs: 0.632, faster on 13 of 15
roarproof ÷ Goaring: 1.358, faster on 1 of 15
roarproof ÷ RoaringBitmap/roaring: 0.365, faster on 15 of 15
roarproof ÷ the fastest: 1.388, faster on 0 of 15

## 4. Opening in place, µs per input

| Input | roarproof | CRoaring | Goaring | RoaringBitmap/roaring |
|---|---|---|---|---|
| sparse | 3,266 | 1,915 | **1,409** | 4,960 |
| dense1 | 54.1 | **37.2** | 46.1 | 55.0 |
| runs | 63.3 | 75.1 | **25.2** | 304 |
| census-income | 160 | **70.5** | 76.4 | 256 |
| census-income_srt | 76.2 | 70.2 | **31.9** | 366 |
| census1881 | 263 | **78.3** | 86.0 | 317 |
| census1881_srt | **39.8** | 47.0 | 45.0 | 205 |
| dimension_003 | **251** | 469 | 648 | 1,543 |
| dimension_008 | **94.8** | 186 | 259 | 614 |
| dimension_033 | **22.0** | 35.1 | 40.7 | 141 |
| uscensus2000 | **6.49** | 18.0 | 35.4 | 64.0 |
| weather_sept_85 | 755 | 312 | **304** | 862 |
| weather_sept_85_srt | 128 | 136 | **66.2** | 674 |
| wikileaks-noquotes | **50.6** | 60.5 | 51.2 | 259 |
| wikileaks-noquotes_srt | **16.7** | 26.0 | 35.1 | 102 |

roarproof ÷ CRoaring: 1.007, faster on 9 of 15
roarproof ÷ Goaring: 1.075, faster on 7 of 15
roarproof ÷ RoaringBitmap/roaring: 0.283, faster on 15 of 15
roarproof ÷ the fastest: 1.242, faster on 7 of 15

## 4. Open many, use one, µs: load / open

| Set | roarproof | CRoaring | roaring-rs | Goaring | RoaringBitmap/roaring |
|---|---|---|---|---|---|
| census-income | 306 / 176 | 285 / 86.8 | 500 / — | 201 / **78.6** | 475 / 266 |
| census-income_srt | 94.6 / 78.1 | 151 / 68.9 | 172 / — | 54.9 / **30.6** | 500 / 361 |
| census1881 | 380 / 263 | 322 / 81.6 | 846 / — | 177 / **80.8** | 523 / 319 |
| census1881_srt | 81.3 / **40.2** | 154 / 51.6 | 164 / — | 55.7 / 44.3 | 288 / 221 |
| dimension_003 | 1,295 / **296** | 1,411 / 557 | 1,604 / — | 958 / 648 | 2,681 / 1,539 |
| dimension_008 | 445 / **101** | 555 / 208 | 676 / — | 361 / 259 | 1,022 / 614 |
| dimension_033 | 62.4 / **21.8** | 163 / 38.1 | 110 / — | 47.5 / 38.2 | 215 / 135 |
| uscensus2000 | 43.0 / **7.54** | 128 / 21.8 | 108 / — | 39.7 / 34.1 | 117 / 65.2 |
| weather_sept_85 | 1,275 / 769 | 1,085 / 327 | 2,219 / — | 731 / **306** | 1,626 / 862 |
| weather_sept_85_srt | 182 / 130 | 348 / 146 | 314 / — | 102 / **66.9** | 896 / 695 |
| wikileaks-noquotes | 93.4 / 59.5 | 202 / 62.1 | 149 / — | 63.3 / **47.6** | 375 / 266 |
| wikileaks-noquotes_srt | 55.6 / **18.0** | 144 / 27.3 | 104 / — | 43.2 / 34.9 | 167 / 93.3 |

## Memory managers: roarproof ÷ each library, all 115, each build's middle round

| Setting | ÷ the fastest | ÷ CRoaring | ÷ roaring-rs | ÷ Goaring | ÷ RoaringBitmap/roaring |
|---|---|---|---|---|---|
| the usual settings | 1.15 | 0.72 | 0.53 | 1.02 | 0.35 |
| glibc keeps the memory it frees | 1.15 | 0.73 | 0.55 | 1.02 | 0.35 |
| Go's collector is on | 1.13 | 0.72 | 0.53 | 0.98 | 0.31 |

| Build | Setting | its time ÷ its usual time |
|---|---|---|
| croaring-avx2 | glibc keeps the memory it frees | 0.99 |
| croaring-default | glibc keeps the memory it frees | 0.96 |
| croaring-avx2-v3 | glibc keeps the memory it frees | 0.99 |
| croaring-default-v3 | glibc keeps the memory it frees | 0.96 |
| roaring-rs | glibc keeps the memory it frees | 0.99 |
| roaring-rs-v3 | glibc keeps the memory it frees | 0.97 |
| goaring | Go's collector is on | 1.07 |
| goaring-v3 | Go's collector is on | 1.06 |
| go | Go's collector is on | 1.14 |
| go-v3 | Go's collector is on | 1.14 |

| census1881, µs per pass | or | xor | andnot |
|---|---|---|---|
| CRoaring | 724 | 678 | 366 |
| CRoaring, glibc keeps its memory | 357 | 321 | 186 |
| roarproof | 190 | 187 | 132 |

