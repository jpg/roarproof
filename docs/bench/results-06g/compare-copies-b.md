| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 819.3 | 824.3 | 1.006 | 0.889 |
| dense | synthetic | and_count | 507.6 | 509.8 | 1.004 | 1.121 |
| dense | synthetic | or | 822.1 | 824.8 | 1.003 | 0.969 |
| dense | synthetic | xor | 821.7 | 824.4 | 1.003 | 0.963 |
| dense | synthetic | andnot | 818.3 | 822.8 | 1.005 | 0.961 |
| dense | hot | and | 250.9 | 250 | 0.996 | 0.897 |
| dense | hot | and_count | 187.7 | 187 | 0.996 | 2.831 |
| dense | hot | or | 251.7 | 250.2 | 0.994 | 1.022 |
| dense | hot | xor | 251.3 | 252.3 | 1.004 | 1.051 |
| dense | hot | andnot | 251.3 | 250 | 0.995 | 1.049 |

dense: after ÷ before geomean 1.001 over 10 rows; after ÷ fastest library geomean 1.099 over 10

| successive | census-income | and | 1928 | 1896 | 0.983 | 3.494 |
| successive | census-income | and_count | 1225 | 1238 | 1.010 | 2.905 |
| successive | census-income | or | 2490 | 2416 | 0.970 | 3.681 |
| successive | census-income | xor | 2429 | 2449 | 1.008 | 2.677 |
| successive | census-income | andnot | 1926 | 1898 | 0.986 | 2.685 |
| successive | census-income_srt | and | 944.3 | 952.4 | 1.009 | 2.509 |
| successive | census-income_srt | and_count | 321.7 | 331.6 | 1.031 | 1.096 |
| successive | census-income_srt | or | 1752 | 1744 | 0.996 | 2.367 |
| successive | census-income_srt | xor | 2157 | 2185 | 1.013 | 2.916 |
| successive | census-income_srt | andnot | 1428 | 1414 | 0.991 | 2.619 |
| successive | census1881 | and | 19.92 | 20.43 | 1.025 | 2.066 |
| successive | census1881 | and_count | 8.69 | 9.058 | 1.042 | 4.328 |
| successive | census1881 | or | 378.4 | 200.6 | 0.530 | 0.395 |
| successive | census1881 | xor | 377.7 | 191.4 | 0.507 | 0.392 |
| successive | census1881 | andnot | 201.9 | 125.1 | 0.620 | 0.702 |
| successive | census1881_srt | and | 14.33 | 13.4 | 0.935 | 0.648 |
| successive | census1881_srt | and_count | 11.25 | 10.5 | 0.933 | 2.244 |
| successive | census1881_srt | or | 173.8 | 141.2 | 0.813 | 0.617 |
| successive | census1881_srt | xor | 173.7 | 156.1 | 0.899 | 0.679 |
| successive | census1881_srt | andnot | 91.64 | 71.98 | 0.785 | 0.558 |
| successive | dimension_003 | and | 185.6 | 187.7 | 1.012 | 0.656 |
| successive | dimension_003 | and_count | 140.4 | 129.4 | 0.922 | 0.905 |
| successive | dimension_003 | or | 876.4 | 835.1 | 0.953 | 0.768 |
| successive | dimension_003 | xor | 883.3 | 860.8 | 0.975 | 0.765 |
| successive | dimension_003 | andnot | 579.6 | 550.8 | 0.950 | 0.667 |
| successive | dimension_008 | and | 181.2 | 183.7 | 1.014 | 0.592 |
| successive | dimension_008 | and_count | 78.16 | 75.68 | 0.968 | 0.813 |
| successive | dimension_008 | or | 627.3 | 601.8 | 0.959 | 1.260 |
| successive | dimension_008 | xor | 702.7 | 684.7 | 0.974 | 1.184 |
| successive | dimension_008 | andnot | 423.6 | 418.2 | 0.987 | 1.050 |
| successive | dimension_033 | and | 43.11 | 56.86 | 1.319 | 0.734 |
| successive | dimension_033 | and_count | 31.48 | 39.3 | 1.248 | 0.758 |
| successive | dimension_033 | or | 281.1 | 254.9 | 0.907 | 1.092 |
| successive | dimension_033 | xor | 455.8 | 441.3 | 0.968 | 1.774 |
| successive | dimension_033 | andnot | 190.4 | 176.2 | 0.926 | 0.910 |
| successive | uscensus2000 | and | 7.425 | 7.487 | 1.008 | 0.907 |
| successive | uscensus2000 | and_count | 7.169 | 7.11 | 0.992 | 3.566 |
| successive | uscensus2000 | or | 87.24 | 72.95 | 0.836 | 0.421 |
| successive | uscensus2000 | xor | 90.75 | 73.22 | 0.807 | 0.411 |
| successive | uscensus2000 | andnot | 49.85 | 37.68 | 0.756 | 0.404 |
| successive | weather_sept_85 | and | 4684 | 4773 | 1.019 | 2.524 |
| successive | weather_sept_85 | and_count | 3921 | 3900 | 0.995 | 2.418 |
| successive | weather_sept_85 | or | 8575 | 7945 | 0.927 | 3.299 |
| successive | weather_sept_85 | xor | 8024 | 8139 | 1.014 | 2.463 |
| successive | weather_sept_85 | andnot | 4386 | 4340 | 0.990 | 2.009 |
| successive | weather_sept_85_srt | and | 969.4 | 965.2 | 0.996 | 1.757 |
| successive | weather_sept_85_srt | and_count | 416.8 | 410.5 | 0.985 | 0.924 |
| successive | weather_sept_85_srt | or | 2823 | 2762 | 0.978 | 2.409 |
| successive | weather_sept_85_srt | xor | 3656 | 3658 | 1.000 | 2.919 |
| successive | weather_sept_85_srt | andnot | 2037 | 2013 | 0.988 | 2.158 |
| successive | wikileaks-noquotes | and | 154.3 | 150.9 | 0.978 | 1.053 |
| successive | wikileaks-noquotes | and_count | 80.9 | 77.97 | 0.964 | 0.703 |
| successive | wikileaks-noquotes | or | 463.6 | 407.2 | 0.878 | 1.045 |
| successive | wikileaks-noquotes | xor | 811.3 | 771.8 | 0.951 | 2.154 |
| successive | wikileaks-noquotes | andnot | 399.9 | 362.5 | 0.906 | 1.386 |
| successive | wikileaks-noquotes_srt | and | 35.18 | 32.9 | 0.935 | 0.755 |
| successive | wikileaks-noquotes_srt | and_count | 12.14 | 12.6 | 1.038 | 1.007 |
| successive | wikileaks-noquotes_srt | or | 161.1 | 147.9 | 0.918 | 0.685 |
| successive | wikileaks-noquotes_srt | xor | 233.3 | 215.7 | 0.925 | 1.180 |
| successive | wikileaks-noquotes_srt | andnot | 116.2 | 95.64 | 0.823 | 0.821 |

successive: after ÷ before geomean 0.936 over 60 rows; after ÷ fastest library geomean 1.244 over 60

| write | sparse | serialize | 3.063e+06 | 3.418e+06 | 1.116 | 1.422 |
| write | dense1 | serialize | 1.449e+05 | 1.432e+05 | 0.988 | 1.101 |
| write | runs | serialize | 4.15e+04 | 4.25e+04 | 1.024 | 1.778 |
| write | census-income | serialize | 1.875e+05 | 1.89e+05 | 1.008 | 1.228 |
| write | census-income_srt | serialize | 5.514e+04 | 5.3e+04 | 0.961 | 2.263 |
| write | census1881 | serialize | 1.839e+05 | 1.854e+05 | 1.009 | 1.303 |
| write | census1881_srt | serialize | 4.785e+04 | 4.615e+04 | 0.964 | 1.209 |
| write | dimension_003 | serialize | 4.473e+05 | 4.487e+05 | 1.003 | 0.845 |
| write | dimension_008 | serialize | 1.762e+05 | 1.646e+05 | 0.934 | 0.829 |
| write | dimension_033 | serialize | 4.015e+04 | 3.697e+04 | 0.921 | 1.028 |
| write | uscensus2000 | serialize | 2.208e+04 | 2.022e+04 | 0.916 | 1.119 |
| write | weather_sept_85 | serialize | 7.319e+05 | 7.453e+05 | 1.018 | 1.288 |
| write | weather_sept_85_srt | serialize | 9.852e+04 | 1.012e+05 | 1.027 | 1.829 |
| write | wikileaks-noquotes | serialize | 5.832e+04 | 5.456e+04 | 0.935 | 1.206 |
| write | wikileaks-noquotes_srt | serialize | 3.215e+04 | 2.919e+04 | 0.908 | 0.893 |

write: after ÷ before geomean 0.981 over 15 rows; after ÷ fastest library geomean 1.239 over 15

| build | sparse | encode_sorted | 0.9056 | 0.9159 | 1.011 | 0.161 |
| build | dense1 | encode_sorted | 0.7534 | 0.7641 | 1.014 | 0.252 |
| build | runs | encode_sorted | 0.9923 | 0.9732 | 0.981 | 0.313 |
| build | census-income | encode_sorted | 0.7928 | 0.7628 | 0.962 | 0.249 |
| build | census-income_srt | encode_sorted | 0.49 | 0.487 | 0.994 | 0.152 |
| build | census1881 | encode_sorted | 0.5271 | 0.5261 | 0.998 | 0.143 |
| build | census1881_srt | encode_sorted | 0.5745 | 0.5613 | 0.977 | 0.125 |
| build | dimension_003 | encode_sorted | 0.3742 | 0.3754 | 1.003 | 0.081 |
| build | dimension_008 | encode_sorted | 0.1757 | 0.1705 | 0.970 | 0.043 |
| build | dimension_033 | encode_sorted | 0.5895 | 0.5862 | 0.994 | 0.154 |
| build | uscensus2000 | encode_sorted | 5.129 | 5.367 | 1.046 | 0.194 |
| build | weather_sept_85 | encode_sorted | 1.086 | 1.076 | 0.991 | 0.328 |
| build | weather_sept_85_srt | encode_sorted | 0.4692 | 0.4415 | 0.941 | 0.135 |
| build | wikileaks-noquotes | encode_sorted | 2.545 | 2.521 | 0.991 | 0.347 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5836 | 0.5579 | 0.956 | 0.106 |

build: after ÷ before geomean 0.988 over 15 rows; after ÷ fastest library geomean 0.163 over 15

All: after ÷ before geomean 0.957 over 100 rows; after ÷ fastest library geomean 0.905 over 100
