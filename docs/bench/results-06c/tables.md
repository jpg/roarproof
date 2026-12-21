
Result checks: 360 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 825 [824–827] | 513 [512–516] | 820 [818–821] | 823 [822–825] | 824 [823–825] |
| croaring-avx2 | 906 [904–908] | 487 [486–487] | 834 [833–838] | 837 [836–839] | 838 [837–839] |
| croaring-default | 2649 [2643–2671] | 446 [442–448] | 2580 [2575–2592] | 2573 [2563–2580] | 2573 [2568–2587] |
| roaring-rs | 2585 [2580–2595] | 682 [680–683] | 2581 [2574–2608] | 2582 [2578–2586] | 2579 [2573–2585] |
| go | 1516 [1500–1534] | 452 [444–497] | 1274 [1260–1324] | 1504 [1478–1506] | 1526 [1521–1540] |
| croaring-avx2-v3 | 908 [905–909] | 476 [476–479] | 836 [834–849] | 838 [836–840] | 832 [831–836] |
| croaring-default-v3 | 2653 [2648–2659] | 441 [438–443] | 2573 [2571–2619] | 2572 [2569–2574] | 2577 [2572–2588] |
| roaring-rs-v3 | 2180 [2177–2183] | 451 [450–452] | 2180 [2177–2184] | 2185 [2179–2219] | 2183 [2180–2186] |
| go-v3 | 1521 [1496–1533] | 449 [444–459] | 1284 [1275–1323] | 1484 [1483–1487] | 1465 [1452–1494] |
| roarproof ÷ fastest | 1.00× | 1.16× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 237 [235–243] | 179 [179–182] | 238 [234–239] | 248 [243–250] | 260 [257–265] |
| croaring-avx2 | 376 [372–379] | 166 [163–173] | 317 [307–319] | 324 [311–325] | 322 [319–324] |
| croaring-default | 272 [270–273] | 61.2 [59.4–63.7] | 237 [236–239] | 234 [231–236] | 235 [233–237] |
| roaring-rs | 772 [770–776] | 679 [677–683] | 772 [772–774] | 771 [767–779] | 769 [768–770] |
| go | 1114 [1103–1119] | 66.4 [62.7–67.2] | 1040 [1022–1088] | 1116 [1084–1129] | 1108 [1100–1114] |
| croaring-avx2-v3 | 372 [368–379] | 167 [166–168] | 315 [308–317] | 317 [316–324] | 316 [316–319] |
| croaring-default-v3 | 273 [271–275] | 60.7 [59.7–62.6] | 238 [236–242] | 236 [234–238] | 237 [235–238] |
| roaring-rs-v3 | 339 [335–343] | 214 [212–216] | 342 [337–349] | 337 [333–340] | 337 [333–342] |
| go-v3 | 1034 [1031–1047] | 63.8 [62.0–66.6] | 1022 [1010–1035] | 1054 [1042–1085] | 1061 [1037–1126] |
| roarproof ÷ fastest | 1.00× | 2.95× | 1.00× | 1.06× | 1.11× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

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

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
