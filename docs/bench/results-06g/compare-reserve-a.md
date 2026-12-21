| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 818.7 | 869 | 1.061 | 0.937 |
| dense | synthetic | and_count | 506.5 | 543.9 | 1.074 | 1.196 |
| dense | synthetic | or | 821 | 864.2 | 1.053 | 1.015 |
| dense | synthetic | xor | 822.2 | 864.5 | 1.052 | 1.009 |
| dense | synthetic | andnot | 819.5 | 865.9 | 1.057 | 1.012 |
| dense | hot | and | 249.8 | 251.6 | 1.007 | 0.903 |
| dense | hot | and_count | 187.1 | 187.9 | 1.004 | 2.846 |
| dense | hot | or | 249.9 | 251.8 | 1.008 | 1.029 |
| dense | hot | xor | 250.3 | 249.1 | 0.995 | 1.038 |
| dense | hot | andnot | 249.9 | 253.8 | 1.016 | 1.065 |

dense: after ÷ before geomean 1.032 over 10 rows; after ÷ fastest library geomean 1.130 over 10

| successive | census-income | and | 1892 | 1924 | 1.017 | 3.546 |
| successive | census-income | and_count | 1219 | 1257 | 1.032 | 2.952 |
| successive | census-income | or | 2377 | 2335 | 0.982 | 3.558 |
| successive | census-income | xor | 2450 | 2471 | 1.009 | 2.701 |
| successive | census-income | andnot | 1887 | 1918 | 1.017 | 2.713 |
| successive | census-income_srt | and | 958 | 961.8 | 1.004 | 2.534 |
| successive | census-income_srt | and_count | 345.5 | 328.5 | 0.951 | 1.086 |
| successive | census-income_srt | or | 1728 | 1761 | 1.019 | 2.390 |
| successive | census-income_srt | xor | 2169 | 2194 | 1.012 | 2.928 |
| successive | census-income_srt | andnot | 1400 | 1443 | 1.031 | 2.672 |
| successive | census1881 | and | 18.31 | 22.42 | 1.224 | 2.268 |
| successive | census1881 | and_count | 9.032 | 10.02 | 1.109 | 4.786 |
| successive | census1881 | or | 196.1 | 195.7 | 0.998 | 0.385 |
| successive | census1881 | xor | 191 | 187.7 | 0.983 | 0.385 |
| successive | census1881 | andnot | 131.6 | 129.3 | 0.982 | 0.726 |
| successive | census1881_srt | and | 13.42 | 16.58 | 1.236 | 0.802 |
| successive | census1881_srt | and_count | 10.62 | 10.08 | 0.949 | 2.154 |
| successive | census1881_srt | or | 145.8 | 129.7 | 0.889 | 0.567 |
| successive | census1881_srt | xor | 150.9 | 131.4 | 0.870 | 0.571 |
| successive | census1881_srt | andnot | 72.34 | 69.03 | 0.954 | 0.535 |
| successive | dimension_003 | and | 191.7 | 270.9 | 1.413 | 0.946 |
| successive | dimension_003 | and_count | 130.1 | 125.6 | 0.965 | 0.878 |
| successive | dimension_003 | or | 831.6 | 832.1 | 1.001 | 0.765 |
| successive | dimension_003 | xor | 853.7 | 883.6 | 1.035 | 0.785 |
| successive | dimension_003 | andnot | 558.9 | 572.4 | 1.024 | 0.693 |
| successive | dimension_008 | and | 182.4 | 198.1 | 1.086 | 0.638 |
| successive | dimension_008 | and_count | 84.38 | 82.6 | 0.979 | 0.887 |
| successive | dimension_008 | or | 607.4 | 613.4 | 1.010 | 1.284 |
| successive | dimension_008 | xor | 705.3 | 682.5 | 0.968 | 1.180 |
| successive | dimension_008 | andnot | 417.5 | 422.4 | 1.012 | 1.061 |
| successive | dimension_033 | and | 54.49 | 50.47 | 0.926 | 0.651 |
| successive | dimension_033 | and_count | 36.79 | 32.27 | 0.877 | 0.622 |
| successive | dimension_033 | or | 256.2 | 243.6 | 0.951 | 1.043 |
| successive | dimension_033 | xor | 432.5 | 430.2 | 0.995 | 1.729 |
| successive | dimension_033 | andnot | 177.7 | 166 | 0.934 | 0.858 |
| successive | uscensus2000 | and | 7.418 | 9.087 | 1.225 | 1.100 |
| successive | uscensus2000 | and_count | 7.095 | 7.281 | 1.026 | 3.651 |
| successive | uscensus2000 | or | 74.89 | 65.77 | 0.878 | 0.380 |
| successive | uscensus2000 | xor | 73.01 | 66.5 | 0.911 | 0.374 |
| successive | uscensus2000 | andnot | 35.9 | 35.75 | 0.996 | 0.383 |
| successive | weather_sept_85 | and | 4724 | 4766 | 1.009 | 2.520 |
| successive | weather_sept_85 | and_count | 3922 | 3908 | 0.996 | 2.422 |
| successive | weather_sept_85 | or | 8034 | 7545 | 0.939 | 3.133 |
| successive | weather_sept_85 | xor | 8050 | 8097 | 1.006 | 2.450 |
| successive | weather_sept_85 | andnot | 4360 | 4355 | 0.999 | 2.016 |
| successive | weather_sept_85_srt | and | 930.8 | 942.7 | 1.013 | 1.716 |
| successive | weather_sept_85_srt | and_count | 411.6 | 420.8 | 1.022 | 0.947 |
| successive | weather_sept_85_srt | or | 2788 | 2809 | 1.008 | 2.449 |
| successive | weather_sept_85_srt | xor | 3646 | 3627 | 0.995 | 2.895 |
| successive | weather_sept_85_srt | andnot | 2014 | 2015 | 1.001 | 2.159 |
| successive | wikileaks-noquotes | and | 143.5 | 148.1 | 1.032 | 1.033 |
| successive | wikileaks-noquotes | and_count | 82.92 | 77.47 | 0.934 | 0.699 |
| successive | wikileaks-noquotes | or | 400.8 | 386.3 | 0.964 | 0.991 |
| successive | wikileaks-noquotes | xor | 761.2 | 761.3 | 1.000 | 2.125 |
| successive | wikileaks-noquotes | andnot | 361 | 349.2 | 0.967 | 1.335 |
| successive | wikileaks-noquotes_srt | and | 36.65 | 36.1 | 0.985 | 0.829 |
| successive | wikileaks-noquotes_srt | and_count | 14.92 | 12.02 | 0.806 | 0.961 |
| successive | wikileaks-noquotes_srt | or | 155.6 | 133.7 | 0.859 | 0.619 |
| successive | wikileaks-noquotes_srt | xor | 198.1 | 202 | 1.020 | 1.105 |
| successive | wikileaks-noquotes_srt | andnot | 107.6 | 98.62 | 0.916 | 0.847 |

successive: after ÷ before geomean 0.995 over 60 rows; after ÷ fastest library geomean 1.243 over 60

| write | sparse | serialize | 2.874e+06 | 2.87e+06 | 0.999 | 1.195 |
| write | dense1 | serialize | 1.427e+05 | 1.508e+05 | 1.056 | 1.159 |
| write | runs | serialize | 4.213e+04 | 4.285e+04 | 1.017 | 1.793 |
| write | census-income | serialize | 1.856e+05 | 1.893e+05 | 1.020 | 1.230 |
| write | census-income_srt | serialize | 5.158e+04 | 5.506e+04 | 1.067 | 2.351 |
| write | census1881 | serialize | 1.925e+05 | 1.938e+05 | 1.007 | 1.361 |
| write | census1881_srt | serialize | 4.673e+04 | 4.921e+04 | 1.053 | 1.290 |
| write | dimension_003 | serialize | 4.568e+05 | 4.488e+05 | 0.982 | 0.845 |
| write | dimension_008 | serialize | 1.632e+05 | 1.634e+05 | 1.001 | 0.823 |
| write | dimension_033 | serialize | 3.9e+04 | 3.688e+04 | 0.946 | 1.026 |
| write | uscensus2000 | serialize | 2.188e+04 | 2.236e+04 | 1.022 | 1.237 |
| write | weather_sept_85 | serialize | 7.437e+05 | 7.825e+05 | 1.052 | 1.352 |
| write | weather_sept_85_srt | serialize | 9.712e+04 | 9.865e+04 | 1.016 | 1.782 |
| write | wikileaks-noquotes | serialize | 5.763e+04 | 5.538e+04 | 0.961 | 1.224 |
| write | wikileaks-noquotes_srt | serialize | 3.064e+04 | 3.118e+04 | 1.018 | 0.954 |

write: after ÷ before geomean 1.014 over 15 rows; after ÷ fastest library geomean 1.258 over 15

| build | sparse | encode_sorted | 0.8849 | 0.9462 | 1.069 | 0.166 |
| build | dense1 | encode_sorted | 0.7643 | 0.7719 | 1.010 | 0.255 |
| build | runs | encode_sorted | 0.9798 | 0.9883 | 1.009 | 0.317 |
| build | census-income | encode_sorted | 0.8165 | 0.8533 | 1.045 | 0.279 |
| build | census-income_srt | encode_sorted | 0.4855 | 0.4936 | 1.017 | 0.154 |
| build | census1881 | encode_sorted | 0.5343 | 0.5504 | 1.030 | 0.149 |
| build | census1881_srt | encode_sorted | 0.5667 | 0.5525 | 0.975 | 0.123 |
| build | dimension_003 | encode_sorted | 0.3786 | 0.3693 | 0.975 | 0.080 |
| build | dimension_008 | encode_sorted | 0.1729 | 0.1742 | 1.008 | 0.044 |
| build | dimension_033 | encode_sorted | 0.5856 | 0.6006 | 1.026 | 0.158 |
| build | uscensus2000 | encode_sorted | 5.292 | 5.15 | 0.973 | 0.186 |
| build | weather_sept_85 | encode_sorted | 1.055 | 1.08 | 1.024 | 0.330 |
| build | weather_sept_85_srt | encode_sorted | 0.4344 | 0.486 | 1.119 | 0.149 |
| build | wikileaks-noquotes | encode_sorted | 2.498 | 2.625 | 1.051 | 0.361 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5626 | 0.5804 | 1.032 | 0.110 |

build: after ÷ before geomean 1.023 over 15 rows; after ÷ fastest library geomean 0.167 over 15

All: after ÷ before geomean 1.006 over 100 rows; after ÷ fastest library geomean 0.913 over 100
