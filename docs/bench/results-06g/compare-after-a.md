| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| dense | synthetic | and | 878.9 | 825 | 0.939 | — |
| dense | synthetic | and_count | 543.2 | 510.3 | 0.939 | — |
| dense | synthetic | or | 870 | 816.5 | 0.938 | — |
| dense | synthetic | xor | 877.5 | 820.1 | 0.935 | — |
| dense | synthetic | andnot | 875.1 | 821.2 | 0.938 | — |
| dense | hot | and | 259.6 | 248.9 | 0.959 | — |
| dense | hot | and_count | 191.8 | 185.5 | 0.967 | — |
| dense | hot | or | 258.1 | 248.7 | 0.964 | — |
| dense | hot | xor | 259.4 | 249.2 | 0.961 | — |
| dense | hot | andnot | 257.4 | 248.7 | 0.966 | — |

dense: after ÷ before geomean 0.950 over 10 rows

| successive | census-income | and | 2943 | 1922 | 0.653 | — |
| successive | census-income | and_count | 1268 | 1228 | 0.968 | — |
| successive | census-income | or | 2573 | 2313 | 0.899 | — |
| successive | census-income | xor | 2683 | 2420 | 0.902 | — |
| successive | census-income | andnot | 3554 | 1908 | 0.537 | — |
| successive | census-income_srt | and | 981 | 935 | 0.953 | — |
| successive | census-income_srt | and_count | 343.5 | 325.4 | 0.947 | — |
| successive | census-income_srt | or | 2307 | 1756 | 0.761 | — |
| successive | census-income_srt | xor | 2725 | 2174 | 0.798 | — |
| successive | census-income_srt | andnot | 1723 | 1424 | 0.826 | — |
| successive | census1881 | and | 21.98 | 22.15 | 1.008 | — |
| successive | census1881 | and_count | 9.026 | 6.307 | 0.699 | — |
| successive | census1881 | or | 373.4 | 185 | 0.495 | — |
| successive | census1881 | xor | 364.3 | 187.9 | 0.516 | — |
| successive | census1881 | andnot | 208.8 | 127.8 | 0.612 | — |
| successive | census1881_srt | and | 13.85 | 13.85 | 1.000 | — |
| successive | census1881_srt | and_count | 10.21 | 5.1 | 0.500 | — |
| successive | census1881_srt | or | 172.6 | 135.3 | 0.784 | — |
| successive | census1881_srt | xor | 182.1 | 136.6 | 0.750 | — |
| successive | census1881_srt | andnot | 92.28 | 72.94 | 0.790 | — |
| successive | dimension_003 | and | 203.5 | 190.7 | 0.937 | — |
| successive | dimension_003 | and_count | 127.8 | 133.5 | 1.045 | — |
| successive | dimension_003 | or | 894.4 | 853.2 | 0.954 | — |
| successive | dimension_003 | xor | 899.6 | 882.3 | 0.981 | — |
| successive | dimension_003 | andnot | 598.4 | 578.9 | 0.967 | — |
| successive | dimension_008 | and | 188.5 | 180 | 0.955 | — |
| successive | dimension_008 | and_count | 70.95 | 74.82 | 1.054 | — |
| successive | dimension_008 | or | 658.5 | 606.7 | 0.921 | — |
| successive | dimension_008 | xor | 724.6 | 688.5 | 0.950 | — |
| successive | dimension_008 | andnot | 454 | 429.7 | 0.947 | — |
| successive | dimension_033 | and | 51.03 | 52.95 | 1.038 | — |
| successive | dimension_033 | and_count | 41.97 | 36.95 | 0.880 | — |
| successive | dimension_033 | or | 299.7 | 246.5 | 0.822 | — |
| successive | dimension_033 | xor | 463.1 | 415.5 | 0.897 | — |
| successive | dimension_033 | andnot | 194.9 | 182.7 | 0.937 | — |
| successive | uscensus2000 | and | 7.77 | 7.717 | 0.993 | — |
| successive | uscensus2000 | and_count | 7.583 | 1.828 | 0.241 | — |
| successive | uscensus2000 | or | 86.83 | 67.35 | 0.776 | — |
| successive | uscensus2000 | xor | 93.52 | 64.22 | 0.687 | — |
| successive | uscensus2000 | andnot | 47.27 | 34.23 | 0.724 | — |
| successive | weather_sept_85 | and | 5992 | 4724 | 0.788 | — |
| successive | weather_sept_85 | and_count | 4082 | 3927 | 0.962 | — |
| successive | weather_sept_85 | or | 8517 | 7462 | 0.876 | — |
| successive | weather_sept_85 | xor | 8275 | 7930 | 0.958 | — |
| successive | weather_sept_85 | andnot | 5721 | 4387 | 0.767 | — |
| successive | weather_sept_85_srt | and | 973.6 | 944.3 | 0.970 | — |
| successive | weather_sept_85_srt | and_count | 439.1 | 414.7 | 0.945 | — |
| successive | weather_sept_85_srt | or | 3468 | 2771 | 0.799 | — |
| successive | weather_sept_85_srt | xor | 4338 | 3601 | 0.830 | — |
| successive | weather_sept_85_srt | andnot | 2248 | 2039 | 0.907 | — |
| successive | wikileaks-noquotes | and | 150.2 | 149.6 | 0.996 | — |
| successive | wikileaks-noquotes | and_count | 86.89 | 79.1 | 0.910 | — |
| successive | wikileaks-noquotes | or | 464.5 | 398.6 | 0.858 | — |
| successive | wikileaks-noquotes | xor | 842.4 | 738.3 | 0.876 | — |
| successive | wikileaks-noquotes | andnot | 396.2 | 369.2 | 0.932 | — |
| successive | wikileaks-noquotes_srt | and | 38.84 | 32.91 | 0.847 | — |
| successive | wikileaks-noquotes_srt | and_count | 19.31 | 11.27 | 0.584 | — |
| successive | wikileaks-noquotes_srt | or | 203.1 | 124.1 | 0.611 | — |
| successive | wikileaks-noquotes_srt | xor | 280.7 | 194.9 | 0.694 | — |
| successive | wikileaks-noquotes_srt | andnot | 121 | 101.4 | 0.838 | — |

successive: after ÷ before geomean 0.813 over 60 rows

| write | sparse | serialize | 4.486e+06 | 3.339e+06 | 0.744 | — |
| write | dense1 | serialize | 1.515e+05 | 1.444e+05 | 0.953 | — |
| write | runs | serialize | 4.455e+04 | 4.435e+04 | 0.995 | — |
| write | census-income | serialize | 2.02e+05 | 1.859e+05 | 0.921 | — |
| write | census-income_srt | serialize | 5.389e+04 | 5.326e+04 | 0.988 | — |
| write | census1881 | serialize | 1.956e+05 | 1.838e+05 | 0.940 | — |
| write | census1881_srt | serialize | 4.713e+04 | 4.736e+04 | 1.005 | — |
| write | dimension_003 | serialize | 4.482e+05 | 4.495e+05 | 1.003 | — |
| write | dimension_008 | serialize | 1.838e+05 | 1.669e+05 | 0.908 | — |
| write | dimension_033 | serialize | 4.178e+04 | 4.213e+04 | 1.008 | — |
| write | uscensus2000 | serialize | 2.364e+04 | 2.186e+04 | 0.925 | — |
| write | weather_sept_85 | serialize | 7.943e+05 | 7.337e+05 | 0.924 | — |
| write | weather_sept_85_srt | serialize | 1.009e+05 | 9.924e+04 | 0.984 | — |
| write | wikileaks-noquotes | serialize | 5.974e+04 | 6.02e+04 | 1.008 | — |
| write | wikileaks-noquotes_srt | serialize | 3.4e+04 | 3.165e+04 | 0.931 | — |

write: after ÷ before geomean 0.947 over 15 rows

| build | sparse | encode_sorted | 1.133 | 0.909 | 0.803 | — |
| build | dense1 | encode_sorted | 0.9029 | 0.7636 | 0.846 | — |
| build | runs | encode_sorted | 1.044 | 0.9852 | 0.943 | — |
| build | census-income | encode_sorted | 0.9453 | 0.7521 | 0.796 | — |
| build | census-income_srt | encode_sorted | 0.5657 | 0.4912 | 0.868 | — |
| build | census1881 | encode_sorted | 0.5974 | 0.531 | 0.889 | — |
| build | census1881_srt | encode_sorted | 0.584 | 0.5652 | 0.968 | — |
| build | dimension_003 | encode_sorted | 0.395 | 0.3715 | 0.940 | — |
| build | dimension_008 | encode_sorted | 0.1673 | 0.1703 | 1.018 | — |
| build | dimension_033 | encode_sorted | 0.6151 | 0.5974 | 0.971 | — |
| build | uscensus2000 | encode_sorted | 5.126 | 5.381 | 1.050 | — |
| build | weather_sept_85 | encode_sorted | 1.171 | 0.9964 | 0.851 | — |
| build | weather_sept_85_srt | encode_sorted | 0.506 | 0.4325 | 0.855 | — |
| build | wikileaks-noquotes | encode_sorted | 2.673 | 2.608 | 0.976 | — |
| build | wikileaks-noquotes_srt | encode_sorted | 0.5912 | 0.5885 | 0.995 | — |

build: after ÷ before geomean 0.915 over 15 rows

All: after ÷ before geomean 0.860 over 100 rows
