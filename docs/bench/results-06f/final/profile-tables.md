
#### census-income (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 389 | 985 / 174 | 960 / 161 | 1365 / 293 | 1334 / 393 | 1308 / 191 |
| AB | 110 | 84 / 117 | 63 / 80 | 102 / 103 | 109 / 187 | 84 / 117 |
| AR | 29 | 81 / 70 | 57 / 49 | 154 / 90 | 156 / 73 | 80 / 63 |
| A- | 22 | 0 / 1 | 0 / 0 | 2 / 2 | 2 / 2 | 2 / 2 |
| BA | 118 | 67 / 70 | 46 / 62 | 77 / 83 | 84 / 145 | 98 / 93 |
| BB | 58 | 220 / 50 | 14 / 8 | 18 / 20 | 18 / 21 | 339 / 74 |
| B- | 4 | 0 / 0 | 0 / 0 | 1 / 1 | 1 / 1 | 1 / 1 |
| RA | 24 | 52 / 46 | 36 / 25 | 106 / 64 | 119 / 70 | 141 / 142 |
| RB | 3 | 24 / 6 | 9 / 4 | 9 / 5 | 9 / 6 | 9 / 11 |
| RR | 4 | 23 / 21 | 9 / 9 | 14 / 7 | 16 / 16 | 15 / 13 |
| R- | 4 | 0 / 0 | 0 / 0 | 1 / 0 | 1 / 0 | 1 / 0 |
| -A | 22 | 0 / 1 | 0 / 0 | 3 / 2 | 3 / 2 | 0 / 1 |
| -B | 6 | 0 / 0 | 0 / 0 | 1 / 1 | 1 / 1 | 0 / 0 |
| -R | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| sum | | 1537 / 556 | 1195 / 398 | 1852 / 672 | 1853 / 917 | 2078 / 708 |

#### census-income_srt (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 99 | 127 / 18 | 131 / 13 | 87 / 34 | 90 / 42 | 110 / 18 |
| AR | 138 | 121 / 100 | 75 / 93 | 341 / 256 | 346 / 289 | 130 / 93 |
| A- | 38 | 0 / 1 | 0 / 0 | 3 / 3 | 3 / 3 | 3 / 3 |
| BA | 3 | 1 / 1 | 0 / 0 | 1 / 1 | 1 / 1 | 1 / 1 |
| RA | 145 | 139 / 110 | 80 / 93 | 369 / 265 | 387 / 250 | 368 / 256 |
| RB | 3 | 4 / 4 | 2 / 0 | 1 / 1 | 1 / 1 | 10 / 13 |
| RR | 226 | 176 / 156 | 135 / 115 | 196 / 184 | 216 / 219 | 200 / 154 |
| R- | 37 | 0 / 1 | 0 / 0 | 3 / 3 | 3 / 3 | 3 / 3 |
| -A | 26 | 0 / 1 | 0 / 0 | 2 / 2 | 2 / 2 | 0 / 1 |
| -R | 47 | 0 / 1 | 0 / 0 | 3 / 4 | 3 / 4 | 0 / 1 |
| sum | | 568 / 393 | 423 / 315 | 1007 / 752 | 1052 / 815 | 824 / 543 |

#### weather_sept_85 (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 1558 | 4865 / 1089 | 4748 / 1086 | 7125 / 1359 | 6967 / 2156 | 7019 / 1164 |
| AB | 420 | 325 / 426 | 239 / 294 | 452 / 449 | 485 / 746 | 346 / 385 |
| AR | 20 | 80 / 67 | 54 / 44 | 175 / 108 | 250 / 75 | 81 / 66 |
| A- | 260 | 1 / 5 | 1 / 1 | 39 / 24 | 40 / 24 | 39 / 25 |
| BA | 440 | 394 / 434 | 297 / 368 | 567 / 523 | 590 / 916 | 669 / 534 |
| BB | 99 | 391 / 94 | 27 / 18 | 35 / 37 | 34 / 39 | 308 / 90 |
| B- | 22 | 0 / 1 | 0 / 0 | 4 / 5 | 4 / 5 | 4 / 5 |
| RA | 16 | 53 / 59 | 43 / 31 | 118 / 77 | 186 / 53 | 164 / 40 |
| RB | 2 | 7 / 6 | 5 / 3 | 6 / 6 | 6 / 6 | 9 / 13 |
| R- | 3 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| -A | 259 | 1 / 5 | 1 / 1 | 36 / 23 | 36 / 23 | 1 / 6 |
| -B | 25 | 0 / 1 | 0 / 0 | 4 / 5 | 4 / 5 | 0 / 1 |
| -R | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| sum | | 6118 / 2188 | 5415 / 1845 | 8561 / 2616 | 8602 / 4049 | 8641 / 2328 |

#### weather_sept_85_srt (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 319 | 116 / 40 | 111 / 27 | 111 / 66 | 107 / 61 | 133 / 36 |
| AR | 319 | 118 / 85 | 79 / 66 | 297 / 228 | 310 / 279 | 127 / 84 |
| A- | 271 | 1 / 6 | 1 / 1 | 20 / 20 | 20 / 19 | 19 / 19 |
| RA | 359 | 152 / 121 | 87 / 104 | 361 / 292 | 362 / 324 | 334 / 399 |
| RR | 534 | 324 / 304 | 238 / 237 | 469 / 454 | 487 / 480 | 393 / 322 |
| R- | 361 | 1 / 8 | 1 / 1 | 34 / 34 | 34 / 33 | 33 / 32 |
| -A | 231 | 1 / 5 | 1 / 1 | 15 / 16 | 15 / 16 | 1 / 5 |
| -R | 391 | 1 / 8 | 1 / 1 | 37 / 35 | 37 / 35 | 2 / 8 |
| sum | | 713 / 577 | 518 / 437 | 1344 / 1145 | 1372 / 1247 | 1041 / 905 |

#### Largest excesses (ours minus CRoaring default, µs per pass)

| set | class | op | ours | CRoaring | excess |
|---|---|---|---|---|---|
| weather_sept_85 | AA | andnot | 7019 | 1164 | 5855 |
| weather_sept_85 | AA | or | 7125 | 1359 | 5766 |
| weather_sept_85 | AA | xor | 6967 | 2156 | 4811 |
| weather_sept_85 | AA | and | 4865 | 1089 | 3776 |
| weather_sept_85 | AA | and_count | 4748 | 1086 | 3663 |
| census-income | AA | andnot | 1308 | 191 | 1117 |
| census-income | AA | or | 1365 | 293 | 1072 |
| census-income | AA | xor | 1334 | 393 | 941 |
| census-income | AA | and | 985 | 174 | 811 |
| census-income | AA | and_count | 960 | 161 | 800 |
| weather_sept_85 | BB | and | 391 | 94 | 297 |
| census-income | BB | andnot | 339 | 74 | 265 |
| weather_sept_85 | BB | andnot | 308 | 90 | 218 |
| weather_sept_85 | AR | xor | 250 | 75 | 175 |
| census-income | BB | and | 220 | 50 | 171 |
| census-income_srt | RA | xor | 387 | 250 | 137 |
| weather_sept_85 | BA | andnot | 669 | 534 | 135 |
| weather_sept_85 | RA | xor | 186 | 53 | 132 |
| weather_sept_85 | RA | andnot | 164 | 40 | 124 |
| census-income_srt | AA | and_count | 131 | 13 | 118 |
| census-income_srt | RA | andnot | 368 | 256 | 112 |
| census-income_srt | AA | and | 127 | 18 | 109 |
| census-income_srt | RA | or | 369 | 265 | 104 |
| weather_sept_85_srt | AA | andnot | 133 | 36 | 97 |
| census-income_srt | AA | andnot | 110 | 18 | 92 |
| census-income_srt | AR | or | 341 | 256 | 85 |
| weather_sept_85_srt | AA | and_count | 111 | 27 | 84 |
| census-income | AR | xor | 156 | 73 | 83 |
| weather_sept_85_srt | AA | and | 116 | 40 | 75 |
| weather_sept_85_srt | RR | andnot | 393 | 322 | 72 |
| weather_sept_85_srt | AR | or | 297 | 228 | 69 |
| weather_sept_85_srt | RA | or | 361 | 292 | 69 |
| weather_sept_85 | AR | or | 175 | 108 | 67 |
| census-income | AR | or | 154 | 90 | 64 |
| census-income_srt | AR | xor | 346 | 289 | 57 |
| census-income_srt | AA | or | 87 | 34 | 53 |
| census-income | RA | xor | 119 | 70 | 49 |
| census-income_srt | AA | xor | 90 | 42 | 48 |
| weather_sept_85_srt | AA | xor | 107 | 61 | 47 |
| census-income_srt | RR | andnot | 200 | 154 | 45 |

#### Excess per class over census-income and weather_sept_85, all five ops (µs)

| class | excess |
|---|---|
| AA | 28612 |
| BB | 953 |
| AR | 463 |
| RA | 412 |
| A- | 41 |
| RB | 27 |
| -A | 18 |
| RR | 10 |
| R- | 1 |
| -R | 0 |
| -B | -3 |
| B- | -3 |
| BA | -338 |
| AB | -616 |
