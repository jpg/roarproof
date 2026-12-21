| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 866.5 | 818.7 | 0.945 | 0.883 |
| dense | synthetic | and_count | 542.5 | 506.5 | 0.934 | 1.114 |
| dense | synthetic | or | 868.5 | 821 | 0.945 | 0.964 |
| dense | synthetic | xor | 869 | 822.2 | 0.946 | 0.960 |
| dense | synthetic | andnot | 866.2 | 819.5 | 0.946 | 0.957 |
| dense | hot | and | 249.7 | 249.8 | 1.000 | 0.896 |
| dense | hot | and_count | 187.3 | 187.1 | 0.999 | 2.833 |
| dense | hot | or | 251 | 249.9 | 0.996 | 1.021 |
| dense | hot | xor | 251.3 | 250.3 | 0.996 | 1.043 |
| dense | hot | andnot | 250.2 | 249.9 | 0.999 | 1.049 |

dense: after ÷ before geomean 0.970 over 10 rows; after ÷ fastest library geomean 1.095 over 10

| successive | census-income | and | 1928 | 1892 | 0.981 | 3.486 |
| successive | census-income | and_count | 1239 | 1219 | 0.984 | 2.861 |
| successive | census-income | or | 2515 | 2377 | 0.945 | 3.621 |
| successive | census-income | xor | 2422 | 2450 | 1.011 | 2.677 |
| successive | census-income | andnot | 1918 | 1887 | 0.984 | 2.668 |
| successive | census-income_srt | and | 958.7 | 958 | 0.999 | 2.523 |
| successive | census-income_srt | and_count | 319.1 | 345.5 | 1.083 | 1.142 |
| successive | census-income_srt | or | 1760 | 1728 | 0.982 | 2.346 |
| successive | census-income_srt | xor | 2131 | 2169 | 1.018 | 2.894 |
| successive | census-income_srt | andnot | 1416 | 1400 | 0.989 | 2.593 |
| successive | census1881 | and | 20.11 | 18.31 | 0.910 | 1.853 |
| successive | census1881 | and_count | 9.767 | 9.032 | 0.925 | 4.315 |
| successive | census1881 | or | 383.5 | 196.1 | 0.511 | 0.386 |
| successive | census1881 | xor | 383.4 | 191 | 0.498 | 0.391 |
| successive | census1881 | andnot | 204.9 | 131.6 | 0.642 | 0.739 |
| successive | census1881_srt | and | 13.46 | 13.42 | 0.997 | 0.649 |
| successive | census1881_srt | and_count | 10.09 | 10.62 | 1.053 | 2.271 |
| successive | census1881_srt | or | 168.7 | 145.8 | 0.864 | 0.637 |
| successive | census1881_srt | xor | 181.7 | 150.9 | 0.830 | 0.656 |
| successive | census1881_srt | andnot | 86.14 | 72.34 | 0.840 | 0.561 |
| successive | dimension_003 | and | 193.7 | 191.7 | 0.990 | 0.670 |
| successive | dimension_003 | and_count | 135.8 | 130.1 | 0.958 | 0.910 |
| successive | dimension_003 | or | 886.3 | 831.6 | 0.938 | 0.765 |
| successive | dimension_003 | xor | 883.6 | 853.7 | 0.966 | 0.759 |
| successive | dimension_003 | andnot | 584.3 | 558.9 | 0.957 | 0.676 |
| successive | dimension_008 | and | 181.5 | 182.4 | 1.005 | 0.588 |
| successive | dimension_008 | and_count | 80.78 | 84.38 | 1.045 | 0.907 |
| successive | dimension_008 | or | 614.9 | 607.4 | 0.988 | 1.272 |
| successive | dimension_008 | xor | 699.4 | 705.3 | 1.008 | 1.219 |
| successive | dimension_008 | andnot | 426.9 | 417.5 | 0.978 | 1.048 |
| successive | dimension_033 | and | 49.31 | 54.49 | 1.105 | 0.703 |
| successive | dimension_033 | and_count | 31.58 | 36.79 | 1.165 | 0.709 |
| successive | dimension_033 | or | 263.7 | 256.2 | 0.971 | 1.097 |
| successive | dimension_033 | xor | 443.6 | 432.5 | 0.975 | 1.739 |
| successive | dimension_033 | andnot | 188.3 | 177.7 | 0.943 | 0.918 |
| successive | uscensus2000 | and | 7.416 | 7.418 | 1.000 | 0.898 |
| successive | uscensus2000 | and_count | 7.111 | 7.095 | 0.998 | 3.558 |
| successive | uscensus2000 | or | 87.21 | 74.89 | 0.859 | 0.433 |
| successive | uscensus2000 | xor | 86.61 | 73.01 | 0.843 | 0.410 |
| successive | uscensus2000 | andnot | 45.5 | 35.9 | 0.789 | 0.385 |
| successive | weather_sept_85 | and | 4672 | 4724 | 1.011 | 2.498 |
| successive | weather_sept_85 | and_count | 3913 | 3922 | 1.002 | 2.431 |
| successive | weather_sept_85 | or | 8556 | 8034 | 0.939 | 3.336 |
| successive | weather_sept_85 | xor | 8038 | 8050 | 1.001 | 2.436 |
| successive | weather_sept_85 | andnot | 4387 | 4360 | 0.994 | 2.018 |
| successive | weather_sept_85_srt | and | 976.1 | 930.8 | 0.954 | 1.694 |
| successive | weather_sept_85_srt | and_count | 418.1 | 411.6 | 0.985 | 0.926 |
| successive | weather_sept_85_srt | or | 2846 | 2788 | 0.980 | 2.431 |
| successive | weather_sept_85_srt | xor | 3654 | 3646 | 0.998 | 2.910 |
| successive | weather_sept_85_srt | andnot | 2028 | 2014 | 0.993 | 2.158 |
| successive | wikileaks-noquotes | and | 141.2 | 143.5 | 1.017 | 1.001 |
| successive | wikileaks-noquotes | and_count | 79.62 | 82.92 | 1.041 | 0.748 |
| successive | wikileaks-noquotes | or | 468.7 | 400.8 | 0.855 | 1.028 |
| successive | wikileaks-noquotes | xor | 815.5 | 761.2 | 0.933 | 2.125 |
| successive | wikileaks-noquotes | andnot | 397.8 | 361 | 0.908 | 1.380 |
| successive | wikileaks-noquotes_srt | and | 32.19 | 36.65 | 1.139 | 0.842 |
| successive | wikileaks-noquotes_srt | and_count | 13.11 | 14.92 | 1.138 | 1.193 |
| successive | wikileaks-noquotes_srt | or | 168.3 | 155.6 | 0.924 | 0.720 |
| successive | wikileaks-noquotes_srt | xor | 232.1 | 198.1 | 0.853 | 1.083 |
| successive | wikileaks-noquotes_srt | andnot | 116.9 | 107.6 | 0.921 | 0.924 |

successive: after ÷ before geomean 0.943 over 60 rows; after ÷ fastest library geomean 1.249 over 60

| write | sparse | serialize | 2.853e+06 | 2.874e+06 | 1.007 | 1.196 |
| write | dense1 | serialize | 1.541e+05 | 1.427e+05 | 0.926 | 1.097 |
| write | runs | serialize | 4.379e+04 | 4.213e+04 | 0.962 | 1.762 |
| write | census-income | serialize | 1.937e+05 | 1.856e+05 | 0.958 | 1.205 |
| write | census-income_srt | serialize | 5.269e+04 | 5.158e+04 | 0.979 | 2.202 |
| write | census1881 | serialize | 1.955e+05 | 1.925e+05 | 0.985 | 1.352 |
| write | census1881_srt | serialize | 4.564e+04 | 4.673e+04 | 1.024 | 1.225 |
| write | dimension_003 | serialize | 4.541e+05 | 4.568e+05 | 1.006 | 0.860 |
| write | dimension_008 | serialize | 1.659e+05 | 1.632e+05 | 0.984 | 0.822 |
| write | dimension_033 | serialize | 3.925e+04 | 3.9e+04 | 0.994 | 1.085 |
| write | uscensus2000 | serialize | 2.391e+04 | 2.188e+04 | 0.915 | 1.211 |
| write | weather_sept_85 | serialize | 7.71e+05 | 7.437e+05 | 0.965 | 1.285 |
| write | weather_sept_85_srt | serialize | 9.648e+04 | 9.712e+04 | 1.007 | 1.755 |
| write | wikileaks-noquotes | serialize | 5.953e+04 | 5.763e+04 | 0.968 | 1.274 |
| write | wikileaks-noquotes_srt | serialize | 3.45e+04 | 3.064e+04 | 0.888 | 0.937 |

write: after ÷ before geomean 0.970 over 15 rows; after ÷ fastest library geomean 1.241 over 15

| build | sparse | encode_sorted | 0.9736 | 0.8849 | 0.909 | 0.156 |
| build | dense1 | encode_sorted | 0.7835 | 0.7643 | 0.976 | 0.252 |
| build | runs | encode_sorted | 1.005 | 0.9798 | 0.975 | 0.315 |
| build | census-income | encode_sorted | 0.7679 | 0.8165 | 1.063 | 0.267 |
| build | census-income_srt | encode_sorted | 0.4887 | 0.4855 | 0.993 | 0.151 |
| build | census1881 | encode_sorted | 0.5486 | 0.5343 | 0.974 | 0.145 |
| build | census1881_srt | encode_sorted | 0.5821 | 0.5667 | 0.973 | 0.126 |
| build | dimension_003 | encode_sorted | 0.3794 | 0.3786 | 0.998 | 0.082 |
| build | dimension_008 | encode_sorted | 0.1778 | 0.1729 | 0.972 | 0.044 |
| build | dimension_033 | encode_sorted | 0.605 | 0.5856 | 0.968 | 0.154 |
| build | uscensus2000 | encode_sorted | 5.324 | 5.292 | 0.994 | 0.191 |
| build | weather_sept_85 | encode_sorted | 0.9997 | 1.055 | 1.055 | 0.322 |
| build | weather_sept_85_srt | encode_sorted | 0.4899 | 0.4344 | 0.887 | 0.133 |
| build | wikileaks-noquotes | encode_sorted | 2.595 | 2.498 | 0.963 | 0.343 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5612 | 0.5626 | 1.003 | 0.107 |

build: after ÷ before geomean 0.979 over 15 rows; after ÷ fastest library geomean 0.163 over 15

All: after ÷ before geomean 0.955 over 100 rows; after ÷ fastest library geomean 0.907 over 100
