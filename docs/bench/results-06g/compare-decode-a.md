| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 878.9 | 866.5 | 0.986 | 0.934 |
| dense | synthetic | and_count | 543.2 | 542.5 | 0.999 | 1.193 |
| dense | synthetic | or | 870 | 868.5 | 0.998 | 1.020 |
| dense | synthetic | xor | 877.5 | 869 | 0.990 | 1.015 |
| dense | synthetic | andnot | 875.1 | 866.2 | 0.990 | 1.012 |
| dense | hot | and | 259.6 | 249.7 | 0.962 | 0.896 |
| dense | hot | and_count | 191.8 | 187.3 | 0.977 | 2.836 |
| dense | hot | or | 258.1 | 251 | 0.973 | 1.026 |
| dense | hot | xor | 259.4 | 251.3 | 0.969 | 1.047 |
| dense | hot | andnot | 257.4 | 250.2 | 0.972 | 1.050 |

dense: after ÷ before geomean 0.981 over 10 rows; after ÷ fastest library geomean 1.128 over 10

| successive | census-income | and | 2943 | 1928 | 0.655 | 3.553 |
| successive | census-income | and_count | 1268 | 1239 | 0.977 | 2.908 |
| successive | census-income | or | 2573 | 2515 | 0.978 | 3.832 |
| successive | census-income | xor | 2683 | 2422 | 0.903 | 2.647 |
| successive | census-income | andnot | 3554 | 1918 | 0.540 | 2.712 |
| successive | census-income_srt | and | 981 | 958.7 | 0.977 | 2.525 |
| successive | census-income_srt | and_count | 343.5 | 319.1 | 0.929 | 1.055 |
| successive | census-income_srt | or | 2307 | 1760 | 0.763 | 2.389 |
| successive | census-income_srt | xor | 2725 | 2131 | 0.782 | 2.844 |
| successive | census-income_srt | andnot | 1723 | 1416 | 0.822 | 2.623 |
| successive | census1881 | and | 21.98 | 20.11 | 0.915 | 2.035 |
| successive | census1881 | and_count | 9.026 | 9.767 | 1.082 | 4.667 |
| successive | census1881 | or | 373.4 | 383.5 | 1.027 | 0.755 |
| successive | census1881 | xor | 364.3 | 383.4 | 1.052 | 0.786 |
| successive | census1881 | andnot | 208.8 | 204.9 | 0.982 | 1.150 |
| successive | census1881_srt | and | 13.85 | 13.46 | 0.972 | 0.651 |
| successive | census1881_srt | and_count | 10.21 | 10.09 | 0.989 | 2.157 |
| successive | census1881_srt | or | 172.6 | 168.7 | 0.978 | 0.737 |
| successive | census1881_srt | xor | 182.1 | 181.7 | 0.998 | 0.790 |
| successive | census1881_srt | andnot | 92.28 | 86.14 | 0.934 | 0.668 |
| successive | dimension_003 | and | 203.5 | 193.7 | 0.952 | 0.677 |
| successive | dimension_003 | and_count | 127.8 | 135.8 | 1.063 | 0.950 |
| successive | dimension_003 | or | 894.4 | 886.3 | 0.991 | 0.815 |
| successive | dimension_003 | xor | 899.6 | 883.6 | 0.982 | 0.785 |
| successive | dimension_003 | andnot | 598.4 | 584.3 | 0.976 | 0.707 |
| successive | dimension_008 | and | 188.5 | 181.5 | 0.963 | 0.585 |
| successive | dimension_008 | and_count | 70.95 | 80.78 | 1.138 | 0.868 |
| successive | dimension_008 | or | 658.5 | 614.9 | 0.934 | 1.288 |
| successive | dimension_008 | xor | 724.6 | 699.4 | 0.965 | 1.209 |
| successive | dimension_008 | andnot | 454 | 426.9 | 0.940 | 1.072 |
| successive | dimension_033 | and | 51.03 | 49.31 | 0.966 | 0.636 |
| successive | dimension_033 | and_count | 41.97 | 31.58 | 0.752 | 0.609 |
| successive | dimension_033 | or | 299.7 | 263.7 | 0.880 | 1.130 |
| successive | dimension_033 | xor | 463.1 | 443.6 | 0.958 | 1.783 |
| successive | dimension_033 | andnot | 194.9 | 188.3 | 0.966 | 0.973 |
| successive | uscensus2000 | and | 7.77 | 7.416 | 0.954 | 0.898 |
| successive | uscensus2000 | and_count | 7.583 | 7.111 | 0.938 | 3.566 |
| successive | uscensus2000 | or | 86.83 | 87.21 | 1.004 | 0.504 |
| successive | uscensus2000 | xor | 93.52 | 86.61 | 0.926 | 0.487 |
| successive | uscensus2000 | andnot | 47.27 | 45.5 | 0.963 | 0.487 |
| successive | weather_sept_85 | and | 5992 | 4672 | 0.780 | 2.470 |
| successive | weather_sept_85 | and_count | 4082 | 3913 | 0.958 | 2.425 |
| successive | weather_sept_85 | or | 8517 | 8556 | 1.005 | 3.553 |
| successive | weather_sept_85 | xor | 8275 | 8038 | 0.971 | 2.432 |
| successive | weather_sept_85 | andnot | 5721 | 4387 | 0.767 | 2.031 |
| successive | weather_sept_85_srt | and | 973.6 | 976.1 | 1.003 | 1.777 |
| successive | weather_sept_85_srt | and_count | 439.1 | 418.1 | 0.952 | 0.941 |
| successive | weather_sept_85_srt | or | 3468 | 2846 | 0.821 | 2.481 |
| successive | weather_sept_85_srt | xor | 4338 | 3654 | 0.842 | 2.916 |
| successive | weather_sept_85_srt | andnot | 2248 | 2028 | 0.902 | 2.173 |
| successive | wikileaks-noquotes | and | 150.2 | 141.2 | 0.940 | 0.985 |
| successive | wikileaks-noquotes | and_count | 86.89 | 79.62 | 0.916 | 0.718 |
| successive | wikileaks-noquotes | or | 464.5 | 468.7 | 1.009 | 1.203 |
| successive | wikileaks-noquotes | xor | 842.4 | 815.5 | 0.968 | 2.276 |
| successive | wikileaks-noquotes | andnot | 396.2 | 397.8 | 1.004 | 1.521 |
| successive | wikileaks-noquotes_srt | and | 38.84 | 32.19 | 0.829 | 0.739 |
| successive | wikileaks-noquotes_srt | and_count | 19.31 | 13.11 | 0.679 | 1.048 |
| successive | wikileaks-noquotes_srt | or | 203.1 | 168.3 | 0.829 | 0.779 |
| successive | wikileaks-noquotes_srt | xor | 280.7 | 232.1 | 0.827 | 1.270 |
| successive | wikileaks-noquotes_srt | andnot | 121 | 116.9 | 0.967 | 1.004 |

successive: after ÷ before geomean 0.917 over 60 rows; after ÷ fastest library geomean 1.325 over 60

| write | sparse | serialize | 4.486e+06 | 2.853e+06 | 0.636 | 1.187 |
| write | dense1 | serialize | 1.515e+05 | 1.541e+05 | 1.017 | 1.185 |
| write | runs | serialize | 4.455e+04 | 4.379e+04 | 0.983 | 1.832 |
| write | census-income | serialize | 2.02e+05 | 1.937e+05 | 0.959 | 1.258 |
| write | census-income_srt | serialize | 5.389e+04 | 5.269e+04 | 0.978 | 2.250 |
| write | census1881 | serialize | 1.956e+05 | 1.955e+05 | 0.999 | 1.373 |
| write | census1881_srt | serialize | 4.713e+04 | 4.564e+04 | 0.968 | 1.196 |
| write | dimension_003 | serialize | 4.482e+05 | 4.541e+05 | 1.013 | 0.855 |
| write | dimension_008 | serialize | 1.838e+05 | 1.659e+05 | 0.903 | 0.836 |
| write | dimension_033 | serialize | 4.178e+04 | 3.925e+04 | 0.939 | 1.092 |
| write | uscensus2000 | serialize | 2.364e+04 | 2.391e+04 | 1.011 | 1.323 |
| write | weather_sept_85 | serialize | 7.943e+05 | 7.71e+05 | 0.971 | 1.332 |
| write | weather_sept_85_srt | serialize | 1.009e+05 | 9.648e+04 | 0.957 | 1.743 |
| write | wikileaks-noquotes | serialize | 5.974e+04 | 5.953e+04 | 0.997 | 1.315 |
| write | wikileaks-noquotes_srt | serialize | 3.4e+04 | 3.45e+04 | 1.015 | 1.056 |

write: after ÷ before geomean 0.951 over 15 rows; after ÷ fastest library geomean 1.279 over 15

| build | sparse | encode_sorted | 1.133 | 0.9736 | 0.860 | 0.171 |
| build | dense1 | encode_sorted | 0.9029 | 0.7835 | 0.868 | 0.259 |
| build | runs | encode_sorted | 1.044 | 1.005 | 0.962 | 0.323 |
| build | census-income | encode_sorted | 0.9453 | 0.7679 | 0.812 | 0.251 |
| build | census-income_srt | encode_sorted | 0.5657 | 0.4887 | 0.864 | 0.152 |
| build | census1881 | encode_sorted | 0.5974 | 0.5486 | 0.918 | 0.149 |
| build | census1881_srt | encode_sorted | 0.584 | 0.5821 | 0.997 | 0.130 |
| build | dimension_003 | encode_sorted | 0.395 | 0.3794 | 0.961 | 0.082 |
| build | dimension_008 | encode_sorted | 0.1673 | 0.1778 | 1.063 | 0.045 |
| build | dimension_033 | encode_sorted | 0.6151 | 0.605 | 0.984 | 0.159 |
| build | uscensus2000 | encode_sorted | 5.126 | 5.324 | 1.039 | 0.192 |
| build | weather_sept_85 | encode_sorted | 1.171 | 0.9997 | 0.854 | 0.305 |
| build | weather_sept_85_srt | encode_sorted | 0.506 | 0.4899 | 0.968 | 0.150 |
| build | wikileaks-noquotes | encode_sorted | 2.673 | 2.595 | 0.971 | 0.357 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5912 | 0.5612 | 0.949 | 0.107 |

build: after ÷ before geomean 0.935 over 15 rows; after ÷ fastest library geomean 0.166 over 15

All: after ÷ before geomean 0.931 over 100 rows; after ÷ fastest library geomean 0.950 over 100
