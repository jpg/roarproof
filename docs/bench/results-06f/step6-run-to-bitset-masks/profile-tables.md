
#### census-income (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 389 | 976 / 174 | 970 / 161 | 1281 / 293 | 1313 / 393 | 1318 / 191 |
| AB | 110 | 84 / 117 | 64 / 80 | 100 / 103 | 109 / 187 | 81 / 117 |
| AR | 29 | 321 / 70 | 60 / 49 | 142 / 90 | 153 / 73 | 301 / 63 |
| A- | 22 | 0 / 1 | 0 / 0 | 2 / 2 | 2 / 2 | 2 / 2 |
| BA | 118 | 63 / 70 | 46 / 62 | 78 / 83 | 83 / 145 | 92 / 93 |
| BB | 58 | 220 / 50 | 14 / 8 | 18 / 20 | 18 / 21 | 327 / 74 |
| B- | 4 | 0 / 0 | 0 / 0 | 1 / 1 | 1 / 1 | 1 / 1 |
| RA | 24 | 237 / 46 | 31 / 25 | 109 / 64 | 120 / 70 | 114 / 142 |
| RB | 3 | 14 / 6 | 121 / 4 | 11 / 5 | 10 / 6 | 10 / 11 |
| RR | 4 | 20 / 21 | 9 / 9 | 9 / 7 | 24 / 16 | 10 / 13 |
| R- | 4 | 0 / 0 | 0 / 0 | 1 / 0 | 1 / 0 | 1 / 0 |
| -A | 22 | 0 / 1 | 0 / 0 | 3 / 2 | 3 / 2 | 0 / 1 |
| -B | 6 | 0 / 0 | 0 / 0 | 1 / 1 | 1 / 1 | 0 / 0 |
| -R | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| sum | | 1935 / 556 | 1315 / 398 | 1754 / 672 | 1837 / 917 | 2258 / 708 |

#### census-income_srt (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 99 | 126 / 18 | 131 / 13 | 88 / 34 | 84 / 42 | 101 / 18 |
| AR | 138 | 402 / 100 | 70 / 93 | 341 / 256 | 344 / 289 | 396 / 93 |
| A- | 38 | 0 / 1 | 0 / 0 | 3 / 3 | 3 / 3 | 3 / 3 |
| BA | 3 | 1 / 1 | 0 / 0 | 1 / 1 | 1 / 1 | 1 / 1 |
| RA | 145 | 434 / 110 | 77 / 93 | 369 / 265 | 385 / 250 | 444 / 256 |
| RB | 3 | 4 / 4 | 2 / 0 | 1 / 1 | 1 / 1 | 9 / 13 |
| RR | 226 | 180 / 156 | 134 / 115 | 202 / 184 | 215 / 219 | 230 / 154 |
| R- | 37 | 0 / 1 | 0 / 0 | 3 / 3 | 3 / 3 | 3 / 3 |
| -A | 26 | 0 / 1 | 0 / 0 | 2 / 2 | 2 / 2 | 0 / 1 |
| -R | 47 | 0 / 1 | 0 / 0 | 3 / 4 | 3 / 4 | 0 / 1 |
| sum | | 1147 / 393 | 414 / 315 | 1013 / 752 | 1040 / 815 | 1187 / 543 |

#### weather_sept_85 (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 1558 | 4793 / 1089 | 4740 / 1086 | 6703 / 1359 | 6867 / 2156 | 6907 / 1164 |
| AB | 420 | 328 / 426 | 242 / 294 | 460 / 449 | 492 / 746 | 350 / 385 |
| AR | 20 | 330 / 67 | 57 / 44 | 167 / 108 | 260 / 75 | 327 / 66 |
| A- | 260 | 1 / 5 | 1 / 1 | 37 / 24 | 38 / 24 | 38 / 25 |
| BA | 440 | 388 / 434 | 309 / 368 | 572 / 523 | 589 / 916 | 656 / 534 |
| BB | 99 | 376 / 94 | 27 / 18 | 34 / 37 | 34 / 39 | 291 / 90 |
| B- | 22 | 0 / 1 | 0 / 0 | 4 / 5 | 4 / 5 | 4 / 5 |
| RA | 16 | 245 / 59 | 38 / 31 | 107 / 77 | 184 / 53 | 177 / 40 |
| RB | 2 | 6 / 6 | 36 / 3 | 6 / 6 | 6 / 6 | 8 / 13 |
| R- | 3 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| -A | 259 | 1 / 5 | 1 / 1 | 32 / 23 | 32 / 23 | 1 / 6 |
| -B | 25 | 0 / 1 | 0 / 0 | 5 / 5 | 5 / 5 | 0 / 1 |
| -R | 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| sum | | 6468 / 2188 | 5451 / 1845 | 8127 / 2616 | 8513 / 4049 | 8759 / 2328 |

#### weather_sept_85_srt (µs per pass: ours / CRoaring default)

| class | pairs | and | and_count | or | xor | andnot |
|---|---|---|---|---|---|---|
| AA | 319 | 112 / 40 | 115 / 27 | 118 / 66 | 110 / 61 | 121 / 36 |
| AR | 319 | 270 / 85 | 55 / 66 | 293 / 228 | 294 / 279 | 296 / 84 |
| A- | 271 | 1 / 6 | 1 / 1 | 19 / 20 | 19 / 19 | 19 / 19 |
| RA | 359 | 414 / 121 | 85 / 104 | 362 / 292 | 352 / 324 | 409 / 399 |
| RR | 534 | 321 / 304 | 232 / 237 | 466 / 454 | 496 / 480 | 509 / 322 |
| R- | 361 | 1 / 8 | 1 / 1 | 32 / 34 | 33 / 33 | 33 / 32 |
| -A | 231 | 1 / 5 | 1 / 1 | 15 / 16 | 15 / 16 | 1 / 5 |
| -R | 391 | 1 / 8 | 1 / 1 | 37 / 35 | 37 / 35 | 2 / 8 |
| sum | | 1120 / 577 | 490 / 437 | 1341 / 1145 | 1357 / 1247 | 1390 / 905 |

#### Largest excesses (ours minus CRoaring default, µs per pass)

| set | class | op | ours | CRoaring | excess |
|---|---|---|---|---|---|
| weather_sept_85 | AA | andnot | 6907 | 1164 | 5744 |
| weather_sept_85 | AA | or | 6703 | 1359 | 5344 |
| weather_sept_85 | AA | xor | 6867 | 2156 | 4711 |
| weather_sept_85 | AA | and | 4793 | 1089 | 3704 |
| weather_sept_85 | AA | and_count | 4740 | 1086 | 3654 |
| census-income | AA | andnot | 1318 | 191 | 1128 |
| census-income | AA | or | 1281 | 293 | 988 |
| census-income | AA | xor | 1313 | 393 | 920 |
| census-income | AA | and_count | 970 | 161 | 809 |
| census-income | AA | and | 976 | 174 | 802 |
| census-income_srt | RA | and | 434 | 110 | 324 |
| census-income_srt | AR | andnot | 396 | 93 | 303 |
| census-income_srt | AR | and | 402 | 100 | 302 |
| weather_sept_85_srt | RA | and | 414 | 121 | 293 |
| weather_sept_85 | BB | and | 376 | 94 | 282 |
| weather_sept_85 | AR | and | 330 | 67 | 263 |
| weather_sept_85 | AR | andnot | 327 | 66 | 261 |
| census-income | BB | andnot | 327 | 74 | 252 |
| census-income | AR | and | 321 | 70 | 251 |
| census-income | AR | andnot | 301 | 63 | 238 |
| weather_sept_85_srt | AR | andnot | 296 | 84 | 212 |
| weather_sept_85 | BB | andnot | 291 | 90 | 200 |
| census-income | RA | and | 237 | 46 | 191 |
| census-income_srt | RA | andnot | 444 | 256 | 188 |
| weather_sept_85_srt | RR | andnot | 509 | 322 | 188 |
| weather_sept_85 | RA | and | 245 | 59 | 186 |
| weather_sept_85 | AR | xor | 260 | 75 | 186 |
| weather_sept_85_srt | AR | and | 270 | 85 | 185 |
| census-income | BB | and | 220 | 50 | 170 |
| weather_sept_85 | RA | andnot | 177 | 40 | 137 |
| census-income_srt | RA | xor | 385 | 250 | 134 |
| weather_sept_85 | RA | xor | 184 | 53 | 131 |
| weather_sept_85 | BA | andnot | 656 | 534 | 122 |
| census-income_srt | AA | and_count | 131 | 13 | 118 |
| census-income | RB | and_count | 121 | 4 | 117 |
| census-income_srt | AA | and | 126 | 18 | 108 |
| census-income_srt | RA | or | 369 | 265 | 104 |
| weather_sept_85_srt | AA | and_count | 115 | 27 | 88 |
| weather_sept_85_srt | AA | andnot | 121 | 36 | 85 |
| census-income_srt | AR | or | 341 | 256 | 85 |

#### Excess per class over census-income and weather_sept_85, all five ops (µs)

| class | excess |
|---|---|
| AA | 27803 |
| AR | 1413 |
| BB | 907 |
| RA | 754 |
| RB | 162 |
| A- | 36 |
| -A | 11 |
| RR | 6 |
| R- | 1 |
| -R | -0 |
| B- | -2 |
| -B | -2 |
| BA | -352 |
| AB | -595 |
