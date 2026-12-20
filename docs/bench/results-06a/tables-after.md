
Result checks: 1000 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 907 [906–910] | 478 [477–478] | 904 [902–910] | 906 [905–909] | 921 [919–927] |
| croaring-avx2 | 986 [985–988] | 533 [532–536] | 908 [906–912] | 908 [907–911] | 908 [905–911] |
| croaring-default | 2820 [2809–2834] | 494 [493–496] | 2737 [2728–2740] | 2731 [2728–2738] | 2740 [2720–2750] |
| roaring-rs | 2752 [2745–2763] | 732 [728–735] | 2734 [2730–2740] | 2737 [2732–2750] | 2737 [2729–2743] |
| go | 1496 [1489–1520] | 510 [499–550] | 1314 [1307–1327] | 1495 [1490–1519] | 1502 [1493–1505] |
| roarproof ÷ fastest | 1.00× | 1.00× | 1.00× | 1.00× | 1.01× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 636 [634–640] | 258 [253–266] | 645 [640–648] | 647 [640–653] | 720 [700–742] |
| croaring-avx2 | 414 [410–422] | 183 [180–186] | 356 [352–359] | 363 [355–366] | 359 [355–363] |
| croaring-default | 299 [292–302] | 77.8 [74.5–78.8] | 299 [295–305] | 293 [275–304] | 269 [260–287] |
| roaring-rs | 819 [814–825] | 725 [724–730] | 820 [819–823] | 820 [817–824] | 820 [817–822] |
| go | 1042 [1030–1051] | 76.0 [73.1–82.8] | 1033 [1026–1061] | 1122 [1096–1127] | 1115 [1100–1119] |
| roarproof ÷ fastest | 2.13× | 3.39× | 2.16× | 2.21× | 2.68× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | roarproof ÷ fastest |
|---|---|---|---|---|---|---|
| census-income | 4430 [4350–4463] | 636 [607–668] | 575 [563–658] | 894 [873–922] | 1730 [1687–1766] | 7.70× |
| census-income_srt | 15046 [14935–15268] | 410 [399–436] | 413 [408–432] | 963 [928–1048] | 750 [710–788] | 36.72× |
| census1881 | 58.8 [58.0–70.6] | 10.9 [10.2–15.3] | 11.1 [11.0–14.9] | 18.4 [18.0–22.3] | 14.7 [13.4–20.4] | 5.40× |
| census1881_srt | 106 [100–122] | 22.8 [22.2–33.3] | 25.0 [22.3–33.7] | 25.6 [24.5–32.1] | 29.2 [26.1–38.6] | 4.66× |
| dimension_003 | 555 [546–607] | 653 [616–683] | 600 [598–639] | 311 [308–327] | 579 [561–621] | 1.78× |
| dimension_008 | 1226 [1201–1249] | 402 [397–423] | 427 [425–466] | 319 [318–347] | 667 [655–712] | 3.85× |
| dimension_033 | 6880 [6797–6921] | 88.0 [84.7–103.3] | 96.8 [93.3–110.8] | 83.1 [80.0–96.3] | 151 [146–160] | 82.79× |
| uscensus2000 | 8.28 [8.17–11.63] | 9.73 [9.33–14.75] | 8.80 [8.46–13.36] | 10.7 [10.7–14.8] | 11.0 [9.8–12.9] | 1.00× |
| weather_sept_85 | 10931 [10823–11146] | 2097 [2063–2271] | 1952 [1905–2096] | 2676 [2645–2725] | 6620 [6526–6856] | 5.60× |
| weather_sept_85_srt | 28649 [28532–28679] | 597 [575–652] | 595 [570–653] | 912 [907–971] | 1075 [1044–1109] | 48.19× |
| wikileaks-noquotes | 1148 [1126–1183] | 168 [155–190] | 160 [156–187] | 185 [170–203] | 275 [267–298] | 7.16× |
| wikileaks-noquotes_srt | 504 [494–548] | 54.1 [52.3–62.8] | 59.3 [53.5–68.5] | 50.2 [44.9–62.3] | 85.2 [78.2–92.3] | 10.02× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | roarproof ÷ fastest |
|---|---|---|---|---|---|---|
| census-income | 4241 [4199–4287] | 466 [460–511] | 460 [455–482] | 535 [524–563] | 1361 [1344–1453] | 9.22× |
| census-income_srt | 17357 [17228–17975] | 322 [319–338] | 329 [323–348] | 525 [520–592] | 519 [516–560] | 53.87× |
| census1881 | 52.6 [52.5–54.3] | 2.40 [2.37–6.10] | 2.89 [2.50–7.01] | 11.8 [11.3–14.0] | 7.31 [6.72–11.74] | 21.89× |
| census1881_srt | 61.0 [60.5–70.4] | 5.73 [5.53–14.63] | 5.68 [5.41–13.74] | 12.0 [11.7–18.8] | 8.64 [7.73–17.90] | 10.73× |
| dimension_003 | 347 [278–367] | 159 [145–180] | 160 [156–182] | 241 [240–247] | 169 [166–178] | 2.18× |
| dimension_008 | 2663 [2575–2694] | 100 [96–120] | 108 [105–121] | 122 [120–133] | 118 [111–126] | 26.55× |
| dimension_033 | 5912 [5773–6224] | 51.0 [44.3–66.3] | 57.1 [53.5–68.5] | 70.6 [67.6–86.5] | 117 [102–122] | 115.85× |
| uscensus2000 | 8.05 [7.96–9.39] | 2.54 [2.40–5.44] | 2.17 [2.16–4.96] | 8.53 [8.40–10.78] | 3.64 [3.47–7.76] | 3.70× |
| weather_sept_85 | 17282 [17181–17542] | 1727 [1687–1759] | 1702 [1663–1759] | 1918 [1897–1977] | 5742 [5695–5924] | 10.15× |
| weather_sept_85_srt | 26557 [26315–29777] | 476 [472–481] | 458 [451–485] | 555 [541–598] | 767 [749–787] | 57.94× |
| wikileaks-noquotes | 1026 [983–1080] | 120 [106–128] | 118 [110–135] | 149 [147–158] | 208 [207–250] | 8.69× |
| wikileaks-noquotes_srt | 228 [222–242] | 14.8 [11.3–31.1] | 17.7 [13.6–32.0] | 35.3 [33.4–44.5] | 36.0 [32.1–51.1] | 15.44× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | roarproof ÷ fastest |
|---|---|---|---|---|---|---|
| census-income | 60440 [60246–60701] | 772 [748–821] | 702 [696–760] | 1033 [1025–1121] | 2039 [2022–2287] | 86.07× |
| census-income_srt | 24038 [23907–24418] | 806 [783–865] | 827 [806–854] | 2294 [2204–2394] | 1337 [1297–1425] | 29.82× |
| census1881 | 405 [395–445] | 735 [717–747] | 742 [711–785] | 553 [535–591] | 591 [574–669] | 1.00× |
| census1881_srt | 289 [284–305] | 233 [227–295] | 281 [246–305] | 278 [262–304] | 401 [376–457] | 1.24× |
| dimension_003 | 1337 [1290–1366] | 1741 [1695–1775] | 1830 [1777–1895] | 1145 [1112–1205] | 3586 [3552–3610] | 1.17× |
| dimension_008 | 6637 [6530–6685] | 759 [753–787] | 801 [790–853] | 480 [480–524] | 1506 [1471–1542] | 13.82× |
| dimension_033 | 8065 [7837–8098] | 259 [244–282] | 267 [261–290] | 330 [318–340] | 488 [454–720] | 31.19× |
| uscensus2000 | 92.9 [86.6–107.2] | 220 [213–235] | 223 [220–247] | 185 [179–197] | 264 [256–297] | 1.00× |
| weather_sept_85 | 160381 [160087–161890] | 2762 [2668–2777] | 2557 [2473–2593] | 4507 [4407–4604] | 8061 [7887–8610] | 62.73× |
| weather_sept_85_srt | 46318 [46016–52457] | 1210 [1176–1249] | 1211 [1183–1280] | 2597 [2527–2643] | 2008 [1919–2112] | 38.28× |
| wikileaks-noquotes | 1237 [1216–1251] | 405 [394–438] | 417 [403–429] | 668 [662–732] | 789 [770–902] | 3.05× |
| wikileaks-noquotes_srt | 663 [652–683] | 241 [223–255] | 246 [241–255] | 407 [380–462] | 413 [387–445] | 2.75× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | roarproof ÷ fastest |
|---|---|---|---|---|---|---|
| census-income | 59989 [59915–60240] | 1045 [1014–1112] | 1056 [1028–1106] | 1782 [1759–1853] | 2173 [2120–2294] | 57.43× |
| census-income_srt | 22320 [22086–22503] | 817 [805–905] | 818 [811–840] | 4776 [4720–4812] | 2862 [2776–3014] | 27.30× |
| census1881 | 404 [389–430] | 689 [671–725] | 697 [683–750] | 523 [509–536] | 589 [582–617] | 1.00× |
| census1881_srt | 272 [265–292] | 240 [233–247] | 256 [248–265] | 291 [282–295] | 853 [817–893] | 1.13× |
| dimension_003 | 1324 [1291–1350] | 1802 [1737–1833] | 1860 [1828–1875] | 1182 [1137–1234] | 6307 [6237–7127] | 1.12× |
| dimension_008 | 6592 [6507–6679] | 794 [787–834] | 826 [825–897] | 614 [592–647] | 8973 [8840–10034] | 10.74× |
| dimension_033 | 7951 [7839–8130] | 261 [255–277] | 280 [273–300] | 512 [497–532] | 2026 [1970–2248] | 30.45× |
| uscensus2000 | 93.5 [89.8–112.9] | 214 [211–221] | 222 [215–227] | 189 [180–212] | 256 [254–271] | 1.00× |
| weather_sept_85 | 159520 [159196–159936] | 3870 [3832–4307] | 3924 [3849–3957] | 5466 [5378–5592] | 8017 [7930–8062] | 41.22× |
| weather_sept_85_srt | 44704 [44276–45485] | 1377 [1318–1388] | 1323 [1309–1409] | 5227 [5175–5252] | 5602 [5552–6673] | 33.79× |
| wikileaks-noquotes | 1226 [1189–1253] | 382 [371–393] | 393 [379–440] | 1014 [1004–1041] | 2856 [2823–2988] | 3.21× |
| wikileaks-noquotes_srt | 653 [636–716] | 198 [187–227] | 205 [197–223] | 436 [426–495] | 1548 [1516–1762] | 3.31× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | roarproof ÷ fastest |
|---|---|---|---|---|---|---|
| census-income | 60877 [60798–61336] | 934 [928–1012] | 770 [762–805] | 1757 [1717–1813] | 2114 [2040–2149] | 79.02× |
| census-income_srt | 22324 [22261–22455] | 578 [562–614] | 587 [568–616] | 2356 [2307–2387] | 1294 [1257–1355] | 38.59× |
| census1881 | 221 [219–237] | 373 [362–399] | 370 [355–387] | 186 [183–198] | 321 [316–360] | 1.19× |
| census1881_srt | 211 [194–238] | 153 [128–167] | 146 [143–161] | 151 [137–166] | 438 [409–479] | 1.45× |
| dimension_003 | 987 [973–1017] | 1206 [1169–1218] | 1249 [1228–1311] | 869 [849–911] | 3081 [2980–3185] | 1.14× |
| dimension_008 | 4585 [4539–4603] | 675 [662–731] | 704 [703–757] | 404 [403–431] | 2472 [2446–2555] | 11.35× |
| dimension_033 | 6903 [6865–7039] | 198 [193–219] | 219 [210–229] | 216 [205–260] | 371 [350–381] | 34.87× |
| uscensus2000 | 43.1 [41.9–54.7] | 112 [108–126] | 109 [105–126] | 94.2 [91.2–105.1] | 150 [146–162] | 1.00× |
| weather_sept_85 | 159608 [159356–159772] | 2521 [2475–2558] | 2285 [2246–2322] | 4494 [4410–4525] | 8612 [8491–8679] | 69.86× |
| weather_sept_85_srt | 42583 [42192–43072] | 1003 [975–1064] | 997 [972–1042] | 2296 [2279–2360] | 2225 [2200–2285] | 42.70× |
| wikileaks-noquotes | 1219 [1204–1256] | 266 [261–303] | 290 [280–302] | 371 [355–391] | 629 [607–672] | 4.58× |
| wikileaks-noquotes_srt | 570 [549–603] | 132 [114–144] | 134 [128–158] | 121 [117–146] | 306 [296–332] | 4.70× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 1.23 [1.19–1.25] | 2.07 [1.79–2.10] | 1.41 [1.32–1.42] | 1.41 [1.34–1.43] |
| croaring-avx2 | 15.0 [14.7–15.5] | 8.24 [2.88–8.31] | 9.97 [6.41–10.68] | 7.32 [6.05–7.66] |
| croaring-default | 15.2 [15.0–15.2] | 8.13 [2.85–8.28] | 10.1 [7.4–10.3] | 6.97 [5.84–7.21] |
| roaring-rs | 14.6 [13.4–14.6] | 8.92 [7.01–9.13] | 2.32 [2.26–2.33] | 5.73 [5.21–5.92] |
| go | 3.38 [3.13–3.51] | 2.16 [2.06–2.17] | 1.24 [1.19–1.30] | 2.45 [2.09–2.54] |
| memcpy | 16.3 [15.5–16.4] | 15.7 [11.2–16.3] | 47.0 [46.9–47.4] | 13.7 [10.4–13.8] |
| roarproof ÷ fastest library | 12.34× slower | 4.32× slower | 7.18× slower | 5.20× slower |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 284 |
| sparse | croaring-avx2 | 20501214 | +0 | 1.000 | 385 |
| sparse | croaring-default | 20501214 | +0 | 1.000 | 385 |
| sparse | roaring-rs | 20501214 | +0 | 1.286 | 184 |
| sparse | go | 20501214 | +0 | 9.000 | 275 |
| dense1 | roarproof | 2099208 | +0 | n/a | 284 |
| dense1 | croaring-avx2 | 2099208 | +0 | 1.000 | 436 |
| dense1 | croaring-default | 2099208 | +0 | 1.000 | 436 |
| dense1 | roaring-rs | 2099208 | +0 | 1.286 | 184 |
| dense1 | go | 2099208 | +0 | 12.000 | 275 |
| runs | roarproof | 279716 | +0 | n/a | 355 |
| runs | croaring-avx2 | 279716 | +0 | 1.000 | 565 |
| runs | croaring-default | 279716 | +0 | 1.000 | 565 |
| runs | roaring-rs | 279716 | +0 | 2.286 | 322 |
| runs | go | 279716 | +0 | 1032.000 | 308 |
| census-income | roarproof | 2246711 | +0 | n/a | 355 |
| census-income | croaring-avx2 | 2246711 | +0 | 1.000 | 591 |
| census-income | croaring-default | 2246711 | +0 | 1.000 | 591 |
| census-income | roaring-rs | 2246711 | +0 | 1.146 | 322 |
| census-income | go | 2246711 | +0 | 5.895 | 308 |
| census-income_srt | roarproof | 455805 | +0 | n/a | 355 |
| census-income_srt | croaring-avx2 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | croaring-default | 455805 | +0 | 1.000 | 614 |
| census-income_srt | roaring-rs | 455805 | +0 | 1.606 | 322 |
| census-income_srt | go | 455805 | +0 | 7.075 | 308 |
| census1881 | roarproof | 1891964 | +0 | n/a | 355 |
| census1881 | croaring-avx2 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default | 1891964 | +0 | 1.000 | 614 |
| census1881 | roaring-rs | 1891964 | +0 | 1.351 | 322 |
| census1881 | go | 1891964 | +0 | 4.290 | 308 |
| census1881_srt | roarproof | 184033 | +0 | n/a | 355 |
| census1881_srt | croaring-avx2 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | croaring-default | 184033 | +0 | 1.000 | 617 |
| census1881_srt | roaring-rs | 184033 | +0 | 1.241 | 322 |
| census1881_srt | go | 184033 | +0 | 10.785 | 308 |
| dimension_003 | roarproof | 268633 | +0 | n/a | 355 |
| dimension_003 | croaring-avx2 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | croaring-default | 268633 | +0 | 1.000 | 634 |
| dimension_003 | roaring-rs | 268633 | +0 | 1.653 | 322 |
| dimension_003 | go | 268633 | +0 | 3.721 | 308 |
| dimension_008 | roarproof | 114002 | +0 | n/a | 355 |
| dimension_008 | croaring-avx2 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | croaring-default | 114002 | +0 | 1.000 | 646 |
| dimension_008 | roaring-rs | 114002 | +0 | 1.616 | 322 |
| dimension_008 | go | 114002 | +0 | 3.617 | 308 |
| dimension_033 | roarproof | 72865 | +0 | n/a | 355 |
| dimension_033 | croaring-avx2 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | croaring-default | 72865 | +0 | 1.000 | 661 |
| dimension_033 | roaring-rs | 72865 | +0 | 1.846 | 322 |
| dimension_033 | go | 72865 | +0 | 13.254 | 308 |
| uscensus2000 | roarproof | 31308 | +0 | n/a | 355 |
| uscensus2000 | croaring-avx2 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | roaring-rs | 31308 | +0 | 1.011 | 322 |
| uscensus2000 | go | 31308 | +0 | 3.255 | 308 |
| weather_sept_85 | roarproof | 8656773 | +0 | n/a | 355 |
| weather_sept_85 | croaring-avx2 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | croaring-default | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | roaring-rs | 8656773 | +0 | 1.081 | 322 |
| weather_sept_85 | go | 8656773 | +0 | 7.025 | 308 |
| weather_sept_85_srt | roarproof | 684777 | +0 | n/a | 355 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | croaring-default | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | roaring-rs | 684777 | +0 | 1.771 | 322 |
| weather_sept_85_srt | go | 684777 | +0 | 12.075 | 308 |
| wikileaks-noquotes | roarproof | 202770 | +0 | n/a | 355 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | roaring-rs | 202770 | +0 | 1.721 | 322 |
| wikileaks-noquotes | go | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes_srt | roarproof | 58726 | +0 | n/a | 355 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +0 | 1.706 | 322 |
| wikileaks-noquotes_srt | go | 58726 | +0 | 10.865 | 308 |

#### 3. Building an index (ns per ID)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 13.7 [13.7–14.0] | 39.9 [39.8–40.0] | 21.5 [21.4–21.6] | 13.2 [13.1–13.5] |
| croaring-avx2 | 4.23 [4.16–4.33] | 5.78 [5.76–5.79] | 4.16 [4.14–4.20] | 4.46 [4.38–4.56] |
| croaring-default | 4.18 [4.10–4.25] | 5.73 [5.65–5.78] | 4.17 [4.10–4.24] | 4.46 [4.39–4.54] |
| roaring-rs | 3.32 [3.29–3.39] | 5.55 [5.54–5.64] | 3.46 [3.42–3.47] | 3.93 [3.84–4.06] |
| go | 3.43 [3.42–3.70] | 6.38 [6.29–6.51] | 3.48 [3.46–3.61] | 3.97 [3.94–4.07] |
| roarproof ÷ fastest library | 4.13× slower | 7.18× slower | 6.22× slower | 3.36× slower |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 355 |
| sparse | croaring-avx2 | 20501214 | +0 | 703546.000 | 879 |
| sparse | croaring-default | 20501214 | +0 | 703546.000 | 879 |
| sparse | roaring-rs | 20501214 | +0 | 457203.286 | 322 |
| sparse | go | 20501214 | +0 | 522804.000 | 308 |
| dense1 | roarproof | 2099208 | +0 | n/a | 355 |
| dense1 | croaring-avx2 | 2099208 | +0 | 5898.000 | 911 |
| dense1 | croaring-default | 2099208 | +0 | 5898.000 | 911 |
| dense1 | roaring-rs | 2099208 | +0 | 3336.286 | 322 |
| dense1 | go | 2099208 | +0 | 4131.000 | 308 |
| runs | roarproof | 279716 | +0 | n/a | 376 |
| runs | croaring-avx2 | 279716 | +0 | 25612.000 | 1040 |
| runs | croaring-default | 279716 | +0 | 25612.000 | 1040 |
| runs | roaring-rs | 279716 | +0 | 19103.286 | 344 |
| runs | go | 279716 | +0 | 19496.000 | 333 |
| census-income | roarproof | 2246711 | +0 | n/a | 376 |
| census-income | croaring-avx2 | 2246711 | +0 | 60.370 | 1066 |
| census-income | croaring-default | 2246711 | +0 | 60.370 | 1040 |
| census-income | roaring-rs | 2246711 | +0 | 36.286 | 344 |
| census-income | go | 2246711 | +0 | 51.425 | 333 |
| census-income_srt | roarproof | 455805 | +0 | n/a | 376 |
| census-income_srt | croaring-avx2 | 455805 | +0 | 59.555 | 1066 |
| census-income_srt | croaring-default | 455805 | +0 | 59.555 | 1063 |
| census-income_srt | roaring-rs | 455805 | +0 | 41.051 | 344 |
| census-income_srt | go | 455805 | +0 | 53.010 | 333 |
| census1881 | roarproof | 1891964 | +0 | n/a | 376 |
| census1881 | croaring-avx2 | 1891964 | +0 | 85.435 | 1066 |
| census1881 | croaring-default | 1891964 | +0 | 85.435 | 1066 |
| census1881 | roaring-rs | 1891964 | +0 | 51.271 | 344 |
| census1881 | go | 1891964 | +0 | 68.400 | 333 |
| census1881_srt | roarproof | 184033 | +0 | n/a | 376 |
| census1881_srt | croaring-avx2 | 184033 | +0 | 93.750 | 1066 |
| census1881_srt | croaring-default | 184033 | +0 | 93.750 | 1066 |
| census1881_srt | roaring-rs | 184033 | +0 | 54.556 | 344 |
| census1881_srt | go | 184033 | +0 | 88.395 | 333 |
| dimension_003 | roarproof | 268633 | +0 | n/a | 376 |
| dimension_003 | croaring-avx2 | 268633 | +0 | 11.380 | 1080 |
| dimension_003 | croaring-default | 268633 | +0 | 11.380 | 1081 |
| dimension_003 | roaring-rs | 268633 | +0 | 7.114 | 344 |
| dimension_003 | go | 268633 | +0 | 14.110 | 333 |
| dimension_008 | roarproof | 114002 | +0 | n/a | 376 |
| dimension_008 | croaring-avx2 | 114002 | +0 | 12.160 | 1091 |
| dimension_008 | croaring-default | 114002 | +0 | 12.160 | 1092 |
| dimension_008 | roaring-rs | 114002 | +0 | 7.512 | 344 |
| dimension_008 | go | 114002 | +0 | 15.677 | 333 |
| dimension_033 | roarproof | 72865 | +0 | n/a | 376 |
| dimension_033 | croaring-avx2 | 72865 | +0 | 155.676 | 1106 |
| dimension_033 | croaring-default | 72865 | +0 | 155.676 | 1106 |
| dimension_033 | roaring-rs | 72865 | +0 | 97.539 | 344 |
| dimension_033 | go | 72865 | +0 | 133.162 | 333 |
| uscensus2000 | roarproof | 31308 | +0 | n/a | 376 |
| uscensus2000 | croaring-avx2 | 31308 | +0 | 35.080 | 1106 |
| uscensus2000 | croaring-default | 31308 | +0 | 35.080 | 1106 |
| uscensus2000 | roaring-rs | 31308 | +0 | 16.586 | 344 |
| uscensus2000 | go | 31308 | +0 | 34.955 | 333 |
| weather_sept_85 | roarproof | 8656773 | +0 | n/a | 376 |
| weather_sept_85 | croaring-avx2 | 8656773 | +0 | 211.070 | 1155 |
| weather_sept_85 | croaring-default | 8656773 | +0 | 211.070 | 1156 |
| weather_sept_85 | roaring-rs | 8656773 | +0 | 122.156 | 344 |
| weather_sept_85 | go | 8656773 | +0 | 159.665 | 333 |
| weather_sept_85_srt | roarproof | 684777 | +0 | n/a | 376 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +0 | 165.380 | 1216 |
| weather_sept_85_srt | croaring-default | 684777 | +0 | 165.380 | 1217 |
| weather_sept_85_srt | roaring-rs | 684777 | +0 | 112.996 | 344 |
| weather_sept_85_srt | go | 684777 | +0 | 137.385 | 333 |
| wikileaks-noquotes | roarproof | 202770 | +0 | n/a | 376 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +0 | 102.650 | 1216 |
| wikileaks-noquotes | croaring-default | 202770 | +0 | 102.650 | 1217 |
| wikileaks-noquotes | roaring-rs | 202770 | +0 | 77.916 | 344 |
| wikileaks-noquotes | go | 202770 | +0 | 96.935 | 333 |
| wikileaks-noquotes_srt | roarproof | 58726 | +0 | n/a | 376 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +0 | 78.030 | 1216 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +0 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +0 | 49.086 | 344 |
| wikileaks-noquotes_srt | go | 58726 | +0 | 75.795 | 333 |
