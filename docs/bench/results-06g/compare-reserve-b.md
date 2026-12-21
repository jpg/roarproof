| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 824.3 | 821.8 | 0.997 | 0.886 |
| dense | synthetic | and_count | 509.8 | 506.5 | 0.994 | 1.114 |
| dense | synthetic | or | 824.8 | 816.1 | 0.989 | 0.959 |
| dense | synthetic | xor | 824.4 | 816.8 | 0.991 | 0.954 |
| dense | synthetic | andnot | 822.8 | 818.3 | 0.995 | 0.956 |
| dense | hot | and | 250 | 249.9 | 0.999 | 0.897 |
| dense | hot | and_count | 187 | 188 | 1.005 | 2.846 |
| dense | hot | or | 250.2 | 250.6 | 1.002 | 1.024 |
| dense | hot | xor | 252.3 | 248.9 | 0.987 | 1.038 |
| dense | hot | andnot | 250 | 251.8 | 1.007 | 1.057 |

dense: after ÷ before geomean 0.997 over 10 rows; after ÷ fastest library geomean 1.095 over 10

| successive | census-income | and | 1896 | 1882 | 0.993 | 3.469 |
| successive | census-income | and_count | 1238 | 1247 | 1.008 | 2.928 |
| successive | census-income | or | 2416 | 2341 | 0.969 | 3.567 |
| successive | census-income | xor | 2449 | 2455 | 1.002 | 2.683 |
| successive | census-income | andnot | 1898 | 1902 | 1.002 | 2.690 |
| successive | census-income_srt | and | 952.4 | 965.4 | 1.014 | 2.543 |
| successive | census-income_srt | and_count | 331.6 | 327.2 | 0.987 | 1.081 |
| successive | census-income_srt | or | 1744 | 1768 | 1.014 | 2.400 |
| successive | census-income_srt | xor | 2185 | 2193 | 1.004 | 2.926 |
| successive | census-income_srt | andnot | 1414 | 1441 | 1.019 | 2.668 |
| successive | census1881 | and | 20.43 | 23.04 | 1.128 | 2.331 |
| successive | census1881 | and_count | 9.058 | 8.976 | 0.991 | 4.289 |
| successive | census1881 | or | 200.6 | 191.8 | 0.956 | 0.378 |
| successive | census1881 | xor | 191.4 | 185.6 | 0.970 | 0.380 |
| successive | census1881 | andnot | 125.1 | 124.5 | 0.995 | 0.699 |
| successive | census1881_srt | and | 13.4 | 14.82 | 1.106 | 0.717 |
| successive | census1881_srt | and_count | 10.5 | 10.14 | 0.966 | 2.168 |
| successive | census1881_srt | or | 141.2 | 129.5 | 0.917 | 0.566 |
| successive | census1881_srt | xor | 156.1 | 137.2 | 0.879 | 0.597 |
| successive | census1881_srt | andnot | 71.98 | 72.33 | 1.005 | 0.560 |
| successive | dimension_003 | and | 187.7 | 266.8 | 1.421 | 0.932 |
| successive | dimension_003 | and_count | 129.4 | 120.5 | 0.931 | 0.843 |
| successive | dimension_003 | or | 835.1 | 832.5 | 0.997 | 0.765 |
| successive | dimension_003 | xor | 860.8 | 855 | 0.993 | 0.760 |
| successive | dimension_003 | andnot | 550.8 | 564 | 1.024 | 0.683 |
| successive | dimension_008 | and | 183.7 | 201 | 1.094 | 0.648 |
| successive | dimension_008 | and_count | 75.68 | 80.41 | 1.063 | 0.864 |
| successive | dimension_008 | or | 601.8 | 598.9 | 0.995 | 1.254 |
| successive | dimension_008 | xor | 684.7 | 693.6 | 1.013 | 1.199 |
| successive | dimension_008 | andnot | 418.2 | 420.6 | 1.006 | 1.056 |
| successive | dimension_033 | and | 56.86 | 55.48 | 0.976 | 0.716 |
| successive | dimension_033 | and_count | 39.3 | 39.84 | 1.014 | 0.768 |
| successive | dimension_033 | or | 254.9 | 244.7 | 0.960 | 1.048 |
| successive | dimension_033 | xor | 441.3 | 426.1 | 0.966 | 1.713 |
| successive | dimension_033 | andnot | 176.2 | 167.5 | 0.950 | 0.865 |
| successive | uscensus2000 | and | 7.487 | 9.312 | 1.244 | 1.128 |
| successive | uscensus2000 | and_count | 7.11 | 7.453 | 1.048 | 3.738 |
| successive | uscensus2000 | or | 72.95 | 69.05 | 0.947 | 0.399 |
| successive | uscensus2000 | xor | 73.22 | 63.87 | 0.872 | 0.359 |
| successive | uscensus2000 | andnot | 37.68 | 33.63 | 0.893 | 0.360 |
| successive | weather_sept_85 | and | 4773 | 4738 | 0.993 | 2.505 |
| successive | weather_sept_85 | and_count | 3900 | 3883 | 0.996 | 2.407 |
| successive | weather_sept_85 | or | 7945 | 7506 | 0.945 | 3.117 |
| successive | weather_sept_85 | xor | 8139 | 8028 | 0.986 | 2.429 |
| successive | weather_sept_85 | andnot | 4340 | 4370 | 1.007 | 2.023 |
| successive | weather_sept_85_srt | and | 965.2 | 953.5 | 0.988 | 1.736 |
| successive | weather_sept_85_srt | and_count | 410.5 | 421.1 | 1.026 | 0.947 |
| successive | weather_sept_85_srt | or | 2762 | 2802 | 1.014 | 2.443 |
| successive | weather_sept_85_srt | xor | 3658 | 3636 | 0.994 | 2.902 |
| successive | weather_sept_85_srt | andnot | 2013 | 2008 | 0.998 | 2.153 |
| successive | wikileaks-noquotes | and | 150.9 | 144.2 | 0.956 | 1.006 |
| successive | wikileaks-noquotes | and_count | 77.97 | 80.78 | 1.036 | 0.729 |
| successive | wikileaks-noquotes | or | 407.2 | 395.6 | 0.972 | 1.015 |
| successive | wikileaks-noquotes | xor | 771.8 | 738.9 | 0.957 | 2.063 |
| successive | wikileaks-noquotes | andnot | 362.5 | 343.6 | 0.948 | 1.313 |
| successive | wikileaks-noquotes_srt | and | 32.9 | 35.49 | 1.079 | 0.815 |
| successive | wikileaks-noquotes_srt | and_count | 12.6 | 12.49 | 0.991 | 0.999 |
| successive | wikileaks-noquotes_srt | or | 147.9 | 133.1 | 0.900 | 0.616 |
| successive | wikileaks-noquotes_srt | xor | 215.7 | 197.1 | 0.914 | 1.078 |
| successive | wikileaks-noquotes_srt | andnot | 95.64 | 91.85 | 0.960 | 0.788 |

successive: after ÷ before geomean 0.997 over 60 rows; after ÷ fastest library geomean 1.240 over 60

| write | sparse | serialize | 3.418e+06 | 3.812e+06 | 1.115 | 1.587 |
| write | dense1 | serialize | 1.432e+05 | 1.448e+05 | 1.011 | 1.113 |
| write | runs | serialize | 4.25e+04 | 4.163e+04 | 0.980 | 1.742 |
| write | census-income | serialize | 1.89e+05 | 1.91e+05 | 1.011 | 1.241 |
| write | census-income_srt | serialize | 5.3e+04 | 5.137e+04 | 0.969 | 2.194 |
| write | census1881 | serialize | 1.854e+05 | 1.86e+05 | 1.003 | 1.307 |
| write | census1881_srt | serialize | 4.615e+04 | 4.7e+04 | 1.018 | 1.232 |
| write | dimension_003 | serialize | 4.487e+05 | 4.304e+05 | 0.959 | 0.810 |
| write | dimension_008 | serialize | 1.646e+05 | 1.634e+05 | 0.993 | 0.823 |
| write | dimension_033 | serialize | 3.697e+04 | 3.706e+04 | 1.003 | 1.031 |
| write | uscensus2000 | serialize | 2.022e+04 | 2.223e+04 | 1.100 | 1.230 |
| write | weather_sept_85 | serialize | 7.453e+05 | 7.401e+05 | 0.993 | 1.279 |
| write | weather_sept_85_srt | serialize | 1.012e+05 | 1.009e+05 | 0.997 | 1.823 |
| write | wikileaks-noquotes | serialize | 5.456e+04 | 5.589e+04 | 1.024 | 1.235 |
| write | wikileaks-noquotes_srt | serialize | 2.919e+04 | 2.992e+04 | 1.025 | 0.915 |

write: after ÷ before geomean 1.013 over 15 rows; after ÷ fastest library geomean 1.255 over 15

| build | sparse | encode_sorted | 0.9159 | 1.018 | 1.111 | 0.179 |
| build | dense1 | encode_sorted | 0.7641 | 0.7879 | 1.031 | 0.260 |
| build | runs | encode_sorted | 0.9732 | 0.9877 | 1.015 | 0.317 |
| build | census-income | encode_sorted | 0.7628 | 0.9267 | 1.215 | 0.303 |
| build | census-income_srt | encode_sorted | 0.487 | 0.511 | 1.049 | 0.159 |
| build | census1881 | encode_sorted | 0.5261 | 0.5387 | 1.024 | 0.146 |
| build | census1881_srt | encode_sorted | 0.5613 | 0.5862 | 1.044 | 0.131 |
| build | dimension_003 | encode_sorted | 0.3754 | 0.3727 | 0.993 | 0.081 |
| build | dimension_008 | encode_sorted | 0.1705 | 0.1724 | 1.011 | 0.044 |
| build | dimension_033 | encode_sorted | 0.5862 | 0.5968 | 1.018 | 0.157 |
| build | uscensus2000 | encode_sorted | 5.367 | 5.159 | 0.961 | 0.186 |
| build | weather_sept_85 | encode_sorted | 1.076 | 1.089 | 1.012 | 0.332 |
| build | weather_sept_85_srt | encode_sorted | 0.4415 | 0.4141 | 0.938 | 0.127 |
| build | wikileaks-noquotes | encode_sorted | 2.521 | 2.564 | 1.017 | 0.353 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5579 | 0.591 | 1.059 | 0.112 |

build: after ÷ before geomean 1.031 over 15 rows; after ÷ fastest library geomean 0.168 over 15

All: after ÷ before geomean 1.004 over 100 rows; after ÷ fastest library geomean 0.909 over 100
