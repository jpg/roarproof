| workload | input | op | ours | fastest | its time | ratio | fastest with in place | ratio |
|---|---|---|---|---|---|---|---|---|
| dense | synthetic | and | 835.2 | croaring-avx2-v3 | 934 | 0.894 | croaring-avx2-v3 | 0.894 |
| dense | synthetic | and_count | 515.5 | croaring-default | 460.1 | 1.120 | croaring-default | 1.120 |
| dense | synthetic | or | 831.3 | croaring-avx2 | 859.8 | 0.967 | croaring-avx2 | 0.967 |
| dense | synthetic | xor | 828.6 | croaring-avx2 | 851.9 | 0.973 | croaring-avx2 | 0.973 |
| dense | synthetic | andnot | 835 | croaring-avx2 | 854.2 | 0.977 | croaring-avx2 | 0.977 |
| dense | hot | and | 258 | croaring-default | 278.7 | 0.926 | croaring-default | 0.926 |
| dense | hot | and_count | 193.6 | croaring-default | 67.86 | 2.853 | croaring-default | 2.853 |
| dense | hot | or | 258.1 | croaring-default | 243.9 | 1.058 | croaring-default | 1.058 |
| dense | hot | xor | 257.3 | croaring-default | 247.9 | 1.038 | croaring-default | 1.038 |
| dense | hot | andnot | 256.7 | croaring-default | 244.7 | 1.049 | croaring-default | 1.049 |
| successive | census-income | and | 984.3 | croaring-default-v3 | 551 | 1.786 | croaring-default-v3 | 1.786 |
| successive | census-income | and_count | 622.8 | croaring-avx2-v3 | 433.1 | 1.438 | croaring-avx2-v3 | 1.438 |
| successive | census-income | or | 1707 | croaring-default-v3 | 663.8 | 2.572 | croaring-default-v3 | 2.572 |
| successive | census-income | xor | 1807 | croaring-avx2-v3 | 937.1 | 1.928 | croaring-avx2-v3 | 1.928 |
| successive | census-income | andnot | 1171 | croaring-default-v3 | 709.7 | 1.649 | croaring-default-v3 | 1.649 |
| successive | census-income_srt | and | 471.4 | croaring-avx2-v3 | 389 | 1.212 | croaring-avx2-v3 | 1.212 |
| successive | census-income_srt | and_count | 331.3 | croaring-default-v3 | 310.1 | 1.068 | croaring-default-v3 | 1.068 |
| successive | census-income_srt | or | 951.4 | croaring-default | 745.7 | 1.276 | croaring-default | 1.276 |
| successive | census-income_srt | xor | 1015 | croaring-default-v3 | 761.7 | 1.332 | croaring-default-v3 | 1.332 |
| successive | census-income_srt | andnot | 743.9 | croaring-avx2 | 544.5 | 1.366 | croaring-avx2 | 1.366 |
| successive | census1881 | and | 11.38 | croaring-default-v3 | 10.02 | 1.136 | croaring-default-v3 | 1.136 |
| successive | census1881 | and_count | 6.92 | croaring-default-v3 | 2.272 | 3.046 | croaring-default-v3 | 3.046 |
| successive | census1881 | or | 190 | roaring-rs-v3 | 527.5 | 0.360 | croaring-default (in place) | 0.686 |
| successive | census1881 | xor | 190.7 | roaring-rs | 502.8 | 0.379 | croaring-avx2-v3 (in place) | 0.783 |
| successive | census1881 | andnot | 121.2 | roaring-rs | 180.1 | 0.673 | croaring-avx2-v3 (in place) | 6.129 |
| successive | census1881_srt | and | 13.73 | croaring-default-v3 | 21.8 | 0.630 | croaring-default-v3 | 0.630 |
| successive | census1881_srt | and_count | 5.222 | croaring-avx2 | 4.918 | 1.062 | croaring-avx2 | 1.062 |
| successive | census1881_srt | or | 109 | croaring-avx2 | 228.3 | 0.478 | croaring-avx2 (in place) | 0.667 |
| successive | census1881_srt | xor | 103.6 | croaring-avx2-v3 | 230.2 | 0.450 | croaring-avx2-v3 (in place) | 0.625 |
| successive | census1881_srt | andnot | 59.16 | croaring-avx2-v3 | 128.6 | 0.460 | roaring-rs-v3 (in place) | 2.291 |
| successive | dimension_003 | and | 170.8 | roaring-rs-v3 | 290.7 | 0.588 | roaring-rs-v3 | 0.588 |
| successive | dimension_003 | and_count | 137.2 | croaring-avx2-v3 | 142.3 | 0.964 | croaring-avx2-v3 | 0.964 |
| successive | dimension_003 | or | 820.7 | roaring-rs-v3 | 1111 | 0.739 | roaring-rs (in place) | 0.838 |
| successive | dimension_003 | xor | 791.8 | roaring-rs-v3 | 1146 | 0.691 | roaring-rs-v3 | 0.691 |
| successive | dimension_003 | andnot | 545 | roaring-rs-v3 | 835 | 0.653 | roaring-rs-v3 (in place) | 2.413 |
| successive | dimension_008 | and | 174.5 | roaring-rs-v3 | 319.7 | 0.546 | roaring-rs (in place) | 0.756 |
| successive | dimension_008 | and_count | 82.7 | croaring-avx2-v3 | 96.25 | 0.859 | croaring-avx2-v3 | 0.859 |
| successive | dimension_008 | or | 360.1 | roaring-rs | 482.7 | 0.746 | roaring-rs (in place) | 0.879 |
| successive | dimension_008 | xor | 371.4 | roaring-rs | 590.2 | 0.629 | roaring-rs | 0.629 |
| successive | dimension_008 | andnot | 276.4 | roaring-rs-v3 | 396.1 | 0.698 | roaring-rs (in place) | 1.599 |
| successive | dimension_033 | and | 50.26 | roaring-rs | 76.34 | 0.658 | roaring-rs | 0.658 |
| successive | dimension_033 | and_count | 38.38 | croaring-avx2-v3 | 48.06 | 0.799 | croaring-avx2-v3 | 0.799 |
| successive | dimension_033 | or | 194.7 | croaring-avx2 | 247.4 | 0.787 | croaring-avx2 (in place) | 0.899 |
| successive | dimension_033 | xor | 192 | croaring-avx2 | 249.7 | 0.769 | croaring-avx2 (in place) | 0.878 |
| successive | dimension_033 | andnot | 134.2 | croaring-avx2-v3 | 196 | 0.685 | croaring-avx2 (in place) | 1.076 |
| successive | uscensus2000 | and | 7.692 | croaring-avx2 | 8.366 | 0.919 | go (in place) | 0.975 |
| successive | uscensus2000 | and_count | 1.896 | croaring-default-v3 | 1.981 | 0.957 | croaring-default-v3 | 0.957 |
| successive | uscensus2000 | or | 65.43 | roaring-rs | 173.3 | 0.377 | croaring-default-v3 (in place) | 0.640 |
| successive | uscensus2000 | xor | 71.53 | roaring-rs | 176.7 | 0.405 | croaring-default (in place) | 0.713 |
| successive | uscensus2000 | andnot | 35.71 | roaring-rs-v3 | 92.61 | 0.386 | croaring-avx2 (in place) | 5.248 |
| successive | weather_sept_85 | and | 3277 | croaring-default-v3 | 1902 | 1.723 | croaring-default-v3 | 1.723 |
| successive | weather_sept_85 | and_count | 2537 | croaring-default-v3 | 1630 | 1.556 | croaring-default-v3 | 1.556 |
| successive | weather_sept_85 | or | 7555 | croaring-default | 2450 | 3.084 | croaring-default | 3.084 |
| successive | weather_sept_85 | xor | 7605 | croaring-default-v3 | 3332 | 2.282 | croaring-default-v3 (in place) | 2.293 |
| successive | weather_sept_85 | andnot | 3390 | croaring-default-v3 | 2229 | 1.521 | croaring-default-v3 | 1.521 |
| successive | weather_sept_85_srt | and | 584.7 | croaring-avx2 | 563.9 | 1.037 | croaring-avx2 | 1.037 |
| successive | weather_sept_85_srt | and_count | 433 | croaring-avx2 | 450.8 | 0.961 | croaring-avx2 | 0.961 |
| successive | weather_sept_85_srt | or | 1218 | croaring-avx2 | 1147 | 1.061 | croaring-avx2 (in place) | 1.067 |
| successive | weather_sept_85_srt | xor | 1303 | croaring-avx2 | 1292 | 1.009 | croaring-avx2 (in place) | 1.040 |
| successive | weather_sept_85_srt | andnot | 953.1 | croaring-avx2 | 946.2 | 1.007 | croaring-avx2 | 1.007 |
| successive | wikileaks-noquotes | and | 115.8 | croaring-avx2 | 146.9 | 0.788 | croaring-avx2 | 0.788 |
| successive | wikileaks-noquotes | and_count | 87.43 | croaring-avx2 | 113.2 | 0.772 | croaring-avx2 | 0.772 |
| successive | wikileaks-noquotes | or | 375 | croaring-avx2 | 380.6 | 0.985 | croaring-avx2 (in place) | 1.036 |
| successive | wikileaks-noquotes | xor | 379.2 | croaring-avx2 | 365.4 | 1.038 | croaring-avx2 (in place) | 1.128 |
| successive | wikileaks-noquotes | andnot | 258.6 | croaring-avx2 | 259.5 | 0.996 | croaring-avx2 (in place) | 1.176 |
| successive | wikileaks-noquotes_srt | and | 21.5 | roaring-rs | 46.55 | 0.462 | roaring-rs | 0.462 |
| successive | wikileaks-noquotes_srt | and_count | 12.49 | croaring-default | 11.76 | 1.063 | croaring-default | 1.063 |
| successive | wikileaks-noquotes_srt | or | 127.6 | croaring-avx2-v3 | 216.8 | 0.589 | croaring-avx2 (in place) | 0.735 |
| successive | wikileaks-noquotes_srt | xor | 128.1 | croaring-avx2 | 179.5 | 0.713 | croaring-avx2 (in place) | 0.826 |
| successive | wikileaks-noquotes_srt | andnot | 94.56 | croaring-default-v3 | 121.1 | 0.781 | roaring-rs (in place) | 1.469 |
| write | sparse | serialize | 2.475e+06 | roaring-rs-v3 | 2.166e+06 | 1.143 | roaring-rs-v3 | 1.143 |
| write | dense1 | serialize | 1.482e+05 | croaring-avx2 | 1.244e+05 | 1.191 | croaring-avx2 | 1.191 |
| write | runs | serialize | 4.508e+04 | croaring-avx2-v3 | 2.441e+04 | 1.847 | croaring-avx2-v3 | 1.847 |
| write | census-income | serialize | 1.933e+05 | croaring-avx2 | 1.501e+05 | 1.288 | croaring-avx2 | 1.288 |
| write | census-income_srt | serialize | 5.317e+04 | croaring-default | 2.518e+04 | 2.111 | croaring-default | 2.111 |
| write | census1881 | serialize | 1.875e+05 | croaring-avx2 | 1.39e+05 | 1.349 | croaring-avx2 | 1.349 |
| write | census1881_srt | serialize | 4.831e+04 | croaring-avx2 | 4.003e+04 | 1.207 | croaring-avx2 | 1.207 |
| write | dimension_003 | serialize | 4.327e+05 | croaring-avx2 | 5.302e+05 | 0.816 | croaring-avx2 | 0.816 |
| write | dimension_008 | serialize | 1.729e+05 | croaring-avx2 | 2.041e+05 | 0.847 | croaring-avx2 | 0.847 |
| write | dimension_033 | serialize | 3.626e+04 | croaring-avx2 | 3.634e+04 | 0.998 | croaring-avx2 | 0.998 |
| write | uscensus2000 | serialize | 2.055e+04 | roaring-rs | 1.869e+04 | 1.100 | roaring-rs | 1.100 |
| write | weather_sept_85 | serialize | 7.365e+05 | croaring-default-v3 | 5.798e+05 | 1.270 | croaring-default-v3 | 1.270 |
| write | weather_sept_85_srt | serialize | 1.046e+05 | croaring-default | 6.091e+04 | 1.717 | croaring-default | 1.717 |
| write | wikileaks-noquotes | serialize | 5.958e+04 | croaring-avx2-v3 | 4.493e+04 | 1.326 | croaring-avx2-v3 | 1.326 |
| write | wikileaks-noquotes_srt | serialize | 3.401e+04 | croaring-avx2 | 3.09e+04 | 1.101 | croaring-avx2 | 1.101 |
| build | sparse | encode_sorted | 0.8753 | croaring-avx2 | 5.55 | 0.158 | croaring-avx2 | 0.158 |
| build | dense1 | encode_sorted | 0.773 | croaring-avx2-v3 | 3.14 | 0.246 | croaring-avx2-v3 | 0.246 |
| build | runs | encode_sorted | 1.067 | croaring-avx2-v3 | 3.235 | 0.330 | croaring-avx2-v3 | 0.330 |
| build | census-income | encode_sorted | 0.78 | croaring-avx2-v3 | 3.166 | 0.246 | croaring-avx2-v3 | 0.246 |
| build | census-income_srt | encode_sorted | 0.7008 | croaring-avx2-v3 | 3.285 | 0.213 | croaring-avx2-v3 | 0.213 |
| build | census1881 | encode_sorted | 0.5414 | croaring-avx2-v3 | 4.131 | 0.131 | croaring-avx2-v3 | 0.131 |
| build | census1881_srt | encode_sorted | 0.5772 | croaring-avx2-v3 | 4.571 | 0.126 | croaring-avx2-v3 | 0.126 |
| build | dimension_003 | encode_sorted | 0.3895 | croaring-avx2-v3 | 5.145 | 0.076 | croaring-avx2-v3 | 0.076 |
| build | dimension_008 | encode_sorted | 0.1769 | croaring-avx2-v3 | 4.148 | 0.043 | croaring-avx2-v3 | 0.043 |
| build | dimension_033 | encode_sorted | 0.8086 | croaring-avx2-v3 | 3.929 | 0.206 | croaring-avx2-v3 | 0.206 |
| build | uscensus2000 | encode_sorted | 5.099 | roaring-rs | 28.74 | 0.177 | roaring-rs | 0.177 |
| build | weather_sept_85 | encode_sorted | 0.8888 | croaring-avx2-v3 | 3.307 | 0.269 | croaring-avx2-v3 | 0.269 |
| build | weather_sept_85_srt | encode_sorted | 0.5323 | croaring-avx2-v3 | 3.326 | 0.160 | croaring-avx2-v3 | 0.160 |
| build | wikileaks-noquotes | encode_sorted | 2.48 | croaring-avx2 | 7.641 | 0.325 | croaring-avx2 | 0.325 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5533 | croaring-avx2-v3 | 5.655 | 0.098 | croaring-avx2-v3 | 0.098 |
| load | census-income | load | 225.1 | croaring-default-v3 | 245.4 | 0.917 | croaring-default-v3 | 0.917 |
| load | census-income_srt | load | 91.78 | croaring-avx2 | 125.2 | 0.733 | croaring-avx2 | 0.733 |
| load | census1881 | load | 356.6 | croaring-default | 450.6 | 0.791 | croaring-default | 0.791 |
| load | census1881_srt | load | 81.14 | croaring-avx2 | 142.5 | 0.569 | croaring-avx2 | 0.569 |
| load | dense1 | load | 183.4 | roaring-rs-v3 | 178.4 | 1.028 | roaring-rs-v3 | 1.028 |
| load | dimension_003 | load | 1110 | croaring-avx2 | 1073 | 1.034 | croaring-avx2 | 1.034 |
| load | dimension_008 | load | 418.5 | croaring-avx2 | 466.2 | 0.898 | croaring-avx2 | 0.898 |
| load | dimension_033 | load | 63.83 | roaring-rs | 102.6 | 0.622 | roaring-rs | 0.622 |
| load | runs | load | 66.82 | roaring-rs | 102.5 | 0.652 | roaring-rs | 0.652 |
| load | sparse | load | 5113 | go-v3 | 8359 | 0.612 | go-v3 | 0.612 |
| load | uscensus2000 | load | 43.49 | roaring-rs | 103.9 | 0.419 | roaring-rs | 0.419 |
| load | weather_sept_85 | load | 1050 | croaring-default | 1230 | 0.854 | croaring-default | 0.854 |
| load | weather_sept_85_srt | load | 179.3 | croaring-avx2 | 266.3 | 0.673 | croaring-avx2 | 0.673 |
| load | wikileaks-noquotes | load | 97.54 | roaring-rs | 140.6 | 0.694 | roaring-rs | 0.694 |
| load | wikileaks-noquotes_srt | load | 57.08 | roaring-rs-v3 | 71.07 | 0.803 | roaring-rs-v3 | 0.803 |
