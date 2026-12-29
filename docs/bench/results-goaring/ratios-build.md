
Result checks: 21109 pairs of implementations compared, 0 mismatches.

roarproof-encode_sorted against the fastest library build, workload build (ns per ID)

| Input | roarproof-encode_sorted | fastest | its time | ratio |
|---|---|---|---|---|
| sparse | 0.885 [0.877–1.385] | goaring | 0.6919 | 1.279 |
| dense1 | 0.762 [0.744–0.780] | goaring-v3 | 0.9917 | 0.768 |
| runs | 1.04 [1.02–1.05] | goaring | 0.5986 | 1.733 |
| census-income | 0.765 [0.754–0.943] | goaring-v3 | 0.9813 | 0.780 |
| census-income_srt | 0.682 [0.668–0.705] | goaring-v3 | 0.3431 | 1.988 |
| census1881 | 0.543 [0.538–1.046] | goaring-v3 | 0.4148 | 1.308 |
| census1881_srt | 0.541 [0.534–0.628] | goaring | 0.8922 | 0.606 |
| dimension_003 | 0.381 [0.377–0.407] | goaring-v3 | 0.4439 | 0.859 |
| dimension_008 | 0.172 [0.169–0.209] | goaring-v3 | 0.2948 | 0.584 |
| dimension_033 | 0.777 [0.770–0.830] | goaring | 0.3159 | 2.461 |
| uscensus2000 | 5.01 [4.90–8.19] | goaring-v3 | 10.21 | 0.491 |
| weather_sept_85 | 0.897 [0.849–1.060] | goaring-v3 | 1.01 | 0.888 |
| weather_sept_85_srt | 0.499 [0.494–0.584] | goaring | 0.3992 | 1.249 |
| wikileaks-noquotes | 2.42 [2.39–2.54] | goaring | 3.042 | 0.795 |
| wikileaks-noquotes_srt | 0.539 [0.530–0.603] | goaring-v3 | 0.8298 | 0.649 |

Geometric mean of the ratio over 15 inputs: 0.979

roarproof-encode_sorted against c-encoder, workload build (ns per ID)

| Input | roarproof-encode_sorted | fastest | its time | ratio |
|---|---|---|---|---|
| sparse | 0.885 [0.877–1.385] | c-encoder | 0.9308 | 0.951 |
| dense1 | 0.762 [0.744–0.780] | c-encoder | 0.8446 | 0.902 |
| runs | 1.04 [1.02–1.05] | c-encoder | 1.047 | 0.991 |
| census-income | 0.765 [0.754–0.943] | c-encoder | 0.8985 | 0.852 |
| census-income_srt | 0.682 [0.668–0.705] | c-encoder | 0.5732 | 1.190 |
| census1881 | 0.543 [0.538–1.046] | c-encoder | 0.4809 | 1.128 |
| census1881_srt | 0.541 [0.534–0.628] | c-encoder | 0.5925 | 0.913 |
| dimension_003 | 0.381 [0.377–0.407] | c-encoder | 0.1887 | 2.021 |
| dimension_008 | 0.172 [0.169–0.209] | c-encoder | 0.09029 | 1.905 |
| dimension_033 | 0.777 [0.770–0.830] | c-encoder | 0.5707 | 1.362 |
| uscensus2000 | 5.01 [4.90–8.19] | c-encoder | 10.72 | 0.467 |
| weather_sept_85 | 0.897 [0.849–1.060] | c-encoder | 0.9236 | 0.971 |
| weather_sept_85_srt | 0.499 [0.494–0.584] | c-encoder | 0.4145 | 1.203 |
| wikileaks-noquotes | 2.42 [2.39–2.54] | c-encoder | 2.256 | 1.072 |
| wikileaks-noquotes_srt | 0.539 [0.530–0.603] | c-encoder | 0.7718 | 0.698 |

Geometric mean of the ratio over 15 inputs: 1.044
