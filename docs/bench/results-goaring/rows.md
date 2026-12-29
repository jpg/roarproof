| workload | input | op | ours | fastest | its time | ratio | fastest with in place | ratio |
|---|---|---|---|---|---|---|---|---|
| dense | synthetic | and | 877 | croaring-avx2 | 961.5 | 0.912 | croaring-avx2 | 0.912 |
| dense | synthetic | and_count | 546 | croaring-default | 475.1 | 1.149 | croaring-default | 1.149 |
| dense | synthetic | or | 870.6 | croaring-avx2-v3 | 884 | 0.985 | croaring-avx2-v3 | 0.985 |
| dense | synthetic | xor | 868.9 | croaring-avx2 | 883.4 | 0.984 | croaring-avx2 | 0.984 |
| dense | synthetic | andnot | 875.5 | croaring-avx2 | 883.1 | 0.991 | croaring-avx2 | 0.991 |
| dense | hot | and | 251.6 | croaring-default-v3 | 268.3 | 0.938 | croaring-default-v3 | 0.938 |
| dense | hot | and_count | 188.9 | croaring-default | 59.8 | 3.159 | croaring-default | 3.159 |
| dense | hot | or | 251 | croaring-default | 234.7 | 1.070 | croaring-default | 1.070 |
| dense | hot | xor | 252.3 | croaring-default | 235.5 | 1.072 | croaring-default | 1.072 |
| dense | hot | andnot | 252.4 | croaring-default | 235.3 | 1.073 | croaring-default | 1.073 |
| successive | census-income | and | 955.3 | goaring-v3 | 442.6 | 2.158 | goaring-v3 | 2.158 |
| successive | census-income | and_count | 596.2 | goaring-v3 | 300.7 | 1.983 | goaring-v3 | 1.983 |
| successive | census-income | or | 1658 | croaring-default-v3 | 654.7 | 2.533 | croaring-default-v3 | 2.533 |
| successive | census-income | xor | 1735 | goaring-v3 | 803.5 | 2.159 | goaring-v3 | 2.159 |
| successive | census-income | andnot | 1120 | goaring-v3 | 615.3 | 1.820 | goaring-v3 | 1.820 |
| successive | census-income_srt | and | 461.1 | goaring-v3 | 345 | 1.336 | goaring-v3 | 1.336 |
| successive | census-income_srt | and_count | 319.8 | goaring-v3 | 254.7 | 1.256 | goaring-v3 | 1.256 |
| successive | census-income_srt | or | 925.2 | goaring-v3 | 647.8 | 1.428 | goaring-v3 | 1.428 |
| successive | census-income_srt | xor | 976.3 | croaring-default-v3 | 741.1 | 1.317 | croaring-default-v3 | 1.317 |
| successive | census-income_srt | andnot | 709.3 | goaring-v3 | 506.2 | 1.401 | goaring-v3 | 1.401 |
| successive | census1881 | and | 11.37 | goaring | 9.66 | 1.177 | goaring | 1.177 |
| successive | census1881 | and_count | 6.052 | croaring-avx2-v3 | 2.07 | 2.924 | croaring-avx2-v3 | 2.924 |
| successive | census1881 | or | 186.3 | goaring | 351.6 | 0.530 | croaring-avx2-v3 (in place) | 0.657 |
| successive | census1881 | xor | 185.9 | goaring-v3 | 351.3 | 0.529 | croaring-avx2-v3 (in place) | 0.738 |
| successive | census1881 | andnot | 124.4 | roaring-rs | 177 | 0.703 | croaring-avx2-v3 (in place) | 6.007 |
| successive | census1881_srt | and | 12.67 | croaring-avx2 | 20.14 | 0.629 | croaring-avx2 | 0.629 |
| successive | census1881_srt | and_count | 5.23 | croaring-avx2-v3 | 4.579 | 1.142 | croaring-avx2-v3 | 1.142 |
| successive | census1881_srt | or | 104.6 | goaring-v3 | 118.1 | 0.886 | goaring-v3 | 0.886 |
| successive | census1881_srt | xor | 102.1 | goaring-v3 | 113.7 | 0.898 | goaring-v3 | 0.898 |
| successive | census1881_srt | andnot | 56.58 | goaring-v3 | 65.43 | 0.865 | roaring-rs-v3 (in place) | 2.130 |
| successive | dimension_003 | and | 167.1 | roaring-rs | 282.5 | 0.591 | roaring-rs | 0.591 |
| successive | dimension_003 | and_count | 135.9 | croaring-avx2 | 142 | 0.957 | croaring-avx2 | 0.957 |
| successive | dimension_003 | or | 783 | roaring-rs | 1053 | 0.744 | roaring-rs-v3 (in place) | 0.813 |
| successive | dimension_003 | xor | 764.5 | roaring-rs | 1094 | 0.699 | roaring-rs | 0.699 |
| successive | dimension_003 | andnot | 533.1 | roaring-rs | 799 | 0.667 | roaring-rs-v3 (in place) | 2.331 |
| successive | dimension_008 | and | 172.4 | roaring-rs | 304.3 | 0.567 | roaring-rs (in place) | 0.779 |
| successive | dimension_008 | and_count | 76.28 | croaring-avx2-v3 | 87.16 | 0.875 | croaring-avx2-v3 | 0.875 |
| successive | dimension_008 | or | 356.7 | roaring-rs | 451.9 | 0.789 | roaring-rs (in place) | 0.926 |
| successive | dimension_008 | xor | 353.9 | roaring-rs | 561.8 | 0.630 | roaring-rs | 0.630 |
| successive | dimension_008 | andnot | 268.6 | roaring-rs-v3 | 373.1 | 0.720 | roaring-rs-v3 (in place) | 1.573 |
| successive | dimension_033 | and | 47.75 | goaring-v3 | 67.77 | 0.705 | goaring-v3 | 0.705 |
| successive | dimension_033 | and_count | 34.89 | croaring-avx2 | 46.65 | 0.748 | croaring-avx2 | 0.748 |
| successive | dimension_033 | or | 180.2 | goaring-v3 | 174 | 1.036 | goaring-v3 | 1.036 |
| successive | dimension_033 | xor | 184.4 | goaring-v3 | 173.8 | 1.061 | goaring-v3 | 1.061 |
| successive | dimension_033 | andnot | 126.9 | goaring-v3 | 131.6 | 0.965 | croaring-avx2 (in place) | 1.019 |
| successive | uscensus2000 | and | 7.615 | go-v3 | 7.968 | 0.956 | go-v3 | 0.956 |
| successive | uscensus2000 | and_count | 1.835 | croaring-avx2-v3 | 1.825 | 1.005 | croaring-avx2-v3 | 1.005 |
| successive | uscensus2000 | or | 63.95 | goaring-v3 | 48.5 | 1.319 | goaring-v3 | 1.319 |
| successive | uscensus2000 | xor | 62.41 | goaring-v3 | 45.47 | 1.373 | goaring-v3 | 1.373 |
| successive | uscensus2000 | andnot | 33.98 | goaring | 29.02 | 1.171 | roaring-rs (in place) | 4.850 |
| successive | weather_sept_85 | and | 3186 | goaring-v3 | 1091 | 2.921 | goaring-v3 | 2.921 |
| successive | weather_sept_85 | and_count | 2430 | goaring-v3 | 841.1 | 2.889 | goaring-v3 | 2.889 |
| successive | weather_sept_85 | or | 7241 | croaring-default-v3 | 2396 | 3.022 | croaring-default-v3 | 3.022 |
| successive | weather_sept_85 | xor | 7434 | goaring-v3 | 2606 | 2.852 | goaring-v3 | 2.852 |
| successive | weather_sept_85 | andnot | 3267 | goaring-v3 | 1765 | 1.851 | goaring-v3 | 1.851 |
| successive | weather_sept_85_srt | and | 575.5 | goaring | 494.1 | 1.165 | goaring | 1.165 |
| successive | weather_sept_85_srt | and_count | 414.3 | goaring-v3 | 379.7 | 1.091 | goaring-v3 | 1.091 |
| successive | weather_sept_85_srt | or | 1188 | goaring-v3 | 885.8 | 1.341 | goaring-v3 | 1.341 |
| successive | weather_sept_85_srt | xor | 1239 | goaring-v3 | 966.2 | 1.282 | goaring-v3 | 1.282 |
| successive | weather_sept_85_srt | andnot | 911.6 | goaring-v3 | 703.1 | 1.297 | goaring-v3 | 1.297 |
| successive | wikileaks-noquotes | and | 109.7 | goaring-v3 | 131.3 | 0.836 | goaring-v3 | 0.836 |
| successive | wikileaks-noquotes | and_count | 82.98 | goaring-v3 | 99.14 | 0.837 | goaring-v3 | 0.837 |
| successive | wikileaks-noquotes | or | 355.8 | goaring | 279.2 | 1.274 | goaring | 1.274 |
| successive | wikileaks-noquotes | xor | 356.3 | goaring-v3 | 286.9 | 1.242 | goaring-v3 | 1.242 |
| successive | wikileaks-noquotes | andnot | 248 | goaring | 209.2 | 1.185 | goaring | 1.185 |
| successive | wikileaks-noquotes_srt | and | 20.03 | goaring-v3 | 38.74 | 0.517 | goaring-v3 | 0.517 |
| successive | wikileaks-noquotes_srt | and_count | 12.63 | croaring-default | 11.11 | 1.137 | croaring-default | 1.137 |
| successive | wikileaks-noquotes_srt | or | 122.4 | goaring-v3 | 139.1 | 0.880 | goaring-v3 | 0.880 |
| successive | wikileaks-noquotes_srt | xor | 120.2 | goaring-v3 | 145.1 | 0.828 | goaring-v3 | 0.828 |
| successive | wikileaks-noquotes_srt | andnot | 81.32 | goaring-v3 | 86.16 | 0.944 | roaring-rs (in place) | 1.376 |
| write | sparse | serialize | 2.38e+06 | goaring | 1.678e+06 | 1.418 | goaring | 1.418 |
| write | dense1 | serialize | 1.48e+05 | croaring-avx2-v3 | 1.288e+05 | 1.149 | croaring-avx2-v3 | 1.149 |
| write | runs | serialize | 4.464e+04 | croaring-avx2-v3 | 2.297e+04 | 1.943 | croaring-avx2-v3 | 1.943 |
| write | census-income | serialize | 1.864e+05 | croaring-avx2 | 1.479e+05 | 1.260 | croaring-avx2 | 1.260 |
| write | census-income_srt | serialize | 5.271e+04 | croaring-default | 2.275e+04 | 2.317 | croaring-default | 2.317 |
| write | census1881 | serialize | 1.876e+05 | croaring-avx2-v3 | 1.426e+05 | 1.315 | croaring-avx2-v3 | 1.315 |
| write | census1881_srt | serialize | 4.655e+04 | croaring-avx2-v3 | 3.806e+04 | 1.223 | croaring-avx2-v3 | 1.223 |
| write | dimension_003 | serialize | 4.202e+05 | goaring | 4.3e+05 | 0.977 | goaring | 0.977 |
| write | dimension_008 | serialize | 1.529e+05 | roaring-rs | 1.949e+05 | 0.784 | roaring-rs | 0.784 |
| write | dimension_033 | serialize | 3.658e+04 | croaring-default-v3 | 3.708e+04 | 0.987 | croaring-default-v3 | 0.987 |
| write | uscensus2000 | serialize | 1.977e+04 | roaring-rs | 1.813e+04 | 1.090 | roaring-rs | 1.090 |
| write | weather_sept_85 | serialize | 7.452e+05 | croaring-default-v3 | 5.93e+05 | 1.257 | croaring-default-v3 | 1.257 |
| write | weather_sept_85_srt | serialize | 1.027e+05 | croaring-default-v3 | 5.818e+04 | 1.766 | croaring-default-v3 | 1.766 |
| write | wikileaks-noquotes | serialize | 5.725e+04 | croaring-avx2-v3 | 4.17e+04 | 1.373 | croaring-avx2-v3 | 1.373 |
| write | wikileaks-noquotes_srt | serialize | 3.457e+04 | croaring-avx2-v3 | 2.92e+04 | 1.184 | croaring-avx2-v3 | 1.184 |
| build | sparse | encode_sorted | 0.8849 | goaring | 0.6919 | 1.279 | goaring | 1.279 |
| build | dense1 | encode_sorted | 0.7621 | goaring-v3 | 0.9917 | 0.768 | goaring-v3 | 0.768 |
| build | runs | encode_sorted | 1.038 | goaring | 0.5986 | 1.733 | goaring | 1.733 |
| build | census-income | encode_sorted | 0.7651 | goaring-v3 | 0.9813 | 0.780 | goaring-v3 | 0.780 |
| build | census-income_srt | encode_sorted | 0.6819 | goaring-v3 | 0.3431 | 1.988 | goaring-v3 | 1.988 |
| build | census1881 | encode_sorted | 0.5426 | goaring-v3 | 0.4148 | 1.308 | goaring-v3 | 1.308 |
| build | census1881_srt | encode_sorted | 0.541 | goaring | 0.8922 | 0.606 | goaring | 0.606 |
| build | dimension_003 | encode_sorted | 0.3813 | goaring-v3 | 0.4439 | 0.859 | goaring-v3 | 0.859 |
| build | dimension_008 | encode_sorted | 0.172 | goaring-v3 | 0.2948 | 0.584 | goaring-v3 | 0.584 |
| build | dimension_033 | encode_sorted | 0.7773 | goaring | 0.3159 | 2.461 | goaring | 2.461 |
| build | uscensus2000 | encode_sorted | 5.007 | goaring-v3 | 10.21 | 0.491 | goaring-v3 | 0.491 |
| build | weather_sept_85 | encode_sorted | 0.8969 | goaring-v3 | 1.01 | 0.888 | goaring-v3 | 0.888 |
| build | weather_sept_85_srt | encode_sorted | 0.4988 | goaring | 0.3992 | 1.249 | goaring | 1.249 |
| build | wikileaks-noquotes | encode_sorted | 2.418 | goaring | 3.042 | 0.795 | goaring | 0.795 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5386 | goaring-v3 | 0.8298 | 0.649 | goaring-v3 | 0.649 |
| load | sparse | load | 5110 | goaring | 3601 | 1.419 | goaring | 1.419 |
| load | dense1 | load | 192.3 | roaring-rs-v3 | 179.5 | 1.071 | roaring-rs-v3 | 1.071 |
| load | runs | load | 65.02 | goaring-v3 | 35.38 | 1.838 | goaring-v3 | 1.838 |
| load | census-income | load | 223.4 | croaring-default-v3 | 154.8 | 1.443 | croaring-default-v3 | 1.443 |
| load | census-income_srt | load | 93.17 | goaring | 53.49 | 1.742 | goaring | 1.742 |
| load | census1881 | load | 354.9 | goaring | 178.8 | 1.986 | goaring | 1.986 |
| load | census1881_srt | load | 79.24 | goaring | 56.53 | 1.402 | goaring | 1.402 |
| load | dimension_003 | load | 1077 | goaring | 960.9 | 1.121 | goaring | 1.121 |
| load | dimension_008 | load | 406.1 | goaring | 361.7 | 1.123 | goaring | 1.123 |
| load | dimension_033 | load | 62.83 | goaring | 51.12 | 1.229 | goaring | 1.229 |
| load | uscensus2000 | load | 44.7 | goaring | 43.05 | 1.038 | goaring | 1.038 |
| load | weather_sept_85 | load | 1028 | goaring | 734.9 | 1.398 | goaring | 1.398 |
| load | weather_sept_85_srt | load | 175.4 | goaring | 103.3 | 1.698 | goaring | 1.698 |
| load | wikileaks-noquotes | load | 96.45 | goaring | 63.41 | 1.521 | goaring | 1.521 |
| load | wikileaks-noquotes_srt | load | 55.02 | goaring | 45.68 | 1.204 | goaring | 1.204 |
