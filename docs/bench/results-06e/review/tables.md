
Result checks: 4050 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 847 [846–849] | 524 [523–527] | 837 [837–840] | 845 [843–847] | 844 [842–846] |
| croaring-avx2 | 936 [933–939] | 509 [508–510] | 862 [859–865] | 866 [862–868] | 867 [863–869] |
| croaring-default | 2689 [2680–2694] | 465 [463–469] | 2615 [2611–2632] | 2611 [2601–2615] | 2611 [2600–2617] |
| roaring-rs | 2636 [2629–2659] | 700 [692–707] | 2607 [2601–2624] | 2608 [2603–2615] | 2606 [2602–2609] |
| go | 1592 [1579–1598] | 479 [468–521] | 1383 [1374–1391] | 1585 [1562–1587] | 1574 [1552–1602] |
| croaring-avx2-v3 | 940 [935–945] | 506 [505–509] | 865 [864–867] | 866 [863–870] | 862 [859–865] |
| croaring-default-v3 | 2703 [2697–2720] | 465 [464–466] | 2634 [2631–2639] | 2631 [2629–2665] | 2658 [2646–2666] |
| roaring-rs-v3 | 2239 [2221–2254] | 480 [477–481] | 2238 [2223–2243] | 2216 [2211–2241] | 2219 [2210–2220] |
| go-v3 | 1576 [1569–1589] | 475 [466–482] | 1381 [1376–1386] | 1606 [1600–1621] | 1620 [1609–1626] |
| roarproof ÷ fastest | 1.00× | 1.13× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 252 [251–256] | 189 [186–191] | 252 [249–255] | 253 [249–255] | 253 [249–255] |
| croaring-avx2 | 384 [379–390] | 168 [165–169] | 334 [332–339] | 323 [321–326] | 324 [324–327] |
| croaring-default | 275 [273–276] | 62.6 [59.6–66.6] | 239 [237–246] | 240 [237–244] | 244 [240–252] |
| roaring-rs | 782 [780–790] | 687 [685–690] | 779 [777–789] | 782 [774–788] | 783 [776–791] |
| go | 1151 [1139–1159] | 67.8 [65.1–69.7] | 1076 [1068–1096] | 1129 [1125–1184] | 1156 [1154–1162] |
| croaring-avx2-v3 | 378 [372–382] | 168 [163–170] | 318 [306–321] | 320 [318–326] | 316 [313–322] |
| croaring-default-v3 | 283 [276–286] | 66.7 [62.4–68.9] | 252 [250–258] | 240 [234–242] | 242 [239–246] |
| roaring-rs-v3 | 339 [335–344] | 216 [212–219] | 344 [340–347] | 339 [335–344] | 341 [337–343] |
| go-v3 | 1166 [1150–1174] | 66.5 [63.3–75.4] | 1123 [1108–1136] | 1183 [1174–1193] | 1171 [1165–1176] |
| roarproof ÷ fastest | 1.00× | 3.02× | 1.05× | 1.06× | 1.05× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2907 [2812–2942] | 591 [588–665] | 535 [523–602] | 856 [828–869] | 1614 [1572–1691] | 580 [568–618] | 529 [522–576] | 802 [787–854] | 1601 [1550–1681] | 5.50× |
| census-income_srt | 977 [958–1045] | 385 [379–415] | 374 [372–417] | 923 [886–989] | 680 [675–706] | 387 [377–414] | 399 [381–468] | 883 [842–908] | 698 [677–747] | 2.61× |
| census1881 | 19.9 [19.8–23.4] | 9.70 [9.60–13.80] | 10.2 [9.9–14.3] | 18.0 [15.2–22.5] | 15.7 [13.6–25.7] | 9.68 [9.48–13.87] | 10.0 [9.9–13.5] | 15.6 [15.1–18.8] | 19.0 [12.7–26.3] | 2.06× |
| census1881_srt | 13.5 [13.2–22.2] | 21.9 [19.9–29.6] | 21.5 [20.8–29.3] | 23.6 [23.1–29.9] | 29.7 [24.8–35.9] | 20.0 [19.4–28.4] | 21.4 [20.5–29.6] | 23.6 [23.1–37.6] | 30.0 [25.5–35.8] | 1.00× |
| dimension_003 | 191 [189–220] | 568 [560–612] | 606 [589–666] | 292 [285–340] | 555 [534–659] | 558 [551–640] | 595 [570–676] | 294 [282–330] | 540 [533–592] | 1.00× |
| dimension_008 | 180 [179–188] | 368 [367–372] | 413 [404–491] | 298 [297–353] | 637 [611–726] | 373 [363–408] | 405 [397–418] | 309 [303–322] | 598 [588–665] | 1.00× |
| dimension_033 | 48.9 [45.4–62.3] | 81.7 [79.3–94.1] | 83.6 [81.3–96.0] | 77.3 [75.4–88.4] | 145 [135–149] | 82.9 [79.0–96.2] | 92.5 [86.0–100.1] | 76.4 [72.0–88.1] | 145 [135–149] | 1.00× |
| uscensus2000 | 7.49 [7.44–10.80] | 9.68 [8.46–12.12] | 8.45 [8.16–12.46] | 10.2 [10.1–13.8] | 11.1 [10.7–17.1] | 9.87 [7.96–14.52] | 7.87 [7.72–11.92] | 10.2 [10.2–14.4] | 11.6 [10.9–15.4] | 1.00× |
| weather_sept_85 | 5781 [5756–5950] | 1991 [1959–2100] | 1878 [1825–2036] | 2544 [2516–2647] | 6336 [6216–6572] | 1894 [1859–2097] | 1858 [1799–2009] | 2464 [2382–2505] | 6200 [6085–6451] | 3.11× |
| weather_sept_85_srt | 969 [955–1048] | 557 [536–584] | 557 [538–572] | 863 [853–909] | 992 [970–1061] | 540 [531–569] | 565 [549–588] | 877 [849–953] | 994 [968–1033] | 1.80× |
| wikileaks-noquotes | 160 [133–179] | 144 [139–153] | 153 [141–160] | 170 [160–200] | 258 [248–309] | 143 [139–159] | 153 [147–168] | 162 [161–197] | 264 [256–274] | 1.12× |
| wikileaks-noquotes_srt | 33.4 [31.5–49.0] | 49.3 [48.6–57.3] | 52.7 [50.2–61.7] | 43.8 [41.1–67.8] | 87.3 [73.2–91.5] | 48.7 [47.6–56.9] | 50.5 [46.9–58.8] | 46.9 [44.4–61.6] | 81.6 [74.0–96.7] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1220 [1218–1316] | 424 [423–433] | 431 [427–470] | 489 [480–561] | 1290 [1264–1425] | 418 [409–482] | 432 [424–456] | 498 [469–509] | 1265 [1241–1333] | 2.92× |
| census-income_srt | 334 [331–339] | 306 [301–353] | 305 [297–321] | 501 [492–573] | 490 [485–553] | 304 [292–311] | 320 [305–357] | 505 [488–519] | 486 [480–551] | 1.10× |
| census1881 | 10.0 [10.0–11.8] | 2.24 [2.21–6.40] | 2.26 [2.14–6.45] | 10.4 [10.3–12.2] | 7.03 [6.29–10.71] | 2.13 [2.03–6.07] | 2.60 [2.57–6.83] | 7.48 [7.44–9.71] | 7.39 [6.61–11.35] | 4.73× |
| census1881_srt | 9.98 [9.83–16.21] | 4.95 [4.74–12.33] | 5.10 [4.55–12.15] | 10.6 [10.5–17.0] | 7.63 [7.33–15.78] | 4.78 [4.45–12.97] | 5.76 [5.10–12.98] | 9.17 [8.96–16.54] | 7.76 [7.16–19.74] | 2.09× |
| dimension_003 | 128 [119–145] | 145 [135–157] | 159 [147–176] | 227 [224–241] | 163 [157–172] | 143 [140–156] | 155 [147–170] | 205 [202–216] | 164 [161–171] | 1.00× |
| dimension_008 | 75.3 [71.6–92.4] | 98.6 [91.0–115.1] | 104 [99–115] | 117 [111–126] | 109 [105–122] | 99.6 [95.3–115.1] | 103 [99–118] | 107 [99–121] | 109 [108–121] | 1.00× |
| dimension_033 | 37.4 [33.9–48.8] | 48.5 [44.6–61.6] | 60.9 [47.3–71.4] | 64.6 [60.3–72.4] | 104 [96–122] | 57.2 [53.5–63.7] | 57.0 [54.8–63.8] | 69.0 [62.1–73.4] | 113 [99–121] | 1.00× |
| uscensus2000 | 7.06 [7.03–9.84] | 2.44 [2.39–5.23] | 2.00 [1.97–4.67] | 8.09 [7.94–10.52] | 3.50 [3.34–7.35] | 1.94 [1.91–4.40] | 1.93 [1.91–4.91] | 6.92 [6.81–9.87] | 4.01 [3.27–7.29] | 3.66× |
| weather_sept_85 | 3889 [3865–3956] | 1646 [1603–1707] | 1615 [1584–1693] | 1797 [1771–1872] | 5499 [5385–5532] | 1583 [1558–1672] | 1607 [1573–1680] | 1821 [1781–1913] | 5347 [5275–5475] | 2.46× |
| weather_sept_85_srt | 416 [407–466] | 442 [430–498] | 434 [429–471] | 533 [523–549] | 737 [723–856] | 444 [434–506] | 444 [443–469] | 529 [521–573] | 722 [704–776] | 1.00× |
| wikileaks-noquotes | 77.7 [72.2–96.4] | 114 [109–128] | 125 [114–133] | 142 [139–152] | 199 [195–211] | 139 [110–151] | 111 [106–129] | 143 [142–148] | 203 [191–218] | 1.00× |
| wikileaks-noquotes_srt | 11.9 [11.0–26.5] | 13.9 [11.4–27.3] | 12.1 [8.8–27.1] | 32.8 [30.1–40.7] | 33.7 [31.6–47.6] | 13.2 [9.6–27.4] | 14.1 [9.9–34.6] | 35.5 [33.1–43.6] | 35.1 [31.1–48.5] | 1.00× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2534 [2480–2600] | 708 [701–808] | 645 [633–750] | 977 [963–1064] | 1965 [1920–2115] | 703 [684–767] | 673 [655–703] | 883 [876–913] | 1983 [1944–2131] | 3.93× |
| census-income_srt | 2272 [2214–2315] | 747 [723–817] | 721 [717–751] | 2148 [2131–2238] | 1243 [1210–1312] | 748 [724–835] | 748 [726–765] | 2119 [2067–2167] | 1263 [1228–1283] | 3.15× |
| census1881 | 385 [360–422] | 708 [700–781] | 729 [683–771] | 509 [503–556] | 560 [544–695] | 728 [719–761] | 737 [717–787] | 536 [495–559] | 560 [542–657] | 1.00× |
| census1881_srt | 177 [169–200] | 244 [229–261] | 243 [233–283] | 264 [249–268] | 377 [364–457] | 230 [227–273] | 247 [233–259] | 240 [229–269] | 352 [345–463] | 1.00× |
| dimension_003 | 863 [858–902] | 1652 [1621–1753] | 1714 [1682–1794] | 1071 [1054–1126] | 3435 [3334–3455] | 1597 [1586–1670] | 1695 [1671–1758] | 1078 [1059–1153] | 3269 [3247–3362] | 1.00× |
| dimension_008 | 634 [631–719] | 707 [697–739] | 726 [721–804] | 463 [461–554] | 1425 [1395–1520] | 706 [683–734] | 736 [734–815] | 467 [463–513] | 1432 [1338–1479] | 1.37× |
| dimension_033 | 279 [264–315] | 246 [237–285] | 249 [244–267] | 311 [304–340] | 478 [449–495] | 257 [236–266] | 262 [239–286] | 310 [300–367] | 460 [436–523] | 1.13× |
| uscensus2000 | 86.2 [83.0–95.5] | 207 [203–216] | 206 [202–214] | 177 [170–216] | 244 [242–310] | 212 [208–215] | 206 [205–214] | 181 [168–206] | 251 [238–299] | 1.00× |
| weather_sept_85 | 8238 [8098–8332] | 2628 [2549–2695] | 2421 [2321–2454] | 4310 [4237–4332] | 7635 [7517–8163] | 2594 [2521–2681] | 2424 [2379–2449] | 3872 [3850–3927] | 7652 [7490–8360] | 3.40× |
| weather_sept_85_srt | 3390 [3303–3420] | 1159 [1138–1180] | 1135 [1109–1205] | 2447 [2389–2450] | 1895 [1851–1949] | 1136 [1120–1206] | 1149 [1128–1195] | 2404 [2329–2441] | 1888 [1857–1976] | 2.99× |
| wikileaks-noquotes | 454 [448–511] | 385 [371–394] | 387 [375–433] | 636 [628–688] | 734 [720–856] | 386 [375–390] | 405 [389–429] | 644 [619–710] | 739 [722–835] | 1.18× |
| wikileaks-noquotes_srt | 202 [190–228] | 213 [205–229] | 224 [213–270] | 366 [362–377] | 370 [353–756] | 212 [201–270] | 230 [214–274] | 385 [364–397] | 369 [354–397] | 1.00× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2647 [2561–2696] | 988 [969–1077] | 954 [934–1031] | 1702 [1665–1754] | 2064 [2033–2162] | 901 [890–1005] | 921 [900–959] | 1651 [1596–1688] | 1947 [1905–2059] | 2.94× |
| census-income_srt | 2668 [2632–2747] | 781 [773–866] | 765 [751–849] | 4546 [4505–4673] | 2791 [2668–3236] | 746 [723–845] | 770 [751–843] | 4533 [4485–4602] | 2592 [2528–3136] | 3.58× |
| census1881 | 364 [362–382] | 670 [662–721] | 686 [667–755] | 485 [476–556] | 565 [551–596] | 675 [668–743] | 673 [659–726] | 491 [481–553] | 564 [556–610] | 1.00× |
| census1881_srt | 175 [166–190] | 242 [237–243] | 243 [230–253] | 278 [264–284] | 795 [778–875] | 235 [227–246] | 240 [232–247] | 261 [257–307] | 806 [794–872] | 1.00× |
| dimension_003 | 874 [866–942] | 1699 [1661–1855] | 1783 [1699–1881] | 1113 [1091–1153] | 6078 [5930–7310] | 1680 [1629–1806] | 1713 [1652–1747] | 1095 [1073–1148] | 6153 [6032–7082] | 1.00× |
| dimension_008 | 725 [710–786] | 742 [742–801] | 742 [741–824] | 566 [564–657] | 10243 [9589–11505] | 749 [728–759] | 756 [751–807] | 577 [567–636] | 10933 [10682–12194] | 1.28× |
| dimension_033 | 461 [446–575] | 258 [245–269] | 264 [255–290] | 481 [470–514] | 1887 [1846–2459] | 249 [242–259] | 261 [255–270] | 476 [466–550] | 1917 [1854–2518] | 1.85× |
| uscensus2000 | 107 [84–115] | 210 [208–217] | 202 [201–208] | 176 [173–188] | 255 [241–288] | 217 [216–237] | 211 [203–237] | 174 [167–190] | 247 [236–272] | 1.00× |
| weather_sept_85 | 8126 [8051–8208] | 3696 [3639–3713] | 3653 [3633–3698] | 5089 [5062–5191] | 7637 [7592–7756] | 3268 [3245–3278] | 3265 [3242–3308] | 4836 [4808–4885] | 7248 [7138–7383] | 2.49× |
| weather_sept_85_srt | 4213 [4148–4271] | 1285 [1265–1298] | 1237 [1229–1277] | 4896 [4868–4938] | 5403 [5241–6834] | 1238 [1217–1354] | 1256 [1230–1337] | 4896 [4849–5074] | 5568 [5232–6645] | 3.41× |
| wikileaks-noquotes | 796 [789–859] | 370 [348–391] | 368 [353–431] | 953 [941–992] | 2713 [2654–2866] | 349 [343–381] | 366 [359–376] | 969 [941–990] | 2751 [2683–3268] | 2.28× |
| wikileaks-noquotes_srt | 254 [249–287] | 189 [181–217] | 196 [188–218] | 422 [408–431] | 1472 [1412–1593] | 184 [174–194] | 187 [179–204] | 407 [396–429] | 1514 [1438–1732] | 1.38× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 3518 [3443–3576] | 870 [853–932] | 719 [687–811] | 1666 [1629–1743] | 1987 [1930–2110] | 870 [854–918] | 714 [702–809] | 1615 [1594–1717] | 1986 [1952–2070] | 4.93× |
| census-income_srt | 1698 [1650–1768] | 536 [519–596] | 531 [514–577] | 2230 [2178–2259] | 1232 [1195–1309] | 549 [524–609] | 541 [518–583] | 2232 [2165–2254] | 1245 [1165–1339] | 3.20× |
| census1881 | 211 [196–223] | 359 [354–404] | 370 [354–419] | 177 [173–187] | 318 [309–343] | 374 [358–406] | 359 [345–401] | 179 [174–204] | 307 [301–315] | 1.20× |
| census1881_srt | 85.5 [80.2–111.4] | 129 [124–143] | 135 [125–151] | 131 [128–142] | 404 [391–431] | 125 [121–147] | 137 [125–148] | 124 [119–140] | 395 [392–434] | 1.00× |
| dimension_003 | 575 [572–688] | 1146 [1132–1188] | 1174 [1163–1396] | 831 [813–926] | 2881 [2822–3038] | 1128 [1107–1222] | 1158 [1152–1264] | 790 [788–838] | 2818 [2701–2869] | 1.00× |
| dimension_008 | 447 [437–469] | 644 [628–710] | 643 [642–690] | 384 [381–400] | 2408 [2308–2532] | 637 [631–680] | 640 [638–673] | 387 [375–440] | 2338 [2307–2720] | 1.16× |
| dimension_033 | 185 [178–204] | 192 [189–205] | 199 [192–210] | 197 [192–218] | 342 [331–354] | 198 [184–208] | 215 [202–229] | 212 [197–221] | 340 [313–410] | 1.00× |
| uscensus2000 | 40.4 [39.4–52.3] | 104 [97–119] | 95.8 [94.5–103.0] | 92.2 [89.1–103.0] | 143 [136–153] | 106 [98–126] | 101 [97–106] | 93.1 [88.3–99.4] | 141 [131–161] | 1.00× |
| weather_sept_85 | 5575 [5492–5856] | 2375 [2321–2453] | 2169 [2109–2211] | 4205 [4197–4259] | 8328 [8209–8400] | 2312 [2257–2381] | 2170 [2099–2288] | 4322 [4233–4344] | 8075 [7987–8176] | 2.57× |
| weather_sept_85_srt | 2189 [2131–2251] | 933 [908–1028] | 914 [905–937] | 2193 [2136–2225] | 2118 [2027–2346] | 917 [903–936] | 933 [921–1009] | 2179 [2158–2238] | 2115 [2035–2165] | 2.40× |
| wikileaks-noquotes | 398 [381–461] | 250 [246–268] | 271 [262–297] | 348 [346–391] | 611 [582–634] | 273 [249–287] | 265 [254–292] | 355 [350–422] | 603 [586–632] | 1.59× |
| wikileaks-noquotes_srt | 121 [106–133] | 120 [113–137] | 128 [116–165] | 123 [114–136] | 285 [284–313] | 113 [109–135] | 136 [129–153] | 125 [117–142] | 305 [276–322] | 1.08× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 14.4 [11.2–14.4] | 7.97 [5.99–8.19] | 6.84 [6.16–6.93] | 6.97 [4.73–7.30] |
| croaring-avx2 | 16.3 [14.7–16.3] | 8.52 [2.75–8.63] | 10.7 [9.3–10.8] | 7.83 [5.93–8.14] |
| croaring-default | 16.0 [14.5–16.1] | 8.49 [2.93–8.55] | 11.9 [9.3–12.0] | 7.64 [6.18–7.83] |
| roaring-rs | 15.2 [12.7–15.3] | 9.42 [7.22–9.62] | 2.45 [2.40–2.47] | 6.06 [5.03–6.21] |
| go | 3.53 [2.98–3.59] | 1.97 [1.88–1.99] | 1.28 [1.12–1.34] | 2.50 [1.91–2.64] |
| croaring-avx2-v3 | 16.0 [14.3–16.2] | 8.55 [2.88–8.76] | 12.2 [10.5–12.5] | 7.83 [6.36–8.10] |
| croaring-default-v3 | 15.7 [13.7–16.1] | 8.51 [2.88–8.69] | 11.4 [9.3–11.7] | 7.49 [6.00–7.73] |
| roaring-rs-v3 | 15.2 [11.6–15.4] | 9.27 [6.82–9.38] | 2.70 [2.69–2.74] | 6.25 [5.42–6.36] |
| go-v3 | 3.50 [3.15–3.67] | 1.87 [1.83–1.97] | 1.24 [1.15–1.40] | 2.53 [1.93–2.66] |
| memcpy | 17.3 [17.1–17.3] | 16.5 [11.4–16.8] | 49.7 [49.4–49.8] | 14.0 [10.5–14.3] |
| roarproof ÷ fastest library | 1.13× slower | 1.18× slower | 1.78× slower | 1.12× slower |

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
| roarproof | 5.85 [5.83–5.91] | 6.41 [6.37–6.46] | 8.20 [8.18–8.22] | 7.85 [7.81–7.90] |
| roarproof-encode_sorted | 0.759 [0.756–0.781] | 0.864 [0.854–1.339] | 0.971 [0.966–1.022] | 0.579 [0.557–0.675] |
| roarproof-encode_sorted_checked | 1.03 [1.02–1.05] | 1.12 [1.11–1.15] | 1.45 [1.44–1.47] | 0.843 [0.821–0.927] |
| c-encoder | 0.858 [0.845–0.870] | 1.05 [0.98–1.82] | 1.13 [1.12–1.14] | 0.632 [0.620–0.703] |
| croaring-avx2 | 3.92 [3.89–3.99] | 5.66 [5.57–5.72] | 3.86 [3.81–3.87] | 4.10 [4.06–4.13] |
| croaring-default | 3.87 [3.80–3.91] | 5.47 [5.45–5.52] | 3.81 [3.80–3.82] | 4.13 [4.09–4.18] |
| roaring-rs | 3.09 [3.05–3.12] | 5.56 [5.51–5.75] | 3.19 [3.18–3.28] | 3.61 [3.54–3.72] |
| go | 3.37 [3.27–3.48] | 6.51 [6.42–6.63] | 3.36 [3.35–3.39] | 3.83 [3.78–3.94] |
| croaring-avx2-v3 | 2.98 [2.94–3.00] | 5.50 [5.39–5.95] | 3.08 [3.07–3.11] | 3.46 [3.44–3.50] |
| croaring-default-v3 | 3.08 [3.01–3.10] | 5.62 [5.49–5.68] | 3.11 [3.08–3.13] | 3.50 [3.46–3.53] |
| roaring-rs-v3 | 3.17 [3.16–3.19] | 5.25 [5.19–5.30] | 3.25 [3.24–3.27] | 3.59 [3.52–3.62] |
| go-v3 | 3.30 [3.23–3.45] | 6.53 [6.46–6.56] | 3.29 [3.28–3.31] | 3.77 [3.72–3.87] |
| roarproof ÷ fastest library | 1.97× slower | 1.22× slower | 2.66× slower | 2.27× slower |
| roarproof-encode_sorted ÷ fastest library | 3.92× faster | 6.08× faster | 3.17× faster | 5.98× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 2.90× faster | 4.69× faster | 2.13× faster | 4.11× faster |
| c-encoder ÷ fastest library | 3.47× faster | 5.00× faster | 2.72× faster | 5.48× faster |
| roarproof-encode_sorted ÷ c-encoder | 0.89× | 0.82× | 0.86× | 0.92× |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 380 |
| sparse | roarproof-encode_sorted | 20501214 | +0 | n/a | 380 |
| sparse | roarproof-encode_sorted_checked | 20501214 | +0 | n/a | 380 |
| sparse | c-encoder | 20501214 | +0 | 1.000 | 59 |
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
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +229 | 49.086 | 344 |
| wikileaks-noquotes_srt | go | 58726 | +229 | 75.795 | 333 |
| wikileaks-noquotes_srt | croaring-avx2-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs-v3 | 58726 | +229 | 49.086 | 336 |
| wikileaks-noquotes_srt | go-v3 | 58726 | +229 | 75.795 | 333 |
