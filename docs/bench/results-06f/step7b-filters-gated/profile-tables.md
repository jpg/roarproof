
#### census-income (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 389 | 989 / 174 | 985 / 161 | 1284 / 293 | 1337 / 393 | 1331 / 191 |
| AB | 110 | 81 / 117 | 63 / 80 | 104 / 103 | 111 / 187 | 84 / 117 |
| AR | 29 | 83 / 70 | 56 / 49 | 147 / 90 | 149 / 73 | 78 / 63 |
| A- | 22 | 0 / 1 | 0 / 0 | 2 / 2 | 2 / 2 | 2 / 2 |
| BA | 118 | 62 / 70 | 45 / 62 | 76 / 83 | 81 / 145 | 95 / 93 |
| BB | 58 | 214 / 50 | 14 / 8 | 18 / 20 | 18 / 21 | 337 / 74 |
| B- | 4 | 0 / 0 | 0 / 0 | 1 / 1 | 1 / 1 | 1 / 1 |
| RA | 24 | 52 / 46 | 33 / 25 | 103 / 64 | 121 / 70 | 112 / 142 |
| RB | 3 | 15 / 6 | 117 / 4 | 9 / 5 | 9 / 6 | 9 / 11 |
| RR | 4 | 20 / 21 | 9 / 9 | 13 / 7 | 19 / 16 | 11 / 13 |
| R- | 4 | 0 / 0 | 0 / 0 | 1 / 0 | 1 / 0 | 1 / 0 |
| -A | 22 | 0 / 1 | 0 / 0 | 3 / 2 | 3 / 2 | 0 / 1 |
| -B | 6 | 0 / 0 | 0 / 0 | 1 / 1 | 1 / 1 | 0 / 0 |
| -R | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| sum | | 1515 / 556 | 1323 / 398 | 1762 / 672 | 1852 / 917 | 2060 / 708 |

#### census-income_srt (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 99 | 130 / 18 | 131 / 13 | 89 / 34 | 89 / 42 | 106 / 18 |
| AR | 138 | 113 / 100 | 70 / 93 | 344 / 256 | 347 / 289 | 121 / 93 |
| A- | 38 | 0 / 1 | 0 / 0 | 3 / 3 | 3 / 3 | 3 / 3 |
| BA | 3 | 1 / 1 | 0 / 0 | 1 / 1 | 1 / 1 | 1 / 1 |
| RA | 145 | 139 / 110 | 79 / 93 | 378 / 265 | 381 / 250 | 447 / 256 |
| RB | 3 | 3 / 4 | 2 / 0 | 1 / 1 | 1 / 1 | 10 / 13 |
| RR | 226 | 190 / 156 | 134 / 115 | 196 / 184 | 208 / 219 | 227 / 154 |
| R- | 37 | 0 / 1 | 0 / 0 | 3 / 3 | 3 / 3 | 3 / 3 |
| -A | 26 | 0 / 1 | 0 / 0 | 2 / 2 | 2 / 2 | 0 / 1 |
| -R | 47 | 0 / 1 | 0 / 0 | 3 / 4 | 3 / 4 | 0 / 1 |
| sum | | 576 / 393 | 417 / 315 | 1020 / 752 | 1038 / 815 | 919 / 543 |

#### weather_sept_85 (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 1558 | 4855 / 1089 | 4811 / 1086 | 6893 / 1359 | 7006 / 2156 | 7051 / 1164 |
| AB | 420 | 322 / 426 | 245 / 294 | 462 / 449 | 490 / 746 | 362 / 385 |
| AR | 20 | 77 / 67 | 54 / 44 | 171 / 108 | 246 / 75 | 80 / 66 |
| A- | 260 | 1 / 5 | 1 / 1 | 38 / 24 | 40 / 24 | 38 / 25 |
| BA | 440 | 398 / 434 | 305 / 368 | 564 / 523 | 594 / 916 | 679 / 534 |
| BB | 99 | 383 / 94 | 27 / 18 | 34 / 37 | 34 / 39 | 305 / 90 |
| B- | 22 | 0 / 1 | 0 / 0 | 4 / 5 | 4 / 5 | 4 / 5 |
| RA | 16 | 63 / 59 | 47 / 31 | 113 / 77 | 178 / 53 | 171 / 40 |
| RB | 2 | 7 / 6 | 38 / 3 | 6 / 6 | 6 / 6 | 8 / 13 |
| R- | 3 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| -A | 259 | 1 / 5 | 1 / 1 | 34 / 23 | 34 / 23 | 1 / 6 |
| -B | 25 | 0 / 1 | 0 / 0 | 5 / 5 | 5 / 5 | 0 / 1 |
| -R | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| sum | | 6105 / 2188 | 5528 / 1845 | 8324 / 2616 | 8637 / 4049 | 8700 / 2328 |

#### weather_sept_85_srt (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 319 | 115 / 40 | 115 / 27 | 110 / 66 | 113 / 61 | 124 / 36 |
| AR | 319 | 112 / 85 | 57 / 66 | 296 / 228 | 302 / 279 | 123 / 84 |
| A- | 271 | 1 / 6 | 1 / 1 | 20 / 20 | 20 / 19 | 19 / 19 |
| RA | 359 | 149 / 121 | 85 / 104 | 364 / 292 | 363 / 324 | 414 / 399 |
| RR | 534 | 331 / 304 | 239 / 237 | 465 / 454 | 484 / 480 | 501 / 322 |
| R- | 361 | 1 / 8 | 1 / 1 | 33 / 34 | 34 / 33 | 31 / 32 |
| -A | 231 | 1 / 5 | 1 / 1 | 15 / 16 | 15 / 16 | 1 / 5 |
| -R | 391 | 1 / 8 | 1 / 1 | 35 / 35 | 35 / 35 | 2 / 8 |
| sum | | 710 / 577 | 500 / 437 | 1338 / 1145 | 1366 / 1247 | 1215 / 905 |

#### Largest excesses (ours minus CRoaring default, µs per pass)

| set | class | op | ours | CRoaring | excess |
|---|---|---|---|---|---|
| weather_sept_85 | AA | andnot | 7051 | 1164 | 5888 |
| weather_sept_85 | AA | or | 6893 | 1359 | 5534 |
| weather_sept_85 | AA | xor | 7006 | 2156 | 4850 |
| weather_sept_85 | AA | and | 4855 | 1089 | 3766 |
| weather_sept_85 | AA | and_count | 4811 | 1086 | 3725 |
| census-income | AA | andnot | 1331 | 191 | 1140 |
| census-income | AA | or | 1284 | 293 | 991 |
| census-income | AA | xor | 1337 | 393 | 944 |
| census-income | AA | and_count | 985 | 161 | 824 |
| census-income | AA | and | 989 | 174 | 815 |
| weather_sept_85 | BB | and | 383 | 94 | 289 |
| census-income | BB | andnot | 337 | 74 | 262 |
| weather_sept_85 | BB | andnot | 305 | 90 | 215 |
| census-income_srt | RA | andnot | 447 | 256 | 191 |
| weather_sept_85_srt | RR | andnot | 501 | 322 | 180 |
| weather_sept_85 | AR | xor | 246 | 75 | 171 |
| census-income | BB | and | 214 | 50 | 165 |
| weather_sept_85 | BA | andnot | 679 | 534 | 145 |
| weather_sept_85 | RA | andnot | 171 | 40 | 131 |
| census-income_srt | RA | xor | 381 | 250 | 130 |
| weather_sept_85 | RA | xor | 178 | 53 | 125 |
| census-income_srt | AA | and_count | 131 | 13 | 118 |
| census-income | RB | and_count | 117 | 4 | 113 |
| census-income_srt | RA | or | 378 | 265 | 113 |
| census-income_srt | AA | and | 130 | 18 | 112 |
| weather_sept_85_srt | AA | and_count | 115 | 27 | 89 |
| weather_sept_85_srt | AA | andnot | 124 | 36 | 88 |
| census-income_srt | AA | andnot | 106 | 18 | 88 |
| census-income_srt | AR | or | 344 | 256 | 87 |
| census-income | AR | xor | 149 | 73 | 76 |
| weather_sept_85_srt | AA | and | 115 | 40 | 75 |
| census-income_srt | RR | andnot | 227 | 154 | 73 |
| weather_sept_85_srt | RA | or | 364 | 292 | 72 |
| weather_sept_85_srt | AR | or | 296 | 228 | 68 |
| weather_sept_85 | AR | or | 171 | 108 | 63 |
| census-income_srt | AR | xor | 347 | 289 | 58 |
| census-income | AR | or | 147 | 90 | 57 |
| census-income_srt | AA | or | 89 | 34 | 55 |
| weather_sept_85_srt | AA | xor | 113 | 61 | 53 |
| census-income | RA | xor | 121 | 70 | 51 |

#### Excess per class over census-income and weather_sept_85, all five ops (µs)

| class | excess |
|---|---|
| AA | 28476 |
| BB | 932 |
| AR | 436 |
| RA | 384 |
| RB | 158 |
| A- | 39 |
| -A | 15 |
| RR | 5 |
| R- | 1 |
| -R | 0 |
| -B | -1 |
| B- | -2 |
| BA | -329 |
| AB | -583 |
