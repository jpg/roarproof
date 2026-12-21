| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 828.9 | 819.3 | 0.988 | 0.883 |
| dense | synthetic | and_count | 511.5 | 507.6 | 0.992 | 1.116 |
| dense | synthetic | or | 823 | 822.1 | 0.999 | 0.966 |
| dense | synthetic | xor | 832.1 | 821.7 | 0.988 | 0.959 |
| dense | synthetic | andnot | 827.7 | 818.3 | 0.989 | 0.956 |
| dense | hot | and | 259.5 | 250.9 | 0.967 | 0.901 |
| dense | hot | and_count | 193.1 | 187.7 | 0.972 | 2.842 |
| dense | hot | or | 258.9 | 251.7 | 0.972 | 1.029 |
| dense | hot | xor | 259.1 | 251.3 | 0.970 | 1.047 |
| dense | hot | andnot | 256.7 | 251.3 | 0.979 | 1.055 |

dense: after ÷ before geomean 0.982 over 10 rows; after ÷ fastest library geomean 1.098 over 10

| successive | census-income | and | 2894 | 1928 | 0.666 | 3.553 |
| successive | census-income | and_count | 1250 | 1225 | 0.980 | 2.876 |
| successive | census-income | or | 2571 | 2490 | 0.969 | 3.795 |
| successive | census-income | xor | 2659 | 2429 | 0.914 | 2.655 |
| successive | census-income | andnot | 3535 | 1926 | 0.545 | 2.723 |
| successive | census-income_srt | and | 970.7 | 944.3 | 0.973 | 2.487 |
| successive | census-income_srt | and_count | 340 | 321.7 | 0.946 | 1.063 |
| successive | census-income_srt | or | 2310 | 1752 | 0.758 | 2.377 |
| successive | census-income_srt | xor | 2810 | 2157 | 0.768 | 2.879 |
| successive | census-income_srt | andnot | 1706 | 1428 | 0.837 | 2.644 |
| successive | census1881 | and | 20.85 | 19.92 | 0.955 | 2.015 |
| successive | census1881 | and_count | 9.233 | 8.69 | 0.941 | 4.152 |
| successive | census1881 | or | 376 | 378.4 | 1.006 | 0.745 |
| successive | census1881 | xor | 364.4 | 377.7 | 1.037 | 0.774 |
| successive | census1881 | andnot | 200.6 | 201.9 | 1.007 | 1.133 |
| successive | census1881_srt | and | 17.05 | 14.33 | 0.840 | 0.693 |
| successive | census1881_srt | and_count | 10.18 | 11.25 | 1.105 | 2.404 |
| successive | census1881_srt | or | 170.3 | 173.8 | 1.021 | 0.760 |
| successive | census1881_srt | xor | 170.4 | 173.7 | 1.019 | 0.755 |
| successive | census1881_srt | andnot | 93.93 | 91.64 | 0.976 | 0.710 |
| successive | dimension_003 | and | 197.3 | 185.6 | 0.941 | 0.648 |
| successive | dimension_003 | and_count | 121.5 | 140.4 | 1.156 | 0.982 |
| successive | dimension_003 | or | 897.9 | 876.4 | 0.976 | 0.806 |
| successive | dimension_003 | xor | 887.4 | 883.3 | 0.995 | 0.785 |
| successive | dimension_003 | andnot | 589.7 | 579.6 | 0.983 | 0.702 |
| successive | dimension_008 | and | 201 | 181.2 | 0.902 | 0.584 |
| successive | dimension_008 | and_count | 88.02 | 78.16 | 0.888 | 0.840 |
| successive | dimension_008 | or | 644.9 | 627.3 | 0.973 | 1.313 |
| successive | dimension_008 | xor | 739.3 | 702.7 | 0.951 | 1.215 |
| successive | dimension_008 | andnot | 451.6 | 423.6 | 0.938 | 1.064 |
| successive | dimension_033 | and | 53.56 | 43.11 | 0.805 | 0.556 |
| successive | dimension_033 | and_count | 33.96 | 31.48 | 0.927 | 0.607 |
| successive | dimension_033 | or | 291 | 281.1 | 0.966 | 1.204 |
| successive | dimension_033 | xor | 464.5 | 455.8 | 0.981 | 1.832 |
| successive | dimension_033 | andnot | 197.1 | 190.4 | 0.966 | 0.984 |
| successive | uscensus2000 | and | 7.627 | 7.425 | 0.974 | 0.899 |
| successive | uscensus2000 | and_count | 7.255 | 7.169 | 0.988 | 3.595 |
| successive | uscensus2000 | or | 87.25 | 87.24 | 1.000 | 0.504 |
| successive | uscensus2000 | xor | 103.7 | 90.75 | 0.875 | 0.510 |
| successive | uscensus2000 | andnot | 42.71 | 49.85 | 1.167 | 0.534 |
| successive | weather_sept_85 | and | 6003 | 4684 | 0.780 | 2.476 |
| successive | weather_sept_85 | and_count | 3965 | 3921 | 0.989 | 2.431 |
| successive | weather_sept_85 | or | 8438 | 8575 | 1.016 | 3.561 |
| successive | weather_sept_85 | xor | 8302 | 8024 | 0.967 | 2.428 |
| successive | weather_sept_85 | andnot | 5721 | 4386 | 0.767 | 2.031 |
| successive | weather_sept_85_srt | and | 991.7 | 969.4 | 0.978 | 1.765 |
| successive | weather_sept_85_srt | and_count | 426.5 | 416.8 | 0.977 | 0.938 |
| successive | weather_sept_85_srt | or | 3407 | 2823 | 0.829 | 2.462 |
| successive | weather_sept_85_srt | xor | 4216 | 3656 | 0.867 | 2.918 |
| successive | weather_sept_85_srt | andnot | 2202 | 2037 | 0.925 | 2.183 |
| successive | wikileaks-noquotes | and | 145 | 154.3 | 1.064 | 1.077 |
| successive | wikileaks-noquotes | and_count | 78.15 | 80.9 | 1.035 | 0.730 |
| successive | wikileaks-noquotes | or | 450.6 | 463.6 | 1.029 | 1.190 |
| successive | wikileaks-noquotes | xor | 802.6 | 811.3 | 1.011 | 2.265 |
| successive | wikileaks-noquotes | andnot | 394.3 | 399.9 | 1.014 | 1.529 |
| successive | wikileaks-noquotes_srt | and | 33.06 | 35.18 | 1.064 | 0.808 |
| successive | wikileaks-noquotes_srt | and_count | 13.16 | 12.14 | 0.922 | 0.971 |
| successive | wikileaks-noquotes_srt | or | 197.7 | 161.1 | 0.815 | 0.746 |
| successive | wikileaks-noquotes_srt | xor | 266.6 | 233.3 | 0.875 | 1.276 |
| successive | wikileaks-noquotes_srt | andnot | 123.7 | 116.2 | 0.940 | 0.998 |

successive: after ÷ before geomean 0.934 over 60 rows; after ÷ fastest library geomean 1.328 over 60

| write | sparse | serialize | 3.355e+06 | 3.063e+06 | 0.913 | 1.275 |
| write | dense1 | serialize | 1.46e+05 | 1.449e+05 | 0.992 | 1.114 |
| write | runs | serialize | 4.454e+04 | 4.15e+04 | 0.932 | 1.736 |
| write | census-income | serialize | 1.888e+05 | 1.875e+05 | 0.993 | 1.218 |
| write | census-income_srt | serialize | 5.328e+04 | 5.514e+04 | 1.035 | 2.355 |
| write | census1881 | serialize | 1.797e+05 | 1.839e+05 | 1.023 | 1.292 |
| write | census1881_srt | serialize | 4.527e+04 | 4.785e+04 | 1.057 | 1.254 |
| write | dimension_003 | serialize | 4.389e+05 | 4.473e+05 | 1.019 | 0.842 |
| write | dimension_008 | serialize | 1.615e+05 | 1.762e+05 | 1.091 | 0.888 |
| write | dimension_033 | serialize | 3.46e+04 | 4.015e+04 | 1.160 | 1.117 |
| write | uscensus2000 | serialize | 2.099e+04 | 2.208e+04 | 1.052 | 1.222 |
| write | weather_sept_85 | serialize | 7.366e+05 | 7.319e+05 | 0.994 | 1.265 |
| write | weather_sept_85_srt | serialize | 1.013e+05 | 9.852e+04 | 0.972 | 1.780 |
| write | wikileaks-noquotes | serialize | 6.025e+04 | 5.832e+04 | 0.968 | 1.289 |
| write | wikileaks-noquotes_srt | serialize | 3.394e+04 | 3.215e+04 | 0.947 | 0.984 |

write: after ÷ before geomean 1.008 over 15 rows; after ÷ fastest library geomean 1.263 over 15

| build | sparse | encode_sorted | 1.19 | 0.9056 | 0.761 | 0.159 |
| build | dense1 | encode_sorted | 0.9099 | 0.7534 | 0.828 | 0.249 |
| build | runs | encode_sorted | 1.024 | 0.9923 | 0.969 | 0.319 |
| build | census-income | encode_sorted | 0.9713 | 0.7928 | 0.816 | 0.259 |
| build | census-income_srt | encode_sorted | 0.5015 | 0.49 | 0.977 | 0.153 |
| build | census1881 | encode_sorted | 0.5481 | 0.5271 | 0.962 | 0.143 |
| build | census1881_srt | encode_sorted | 0.6062 | 0.5745 | 0.948 | 0.128 |
| build | dimension_003 | encode_sorted | 0.383 | 0.3742 | 0.977 | 0.081 |
| build | dimension_008 | encode_sorted | 0.1672 | 0.1757 | 1.051 | 0.045 |
| build | dimension_033 | encode_sorted | 0.618 | 0.5895 | 0.954 | 0.155 |
| build | uscensus2000 | encode_sorted | 5.305 | 5.129 | 0.967 | 0.185 |
| build | weather_sept_85 | encode_sorted | 1.127 | 1.086 | 0.964 | 0.331 |
| build | weather_sept_85_srt | encode_sorted | 0.5051 | 0.4692 | 0.929 | 0.144 |
| build | wikileaks-noquotes | encode_sorted | 2.578 | 2.545 | 0.987 | 0.350 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5924 | 0.5836 | 0.985 | 0.111 |

build: after ÷ before geomean 0.935 over 15 rows; after ÷ fastest library geomean 0.165 over 15

All: after ÷ before geomean 0.950 over 100 rows; after ÷ fastest library geomean 0.946 over 100
