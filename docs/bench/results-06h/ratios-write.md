
Result checks: 7197 pairs of implementations compared, 0 mismatches.

roarproof against the fastest library build, workload write (µs per pass)

| Input | roarproof | fastest | its time | ratio |
|---|---|---|---|---|
| sparse | 2453 [2327–3652] | roaring-rs-v3 | 2236 | 1.097 |
| dense1 | 151 [150–224] | croaring-avx2 | 128.5 | 1.172 |
| runs | 47.9 [47.2–55.0] | croaring-avx2-v3 | 22.24 | 2.155 |
| census-income | 184 [181–251] | croaring-avx2 | 155.9 | 1.182 |
| census-income_srt | 52.7 [52.2–59.9] | croaring-default-v3 | 23.87 | 2.206 |
| census1881 | 184 [182–381] | croaring-default | 147.2 | 1.251 |
| census1881_srt | 45.8 [45.3–53.3] | croaring-avx2 | 39.5 | 1.158 |
| dimension_003 | 422 [418–475] | croaring-avx2 | 523.9 | 0.806 |
| dimension_008 | 151 [149–159] | croaring-avx2 | 195.2 | 0.773 |
| dimension_033 | 35.1 [33.6–52.2] | croaring-avx2-v3 | 36.24 | 0.968 |
| uscensus2000 | 19.6 [19.1–24.8] | roaring-rs | 18.64 | 1.050 |
| weather_sept_85 | 730 [722–1503] | croaring-default | 591.5 | 1.234 |
| weather_sept_85_srt | 107 [101–124] | croaring-default-v3 | 60.37 | 1.780 |
| wikileaks-noquotes | 56.2 [53.6–72.0] | croaring-avx2-v3 | 42.19 | 1.333 |
| wikileaks-noquotes_srt | 30.3 [29.4–40.2] | croaring-avx2-v3 | 30.54 | 0.991 |

Geometric mean of the ratio over 15 inputs: 1.218
