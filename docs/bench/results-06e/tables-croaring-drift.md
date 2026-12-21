
Result checks: 0 pairs of implementations compared, 0 mismatches.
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

| Data set | croaring-avx2-v3 | roarproof ÷ fastest |
|---|---|---|
| census-income | 602 [582–633] | — |
| census-income_srt | 403 [382–412] | — |
| census1881 | 10.1 [9.9–14.1] | — |
| census1881_srt | 20.9 [19.8–29.0] | — |
| dimension_003 | 578 [576–621] | — |
| dimension_008 | 374 [372–382] | — |
| dimension_033 | 91.0 [83.5–97.4] | — |
| uscensus2000 | 8.57 [8.20–12.60] | — |
| weather_sept_85 | 2023 [1947–2324] | — |
| weather_sept_85_srt | 555 [546–587] | — |
| wikileaks-noquotes | 153 [146–175] | — |
| wikileaks-noquotes_srt | 50.4 [49.7–66.3] | — |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | croaring-avx2-v3 | roarproof ÷ fastest |
|---|---|---|
| census-income | 434 [422–468] | — |
| census-income_srt | 308 [302–325] | — |
| census1881 | 2.21 [2.06–7.07] | — |
| census1881_srt | 5.23 [4.72–12.71] | — |
| dimension_003 | 152 [149–165] | — |
| dimension_008 | 102 [100–127] | — |
| dimension_033 | 58.6 [51.2–67.0] | — |
| uscensus2000 | 2.04 [1.97–4.60] | — |
| weather_sept_85 | 1661 [1606–1675] | — |
| weather_sept_85_srt | 454 [442–469] | — |
| wikileaks-noquotes | 123 [119–143] | — |
| wikileaks-noquotes_srt | 13.5 [8.9–30.0] | — |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | croaring-avx2-v3 | roarproof ÷ fastest |
|---|---|---|
| census-income | 706 [701–739] | — |
| census-income_srt | 758 [752–820] | — |
| census1881 | 714 [686–738] | — |
| census1881_srt | 230 [227–254] | — |
| dimension_003 | 1661 [1644–1676] | — |
| dimension_008 | 725 [701–733] | — |
| dimension_033 | 249 [243–263] | — |
| uscensus2000 | 224 [221–233] | — |
| weather_sept_85 | 2650 [2565–2751] | — |
| weather_sept_85_srt | 1158 [1147–1194] | — |
| wikileaks-noquotes | 402 [387–444] | — |
| wikileaks-noquotes_srt | 229 [207–242] | — |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | croaring-avx2-v3 | roarproof ÷ fastest |
|---|---|---|
| census-income | 939 [921–988] | — |
| census-income_srt | 776 [759–805] | — |
| census1881 | 684 [669–725] | — |
| census1881_srt | 231 [229–259] | — |
| dimension_003 | 1725 [1695–1837] | — |
| dimension_008 | 751 [747–840] | — |
| dimension_033 | 265 [249–277] | — |
| uscensus2000 | 223 [214–232] | — |
| weather_sept_85 | 3322 [3265–3388] | — |
| weather_sept_85_srt | 1296 [1271–1314] | — |
| wikileaks-noquotes | 357 [352–378] | — |
| wikileaks-noquotes_srt | 185 [178–203] | — |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | croaring-avx2-v3 | roarproof ÷ fastest |
|---|---|---|
| census-income | 882 [870–949] | — |
| census-income_srt | 554 [538–562] | — |
| census1881 | 368 [362–380] | — |
| census1881_srt | 132 [128–149] | — |
| dimension_003 | 1161 [1139–1216] | — |
| dimension_008 | 658 [646–688] | — |
| dimension_033 | 204 [195–219] | — |
| uscensus2000 | 103 [102–109] | — |
| weather_sept_85 | 2378 [2322–2414] | — |
| weather_sept_85_srt | 945 [932–1013] | — |
| wikileaks-noquotes | 262 [252–275] | — |
| wikileaks-noquotes_srt | 121 [114–137] | — |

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
