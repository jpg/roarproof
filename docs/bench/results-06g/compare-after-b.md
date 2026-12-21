| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 828.9 | 820.8 | 0.990 | — |
| dense | synthetic | and_count | 511.5 | 509.1 | 0.995 | — |
| dense | synthetic | or | 823 | 812.4 | 0.987 | — |
| dense | synthetic | xor | 832.1 | 815.1 | 0.980 | — |
| dense | synthetic | andnot | 827.7 | 816.8 | 0.987 | — |
| dense | hot | and | 259.5 | 248.3 | 0.957 | — |
| dense | hot | and_count | 193.1 | 185.2 | 0.959 | — |
| dense | hot | or | 258.9 | 248.5 | 0.960 | — |
| dense | hot | xor | 259.1 | 250.1 | 0.965 | — |
| dense | hot | andnot | 256.7 | 250 | 0.974 | — |

dense: after ÷ before geomean 0.975 over 10 rows

| successive | census-income | and | 2894 | 1897 | 0.656 | — |
| successive | census-income | and_count | 1250 | 1245 | 0.996 | — |
| successive | census-income | or | 2571 | 2315 | 0.901 | — |
| successive | census-income | xor | 2659 | 2428 | 0.913 | — |
| successive | census-income | andnot | 3535 | 1921 | 0.543 | — |
| successive | census-income_srt | and | 970.7 | 947 | 0.976 | — |
| successive | census-income_srt | and_count | 340 | 316 | 0.930 | — |
| successive | census-income_srt | or | 2310 | 1743 | 0.755 | — |
| successive | census-income_srt | xor | 2810 | 2151 | 0.766 | — |
| successive | census-income_srt | andnot | 1706 | 1420 | 0.832 | — |
| successive | census1881 | and | 20.85 | 18.94 | 0.908 | — |
| successive | census1881 | and_count | 9.233 | 7.203 | 0.780 | — |
| successive | census1881 | or | 376 | 188.7 | 0.502 | — |
| successive | census1881 | xor | 364.4 | 184.8 | 0.507 | — |
| successive | census1881 | andnot | 200.6 | 127.6 | 0.636 | — |
| successive | census1881_srt | and | 17.05 | 13.52 | 0.793 | — |
| successive | census1881_srt | and_count | 10.18 | 5.218 | 0.513 | — |
| successive | census1881_srt | or | 170.3 | 130.3 | 0.765 | — |
| successive | census1881_srt | xor | 170.4 | 140.2 | 0.823 | — |
| successive | census1881_srt | andnot | 93.93 | 72.43 | 0.771 | — |
| successive | dimension_003 | and | 197.3 | 192.8 | 0.977 | — |
| successive | dimension_003 | and_count | 121.5 | 127.4 | 1.048 | — |
| successive | dimension_003 | or | 897.9 | 849 | 0.945 | — |
| successive | dimension_003 | xor | 887.4 | 910 | 1.026 | — |
| successive | dimension_003 | andnot | 589.7 | 586.8 | 0.995 | — |
| successive | dimension_008 | and | 201 | 188.3 | 0.937 | — |
| successive | dimension_008 | and_count | 88.02 | 80.08 | 0.910 | — |
| successive | dimension_008 | or | 644.9 | 615.1 | 0.954 | — |
| successive | dimension_008 | xor | 739.3 | 688.1 | 0.931 | — |
| successive | dimension_008 | andnot | 451.6 | 426.9 | 0.945 | — |
| successive | dimension_033 | and | 53.56 | 53.01 | 0.990 | — |
| successive | dimension_033 | and_count | 33.96 | 37.55 | 1.106 | — |
| successive | dimension_033 | or | 291 | 244 | 0.839 | — |
| successive | dimension_033 | xor | 464.5 | 421.4 | 0.907 | — |
| successive | dimension_033 | andnot | 197.1 | 181.5 | 0.921 | — |
| successive | uscensus2000 | and | 7.627 | 7.47 | 0.979 | — |
| successive | uscensus2000 | and_count | 7.255 | 1.79 | 0.247 | — |
| successive | uscensus2000 | or | 87.25 | 64.36 | 0.738 | — |
| successive | uscensus2000 | xor | 103.7 | 68.33 | 0.659 | — |
| successive | uscensus2000 | andnot | 42.71 | 35.44 | 0.830 | — |
| successive | weather_sept_85 | and | 6003 | 4778 | 0.796 | — |
| successive | weather_sept_85 | and_count | 3965 | 3865 | 0.975 | — |
| successive | weather_sept_85 | or | 8438 | 7471 | 0.885 | — |
| successive | weather_sept_85 | xor | 8302 | 7898 | 0.951 | — |
| successive | weather_sept_85 | andnot | 5721 | 4386 | 0.767 | — |
| successive | weather_sept_85_srt | and | 991.7 | 950.6 | 0.959 | — |
| successive | weather_sept_85_srt | and_count | 426.5 | 414.6 | 0.972 | — |
| successive | weather_sept_85_srt | or | 3407 | 2777 | 0.815 | — |
| successive | weather_sept_85_srt | xor | 4216 | 3598 | 0.853 | — |
| successive | weather_sept_85_srt | andnot | 2202 | 2020 | 0.917 | — |
| successive | wikileaks-noquotes | and | 145 | 140.1 | 0.966 | — |
| successive | wikileaks-noquotes | and_count | 78.15 | 88.58 | 1.133 | — |
| successive | wikileaks-noquotes | or | 450.6 | 394.2 | 0.875 | — |
| successive | wikileaks-noquotes | xor | 802.6 | 737.2 | 0.918 | — |
| successive | wikileaks-noquotes | andnot | 394.3 | 349.9 | 0.887 | — |
| successive | wikileaks-noquotes_srt | and | 33.06 | 33.43 | 1.011 | — |
| successive | wikileaks-noquotes_srt | and_count | 13.16 | 11.56 | 0.878 | — |
| successive | wikileaks-noquotes_srt | or | 197.7 | 140.5 | 0.711 | — |
| successive | wikileaks-noquotes_srt | xor | 266.6 | 189.2 | 0.710 | — |
| successive | wikileaks-noquotes_srt | andnot | 123.7 | 97.39 | 0.787 | — |

successive: after ÷ before geomean 0.828 over 60 rows

| write | sparse | serialize | 3.355e+06 | 3.664e+06 | 1.092 | — |
| write | dense1 | serialize | 1.46e+05 | 1.43e+05 | 0.979 | — |
| write | runs | serialize | 4.454e+04 | 4.209e+04 | 0.945 | — |
| write | census-income | serialize | 1.888e+05 | 1.934e+05 | 1.024 | — |
| write | census-income_srt | serialize | 5.328e+04 | 5.286e+04 | 0.992 | — |
| write | census1881 | serialize | 1.797e+05 | 1.869e+05 | 1.040 | — |
| write | census1881_srt | serialize | 4.527e+04 | 4.67e+04 | 1.032 | — |
| write | dimension_003 | serialize | 4.389e+05 | 4.527e+05 | 1.032 | — |
| write | dimension_008 | serialize | 1.615e+05 | 1.648e+05 | 1.020 | — |
| write | dimension_033 | serialize | 3.46e+04 | 4.244e+04 | 1.226 | — |
| write | uscensus2000 | serialize | 2.099e+04 | 2.246e+04 | 1.070 | — |
| write | weather_sept_85 | serialize | 7.366e+05 | 7.397e+05 | 1.004 | — |
| write | weather_sept_85_srt | serialize | 1.013e+05 | 9.731e+04 | 0.960 | — |
| write | wikileaks-noquotes | serialize | 6.025e+04 | 5.98e+04 | 0.993 | — |
| write | wikileaks-noquotes_srt | serialize | 3.394e+04 | 3.352e+04 | 0.988 | — |

write: after ÷ before geomean 1.025 over 15 rows

| build | sparse | encode_sorted | 1.19 | 0.8935 | 0.751 | — |
| build | dense1 | encode_sorted | 0.9099 | 0.7843 | 0.862 | — |
| build | runs | encode_sorted | 1.024 | 1.001 | 0.977 | — |
| build | census-income | encode_sorted | 0.9713 | 0.9176 | 0.945 | — |
| build | census-income_srt | encode_sorted | 0.5015 | 0.4947 | 0.986 | — |
| build | census1881 | encode_sorted | 0.5481 | 0.5282 | 0.964 | — |
| build | census1881_srt | encode_sorted | 0.6062 | 0.5782 | 0.954 | — |
| build | dimension_003 | encode_sorted | 0.383 | 0.3705 | 0.967 | — |
| build | dimension_008 | encode_sorted | 0.1672 | 0.1738 | 1.040 | — |
| build | dimension_033 | encode_sorted | 0.618 | 0.5894 | 0.954 | — |
| build | uscensus2000 | encode_sorted | 5.305 | 5.464 | 1.030 | — |
| build | weather_sept_85 | encode_sorted | 1.127 | 1.05 | 0.932 | — |
| build | weather_sept_85_srt | encode_sorted | 0.5051 | 0.408 | 0.808 | — |
| build | wikileaks-noquotes | encode_sorted | 2.578 | 2.619 | 1.016 | — |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5924 | 0.586 | 0.989 | — |

build: after ÷ before geomean 0.942 over 15 rows

All: after ÷ before geomean 0.886 over 100 rows
