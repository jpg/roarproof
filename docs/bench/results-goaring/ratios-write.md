
Result checks: 21109 pairs of implementations compared, 0 mismatches.

roarproof against the fastest library build, workload write (µs per pass)

| Input | roarproof | fastest | its time | ratio |
|---|---|---|---|---|
| sparse | 2380 [2311–3544] | goaring | 1678 | 1.418 |
| dense1 | 148 [147–203] | croaring-avx2-v3 | 128.8 | 1.149 |
| runs | 44.6 [44.2–48.1] | croaring-avx2-v3 | 22.97 | 1.943 |
| census-income | 186 [185–270] | croaring-avx2 | 147.9 | 1.260 |
| census-income_srt | 52.7 [51.5–57.2] | croaring-default | 22.75 | 2.317 |
| census1881 | 188 [186–412] | croaring-avx2-v3 | 142.7 | 1.315 |
| census1881_srt | 46.6 [44.7–55.0] | croaring-avx2-v3 | 38.06 | 1.223 |
| dimension_003 | 420 [419–502] | goaring | 430 | 0.977 |
| dimension_008 | 153 [150–157] | roaring-rs | 194.9 | 0.784 |
| dimension_033 | 36.6 [34.2–53.7] | croaring-default-v3 | 37.09 | 0.987 |
| uscensus2000 | 19.8 [19.4–25.4] | roaring-rs | 18.13 | 1.090 |
| weather_sept_85 | 745 [738–1458] | croaring-default-v3 | 593 | 1.257 |
| weather_sept_85_srt | 103 [100–127] | croaring-default-v3 | 58.18 | 1.766 |
| wikileaks-noquotes | 57.2 [52.5–69.2] | croaring-avx2-v3 | 41.7 | 1.373 |
| wikileaks-noquotes_srt | 34.6 [31.7–42.5] | croaring-avx2-v3 | 29.2 | 1.184 |

Geometric mean of the ratio over 15 inputs: 1.287
