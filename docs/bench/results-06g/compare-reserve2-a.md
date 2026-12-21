| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| successive | census-income | and | 1892 | 1919 | 1.015 | — |
| successive | census-income | and_count | 1219 | 1241 | 1.018 | — |
| successive | census-income | or | 2377 | 2301 | 0.968 | — |
| successive | census-income | xor | 2450 | 2455 | 1.002 | — |
| successive | census-income | andnot | 1887 | 1943 | 1.030 | — |
| successive | census-income_srt | and | 958 | 937.2 | 0.978 | — |
| successive | census-income_srt | and_count | 345.5 | 336.2 | 0.973 | — |
| successive | census-income_srt | or | 1728 | 1761 | 1.019 | — |
| successive | census-income_srt | xor | 2169 | 2189 | 1.009 | — |
| successive | census-income_srt | andnot | 1400 | 1438 | 1.027 | — |
| successive | census1881 | and | 18.31 | 19.37 | 1.058 | — |
| successive | census1881 | and_count | 9.032 | 8.935 | 0.989 | — |
| successive | census1881 | or | 196.1 | 193.7 | 0.988 | — |
| successive | census1881 | xor | 191 | 192.1 | 1.006 | — |
| successive | census1881 | andnot | 131.6 | 133.1 | 1.011 | — |
| successive | census1881_srt | and | 13.42 | 13.01 | 0.970 | — |
| successive | census1881_srt | and_count | 10.62 | 9.853 | 0.927 | — |
| successive | census1881_srt | or | 145.8 | 129.7 | 0.890 | — |
| successive | census1881_srt | xor | 150.9 | 132 | 0.875 | — |
| successive | census1881_srt | andnot | 72.34 | 75.12 | 1.039 | — |
| successive | dimension_003 | and | 191.7 | 202.7 | 1.057 | — |
| successive | dimension_003 | and_count | 130.1 | 124.1 | 0.954 | — |
| successive | dimension_003 | or | 831.6 | 849.8 | 1.022 | — |
| successive | dimension_003 | xor | 853.7 | 846.5 | 0.992 | — |
| successive | dimension_003 | andnot | 558.9 | 564.2 | 1.009 | — |
| successive | dimension_008 | and | 182.4 | 175.9 | 0.964 | — |
| successive | dimension_008 | and_count | 84.38 | 78.75 | 0.933 | — |
| successive | dimension_008 | or | 607.4 | 600.7 | 0.989 | — |
| successive | dimension_008 | xor | 705.3 | 667.7 | 0.947 | — |
| successive | dimension_008 | andnot | 417.5 | 425.3 | 1.019 | — |
| successive | dimension_033 | and | 54.49 | 49.24 | 0.904 | — |
| successive | dimension_033 | and_count | 36.79 | 29.8 | 0.810 | — |
| successive | dimension_033 | or | 256.2 | 244.5 | 0.954 | — |
| successive | dimension_033 | xor | 432.5 | 431.1 | 0.997 | — |
| successive | dimension_033 | andnot | 177.7 | 176.6 | 0.994 | — |
| successive | uscensus2000 | and | 7.418 | 7.94 | 1.070 | — |
| successive | uscensus2000 | and_count | 7.095 | 7.459 | 1.051 | — |
| successive | uscensus2000 | or | 74.89 | 68.19 | 0.910 | — |
| successive | uscensus2000 | xor | 73.01 | 65.65 | 0.899 | — |
| successive | uscensus2000 | andnot | 35.9 | 33.87 | 0.944 | — |
| successive | weather_sept_85 | and | 4724 | 4785 | 1.013 | — |
| successive | weather_sept_85 | and_count | 3922 | 4010 | 1.022 | — |
| successive | weather_sept_85 | or | 8034 | 7553 | 0.940 | — |
| successive | weather_sept_85 | xor | 8050 | 7973 | 0.991 | — |
| successive | weather_sept_85 | andnot | 4360 | 4401 | 1.009 | — |
| successive | weather_sept_85_srt | and | 930.8 | 948.3 | 1.019 | — |
| successive | weather_sept_85_srt | and_count | 411.6 | 419.8 | 1.020 | — |
| successive | weather_sept_85_srt | or | 2788 | 2791 | 1.001 | — |
| successive | weather_sept_85_srt | xor | 3646 | 3632 | 0.996 | — |
| successive | weather_sept_85_srt | andnot | 2014 | 2025 | 1.006 | — |
| successive | wikileaks-noquotes | and | 143.5 | 145.7 | 1.015 | — |
| successive | wikileaks-noquotes | and_count | 82.92 | 74.8 | 0.902 | — |
| successive | wikileaks-noquotes | or | 400.8 | 389 | 0.971 | — |
| successive | wikileaks-noquotes | xor | 761.2 | 736 | 0.967 | — |
| successive | wikileaks-noquotes | andnot | 361 | 361 | 1.000 | — |
| successive | wikileaks-noquotes_srt | and | 36.65 | 33.05 | 0.902 | — |
| successive | wikileaks-noquotes_srt | and_count | 14.92 | 14.34 | 0.961 | — |
| successive | wikileaks-noquotes_srt | or | 155.6 | 133.3 | 0.857 | — |
| successive | wikileaks-noquotes_srt | xor | 198.1 | 185.6 | 0.937 | — |
| successive | wikileaks-noquotes_srt | andnot | 107.6 | 101 | 0.938 | — |

successive: after ÷ before geomean 0.977 over 60 rows

All: after ÷ before geomean 0.977 over 60 rows
