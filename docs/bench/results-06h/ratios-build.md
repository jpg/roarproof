
Result checks: 7362 pairs of implementations compared, 0 mismatches.

roarproof-encode_sorted against the fastest library build, workload build (ns per ID)

| Input | roarproof-encode_sorted | fastest | its time | ratio |
|---|---|---|---|---|
| sparse | 0.848 [0.840–1.371] | roaring-rs | 5.431 | 0.156 |
| dense1 | 0.753 [0.737–0.762] | croaring-avx2-v3 | 2.976 | 0.253 |
| runs | 1.00 [0.98–1.03] | croaring-avx2-v3 | 3.089 | 0.324 |
| census-income | 0.753 [0.739–0.921] | croaring-avx2-v3 | 3.022 | 0.249 |
| census-income_srt | 0.683 [0.668–0.694] | croaring-avx2-v3 | 3.151 | 0.217 |
| census1881 | 0.527 [0.521–0.962] | croaring-avx2-v3 | 3.999 | 0.132 |
| census1881_srt | 0.534 [0.530–0.608] | croaring-avx2-v3 | 4.418 | 0.121 |
| dimension_003 | 0.382 [0.375–0.410] | croaring-avx2-v3 | 4.899 | 0.078 |
| dimension_008 | 0.171 [0.170–0.192] | croaring-avx2-v3 | 4.007 | 0.043 |
| dimension_033 | 0.786 [0.769–0.795] | croaring-avx2-v3 | 3.835 | 0.205 |
| uscensus2000 | 5.87 [5.83–9.95] | roaring-rs | 27.11 | 0.217 |
| weather_sept_85 | 0.857 [0.818–1.036] | croaring-avx2-v3 | 3.213 | 0.267 |
| weather_sept_85_srt | 0.490 [0.484–0.569] | croaring-avx2-v3 | 3.216 | 0.152 |
| wikileaks-noquotes | 2.41 [2.39–2.74] | croaring-avx2 | 7.421 | 0.324 |
| wikileaks-noquotes_srt | 0.540 [0.529–0.608] | croaring-avx2-v3 | 5.37 | 0.101 |

Geometric mean of the ratio over 15 inputs: 0.167

roarproof-encode_sorted against c-encoder, workload build (ns per ID)

| Input | roarproof-encode_sorted | fastest | its time | ratio |
|---|---|---|---|---|
| sparse | 0.848 [0.840–1.371] | c-encoder | 0.8883 | 0.955 |
| dense1 | 0.753 [0.737–0.762] | c-encoder | 0.8475 | 0.889 |
| runs | 1.00 [0.98–1.03] | c-encoder | 1.061 | 0.943 |
| census-income | 0.753 [0.739–0.921] | c-encoder | 0.9035 | 0.833 |
| census-income_srt | 0.683 [0.668–0.694] | c-encoder | 0.5599 | 1.220 |
| census1881 | 0.527 [0.521–0.962] | c-encoder | 0.5015 | 1.051 |
| census1881_srt | 0.534 [0.530–0.608] | c-encoder | 0.6006 | 0.889 |
| dimension_003 | 0.382 [0.375–0.410] | c-encoder | 0.1914 | 1.997 |
| dimension_008 | 0.171 [0.170–0.192] | c-encoder | 0.08997 | 1.900 |
| dimension_033 | 0.786 [0.769–0.795] | c-encoder | 0.5808 | 1.353 |
| uscensus2000 | 5.87 [5.83–9.95] | c-encoder | 10.47 | 0.561 |
| weather_sept_85 | 0.857 [0.818–1.036] | c-encoder | 0.8856 | 0.968 |
| weather_sept_85_srt | 0.490 [0.484–0.569] | c-encoder | 0.422 | 1.161 |
| wikileaks-noquotes | 2.41 [2.39–2.74] | c-encoder | 2.26 | 1.065 |
| wikileaks-noquotes_srt | 0.540 [0.529–0.608] | c-encoder | 0.8046 | 0.671 |

Geometric mean of the ratio over 15 inputs: 1.038
