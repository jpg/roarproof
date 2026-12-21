| workload | input | op | ours | fastest | its time | ratio | fastest with in place | ratio |
|---|---|---|---|---|---|---|---|---|
| dense | synthetic | and | 829.2 | croaring-avx2-v3 | 962.8 | 0.861 | croaring-avx2-v3 | 0.861 |
| dense | synthetic | and_count | 512.2 | croaring-default-v3 | 475.9 | 1.076 | croaring-default-v3 | 1.076 |
| dense | synthetic | or | 824.7 | croaring-avx2 | 886.5 | 0.930 | croaring-avx2 | 0.930 |
| dense | synthetic | xor | 820.1 | croaring-avx2 | 886.2 | 0.925 | croaring-avx2 | 0.925 |
| dense | synthetic | andnot | 827 | croaring-avx2 | 885.8 | 0.934 | croaring-avx2 | 0.934 |
| dense | hot | and | 238.2 | croaring-default-v3 | 272.3 | 0.875 | croaring-default-v3 | 0.875 |
| dense | hot | and_count | 187.9 | croaring-default-v3 | 60.38 | 3.111 | croaring-default-v3 | 3.111 |
| dense | hot | or | 244.5 | croaring-default | 236.1 | 1.036 | croaring-default | 1.036 |
| dense | hot | xor | 252.1 | croaring-default-v3 | 235.8 | 1.069 | croaring-default-v3 | 1.069 |
| dense | hot | andnot | 251 | croaring-default | 235.4 | 1.067 | croaring-default | 1.067 |
| successive | census-income | and | 964.8 | croaring-default-v3 | 528.3 | 1.826 | croaring-default-v3 | 1.826 |
| successive | census-income | and_count | 606.8 | croaring-default-v3 | 424.3 | 1.430 | croaring-default-v3 | 1.430 |
| successive | census-income | or | 1659 | croaring-default-v3 | 644.9 | 2.572 | croaring-default-v3 | 2.572 |
| successive | census-income | xor | 1714 | croaring-default-v3 | 884.3 | 1.938 | croaring-default-v3 | 1.938 |
| successive | census-income | andnot | 1119 | croaring-default-v3 | 695.4 | 1.609 | croaring-default-v3 | 1.609 |
| successive | census-income_srt | and | 461.1 | croaring-default-v3 | 372.5 | 1.238 | croaring-default-v3 | 1.238 |
| successive | census-income_srt | and_count | 323.3 | croaring-default | 297.5 | 1.087 | croaring-default | 1.087 |
| successive | census-income_srt | or | 928.3 | croaring-default | 723.2 | 1.283 | croaring-default | 1.283 |
| successive | census-income_srt | xor | 980 | croaring-default-v3 | 739.3 | 1.326 | croaring-default-v3 | 1.326 |
| successive | census-income_srt | andnot | 707.3 | croaring-avx2-v3 | 533.5 | 1.326 | croaring-avx2-v3 | 1.326 |
| successive | census1881 | and | 11.04 | croaring-avx2-v3 | 9.722 | 1.136 | croaring-avx2-v3 | 1.136 |
| successive | census1881 | and_count | 5.743 | croaring-avx2 | 2.146 | 2.676 | croaring-avx2 | 2.676 |
| successive | census1881 | or | 186.3 | roaring-rs-v3 | 512.9 | 0.363 | croaring-default (in place) | 0.666 |
| successive | census1881 | xor | 180.8 | roaring-rs-v3 | 484.8 | 0.373 | croaring-avx2-v3 (in place) | 0.725 |
| successive | census1881 | andnot | 119.9 | roaring-rs | 178.5 | 0.672 | croaring-avx2-v3 (in place) | 6.341 |
| successive | census1881_srt | and | 12.86 | croaring-default-v3 | 20.23 | 0.636 | croaring-default-v3 | 0.636 |
| successive | census1881_srt | and_count | 5.127 | croaring-avx2 | 4.611 | 1.112 | croaring-avx2 | 1.112 |
| successive | census1881_srt | or | 105.7 | croaring-avx2 | 223.4 | 0.473 | croaring-avx2-v3 (in place) | 0.669 |
| successive | census1881_srt | xor | 104.2 | croaring-avx2 | 225 | 0.463 | croaring-avx2-v3 (in place) | 0.647 |
| successive | census1881_srt | andnot | 57.9 | croaring-avx2 | 123.9 | 0.467 | roaring-rs-v3 (in place) | 2.192 |
| successive | dimension_003 | and | 162.6 | roaring-rs-v3 | 289.8 | 0.561 | roaring-rs-v3 | 0.561 |
| successive | dimension_003 | and_count | 134.4 | croaring-avx2-v3 | 137.9 | 0.975 | croaring-avx2-v3 | 0.975 |
| successive | dimension_003 | or | 779.8 | roaring-rs | 1063 | 0.734 | roaring-rs-v3 (in place) | 0.819 |
| successive | dimension_003 | xor | 755.3 | roaring-rs | 1070 | 0.706 | roaring-rs | 0.706 |
| successive | dimension_003 | andnot | 530.8 | roaring-rs | 793.1 | 0.669 | roaring-rs-v3 (in place) | 2.310 |
| successive | dimension_008 | and | 171.2 | roaring-rs | 302.7 | 0.566 | roaring-rs (in place) | 0.777 |
| successive | dimension_008 | and_count | 76.56 | croaring-default-v3 | 88.33 | 0.867 | croaring-default-v3 | 0.867 |
| successive | dimension_008 | or | 348.1 | roaring-rs | 454.7 | 0.766 | roaring-rs-v3 (in place) | 0.886 |
| successive | dimension_008 | xor | 354.8 | roaring-rs | 566.2 | 0.627 | roaring-rs | 0.627 |
| successive | dimension_008 | andnot | 265.4 | roaring-rs-v3 | 371.7 | 0.714 | roaring-rs-v3 (in place) | 1.565 |
| successive | dimension_033 | and | 47.55 | roaring-rs | 77.12 | 0.617 | roaring-rs | 0.617 |
| successive | dimension_033 | and_count | 35.62 | croaring-avx2-v3 | 43.1 | 0.827 | croaring-avx2-v3 | 0.827 |
| successive | dimension_033 | or | 187 | croaring-avx2-v3 | 242.6 | 0.771 | croaring-avx2 (in place) | 0.893 |
| successive | dimension_033 | xor | 183.9 | croaring-avx2-v3 | 247.5 | 0.743 | croaring-avx2 (in place) | 0.848 |
| successive | dimension_033 | andnot | 127.6 | croaring-avx2 | 190 | 0.672 | croaring-avx2 (in place) | 1.055 |
| successive | uscensus2000 | and | 7.519 | croaring-avx2 | 7.885 | 0.954 | go-v3 (in place) | 0.962 |
| successive | uscensus2000 | and_count | 1.812 | croaring-default-v3 | 1.89 | 0.959 | croaring-default-v3 | 0.959 |
| successive | uscensus2000 | or | 62.74 | roaring-rs | 166.8 | 0.376 | croaring-default (in place) | 0.646 |
| successive | uscensus2000 | xor | 64.75 | roaring-rs-v3 | 171.6 | 0.377 | croaring-avx2 (in place) | 0.666 |
| successive | uscensus2000 | andnot | 33.69 | roaring-rs-v3 | 88.56 | 0.380 | croaring-avx2-v3 (in place) | 4.852 |
| successive | weather_sept_85 | and | 3193 | croaring-default-v3 | 1838 | 1.738 | croaring-default-v3 | 1.738 |
| successive | weather_sept_85 | and_count | 2430 | croaring-default-v3 | 1579 | 1.539 | croaring-default-v3 | 1.539 |
| successive | weather_sept_85 | or | 7264 | croaring-default-v3 | 2392 | 3.037 | croaring-default-v3 | 3.037 |
| successive | weather_sept_85 | xor | 7528 | croaring-default-v3 | 3233 | 2.328 | croaring-default-v3 (in place) | 2.363 |
| successive | weather_sept_85 | andnot | 3286 | croaring-default-v3 | 2150 | 1.528 | croaring-default-v3 | 1.528 |
| successive | weather_sept_85_srt | and | 574.3 | croaring-default | 538.6 | 1.066 | croaring-default | 1.066 |
| successive | weather_sept_85_srt | and_count | 413.9 | croaring-default | 424.6 | 0.975 | croaring-default | 0.975 |
| successive | weather_sept_85_srt | or | 1201 | croaring-avx2 | 1124 | 1.068 | croaring-default (in place) | 1.080 |
| successive | weather_sept_85_srt | xor | 1241 | croaring-default-v3 | 1217 | 1.020 | croaring-default-v3 (in place) | 1.035 |
| successive | weather_sept_85_srt | andnot | 916.5 | croaring-avx2-v3 | 919.9 | 0.996 | croaring-avx2-v3 (in place) | 1.001 |
| successive | wikileaks-noquotes | and | 110.9 | croaring-avx2-v3 | 145 | 0.765 | croaring-avx2-v3 | 0.765 |
| successive | wikileaks-noquotes | and_count | 81.93 | croaring-avx2-v3 | 102.8 | 0.797 | croaring-avx2-v3 | 0.797 |
| successive | wikileaks-noquotes | or | 350.3 | croaring-avx2-v3 | 380.3 | 0.921 | croaring-avx2 (in place) | 1.003 |
| successive | wikileaks-noquotes | xor | 357.7 | croaring-default | 355.7 | 1.006 | croaring-avx2 (in place) | 1.105 |
| successive | wikileaks-noquotes | andnot | 248.2 | croaring-avx2-v3 | 256.1 | 0.969 | croaring-avx2 (in place) | 1.176 |
| successive | wikileaks-noquotes_srt | and | 20.19 | roaring-rs | 44.47 | 0.454 | roaring-rs | 0.454 |
| successive | wikileaks-noquotes_srt | and_count | 11.92 | croaring-default | 9.731 | 1.225 | croaring-default | 1.225 |
| successive | wikileaks-noquotes_srt | or | 129.6 | croaring-avx2 | 206.9 | 0.626 | croaring-avx2 (in place) | 0.753 |
| successive | wikileaks-noquotes_srt | xor | 119.9 | croaring-avx2 | 181.6 | 0.660 | croaring-avx2 (in place) | 0.792 |
| successive | wikileaks-noquotes_srt | andnot | 78.59 | roaring-rs | 115.5 | 0.680 | roaring-rs (in place) | 1.309 |
| write | sparse | serialize | 2.453e+06 | roaring-rs-v3 | 2.236e+06 | 1.097 | roaring-rs-v3 | 1.097 |
| write | dense1 | serialize | 1.506e+05 | croaring-avx2 | 1.285e+05 | 1.172 | croaring-avx2 | 1.172 |
| write | runs | serialize | 4.793e+04 | croaring-avx2-v3 | 2.224e+04 | 2.155 | croaring-avx2-v3 | 2.155 |
| write | census-income | serialize | 1.843e+05 | croaring-avx2 | 1.559e+05 | 1.182 | croaring-avx2 | 1.182 |
| write | census-income_srt | serialize | 5.266e+04 | croaring-default-v3 | 2.387e+04 | 2.206 | croaring-default-v3 | 2.206 |
| write | census1881 | serialize | 1.841e+05 | croaring-default | 1.472e+05 | 1.251 | croaring-default | 1.251 |
| write | census1881_srt | serialize | 4.575e+04 | croaring-avx2 | 3.95e+04 | 1.158 | croaring-avx2 | 1.158 |
| write | dimension_003 | serialize | 4.22e+05 | croaring-avx2 | 5.239e+05 | 0.806 | croaring-avx2 | 0.806 |
| write | dimension_008 | serialize | 1.51e+05 | croaring-avx2 | 1.952e+05 | 0.773 | croaring-avx2 | 0.773 |
| write | dimension_033 | serialize | 3.508e+04 | croaring-avx2-v3 | 3.624e+04 | 0.968 | croaring-avx2-v3 | 0.968 |
| write | uscensus2000 | serialize | 1.958e+04 | roaring-rs | 1.864e+04 | 1.050 | roaring-rs | 1.050 |
| write | weather_sept_85 | serialize | 7.297e+05 | croaring-default | 5.915e+05 | 1.234 | croaring-default | 1.234 |
| write | weather_sept_85_srt | serialize | 1.075e+05 | croaring-default-v3 | 6.037e+04 | 1.780 | croaring-default-v3 | 1.780 |
| write | wikileaks-noquotes | serialize | 5.624e+04 | croaring-avx2-v3 | 4.219e+04 | 1.333 | croaring-avx2-v3 | 1.333 |
| write | wikileaks-noquotes_srt | serialize | 3.025e+04 | croaring-avx2-v3 | 3.054e+04 | 0.991 | croaring-avx2-v3 | 0.991 |
| build | sparse | encode_sorted | 0.8482 | roaring-rs | 5.431 | 0.156 | roaring-rs | 0.156 |
| build | dense1 | encode_sorted | 0.7533 | croaring-avx2-v3 | 2.976 | 0.253 | croaring-avx2-v3 | 0.253 |
| build | runs | encode_sorted | 1 | croaring-avx2-v3 | 3.089 | 0.324 | croaring-avx2-v3 | 0.324 |
| build | census-income | encode_sorted | 0.7525 | croaring-avx2-v3 | 3.022 | 0.249 | croaring-avx2-v3 | 0.249 |
| build | census-income_srt | encode_sorted | 0.6832 | croaring-avx2-v3 | 3.151 | 0.217 | croaring-avx2-v3 | 0.217 |
| build | census1881 | encode_sorted | 0.5272 | croaring-avx2-v3 | 3.999 | 0.132 | croaring-avx2-v3 | 0.132 |
| build | census1881_srt | encode_sorted | 0.5338 | croaring-avx2-v3 | 4.418 | 0.121 | croaring-avx2-v3 | 0.121 |
| build | dimension_003 | encode_sorted | 0.3822 | croaring-avx2-v3 | 4.899 | 0.078 | croaring-avx2-v3 | 0.078 |
| build | dimension_008 | encode_sorted | 0.1709 | croaring-avx2-v3 | 4.007 | 0.043 | croaring-avx2-v3 | 0.043 |
| build | dimension_033 | encode_sorted | 0.7858 | croaring-avx2-v3 | 3.835 | 0.205 | croaring-avx2-v3 | 0.205 |
| build | uscensus2000 | encode_sorted | 5.875 | roaring-rs | 27.11 | 0.217 | roaring-rs | 0.217 |
| build | weather_sept_85 | encode_sorted | 0.8572 | croaring-avx2-v3 | 3.213 | 0.267 | croaring-avx2-v3 | 0.267 |
| build | weather_sept_85_srt | encode_sorted | 0.4897 | croaring-avx2-v3 | 3.216 | 0.152 | croaring-avx2-v3 | 0.152 |
| build | wikileaks-noquotes | encode_sorted | 2.407 | croaring-avx2 | 7.421 | 0.324 | croaring-avx2 | 0.324 |
| build | wikileaks-noquotes_srt | encode_sorted | 0.54 | croaring-avx2-v3 | 5.37 | 0.101 | croaring-avx2-v3 | 0.101 |
| load | census-income | load | 224 | croaring-default-v3 | 240.9 | 0.930 | croaring-default-v3 | 0.930 |
| load | census-income_srt | load | 90.86 | croaring-avx2 | 120.5 | 0.754 | croaring-avx2 | 0.754 |
| load | census1881 | load | 351.3 | croaring-avx2 | 455 | 0.772 | croaring-avx2 | 0.772 |
| load | census1881_srt | load | 79.82 | croaring-avx2 | 144.1 | 0.554 | croaring-avx2 | 0.554 |
| load | dense1 | load | 181.3 | roaring-rs-v3 | 178.6 | 1.015 | roaring-rs-v3 | 1.015 |
| load | dimension_003 | load | 1078 | croaring-avx2-v3 | 1058 | 1.019 | croaring-avx2-v3 | 1.019 |
| load | dimension_008 | load | 409.3 | croaring-avx2-v3 | 462.8 | 0.884 | croaring-avx2-v3 | 0.884 |
| load | dimension_033 | load | 63.87 | roaring-rs-v3 | 96.05 | 0.665 | roaring-rs-v3 | 0.665 |
| load | runs | load | 65.29 | roaring-rs-v3 | 100.1 | 0.652 | roaring-rs-v3 | 0.652 |
| load | sparse | load | 5026 | go-v3 | 8273 | 0.607 | go-v3 | 0.607 |
| load | uscensus2000 | load | 45.7 | roaring-rs | 99.86 | 0.458 | roaring-rs | 0.458 |
| load | weather_sept_85 | load | 1004 | croaring-avx2 | 1241 | 0.809 | croaring-avx2 | 0.809 |
| load | weather_sept_85_srt | load | 171.9 | croaring-avx2-v3 | 260.6 | 0.660 | croaring-avx2-v3 | 0.660 |
| load | wikileaks-noquotes | load | 93.73 | roaring-rs | 130.2 | 0.720 | roaring-rs | 0.720 |
| load | wikileaks-noquotes_srt | load | 55.07 | roaring-rs | 68.27 | 0.807 | roaring-rs | 0.807 |
