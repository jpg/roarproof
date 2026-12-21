
Result checks: 4230 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 771 [768–775] | 487 [485–490] | 778 [776–784] | 784 [778–789] | 781 [770–789] |
| croaring-avx2 | 943 [935–947] | 507 [503–508] | 863 [860–870] | 866 [863–875] | 863 [860–870] |
| croaring-default | 2715 [2699–2738] | 461 [458–464] | 2655 [2631–2670] | 2651 [2636–2691] | 2648 [2631–2652] |
| roaring-rs | 2666 [2655–2674] | 694 [690–706] | 2647 [2636–2681] | 2649 [2646–2675] | 2666 [2645–2685] |
| go | 1550 [1544–1569] | 472 [461–518] | 1354 [1350–1368] | 1581 [1569–1585] | 1583 [1569–1599] |
| croaring-avx2-v3 | 938 [932–943] | 502 [498–504] | 869 [862–878] | 866 [861–869] | 864 [861–867] |
| croaring-default-v3 | 2772 [2765–2782] | 459 [459–464] | 2667 [2650–2704] | 2657 [2645–2683] | 2657 [2645–2667] |
| roaring-rs-v3 | 2236 [2217–2249] | 473 [470–476] | 2228 [2217–2238] | 2235 [2220–2243] | 2229 [2219–2253] |
| go-v3 | 1565 [1558–1573] | 471 [463–517] | 1356 [1353–1369] | 1579 [1571–1587] | 1581 [1570–1605] |
| roarproof ÷ fastest | 1.00× | 1.06× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 446 [443–456] | 241 [238–243] | 451 [443–462] | 460 [455–464] | 496 [493–503] |
| croaring-avx2 | 379 [376–382] | 167 [166–171] | 318 [317–321] | 324 [321–328] | 325 [322–328] |
| croaring-default | 279 [272–281] | 62.3 [59.6–67.6] | 250 [240–258] | 238 [234–240] | 246 [243–247] |
| roaring-rs | 798 [796–807] | 706 [702–713] | 795 [788–800] | 793 [783–801] | 803 [798–803] |
| go | 1153 [1145–1156] | 71.2 [67.1–74.4] | 1092 [1084–1118] | 1156 [1148–1177] | 1133 [1125–1144] |
| croaring-avx2-v3 | 384 [379–389] | 169 [167–170] | 322 [318–325] | 324 [318–330] | 323 [319–332] |
| croaring-default-v3 | 282 [276–284] | 68.4 [66.3–72.1] | 253 [250–257] | 241 [236–244] | 239 [238–245] |
| roaring-rs-v3 | 346 [341–351] | 220 [217–221] | 345 [341–358] | 344 [338–348] | 346 [343–351] |
| go-v3 | 1136 [1118–1160] | 70.9 [67.8–76.8] | 1069 [1060–1129] | 1109 [1100–1124] | 1126 [1119–1136] |
| roarproof ÷ fastest | 1.60× | 3.86× | 1.81× | 1.93× | 2.07× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 3438 [3366–3504] | 593 [586–633] | 541 [533–594] | 869 [848–916] | 1647 [1571–1687] | 589 [581–621] | 522 [513–587] | 821 [813–877] | 1604 [1573–1739] | 6.58× |
| census-income_srt | 1064 [1047–1165] | 382 [374–402] | 385 [377–414] | 971 [919–1055] | 674 [654–701] | 382 [377–385] | 400 [384–449] | 882 [864–924] | 678 [668–738] | 2.79× |
| census1881 | 21.8 [21.7–25.7] | 9.95 [9.61–13.87] | 10.1 [9.9–14.1] | 16.6 [16.3–19.2] | 14.3 [12.8–45.0] | 11.9 [11.0–16.8] | 10.1 [9.9–14.2] | 15.4 [15.1–19.2] | 17.3 [13.5–27.6] | 2.19× |
| census1881_srt | 13.7 [13.5–21.6] | 21.6 [20.9–28.9] | 22.5 [21.0–47.6] | 28.5 [23.6–37.3] | 27.6 [24.8–35.7] | 20.9 [19.9–28.9] | 21.9 [20.9–29.5] | 25.6 [24.4–34.3] | 28.7 [25.8–36.6] | 1.00× |
| dimension_003 | 187 [167–234] | 579 [566–676] | 602 [598–704] | 320 [296–335] | 572 [536–625] | 569 [561–623] | 579 [566–670] | 292 [285–381] | 540 [531–557] | 1.00× |
| dimension_008 | 187 [184–198] | 370 [368–404] | 414 [406–453] | 320 [312–355] | 626 [611–716] | 371 [370–384] | 395 [390–463] | 314 [311–321] | 608 [593–649] | 1.00× |
| dimension_033 | 45.6 [40.0–66.0] | 95.9 [89.8–108.2] | 88.9 [86.1–99.1] | 77.7 [75.8–91.2] | 146 [139–173] | 93.6 [89.7–108.8] | 85.2 [83.6–99.4] | 78.3 [74.0–87.9] | 146 [135–170] | 1.00× |
| uscensus2000 | 7.84 [7.68–11.06] | 8.12 [7.72–12.36] | 8.46 [8.20–12.00] | 10.6 [10.4–14.3] | 12.6 [10.3–15.1] | 8.54 [8.24–12.65] | 9.71 [9.45–14.56] | 10.5 [10.5–14.8] | 11.8 [10.8–14.3] | 1.00× |
| weather_sept_85 | 8050 [7923–8373] | 2030 [1908–2143] | 1896 [1882–2237] | 2535 [2521–2739] | 6215 [6164–6406] | 1918 [1858–2107] | 1825 [1769–2067] | 2450 [2380–2656] | 6236 [6147–6428] | 4.41× |
| weather_sept_85_srt | 1056 [1034–1162] | 563 [543–635] | 571 [562–588] | 888 [876–923] | 1004 [993–1152] | 549 [531–609] | 569 [556–650] | 879 [855–926] | 1003 [972–1061] | 1.92× |
| wikileaks-noquotes | 154 [149–178] | 175 [143–177] | 155 [147–175] | 164 [160–178] | 265 [255–305] | 148 [145–160] | 155 [145–187] | 167 [165–174] | 259 [250–301] | 1.04× |
| wikileaks-noquotes_srt | 38.7 [36.4–57.7] | 48.8 [47.0–58.0] | 53.1 [49.5–62.2] | 43.2 [42.1–57.6] | 76.9 [72.9–90.6] | 51.2 [47.2–57.5] | 50.1 [46.3–71.3] | 48.2 [44.1–61.5] | 77.7 [70.2–110.9] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1780 [1722–1857] | 432 [426–481] | 441 [432–458] | 523 [496–572] | 1283 [1270–1346] | 437 [429–765] | 431 [417–502] | 499 [477–544] | 1273 [1234–1372] | 4.13× |
| census-income_srt | 395 [389–462] | 309 [302–350] | 307 [295–314] | 522 [514–545] | 489 [484–550] | 310 [306–333] | 322 [309–355] | 494 [490–560] | 492 [483–512] | 1.28× |
| census1881 | 9.90 [9.87–12.69] | 2.23 [2.19–6.40] | 2.26 [2.13–5.48] | 10.8 [10.6–13.7] | 8.05 [6.92–10.75] | 2.33 [2.19–5.80] | 2.34 [2.23–5.52] | 7.31 [7.25–9.61] | 7.66 [6.50–10.93] | 4.45× |
| census1881_srt | 10.2 [9.9–16.1] | 4.85 [4.74–12.21] | 4.90 [4.59–11.91] | 11.0 [11.0–17.6] | 9.24 [7.19–17.08] | 5.26 [4.74–12.91] | 5.09 [4.82–13.74] | 9.72 [9.51–17.08] | 9.51 [7.47–17.33] | 2.11× |
| dimension_003 | 125 [116–154] | 144 [141–154] | 147 [141–166] | 245 [241–247] | 160 [158–168] | 155 [148–166] | 159 [149–164] | 209 [207–223] | 166 [159–173] | 1.00× |
| dimension_008 | 78.8 [58.3–93.9] | 95.6 [91.3–112.6] | 97.5 [90.1–112.0] | 110 [107–129] | 108 [106–119] | 101 [98–137] | 100 [97–119] | 116 [100–121] | 110 [105–146] | 1.00× |
| dimension_033 | 31.4 [27.9–49.7] | 49.2 [45.4–63.9] | 54.7 [47.6–64.2] | 66.9 [62.0–76.7] | 105 [96–135] | 51.2 [47.0–68.5] | 50.3 [44.2–65.5] | 68.0 [63.4–73.6] | 99.2 [95.5–122.5] | 1.00× |
| uscensus2000 | 7.55 [7.41–10.00] | 2.03 [2.02–4.29] | 2.02 [2.00–4.39] | 8.26 [8.22–10.96] | 3.90 [3.52–7.08] | 1.96 [1.94–4.93] | 2.35 [2.26–5.72] | 6.85 [6.72–9.65] | 3.69 [3.29–7.22] | 3.86× |
| weather_sept_85 | 6303 [6197–6397] | 1632 [1589–1711] | 1637 [1614–1669] | 1795 [1747–1812] | 5458 [5432–5503] | 1597 [1575–1621] | 1582 [1554–1739] | 1822 [1805–1866] | 5370 [5315–5528] | 3.98× |
| weather_sept_85_srt | 465 [461–489] | 458 [455–491] | 448 [439–463] | 534 [513–568] | 739 [723–846] | 437 [435–477] | 457 [447–499] | 518 [511–557] | 732 [709–771] | 1.06× |
| wikileaks-noquotes | 85.1 [81.2–101.4] | 111 [106–125] | 120 [115–133] | 149 [143–160] | 220 [214–235] | 128 [121–133] | 112 [105–122] | 144 [143–154] | 203 [192–243] | 1.00× |
| wikileaks-noquotes_srt | 11.8 [11.5–27.9] | 14.3 [11.2–28.2] | 16.2 [13.2–29.0] | 32.5 [30.2–42.8] | 35.2 [31.1–47.7] | 12.3 [8.7–27.2] | 16.3 [11.8–28.9] | 41.1 [38.1–52.1] | 34.0 [31.3–46.3] | 1.00× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2673 [2616–2720] | 714 [701–739] | 654 [642–724] | 1003 [987–1072] | 1956 [1886–2181] | 704 [697–740] | 666 [646–711] | 923 [883–1007] | 1939 [1898–2118] | 4.09× |
| census-income_srt | 2305 [2270–2365] | 738 [728–837] | 747 [733–761] | 2197 [2149–2288] | 1285 [1239–1331] | 759 [721–839] | 752 [728–857] | 2098 [2087–2200] | 1229 [1218–1280] | 3.12× |
| census1881 | 380 [370–446] | 729 [718–754] | 703 [678–812] | 542 [527–595] | 562 [541–666] | 717 [711–735] | 723 [708–744] | 515 [492–528] | 549 [536–683] | 1.00× |
| census1881_srt | 184 [177–198] | 237 [234–248] | 243 [235–261] | 266 [250–272] | 371 [353–468] | 229 [224–274] | 254 [242–275] | 251 [243–270] | 365 [348–460] | 1.00× |
| dimension_003 | 940 [921–1006] | 1682 [1632–1767] | 1734 [1687–1801] | 1123 [1082–1197] | 3427 [3386–3541] | 1614 [1597–1685] | 1703 [1681–1746] | 1069 [1061–1166] | 3310 [3187–3524] | 1.00× |
| dimension_008 | 692 [663–726] | 708 [692–783] | 721 [714–745] | 479 [475–542] | 1408 [1368–1661] | 695 [668–723] | 740 [732–774] | 480 [470–504] | 1349 [1316–1455] | 1.44× |
| dimension_033 | 278 [269–324] | 242 [233–257] | 255 [250–298] | 313 [302–336] | 469 [432–510] | 242 [236–263] | 255 [245–284] | 314 [301–339] | 453 [438–515] | 1.15× |
| uscensus2000 | 84.6 [81.7–97.7] | 218 [206–243] | 215 [210–220] | 183 [172–190] | 246 [241–311] | 220 [210–244] | 212 [210–218] | 181 [173–207] | 266 [236–297] | 1.00× |
| weather_sept_85 | 8489 [8424–8703] | 2644 [2611–2652] | 2449 [2348–2527] | 4295 [4188–4435] | 7623 [7554–8290] | 2589 [2573–2644] | 2453 [2414–2533] | 3871 [3838–3951] | 7781 [7527–8359] | 3.47× |
| weather_sept_85_srt | 3515 [3500–3587] | 1136 [1107–1225] | 1147 [1130–1189] | 2444 [2390–2535] | 1903 [1841–2001] | 1127 [1109–1193] | 1136 [1111–1210] | 2402 [2326–2410] | 1885 [1822–1951] | 3.12× |
| wikileaks-noquotes | 468 [458–500] | 383 [369–429] | 411 [387–456] | 641 [626–667] | 745 [721–824] | 386 [377–401] | 395 [389–436] | 644 [629–726] | 748 [723–866] | 1.22× |
| wikileaks-noquotes_srt | 213 [201–224] | 214 [205–227] | 226 [218–236] | 378 [348–436] | 389 [369–427] | 222 [201–255] | 227 [215–234] | 367 [362–392] | 351 [343–417] | 1.00× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2756 [2668–2808] | 1015 [975–1040] | 970 [957–1034] | 1759 [1707–1845] | 2050 [1998–2095] | 950 [922–1012] | 917 [891–929] | 1628 [1617–1750] | 1968 [1904–2082] | 3.01× |
| census-income_srt | 2785 [2715–2840] | 801 [777–841] | 782 [762–818] | 4689 [4618–4798] | 2772 [2739–3175] | 759 [746–801] | 771 [759–847] | 4516 [4488–4564] | 2634 [2566–3063] | 3.67× |
| census1881 | 380 [363–421] | 689 [677–793] | 682 [664–721] | 496 [488–568] | 556 [551–616] | 682 [660–739] | 676 [670–704] | 490 [477–539] | 568 [543–600] | 1.00× |
| census1881_srt | 189 [177–221] | 238 [231–261] | 232 [229–250] | 283 [274–334] | 803 [775–901] | 223 [221–244] | 234 [231–246] | 268 [259–277] | 792 [785–925] | 1.00× |
| dimension_003 | 943 [936–1018] | 1739 [1676–1840] | 1759 [1723–1864] | 1147 [1115–1235] | 5930 [5885–6938] | 1683 [1640–1720] | 1679 [1648–1783] | 1129 [1098–1168] | 5986 [5916–6714] | 1.00× |
| dimension_008 | 747 [733–782] | 758 [747–794] | 754 [747–814] | 587 [579–637] | 10433 [10246–10947] | 750 [734–781] | 792 [753–849] | 584 [578–608] | 9263 [9030–10521] | 1.28× |
| dimension_033 | 463 [460–520] | 259 [243–288] | 257 [249–279] | 484 [466–509] | 1921 [1885–2358] | 258 [250–278] | 261 [253–280] | 486 [470–527] | 1898 [1844–2364] | 1.80× |
| uscensus2000 | 84.6 [81.7–96.7] | 210 [207–214] | 203 [200–217] | 185 [172–194] | 248 [241–308] | 212 [210–218] | 209 [205–211] | 178 [174–185] | 252 [237–281] | 1.00× |
| weather_sept_85 | 8403 [8275–8523] | 3647 [3616–3724] | 3719 [3642–3799] | 5206 [5145–5259] | 7730 [7674–7809] | 3270 [3202–3306] | 3276 [3227–3391] | 4871 [4824–4910] | 7135 [7096–7219] | 2.57× |
| weather_sept_85_srt | 4346 [4283–4382] | 1258 [1242–1305] | 1270 [1249–1296] | 4976 [4893–5025] | 5370 [5215–6506] | 1242 [1224–1324] | 1269 [1255–1312] | 4936 [4869–4987] | 5530 [5182–6576] | 3.50× |
| wikileaks-noquotes | 841 [815–890] | 356 [345–360] | 381 [372–402] | 960 [950–1037] | 2685 [2635–2932] | 354 [347–396] | 369 [356–394] | 984 [964–1027] | 2710 [2590–2992] | 2.37× |
| wikileaks-noquotes_srt | 280 [260–307] | 192 [183–199] | 210 [187–230] | 412 [404–470] | 1474 [1409–1561] | 181 [172–199] | 195 [182–214] | 402 [391–467] | 1494 [1451–1588] | 1.55× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 4339 [4263–4379] | 873 [855–957] | 717 [693–777] | 1736 [1674–1743] | 2027 [1985–2072] | 919 [868–939] | 717 [682–757] | 1645 [1602–1670] | 1987 [1959–2014] | 6.05× |
| census-income_srt | 1802 [1763–1852] | 540 [521–592] | 526 [515–595] | 2298 [2228–2362] | 1265 [1228–1355] | 542 [534–564] | 548 [531–564] | 2216 [2158–2312] | 1205 [1192–1277] | 3.42× |
| census1881 | 213 [210–224] | 365 [356–370] | 361 [349–406] | 179 [175–189] | 308 [297–341] | 362 [358–373] | 362 [354–398] | 179 [172–190] | 299 [295–351] | 1.19× |
| census1881_srt | 91.4 [86.6–108.2] | 131 [125–147] | 128 [125–148] | 133 [129–147] | 404 [394–515] | 133 [123–145] | 129 [125–148] | 130 [124–140] | 392 [386–477] | 1.00× |
| dimension_003 | 613 [601–638] | 1162 [1143–1197] | 1189 [1181–1289] | 869 [839–958] | 2898 [2844–2980] | 1183 [1128–1200] | 1126 [1119–1218] | 808 [802–865] | 2818 [2720–2886] | 1.00× |
| dimension_008 | 451 [449–496] | 639 [635–705] | 653 [642–669] | 394 [391–424] | 2416 [2316–2515] | 649 [643–674] | 631 [623–707] | 390 [380–415] | 2402 [2267–2550] | 1.16× |
| dimension_033 | 199 [188–245] | 196 [188–206] | 197 [192–212] | 209 [202–227] | 342 [326–372] | 193 [186–216] | 194 [186–209] | 209 [195–240] | 339 [311–360] | 1.03× |
| uscensus2000 | 46.8 [43.1–53.6] | 103 [101–107] | 97.6 [96.2–104.4] | 92.0 [89.5–103.2] | 150 [140–165] | 101 [97–108] | 99.8 [98.3–119.1] | 92.3 [89.7–114.5] | 147 [131–162] | 1.00× |
| weather_sept_85 | 10111 [10004–10346] | 2408 [2337–2489] | 2217 [2168–2304] | 4308 [4257–4430] | 8223 [8123–8421] | 2344 [2279–2385] | 2209 [2163–2254] | 4329 [4252–4341] | 8083 [7981–8205] | 4.58× |
| weather_sept_85_srt | 2282 [2275–2397] | 920 [905–988] | 940 [923–1061] | 2207 [2131–2237] | 2120 [2036–2155] | 925 [905–940] | 933 [919–971] | 2187 [2177–2283] | 2054 [2027–2131] | 2.48× |
| wikileaks-noquotes | 394 [384–419] | 251 [246–307] | 270 [266–315] | 347 [340–367] | 596 [569–612] | 265 [256–300] | 265 [257–316] | 366 [344–417] | 583 [562–678] | 1.57× |
| wikileaks-noquotes_srt | 117 [109–139] | 117 [110–136] | 129 [120–143] | 121 [113–141] | 311 [292–379] | 124 [109–132] | 122 [118–141] | 115 [110–135] | 301 [281–329] | 1.02× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 1.18 [1.14–1.21] | 2.56 [2.51–2.58] | 1.52 [1.49–1.52] | 1.59 [1.46–1.64] |
| croaring-avx2 | 15.9 [13.5–16.0] | 8.44 [2.84–8.66] | 11.2 [9.9–11.7] | 7.87 [5.83–8.08] |
| croaring-default | 16.0 [13.4–16.1] | 8.34 [2.73–8.58] | 11.4 [9.2–11.6] | 7.47 [5.27–7.72] |
| roaring-rs | 15.3 [12.5–15.3] | 9.24 [6.53–9.43] | 2.38 [2.16–2.48] | 6.07 [5.36–6.20] |
| go | 3.55 [3.10–3.68] | 1.94 [1.92–1.98] | 1.38 [1.16–1.40] | 2.55 [1.91–2.67] |
| croaring-avx2-v3 | 16.2 [14.5–16.2] | 8.50 [2.75–8.67] | 11.5 [7.2–12.3] | 7.72 [5.87–7.93] |
| croaring-default-v3 | 16.0 [12.3–16.2] | 8.38 [2.74–8.68] | 11.2 [9.3–11.4] | 7.69 [5.62–7.87] |
| roaring-rs-v3 | 15.2 [12.4–15.3] | 9.16 [6.51–9.58] | 2.69 [2.60–2.70] | 6.11 [5.16–6.26] |
| go-v3 | 3.58 [3.14–3.66] | 2.01 [1.91–2.06] | 1.33 [1.21–1.38] | 2.56 [1.98–2.68] |
| memcpy | 17.1 [14.9–17.1] | 15.4 [10.8–17.0] | 49.7 [49.6–50.0] | 14.2 [10.5–14.4] |
| roarproof ÷ fastest library | 13.66× slower | 3.62× slower | 7.59× slower | 4.96× slower |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 288 |
| sparse | croaring-avx2 | 20501214 | +0 | 1.000 | 385 |
| sparse | croaring-default | 20501214 | +0 | 1.000 | 385 |
| sparse | roaring-rs | 20501214 | +0 | 1.286 | 184 |
| sparse | go | 20501214 | +0 | 9.000 | 275 |
| sparse | croaring-avx2-v3 | 20501214 | +0 | 1.000 | 385 |
| sparse | croaring-default-v3 | 20501214 | +0 | 1.000 | 385 |
| sparse | roaring-rs-v3 | 20501214 | +0 | 1.286 | 200 |
| sparse | go-v3 | 20501214 | +0 | 9.000 | 275 |
| dense1 | roarproof | 2099208 | +0 | n/a | 288 |
| dense1 | croaring-avx2 | 2099208 | +0 | 1.000 | 437 |
| dense1 | croaring-default | 2099208 | +0 | 1.000 | 437 |
| dense1 | roaring-rs | 2099208 | +0 | 1.286 | 184 |
| dense1 | go | 2099208 | +0 | 12.000 | 275 |
| dense1 | croaring-avx2-v3 | 2099208 | +0 | 1.000 | 437 |
| dense1 | croaring-default-v3 | 2099208 | +0 | 1.000 | 437 |
| dense1 | roaring-rs-v3 | 2099208 | +0 | 1.286 | 200 |
| dense1 | go-v3 | 2099208 | +0 | 12.000 | 275 |
| runs | roarproof | 279716 | +0 | n/a | 380 |
| runs | croaring-avx2 | 279716 | +0 | 1.000 | 565 |
| runs | croaring-default | 279716 | +0 | 1.000 | 565 |
| runs | roaring-rs | 279716 | +0 | 2.286 | 322 |
| runs | go | 279716 | +0 | 1032.000 | 308 |
| runs | croaring-avx2-v3 | 279716 | +0 | 1.000 | 565 |
| runs | croaring-default-v3 | 279716 | +0 | 1.000 | 565 |
| runs | roaring-rs-v3 | 279716 | +0 | 2.286 | 334 |
| runs | go-v3 | 279716 | +0 | 1032.000 | 308 |
| census-income | roarproof | 2246711 | +0 | n/a | 380 |
| census-income | croaring-avx2 | 2246711 | +0 | 1.000 | 591 |
| census-income | croaring-default | 2246711 | +0 | 1.000 | 591 |
| census-income | roaring-rs | 2246711 | +0 | 1.146 | 322 |
| census-income | go | 2246711 | +0 | 5.895 | 308 |
| census-income | croaring-avx2-v3 | 2246711 | +0 | 1.000 | 591 |
| census-income | croaring-default-v3 | 2246711 | +0 | 1.000 | 591 |
| census-income | roaring-rs-v3 | 2246711 | +0 | 1.146 | 334 |
| census-income | go-v3 | 2246711 | +0 | 5.895 | 308 |
| census-income_srt | roarproof | 455805 | +0 | n/a | 380 |
| census-income_srt | croaring-avx2 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | croaring-default | 455805 | +0 | 1.000 | 615 |
| census-income_srt | roaring-rs | 455805 | +0 | 1.606 | 322 |
| census-income_srt | go | 455805 | +0 | 7.075 | 308 |
| census-income_srt | croaring-avx2-v3 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | croaring-default-v3 | 455805 | +0 | 1.000 | 615 |
| census-income_srt | roaring-rs-v3 | 455805 | +0 | 1.606 | 334 |
| census-income_srt | go-v3 | 455805 | +0 | 7.075 | 308 |
| census1881 | roarproof | 1891964 | +0 | n/a | 380 |
| census1881 | croaring-avx2 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default | 1891964 | +0 | 1.000 | 615 |
| census1881 | roaring-rs | 1891964 | +0 | 1.351 | 322 |
| census1881 | go | 1891964 | +0 | 4.290 | 308 |
| census1881 | croaring-avx2-v3 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default-v3 | 1891964 | +0 | 1.000 | 615 |
| census1881 | roaring-rs-v3 | 1891964 | +0 | 1.351 | 334 |
| census1881 | go-v3 | 1891964 | +0 | 4.290 | 308 |
| census1881_srt | roarproof | 184033 | +0 | n/a | 380 |
| census1881_srt | croaring-avx2 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | croaring-default | 184033 | +0 | 1.000 | 617 |
| census1881_srt | roaring-rs | 184033 | +0 | 1.241 | 322 |
| census1881_srt | go | 184033 | +0 | 10.785 | 308 |
| census1881_srt | croaring-avx2-v3 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | croaring-default-v3 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | roaring-rs-v3 | 184033 | +0 | 1.241 | 334 |
| census1881_srt | go-v3 | 184033 | +0 | 10.785 | 308 |
| dimension_003 | roarproof | 268633 | +0 | n/a | 380 |
| dimension_003 | croaring-avx2 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | croaring-default | 268633 | +0 | 1.000 | 634 |
| dimension_003 | roaring-rs | 268633 | +0 | 1.653 | 322 |
| dimension_003 | go | 268633 | +0 | 3.721 | 308 |
| dimension_003 | croaring-avx2-v3 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | croaring-default-v3 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | roaring-rs-v3 | 268633 | +0 | 1.653 | 334 |
| dimension_003 | go-v3 | 268633 | +0 | 3.721 | 308 |
| dimension_008 | roarproof | 114002 | +0 | n/a | 380 |
| dimension_008 | croaring-avx2 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | croaring-default | 114002 | +0 | 1.000 | 646 |
| dimension_008 | roaring-rs | 114002 | +0 | 1.616 | 322 |
| dimension_008 | go | 114002 | +0 | 3.617 | 308 |
| dimension_008 | croaring-avx2-v3 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | croaring-default-v3 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | roaring-rs-v3 | 114002 | +0 | 1.616 | 334 |
| dimension_008 | go-v3 | 114002 | +0 | 3.617 | 308 |
| dimension_033 | roarproof | 72865 | +0 | n/a | 380 |
| dimension_033 | croaring-avx2 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | croaring-default | 72865 | +0 | 1.000 | 662 |
| dimension_033 | roaring-rs | 72865 | +0 | 1.846 | 322 |
| dimension_033 | go | 72865 | +0 | 13.254 | 308 |
| dimension_033 | croaring-avx2-v3 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | croaring-default-v3 | 72865 | +0 | 1.000 | 662 |
| dimension_033 | roaring-rs-v3 | 72865 | +0 | 1.846 | 334 |
| dimension_033 | go-v3 | 72865 | +0 | 13.254 | 308 |
| uscensus2000 | roarproof | 31308 | +0 | n/a | 380 |
| uscensus2000 | croaring-avx2 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default | 31308 | +0 | 1.000 | 662 |
| uscensus2000 | roaring-rs | 31308 | +0 | 1.011 | 322 |
| uscensus2000 | go | 31308 | +0 | 3.255 | 308 |
| uscensus2000 | croaring-avx2-v3 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default-v3 | 31308 | +0 | 1.000 | 662 |
| uscensus2000 | roaring-rs-v3 | 31308 | +0 | 1.011 | 334 |
| uscensus2000 | go-v3 | 31308 | +0 | 3.255 | 308 |
| weather_sept_85 | roarproof | 8656773 | +0 | n/a | 380 |
| weather_sept_85 | croaring-avx2 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | croaring-default | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | roaring-rs | 8656773 | +0 | 1.081 | 322 |
| weather_sept_85 | go | 8656773 | +0 | 7.025 | 308 |
| weather_sept_85 | croaring-avx2-v3 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | croaring-default-v3 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | roaring-rs-v3 | 8656773 | +0 | 1.081 | 334 |
| weather_sept_85 | go-v3 | 8656773 | +0 | 7.025 | 308 |
| weather_sept_85_srt | roarproof | 684777 | +0 | n/a | 380 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | croaring-default | 684777 | +0 | 1.000 | 798 |
| weather_sept_85_srt | roaring-rs | 684777 | +0 | 1.771 | 322 |
| weather_sept_85_srt | go | 684777 | +0 | 12.075 | 308 |
| weather_sept_85_srt | croaring-avx2-v3 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | croaring-default-v3 | 684777 | +0 | 1.000 | 798 |
| weather_sept_85_srt | roaring-rs-v3 | 684777 | +0 | 1.771 | 334 |
| weather_sept_85_srt | go-v3 | 684777 | +0 | 12.075 | 308 |
| wikileaks-noquotes | roarproof | 202770 | +0 | n/a | 380 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default | 202770 | +0 | 1.000 | 798 |
| wikileaks-noquotes | roaring-rs | 202770 | +0 | 1.721 | 322 |
| wikileaks-noquotes | go | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes | croaring-avx2-v3 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default-v3 | 202770 | +0 | 1.000 | 798 |
| wikileaks-noquotes | roaring-rs-v3 | 202770 | +0 | 1.721 | 334 |
| wikileaks-noquotes | go-v3 | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes_srt | roarproof | 58726 | +0 | n/a | 380 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +0 | 1.000 | 798 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +0 | 1.706 | 322 |
| wikileaks-noquotes_srt | go | 58726 | +0 | 10.865 | 308 |
| wikileaks-noquotes_srt | croaring-avx2-v3 | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | croaring-default-v3 | 58726 | +0 | 1.000 | 798 |
| wikileaks-noquotes_srt | roaring-rs-v3 | 58726 | +0 | 1.706 | 334 |
| wikileaks-noquotes_srt | go-v3 | 58726 | +0 | 10.865 | 308 |

#### 3. Building an index (ns per ID)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 6.03 [5.98–6.07] | 6.55 [6.52–6.63] | 8.24 [8.15–8.28] | 7.94 [7.86–8.02] |
| roarproof-encode_sorted | 1.53 [1.48–1.57] | 0.896 [0.884–1.398] | 0.915 [0.888–0.952] | 0.907 [0.868–0.984] |
| roarproof-encode_sorted_checked | 1.80 [1.75–1.84] | 1.24 [1.18–1.27] | 1.40 [1.36–1.44] | 1.18 [1.13–1.25] |
| c-encoder | 0.844 [0.843–0.860] | 0.871 [0.860–1.542] | 1.11 [1.09–1.14] | 0.637 [0.610–0.705] |
| c-encoder-scalar | 0.859 [0.842–0.872] | 1.06 [0.94–1.80] | 1.23 [1.20–1.24] | 0.665 [0.653–0.757] |
| croaring-avx2 | 3.93 [3.83–3.96] | 5.82 [5.62–5.91] | 3.87 [3.85–3.91] | 4.17 [4.11–4.21] |
| croaring-default | 3.90 [3.80–3.94] | 5.69 [5.62–5.86] | 3.85 [3.82–3.88] | 4.18 [4.13–4.25] |
| roaring-rs | 3.11 [3.09–3.15] | 5.77 [5.63–5.82] | 3.17 [3.15–3.19] | 3.67 [3.58–3.89] |
| go | 3.38 [3.32–3.48] | 6.52 [6.49–6.58] | 3.34 [3.31–3.41] | 3.81 [3.77–3.92] |
| croaring-avx2-v3 | 2.98 [2.94–3.02] | 5.52 [5.39–5.68] | 3.10 [3.08–3.12] | 3.49 [3.46–3.52] |
| croaring-default-v3 | 3.08 [3.04–3.17] | 5.64 [5.56–5.84] | 3.15 [3.12–3.24] | 3.51 [3.46–3.55] |
| roaring-rs-v3 | 3.24 [3.19–3.27] | 5.45 [5.29–5.54] | 3.27 [3.25–3.30] | 3.55 [3.52–3.59] |
| go-v3 | 3.39 [3.29–3.45] | 6.34 [6.30–6.40] | 3.38 [3.30–3.39] | 3.80 [3.75–3.91] |
| roarproof ÷ fastest library | 2.03× slower | 1.20× slower | 2.66× slower | 2.28× slower |
| roarproof-encode_sorted ÷ fastest library | 1.95× faster | 6.08× faster | 3.38× faster | 3.84× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 1.66× faster | 4.39× faster | 2.22× faster | 2.96× faster |
| c-encoder ÷ fastest library | 3.52× faster | 6.25× faster | 2.80× faster | 5.48× faster |
| c-encoder-scalar ÷ fastest library | 3.46× faster | 5.16× faster | 2.53× faster | 5.24× faster |
| roarproof-encode_sorted ÷ c-encoder | 1.81× | 1.03× | 0.83× | 1.43× |
| roarproof-encode_sorted ÷ c-encoder-scalar | 1.78× | 0.85× | 0.75× | 1.36× |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 380 |
| sparse | roarproof-encode_sorted | 20501214 | +0 | n/a | 380 |
| sparse | roarproof-encode_sorted_checked | 20501214 | +0 | n/a | 380 |
| sparse | c-encoder | 20501214 | +0 | 1.000 | 59 |
| sparse | c-encoder-scalar | 20501214 | +0 | 1.000 | 59 |
| sparse | croaring-avx2 | 20501214 | +0 | 703546.000 | 880 |
| sparse | croaring-default | 20501214 | +0 | 703546.000 | 880 |
| sparse | roaring-rs | 20501214 | +0 | 457203.286 | 322 |
| sparse | go | 20501214 | +0 | 522804.000 | 308 |
| sparse | croaring-avx2-v3 | 20501214 | +0 | 703546.000 | 880 |
| sparse | croaring-default-v3 | 20501214 | +0 | 703546.000 | 880 |
| sparse | roaring-rs-v3 | 20501214 | +0 | 457203.286 | 334 |
| sparse | go-v3 | 20501214 | +0 | 522804.000 | 308 |
| dense1 | roarproof | 2099208 | +0 | n/a | 380 |
| dense1 | roarproof-encode_sorted | 2099208 | +0 | n/a | 380 |
| dense1 | roarproof-encode_sorted_checked | 2099208 | +0 | n/a | 380 |
| dense1 | c-encoder | 2099208 | +0 | 1.000 | 59 |
| dense1 | c-encoder-scalar | 2099208 | +0 | 1.000 | 59 |
| dense1 | croaring-avx2 | 2099208 | +0 | 5898.000 | 912 |
| dense1 | croaring-default | 2099208 | +0 | 5898.000 | 912 |
| dense1 | roaring-rs | 2099208 | +0 | 3336.286 | 322 |
| dense1 | go | 2099208 | +0 | 4131.000 | 308 |
| dense1 | croaring-avx2-v3 | 2099208 | +0 | 5898.000 | 912 |
| dense1 | croaring-default-v3 | 2099208 | +0 | 5898.000 | 912 |
| dense1 | roaring-rs-v3 | 2099208 | +0 | 3336.286 | 334 |
| dense1 | go-v3 | 2099208 | +0 | 4131.000 | 308 |
| runs | roarproof | 279716 | +0 | n/a | 384 |
| runs | roarproof-encode_sorted | 279716 | +0 | n/a | 384 |
| runs | roarproof-encode_sorted_checked | 279716 | +0 | n/a | 384 |
| runs | c-encoder | 279716 | +0 | 1.000 | 149 |
| runs | c-encoder-scalar | 279716 | +0 | 1.000 | 149 |
| runs | croaring-avx2 | 279716 | +0 | 25612.000 | 1040 |
| runs | croaring-default | 279716 | +0 | 25612.000 | 1040 |
| runs | roaring-rs | 279716 | +0 | 19103.286 | 344 |
| runs | go | 279716 | +0 | 19496.000 | 333 |
| runs | croaring-avx2-v3 | 279716 | +0 | 25612.000 | 1040 |
| runs | croaring-default-v3 | 279716 | +0 | 25612.000 | 1040 |
| runs | roaring-rs-v3 | 279716 | +0 | 19103.286 | 336 |
| runs | go-v3 | 279716 | +0 | 19496.000 | 333 |
| census-income | roarproof | 2246711 | +89 | n/a | 384 |
| census-income | roarproof-encode_sorted | 2246622 | +0 | n/a | 384 |
| census-income | roarproof-encode_sorted_checked | 2246622 | +0 | n/a | 384 |
| census-income | c-encoder | 2246622 | +0 | 1.000 | 149 |
| census-income | c-encoder-scalar | 2246622 | +0 | 1.000 | 149 |
| census-income | croaring-avx2 | 2246711 | +89 | 60.370 | 1066 |
| census-income | croaring-default | 2246711 | +89 | 60.370 | 1040 |
| census-income | roaring-rs | 2246711 | +89 | 36.286 | 344 |
| census-income | go | 2246711 | +89 | 51.425 | 333 |
| census-income | croaring-avx2-v3 | 2246711 | +89 | 60.370 | 1066 |
| census-income | croaring-default-v3 | 2246711 | +89 | 60.370 | 1040 |
| census-income | roaring-rs-v3 | 2246711 | +89 | 36.286 | 336 |
| census-income | go-v3 | 2246711 | +89 | 51.425 | 333 |
| census-income_srt | roarproof | 455805 | +131 | n/a | 384 |
| census-income_srt | roarproof-encode_sorted | 455674 | +0 | n/a | 384 |
| census-income_srt | roarproof-encode_sorted_checked | 455674 | +0 | n/a | 384 |
| census-income_srt | c-encoder | 455674 | +0 | 1.000 | 149 |
| census-income_srt | c-encoder-scalar | 455674 | +0 | 1.000 | 149 |
| census-income_srt | croaring-avx2 | 455805 | +131 | 59.555 | 1066 |
| census-income_srt | croaring-default | 455805 | +131 | 59.555 | 1063 |
| census-income_srt | roaring-rs | 455805 | +131 | 41.051 | 344 |
| census-income_srt | go | 455805 | +131 | 53.010 | 333 |
| census-income_srt | croaring-avx2-v3 | 455805 | +131 | 59.555 | 1066 |
| census-income_srt | croaring-default-v3 | 455805 | +131 | 59.555 | 1063 |
| census-income_srt | roaring-rs-v3 | 455805 | +131 | 41.051 | 336 |
| census-income_srt | go-v3 | 455805 | +131 | 53.010 | 333 |
| census1881 | roarproof | 1891964 | +387 | n/a | 384 |
| census1881 | roarproof-encode_sorted | 1891577 | +0 | n/a | 384 |
| census1881 | roarproof-encode_sorted_checked | 1891577 | +0 | n/a | 384 |
| census1881 | c-encoder | 1891577 | +0 | 1.000 | 149 |
| census1881 | c-encoder-scalar | 1891577 | +0 | 1.000 | 149 |
| census1881 | croaring-avx2 | 1891964 | +387 | 85.435 | 1066 |
| census1881 | croaring-default | 1891964 | +387 | 85.435 | 1066 |
| census1881 | roaring-rs | 1891964 | +387 | 51.271 | 344 |
| census1881 | go | 1891964 | +387 | 68.400 | 333 |
| census1881 | croaring-avx2-v3 | 1891964 | +387 | 85.435 | 1066 |
| census1881 | croaring-default-v3 | 1891964 | +387 | 85.435 | 1066 |
| census1881 | roaring-rs-v3 | 1891964 | +387 | 51.271 | 336 |
| census1881 | go-v3 | 1891964 | +387 | 68.400 | 333 |
| census1881_srt | roarproof | 184033 | +447 | n/a | 384 |
| census1881_srt | roarproof-encode_sorted | 183586 | +0 | n/a | 384 |
| census1881_srt | roarproof-encode_sorted_checked | 183586 | +0 | n/a | 384 |
| census1881_srt | c-encoder | 183586 | +0 | 1.000 | 149 |
| census1881_srt | c-encoder-scalar | 183586 | +0 | 1.000 | 149 |
| census1881_srt | croaring-avx2 | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | croaring-default | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | roaring-rs | 184033 | +447 | 54.556 | 344 |
| census1881_srt | go | 184033 | +447 | 88.395 | 333 |
| census1881_srt | croaring-avx2-v3 | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | croaring-default-v3 | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | roaring-rs-v3 | 184033 | +447 | 54.556 | 336 |
| census1881_srt | go-v3 | 184033 | +447 | 88.395 | 333 |
| dimension_003 | roarproof | 268633 | +23359 | n/a | 384 |
| dimension_003 | roarproof-encode_sorted | 245274 | +0 | n/a | 384 |
| dimension_003 | roarproof-encode_sorted_checked | 245274 | +0 | n/a | 384 |
| dimension_003 | c-encoder | 245274 | +0 | 1.000 | 149 |
| dimension_003 | c-encoder-scalar | 245274 | +0 | 1.000 | 149 |
| dimension_003 | croaring-avx2 | 268633 | +23359 | 11.380 | 1080 |
| dimension_003 | croaring-default | 268633 | +23359 | 11.380 | 1081 |
| dimension_003 | roaring-rs | 268633 | +23359 | 7.114 | 344 |
| dimension_003 | go | 268633 | +23359 | 14.110 | 333 |
| dimension_003 | croaring-avx2-v3 | 268633 | +23359 | 11.380 | 1080 |
| dimension_003 | croaring-default-v3 | 268633 | +23359 | 11.380 | 1081 |
| dimension_003 | roaring-rs-v3 | 268633 | +23359 | 7.114 | 336 |
| dimension_003 | go-v3 | 268633 | +23359 | 14.110 | 333 |
| dimension_008 | roarproof | 114002 | +10602 | n/a | 384 |
| dimension_008 | roarproof-encode_sorted | 103400 | +0 | n/a | 384 |
| dimension_008 | roarproof-encode_sorted_checked | 103400 | +0 | n/a | 384 |
| dimension_008 | c-encoder | 103400 | +0 | 1.000 | 149 |
| dimension_008 | c-encoder-scalar | 103400 | +0 | 1.000 | 149 |
| dimension_008 | croaring-avx2 | 114002 | +10602 | 12.160 | 1091 |
| dimension_008 | croaring-default | 114002 | +10602 | 12.160 | 1092 |
| dimension_008 | roaring-rs | 114002 | +10602 | 7.512 | 344 |
| dimension_008 | go | 114002 | +10602 | 15.677 | 333 |
| dimension_008 | croaring-avx2-v3 | 114002 | +10602 | 12.160 | 1091 |
| dimension_008 | croaring-default-v3 | 114002 | +10602 | 12.160 | 1092 |
| dimension_008 | roaring-rs-v3 | 114002 | +10602 | 7.512 | 336 |
| dimension_008 | go-v3 | 114002 | +10602 | 15.677 | 333 |
| dimension_033 | roarproof | 72865 | +109 | n/a | 384 |
| dimension_033 | roarproof-encode_sorted | 72756 | +0 | n/a | 384 |
| dimension_033 | roarproof-encode_sorted_checked | 72756 | +0 | n/a | 384 |
| dimension_033 | c-encoder | 72756 | +0 | 1.000 | 149 |
| dimension_033 | c-encoder-scalar | 72756 | +0 | 1.000 | 149 |
| dimension_033 | croaring-avx2 | 72865 | +109 | 155.676 | 1106 |
| dimension_033 | croaring-default | 72865 | +109 | 155.676 | 1107 |
| dimension_033 | roaring-rs | 72865 | +109 | 97.539 | 344 |
| dimension_033 | go | 72865 | +109 | 133.162 | 333 |
| dimension_033 | croaring-avx2-v3 | 72865 | +109 | 155.676 | 1106 |
| dimension_033 | croaring-default-v3 | 72865 | +109 | 155.676 | 1107 |
| dimension_033 | roaring-rs-v3 | 72865 | +109 | 97.539 | 336 |
| dimension_033 | go-v3 | 72865 | +109 | 133.162 | 333 |
| uscensus2000 | roarproof | 31308 | +704 | n/a | 384 |
| uscensus2000 | roarproof-encode_sorted | 30604 | +0 | n/a | 384 |
| uscensus2000 | roarproof-encode_sorted_checked | 30604 | +0 | n/a | 384 |
| uscensus2000 | c-encoder | 30604 | +0 | 1.000 | 149 |
| uscensus2000 | c-encoder-scalar | 30604 | +0 | 1.000 | 149 |
| uscensus2000 | croaring-avx2 | 31308 | +704 | 35.080 | 1106 |
| uscensus2000 | croaring-default | 31308 | +704 | 35.080 | 1107 |
| uscensus2000 | roaring-rs | 31308 | +704 | 16.586 | 344 |
| uscensus2000 | go | 31308 | +704 | 34.955 | 333 |
| uscensus2000 | croaring-avx2-v3 | 31308 | +704 | 35.080 | 1106 |
| uscensus2000 | croaring-default-v3 | 31308 | +704 | 35.080 | 1107 |
| uscensus2000 | roaring-rs-v3 | 31308 | +704 | 16.586 | 336 |
| uscensus2000 | go-v3 | 31308 | +704 | 34.955 | 333 |
| weather_sept_85 | roarproof | 8656773 | +7 | n/a | 384 |
| weather_sept_85 | roarproof-encode_sorted | 8656766 | +0 | n/a | 384 |
| weather_sept_85 | roarproof-encode_sorted_checked | 8656766 | +0 | n/a | 384 |
| weather_sept_85 | c-encoder | 8656766 | +0 | 1.000 | 149 |
| weather_sept_85 | c-encoder-scalar | 8656766 | +0 | 1.000 | 149 |
| weather_sept_85 | croaring-avx2 | 8656773 | +7 | 211.070 | 1155 |
| weather_sept_85 | croaring-default | 8656773 | +7 | 211.070 | 1156 |
| weather_sept_85 | roaring-rs | 8656773 | +7 | 122.156 | 344 |
| weather_sept_85 | go | 8656773 | +7 | 159.665 | 333 |
| weather_sept_85 | croaring-avx2-v3 | 8656773 | +7 | 211.070 | 1155 |
| weather_sept_85 | croaring-default-v3 | 8656773 | +7 | 211.070 | 1156 |
| weather_sept_85 | roaring-rs-v3 | 8656773 | +7 | 122.156 | 336 |
| weather_sept_85 | go-v3 | 8656773 | +7 | 159.665 | 333 |
| weather_sept_85_srt | roarproof | 684777 | +15 | n/a | 384 |
| weather_sept_85_srt | roarproof-encode_sorted | 684762 | +0 | n/a | 384 |
| weather_sept_85_srt | roarproof-encode_sorted_checked | 684762 | +0 | n/a | 384 |
| weather_sept_85_srt | c-encoder | 684762 | +0 | 1.000 | 149 |
| weather_sept_85_srt | c-encoder-scalar | 684762 | +0 | 1.000 | 149 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | croaring-default | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | roaring-rs | 684777 | +15 | 112.996 | 344 |
| weather_sept_85_srt | go | 684777 | +15 | 137.385 | 333 |
| weather_sept_85_srt | croaring-avx2-v3 | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | croaring-default-v3 | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | roaring-rs-v3 | 684777 | +15 | 112.996 | 336 |
| weather_sept_85_srt | go-v3 | 684777 | +15 | 137.385 | 333 |
| wikileaks-noquotes | roarproof | 202770 | +196 | n/a | 384 |
| wikileaks-noquotes | roarproof-encode_sorted | 202574 | +0 | n/a | 384 |
| wikileaks-noquotes | roarproof-encode_sorted_checked | 202574 | +0 | n/a | 384 |
| wikileaks-noquotes | c-encoder | 202574 | +0 | 1.000 | 149 |
| wikileaks-noquotes | c-encoder-scalar | 202574 | +0 | 1.000 | 149 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | croaring-default | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | roaring-rs | 202770 | +196 | 77.916 | 344 |
| wikileaks-noquotes | go | 202770 | +196 | 96.935 | 333 |
| wikileaks-noquotes | croaring-avx2-v3 | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | croaring-default-v3 | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | roaring-rs-v3 | 202770 | +196 | 77.916 | 336 |
| wikileaks-noquotes | go-v3 | 202770 | +196 | 96.935 | 333 |
| wikileaks-noquotes_srt | roarproof | 58726 | +229 | n/a | 384 |
| wikileaks-noquotes_srt | roarproof-encode_sorted | 58497 | +0 | n/a | 384 |
| wikileaks-noquotes_srt | roarproof-encode_sorted_checked | 58497 | +0 | n/a | 384 |
| wikileaks-noquotes_srt | c-encoder | 58497 | +0 | 1.000 | 149 |
| wikileaks-noquotes_srt | c-encoder-scalar | 58497 | +0 | 1.000 | 149 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +229 | 49.086 | 344 |
| wikileaks-noquotes_srt | go | 58726 | +229 | 75.795 | 333 |
| wikileaks-noquotes_srt | croaring-avx2-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs-v3 | 58726 | +229 | 49.086 | 336 |
| wikileaks-noquotes_srt | go-v3 | 58726 | +229 | 75.795 | 333 |
