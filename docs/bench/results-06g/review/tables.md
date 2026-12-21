
Result checks: 4050 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 856 [855–858] | 531 [530–533] | 851 [850–853] | 851 [849–855] | 853 [850–856] |
| croaring-avx2 | 953 [950–955] | 512 [510–513] | 876 [875–878] | 878 [875–879] | 877 [876–880] |
| croaring-default | 2731 [2726–2738] | 467 [465–468] | 2661 [2659–2682] | 2650 [2644–2652] | 2650 [2648–2659] |
| roaring-rs | 2690 [2685–2692] | 710 [707–716] | 2682 [2673–2692] | 2684 [2676–2700] | 2680 [2672–2687] |
| go | 1593 [1587–1600] | 477 [472–530] | 1404 [1394–1414] | 1614 [1605–1618] | 1636 [1624–1655] |
| croaring-avx2-v3 | 952 [945–955] | 516 [515–521] | 885 [883–898] | 882 [879–883] | 888 [881–895] |
| croaring-default-v3 | 2749 [2742–2753] | 471 [471–474] | 2686 [2677–2696] | 2679 [2669–2695] | 2723 [2720–2735] |
| roaring-rs-v3 | 2253 [2240–2259] | 481 [478–482] | 2253 [2245–2259] | 2254 [2248–2261] | 2263 [2253–2269] |
| go-v3 | 1590 [1575–1606] | 482 [473–529] | 1396 [1390–1399] | 1617 [1611–1624] | 1636 [1629–1643] |
| roarproof ÷ fastest | 1.00× | 1.14× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 254 [245–261] | 193 [189–197] | 250 [248–258] | 258 [251–269] | 259 [251–263] |
| croaring-avx2 | 386 [382–390] | 173 [172–174] | 329 [315–330] | 332 [319–338] | 331 [322–332] |
| croaring-default | 288 [282–290] | 67.4 [67.2–71.8] | 244 [237–248] | 248 [247–252] | 247 [241–248] |
| roaring-rs | 802 [795–807] | 710 [703–717] | 799 [795–806] | 801 [796–803] | 799 [797–806] |
| go | 1192 [1183–1204] | 71.8 [70.7–74.3] | 1160 [1153–1179] | 1219 [1198–1230] | 1211 [1203–1227] |
| croaring-avx2-v3 | 407 [403–414] | 174 [172–178] | 351 [333–354] | 348 [338–355] | 339 [330–341] |
| croaring-default-v3 | 289 [285–291] | 70.8 [68.3–74.4] | 268 [255–274] | 258 [256–262] | 257 [256–260] |
| roaring-rs-v3 | 350 [345–355] | 221 [220–232] | 352 [349–364] | 352 [348–354] | 352 [350–356] |
| go-v3 | 1185 [1172–1189] | 73.1 [70.9–75.0] | 1164 [1159–1167] | 1221 [1214–1233] | 1213 [1209–1228] |
| roarproof ÷ fastest | 1.00× | 2.87× | 1.03× | 1.04× | 1.05× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 996 [983–1037] | 601 [594–688] | 558 [539–626] | 899 [860–972] | 1647 [1594–1794] | 586 [581–630] | 558 [546–618] | 829 [815–951] | 1655 [1625–1820] | 1.79× |
| census-income_srt | 466 [458–491] | 404 [395–439] | 401 [392–404] | 933 [917–1043] | 706 [687–749] | 405 [397–434] | 396 [380–451] | 886 [861–1005] | 704 [676–744] | 1.18× |
| census1881 | 12.1 [12.1–15.6] | 10.6 [10.4–15.1] | 10.6 [10.6–15.2] | 16.3 [15.9–20.1] | 15.2 [13.1–28.5] | 11.2 [10.3–15.7] | 10.3 [10.0–14.3] | 15.3 [15.2–19.1] | 18.4 [14.7–27.5] | 1.18× |
| census1881_srt | 14.3 [13.8–21.5] | 21.5 [20.5–29.2] | 20.7 [20.1–30.0] | 23.9 [23.4–31.3] | 29.1 [25.1–37.9] | 23.7 [20.6–30.8] | 25.3 [23.8–34.7] | 28.3 [26.8–39.4] | 32.4 [26.1–36.8] | 1.00× |
| dimension_003 | 173 [170–234] | 566 [562–660] | 599 [598–632] | 291 [289–386] | 567 [553–620] | 595 [594–698] | 617 [591–652] | 288 [286–420] | 580 [557–643] | 1.00× |
| dimension_008 | 186 [183–195] | 380 [378–386] | 416 [415–453] | 311 [311–322] | 686 [619–716] | 408 [399–453] | 391 [388–416] | 319 [309–343] | 641 [620–697] | 1.00× |
| dimension_033 | 51.0 [46.5–65.4] | 87.4 [84.4–98.4] | 93.5 [89.1–97.7] | 80.2 [76.2–91.7] | 150 [144–158] | 106 [105–125] | 85.1 [81.2–102.8] | 83.7 [83.5–98.3] | 149 [143–156] | 1.00× |
| uscensus2000 | 7.99 [7.93–11.33] | 9.00 [8.46–13.08] | 8.54 [8.28–12.51] | 12.1 [12.0–17.0] | 13.4 [10.5–17.5] | 9.08 [8.92–13.32] | 10.2 [8.1–14.1] | 10.4 [10.3–14.8] | 11.3 [10.5–15.4] | 1.00× |
| weather_sept_85 | 3267 [3233–3569] | 2032 [1975–2356] | 1939 [1889–2333] | 2591 [2540–2915] | 6690 [6593–6961] | 2059 [2004–2435] | 1905 [1852–2294] | 2577 [2497–2963] | 6814 [6755–6927] | 1.71× |
| weather_sept_85_srt | 587 [577–600] | 573 [559–613] | 565 [558–585] | 903 [870–967] | 1025 [1002–1049] | 586 [560–604] | 572 [565–633] | 905 [891–991] | 1026 [999–1129] | 1.04× |
| wikileaks-noquotes | 112 [104–128] | 151 [145–164] | 166 [159–171] | 167 [166–201] | 276 [263–308] | 148 [143–162] | 151 [147–170] | 174 [170–184] | 272 [265–298] | 1.00× |
| wikileaks-noquotes_srt | 19.7 [18.2–35.3] | 50.1 [48.7–58.7] | 51.9 [50.5–61.7] | 47.9 [44.5–63.2] | 79.9 [75.6–98.7] | 52.1 [51.4–61.1] | 53.9 [52.2–64.2] | 53.9 [49.2–65.5] | 80.0 [74.3–93.0] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 630 [617–639] | 444 [438–464] | 430 [424–483] | 519 [504–543] | 1323 [1279–1406] | 424 [420–465] | 455 [439–491] | 495 [487–522] | 1283 [1263–1364] | 1.49× |
| census-income_srt | 324 [321–352] | 318 [308–356] | 313 [306–344] | 522 [515–574] | 497 [488–556] | 319 [315–345] | 321 [313–346] | 518 [495–544] | 516 [494–564] | 1.03× |
| census1881 | 7.54 [7.48–10.10] | 2.46 [2.29–6.71] | 2.42 [2.33–6.13] | 10.6 [10.3–12.7] | 7.46 [6.59–10.62] | 2.57 [2.48–6.25] | 2.28 [2.23–5.68] | 8.09 [8.05–10.25] | 6.70 [6.04–10.49] | 3.30× |
| census1881_srt | 5.68 [5.36–12.76] | 5.66 [4.78–13.76] | 5.03 [4.74–12.46] | 10.4 [10.3–16.8] | 12.0 [7.5–17.4] | 5.14 [5.02–13.26] | 6.32 [6.04–15.80] | 12.3 [12.0–20.1] | 8.00 [7.22–17.40] | 1.13× |
| dimension_003 | 142 [137–158] | 154 [139–177] | 153 [150–165] | 216 [215–224] | 188 [164–203] | 148 [144–165] | 143 [138–171] | 223 [210–238] | 173 [166–192] | 1.00× |
| dimension_008 | 77.8 [70.0–103.8] | 98.1 [94.1–120.8] | 103 [96–128] | 114 [113–141] | 115 [107–135] | 106 [103–125] | 109 [103–119] | 117 [113–127] | 125 [108–131] | 1.00× |
| dimension_033 | 35.7 [31.7–52.4] | 53.0 [50.5–63.0] | 52.1 [47.2–69.0] | 67.5 [66.1–75.9] | 102 [98–119] | 58.7 [53.0–89.8] | 47.7 [43.4–61.7] | 59.9 [57.7–71.2] | 117 [97–124] | 1.00× |
| uscensus2000 | 1.97 [1.92–4.82] | 2.51 [2.31–4.94] | 2.01 [2.00–4.69] | 8.38 [8.33–11.39] | 3.72 [3.32–7.99] | 2.29 [2.21–4.99] | 2.18 [2.13–4.79] | 7.75 [7.70–10.72] | 4.65 [3.96–7.52] | 1.00× |
| weather_sept_85 | 2518 [2495–2542] | 1682 [1651–1738] | 1654 [1627–1691] | 1819 [1782–1911] | 5638 [5600–5747] | 1691 [1647–1748] | 1661 [1637–1691] | 1849 [1814–1922] | 5574 [5496–5749] | 1.52× |
| weather_sept_85_srt | 427 [419–432] | 458 [442–465] | 451 [437–468] | 565 [559–594] | 742 [724–808] | 458 [449–480] | 447 [442–500] | 542 [522–589] | 758 [724–792] | 1.00× |
| wikileaks-noquotes | 88.5 [83.2–101.7] | 104 [100–120] | 112 [108–147] | 146 [145–154] | 206 [198–227] | 128 [116–136] | 115 [111–139] | 133 [132–145] | 209 [203–230] | 1.00× |
| wikileaks-noquotes_srt | 15.7 [10.8–28.0] | 13.6 [10.4–38.1] | 10.8 [8.5–26.6] | 34.9 [32.6–43.8] | 36.2 [31.9–49.4] | 12.9 [9.6–27.7] | 12.2 [9.7–29.9] | 39.2 [36.4–49.8] | 34.4 [31.6–49.2] | 1.45× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1797 [1750–1842] | 719 [708–788] | 671 [659–751] | 990 [980–1092] | 2004 [1926–2183] | 736 [722–801] | 682 [678–752] | 940 [910–1014] | 2056 [1952–2190] | 2.68× |
| census-income_srt | 997 [968–1014] | 779 [751–847] | 766 [750–818] | 2170 [2131–2240] | 1239 [1206–1333] | 769 [744–800] | 768 [750–803] | 2178 [2142–2260] | 1318 [1252–1371] | 1.30× |
| census1881 | 193 [189–211] | 727 [702–776] | 718 [688–800] | 520 [491–539] | 576 [555–787] | 745 [732–827] | 725 [688–791] | 537 [503–600] | 601 [572–748] | 1.00× |
| census1881_srt | 115 [106–138] | 235 [230–254] | 244 [237–263] | 259 [254–318] | 369 [348–477] | 248 [240–260] | 244 [231–265] | 248 [238–260] | 373 [355–479] | 1.00× |
| dimension_003 | 810 [801–848] | 1672 [1635–1764] | 1769 [1723–1843] | 1099 [1090–1210] | 3428 [3321–3593] | 1736 [1694–1838] | 1700 [1680–1880] | 1117 [1097–1206] | 3489 [3424–3533] | 1.00× |
| dimension_008 | 370 [370–377] | 717 [712–772] | 731 [727–794] | 478 [471–493] | 1446 [1412–1556] | 743 [740–803] | 722 [717–812] | 495 [481–523] | 1464 [1403–1554] | 1.00× |
| dimension_033 | 190 [186–207] | 265 [242–299] | 254 [249–279] | 323 [309–366] | 484 [441–551] | 257 [245–283] | 250 [244–271] | 319 [311–336] | 474 [455–543] | 1.00× |
| uscensus2000 | 72.3 [68.1–79.0] | 209 [204–221] | 217 [213–229] | 172 [169–189] | 255 [244–349] | 228 [221–250] | 217 [215–235] | 176 [173–187] | 311 [260–328] | 1.00× |
| weather_sept_85 | 7645 [7526–7864] | 2681 [2622–2689] | 2422 [2384–2497] | 4301 [4200–4323] | 8493 [8402–8813] | 2775 [2734–2860] | 2530 [2503–2584] | 4042 [3975–4091] | 8355 [8291–8824] | 3.16× |
| weather_sept_85_srt | 1263 [1251–1276] | 1159 [1137–1248] | 1160 [1151–1220] | 2468 [2442–2529] | 1900 [1859–1984] | 1163 [1145–1214] | 1201 [1175–1264] | 2457 [2396–2523] | 1973 [1915–2036] | 1.09× |
| wikileaks-noquotes | 363 [355–383] | 382 [377–410] | 404 [394–447] | 647 [641–688] | 768 [749–874] | 401 [385–415] | 414 [402–465] | 645 [628–678] | 762 [757–866] | 1.00× |
| wikileaks-noquotes_srt | 138 [121–156] | 210 [204–229] | 225 [218–240] | 377 [367–433] | 389 [376–425] | 228 [217–244] | 224 [211–273] | 382 [367–394] | 380 [368–407] | 1.00× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1820 [1768–1838] | 1002 [996–1087] | 992 [972–1041] | 1732 [1701–1842] | 2101 [2036–2217] | 950 [933–983] | 935 [926–967] | 1698 [1661–1713] | 2047 [1985–2113] | 1.95× |
| census-income_srt | 1039 [1022–1062] | 790 [788–813] | 779 [770–840] | 4643 [4598–4706] | 2794 [2761–3317] | 791 [777–828] | 768 [751–802] | 4623 [4578–4723] | 2707 [2591–3255] | 1.35× |
| census1881 | 192 [188–202] | 675 [669–733] | 684 [671–710] | 500 [491–536] | 583 [561–607] | 695 [694–770] | 705 [685–770] | 501 [486–544] | 568 [561–632] | 1.00× |
| census1881_srt | 115 [110–128] | 252 [231–279] | 265 [244–281] | 283 [272–310] | 812 [789–967] | 247 [231–274] | 254 [239–268] | 278 [260–305] | 750 [742–877] | 1.00× |
| dimension_003 | 814 [801–844] | 1711 [1691–1795] | 1757 [1706–1839] | 1126 [1096–1145] | 7260 [6985–7325] | 1782 [1731–1822] | 1763 [1737–1843] | 1128 [1106–1203] | 7061 [6760–7274] | 1.00× |
| dimension_008 | 397 [396–407] | 763 [762–848] | 767 [759–854] | 574 [567–598] | 12151 [11745–12761] | 793 [787–840] | 792 [774–826] | 599 [597–621] | 10930 [10703–11694] | 1.00× |
| dimension_033 | 190 [184–204] | 262 [250–275] | 268 [256–288] | 491 [473–561] | 1966 [1913–2604] | 277 [259–288] | 260 [257–275] | 489 [480–506] | 1862 [1789–2593] | 1.00× |
| uscensus2000 | 69.2 [67.2–77.2] | 221 [210–237] | 214 [209–225] | 179 [173–188] | 249 [243–287] | 216 [215–234] | 211 [208–224] | 187 [178–210] | 282 [249–345] | 1.00× |
| weather_sept_85 | 7686 [7653–7763] | 3776 [3670–3819] | 3750 [3694–3776] | 5265 [5162–5303] | 8287 [8227–8398] | 3405 [3364–3456] | 3345 [3314–3437] | 4963 [4914–5063] | 8216 [8092–8310] | 2.30× |
| weather_sept_85_srt | 1314 [1289–1327] | 1315 [1285–1383] | 1296 [1275–1373] | 5049 [4990–5160] | 6514 [6261–7173] | 1283 [1254–1329] | 1294 [1264–1349] | 5012 [4942–5111] | 6586 [6316–6981] | 1.02× |
| wikileaks-noquotes | 370 [357–385] | 370 [352–393] | 381 [366–414] | 988 [972–1084] | 2941 [2798–3604] | 369 [356–432] | 396 [382–441] | 977 [961–1061] | 2836 [2696–3581] | 1.00× |
| wikileaks-noquotes_srt | 127 [120–150] | 190 [176–202] | 204 [187–221] | 410 [405–481] | 1512 [1478–1976] | 192 [184–205] | 198 [193–210] | 430 [414–492] | 1402 [1365–1741] | 1.00× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1189 [1157–1214] | 900 [878–963] | 720 [704–798] | 1708 [1683–1796] | 2064 [2020–2135] | 890 [875–907] | 728 [701–763] | 1662 [1630–1735] | 1995 [1942–2084] | 1.65× |
| census-income_srt | 715 [699–742] | 565 [553–596] | 559 [533–567] | 2306 [2242–2388] | 1252 [1238–1319] | 561 [539–610] | 558 [538–590] | 2259 [2216–2341] | 1252 [1215–1326] | 1.28× |
| census1881 | 126 [123–141] | 366 [362–384] | 366 [358–373] | 186 [181–191] | 313 [306–342] | 382 [369–404] | 365 [361–371] | 182 [180–209] | 314 [307–350] | 1.00× |
| census1881_srt | 63.8 [59.1–88.2] | 135 [126–150] | 135 [128–152] | 135 [133–151] | 411 [396–432] | 136 [130–151] | 136 [127–170] | 128 [123–157] | 437 [434–482] | 1.00× |
| dimension_003 | 564 [550–587] | 1170 [1110–1194] | 1191 [1169–1254] | 837 [823–896] | 2941 [2914–3143] | 1190 [1165–1314] | 1170 [1150–1244] | 840 [813–909] | 3132 [3033–3245] | 1.00× |
| dimension_008 | 292 [290–302] | 635 [626–691] | 668 [662–720] | 388 [383–440] | 2540 [2383–3000] | 665 [661–730] | 664 [655–692] | 389 [388–416] | 2792 [2617–3168] | 1.00× |
| dimension_033 | 139 [131–153] | 210 [189–235] | 207 [198–239] | 223 [202–237] | 330 [322–396] | 199 [193–220] | 208 [203–219] | 218 [208–261] | 351 [338–384] | 1.00× |
| uscensus2000 | 37.4 [35.3–48.0] | 102 [98–108] | 100 [99–108] | 103 [94–113] | 150 [138–158] | 107 [104–123] | 101 [98–120] | 92.0 [88.3–102.0] | 146 [139–168] | 1.00× |
| weather_sept_85 | 3385 [3355–3422] | 2470 [2369–2537] | 2244 [2158–2279] | 4506 [4484–4614] | 8707 [8480–8787] | 2427 [2403–2449] | 2224 [2169–2246] | 4268 [4233–4386] | 8774 [8721–8876] | 1.52× |
| weather_sept_85_srt | 920 [909–965] | 949 [945–988] | 951 [938–1017] | 2257 [2190–2322] | 2146 [2121–2315] | 960 [925–995] | 963 [940–1083] | 2210 [2177–2310] | 2181 [2099–2271] | 1.00× |
| wikileaks-noquotes | 256 [252–270] | 254 [249–297] | 274 [264–304] | 349 [346–369] | 624 [587–641] | 262 [257–290] | 279 [268–290] | 370 [351–402] | 639 [610–661] | 1.01× |
| wikileaks-noquotes_srt | 84.2 [76.1–107.3] | 128 [114–138] | 125 [122–143] | 116 [112–138] | 323 [296–362] | 131 [124–137] | 134 [122–147] | 128 [121–144] | 322 [303–361] | 1.00× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 14.0 [10.9–14.1] | 5.27 [4.49–6.09] | 5.87 [5.07–6.01] | 6.98 [4.30–7.13] |
| croaring-avx2 | 15.9 [11.5–16.0] | 7.86 [2.51–8.21] | 10.1 [8.6–10.4] | 7.67 [5.18–7.95] |
| croaring-default | 15.8 [11.2–15.8] | 6.38 [2.50–7.06] | 11.5 [9.4–11.7] | 7.37 [5.27–7.64] |
| roaring-rs | 15.2 [12.5–15.2] | 7.05 [5.29–7.49] | 2.41 [2.35–2.42] | 6.00 [4.49–6.12] |
| go | 3.45 [2.84–3.55] | 1.83 [1.78–1.86] | 1.30 [1.22–1.37] | 2.19 [1.80–2.37] |
| croaring-avx2-v3 | 15.6 [11.3–15.7] | 6.38 [2.46–7.12] | 11.2 [5.3–11.4] | 7.56 [5.14–7.81] |
| croaring-default-v3 | 14.2 [10.3–15.5] | 5.55 [2.39–6.35] | 10.2 [8.8–11.2] | 7.24 [5.15–7.57] |
| roaring-rs-v3 | 15.0 [12.0–15.1] | 7.29 [5.11–8.71] | 2.61 [2.21–2.67] | 6.06 [4.58–6.21] |
| go-v3 | 3.41 [2.92–3.57] | 1.85 [1.74–1.88] | 1.24 [1.19–1.38] | 2.36 [1.84–2.53] |
| memcpy | 16.6 [13.4–16.7] | 14.1 [8.8–15.9] | 48.4 [48.2–48.7] | 13.7 [9.9–13.9] |
| roarproof ÷ fastest library | 1.14× slower | 1.49× slower | 1.96× slower | 1.10× slower |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 292 |
| sparse | croaring-avx2 | 20501214 | +0 | 1.000 | 385 |
| sparse | croaring-default | 20501214 | +0 | 1.000 | 385 |
| sparse | roaring-rs | 20501214 | +0 | 1.286 | 184 |
| sparse | go | 20501214 | +0 | 9.000 | 275 |
| sparse | croaring-avx2-v3 | 20501214 | +0 | 1.000 | 385 |
| sparse | croaring-default-v3 | 20501214 | +0 | 1.000 | 385 |
| sparse | roaring-rs-v3 | 20501214 | +0 | 1.286 | 200 |
| sparse | go-v3 | 20501214 | +0 | 9.000 | 275 |
| dense1 | roarproof | 2099208 | +0 | n/a | 292 |
| dense1 | croaring-avx2 | 2099208 | +0 | 1.000 | 437 |
| dense1 | croaring-default | 2099208 | +0 | 1.000 | 437 |
| dense1 | roaring-rs | 2099208 | +0 | 1.286 | 184 |
| dense1 | go | 2099208 | +0 | 12.000 | 275 |
| dense1 | croaring-avx2-v3 | 2099208 | +0 | 1.000 | 437 |
| dense1 | croaring-default-v3 | 2099208 | +0 | 1.000 | 437 |
| dense1 | roaring-rs-v3 | 2099208 | +0 | 1.286 | 200 |
| dense1 | go-v3 | 2099208 | +0 | 12.000 | 275 |
| runs | roarproof | 279716 | +0 | n/a | 382 |
| runs | croaring-avx2 | 279716 | +0 | 1.000 | 565 |
| runs | croaring-default | 279716 | +0 | 1.000 | 565 |
| runs | roaring-rs | 279716 | +0 | 2.286 | 322 |
| runs | go | 279716 | +0 | 1032.000 | 308 |
| runs | croaring-avx2-v3 | 279716 | +0 | 1.000 | 565 |
| runs | croaring-default-v3 | 279716 | +0 | 1.000 | 565 |
| runs | roaring-rs-v3 | 279716 | +0 | 2.286 | 334 |
| runs | go-v3 | 279716 | +0 | 1032.000 | 308 |
| census-income | roarproof | 2246711 | +0 | n/a | 382 |
| census-income | croaring-avx2 | 2246711 | +0 | 1.000 | 591 |
| census-income | croaring-default | 2246711 | +0 | 1.000 | 591 |
| census-income | roaring-rs | 2246711 | +0 | 1.146 | 322 |
| census-income | go | 2246711 | +0 | 5.895 | 308 |
| census-income | croaring-avx2-v3 | 2246711 | +0 | 1.000 | 591 |
| census-income | croaring-default-v3 | 2246711 | +0 | 1.000 | 591 |
| census-income | roaring-rs-v3 | 2246711 | +0 | 1.146 | 334 |
| census-income | go-v3 | 2246711 | +0 | 5.895 | 308 |
| census-income_srt | roarproof | 455805 | +0 | n/a | 382 |
| census-income_srt | croaring-avx2 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | croaring-default | 455805 | +0 | 1.000 | 615 |
| census-income_srt | roaring-rs | 455805 | +0 | 1.606 | 322 |
| census-income_srt | go | 455805 | +0 | 7.075 | 308 |
| census-income_srt | croaring-avx2-v3 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | croaring-default-v3 | 455805 | +0 | 1.000 | 615 |
| census-income_srt | roaring-rs-v3 | 455805 | +0 | 1.606 | 334 |
| census-income_srt | go-v3 | 455805 | +0 | 7.075 | 308 |
| census1881 | roarproof | 1891964 | +0 | n/a | 382 |
| census1881 | croaring-avx2 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default | 1891964 | +0 | 1.000 | 615 |
| census1881 | roaring-rs | 1891964 | +0 | 1.351 | 322 |
| census1881 | go | 1891964 | +0 | 4.290 | 308 |
| census1881 | croaring-avx2-v3 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default-v3 | 1891964 | +0 | 1.000 | 615 |
| census1881 | roaring-rs-v3 | 1891964 | +0 | 1.351 | 334 |
| census1881 | go-v3 | 1891964 | +0 | 4.290 | 308 |
| census1881_srt | roarproof | 184033 | +0 | n/a | 382 |
| census1881_srt | croaring-avx2 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | croaring-default | 184033 | +0 | 1.000 | 617 |
| census1881_srt | roaring-rs | 184033 | +0 | 1.241 | 322 |
| census1881_srt | go | 184033 | +0 | 10.785 | 308 |
| census1881_srt | croaring-avx2-v3 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | croaring-default-v3 | 184033 | +0 | 1.000 | 617 |
| census1881_srt | roaring-rs-v3 | 184033 | +0 | 1.241 | 334 |
| census1881_srt | go-v3 | 184033 | +0 | 10.785 | 308 |
| dimension_003 | roarproof | 268633 | +0 | n/a | 382 |
| dimension_003 | croaring-avx2 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | croaring-default | 268633 | +0 | 1.000 | 634 |
| dimension_003 | roaring-rs | 268633 | +0 | 1.653 | 322 |
| dimension_003 | go | 268633 | +0 | 3.721 | 308 |
| dimension_003 | croaring-avx2-v3 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | croaring-default-v3 | 268633 | +0 | 1.000 | 634 |
| dimension_003 | roaring-rs-v3 | 268633 | +0 | 1.653 | 334 |
| dimension_003 | go-v3 | 268633 | +0 | 3.721 | 308 |
| dimension_008 | roarproof | 114002 | +0 | n/a | 382 |
| dimension_008 | croaring-avx2 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | croaring-default | 114002 | +0 | 1.000 | 646 |
| dimension_008 | roaring-rs | 114002 | +0 | 1.616 | 322 |
| dimension_008 | go | 114002 | +0 | 3.617 | 308 |
| dimension_008 | croaring-avx2-v3 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | croaring-default-v3 | 114002 | +0 | 1.000 | 646 |
| dimension_008 | roaring-rs-v3 | 114002 | +0 | 1.616 | 334 |
| dimension_008 | go-v3 | 114002 | +0 | 3.617 | 308 |
| dimension_033 | roarproof | 72865 | +0 | n/a | 382 |
| dimension_033 | croaring-avx2 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | croaring-default | 72865 | +0 | 1.000 | 662 |
| dimension_033 | roaring-rs | 72865 | +0 | 1.846 | 322 |
| dimension_033 | go | 72865 | +0 | 13.254 | 308 |
| dimension_033 | croaring-avx2-v3 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | croaring-default-v3 | 72865 | +0 | 1.000 | 662 |
| dimension_033 | roaring-rs-v3 | 72865 | +0 | 1.846 | 334 |
| dimension_033 | go-v3 | 72865 | +0 | 13.254 | 308 |
| uscensus2000 | roarproof | 31308 | +0 | n/a | 382 |
| uscensus2000 | croaring-avx2 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default | 31308 | +0 | 1.000 | 662 |
| uscensus2000 | roaring-rs | 31308 | +0 | 1.011 | 322 |
| uscensus2000 | go | 31308 | +0 | 3.255 | 308 |
| uscensus2000 | croaring-avx2-v3 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default-v3 | 31308 | +0 | 1.000 | 662 |
| uscensus2000 | roaring-rs-v3 | 31308 | +0 | 1.011 | 334 |
| uscensus2000 | go-v3 | 31308 | +0 | 3.255 | 308 |
| weather_sept_85 | roarproof | 8656773 | +0 | n/a | 382 |
| weather_sept_85 | croaring-avx2 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | croaring-default | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | roaring-rs | 8656773 | +0 | 1.081 | 322 |
| weather_sept_85 | go | 8656773 | +0 | 7.025 | 308 |
| weather_sept_85 | croaring-avx2-v3 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | croaring-default-v3 | 8656773 | +0 | 1.000 | 728 |
| weather_sept_85 | roaring-rs-v3 | 8656773 | +0 | 1.081 | 334 |
| weather_sept_85 | go-v3 | 8656773 | +0 | 7.025 | 308 |
| weather_sept_85_srt | roarproof | 684777 | +0 | n/a | 382 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | croaring-default | 684777 | +0 | 1.000 | 798 |
| weather_sept_85_srt | roaring-rs | 684777 | +0 | 1.771 | 322 |
| weather_sept_85_srt | go | 684777 | +0 | 12.075 | 308 |
| weather_sept_85_srt | croaring-avx2-v3 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | croaring-default-v3 | 684777 | +0 | 1.000 | 798 |
| weather_sept_85_srt | roaring-rs-v3 | 684777 | +0 | 1.771 | 334 |
| weather_sept_85_srt | go-v3 | 684777 | +0 | 12.075 | 308 |
| wikileaks-noquotes | roarproof | 202770 | +0 | n/a | 382 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default | 202770 | +0 | 1.000 | 798 |
| wikileaks-noquotes | roaring-rs | 202770 | +0 | 1.721 | 322 |
| wikileaks-noquotes | go | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes | croaring-avx2-v3 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default-v3 | 202770 | +0 | 1.000 | 798 |
| wikileaks-noquotes | roaring-rs-v3 | 202770 | +0 | 1.721 | 334 |
| wikileaks-noquotes | go-v3 | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes_srt | roarproof | 58726 | +0 | n/a | 382 |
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
| roarproof | 6.18 [6.10–6.37] | 6.20 [6.17–6.23] | 8.91 [8.88–9.02] | 8.08 [8.05–8.12] |
| roarproof-encode_sorted | 0.915 [0.842–1.066] | 1.12 [1.11–1.67] | 1.05 [1.05–1.06] | 0.737 [0.711–0.799] |
| roarproof-encode_sorted_checked | 1.21 [1.16–1.39] | 1.61 [1.58–1.64] | 1.55 [1.55–1.57] | 1.01 [0.98–1.06] |
| c-encoder | 0.957 [0.930–1.088] | 1.63 [1.56–2.09] | 1.19 [1.19–1.20] | 0.731 [0.713–0.777] |
| croaring-avx2 | 3.96 [3.93–3.99] | 6.16 [6.11–6.28] | 3.90 [3.88–3.93] | 4.18 [4.14–4.23] |
| croaring-default | 4.00 [3.93–4.01] | 6.00 [5.93–6.09] | 4.09 [4.00–4.13] | 4.39 [4.30–4.47] |
| roaring-rs | 3.57 [3.55–3.73] | 6.62 [6.60–6.65] | 3.65 [3.59–3.66] | 4.10 [4.06–4.24] |
| go | 3.54 [3.44–3.61] | 6.71 [6.67–6.79] | 3.47 [3.45–3.50] | 4.04 [3.98–4.10] |
| croaring-avx2-v3 | 3.29 [3.24–3.34] | 6.37 [6.25–6.48] | 3.38 [3.33–3.44] | 3.81 [3.74–3.90] |
| croaring-default-v3 | 3.20 [3.14–3.24] | 6.26 [6.17–6.35] | 3.28 [3.27–3.29] | 3.77 [3.71–3.83] |
| roaring-rs-v3 | 3.27 [3.25–3.29] | 5.82 [5.77–5.89] | 3.36 [3.35–3.38] | 3.68 [3.63–3.75] |
| go-v3 | 3.42 [3.36–3.48] | 6.49 [6.47–6.53] | 3.38 [3.35–3.42] | 3.91 [3.86–4.02] |
| roarproof ÷ fastest library | 1.93× slower | 1.07× slower | 2.72× slower | 2.20× slower |
| roarproof-encode_sorted ÷ fastest library | 3.50× faster | 5.19× faster | 3.11× faster | 4.99× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 2.65× faster | 3.62× faster | 2.11× faster | 3.64× faster |
| c-encoder ÷ fastest library | 3.34× faster | 3.57× faster | 2.76× faster | 5.04× faster |
| roarproof-encode_sorted ÷ c-encoder | 0.96× | 0.69× | 0.89× | 1.01× |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 382 |
| sparse | roarproof-encode_sorted | 20501214 | +0 | n/a | 382 |
| sparse | roarproof-encode_sorted_checked | 20501214 | +0 | n/a | 382 |
| sparse | c-encoder | 20501214 | +0 | 1.000 | 59 |
| sparse | croaring-avx2 | 20501214 | +0 | 703546.000 | 880 |
| sparse | croaring-default | 20501214 | +0 | 703546.000 | 880 |
| sparse | roaring-rs | 20501214 | +0 | 457203.286 | 322 |
| sparse | go | 20501214 | +0 | 522804.000 | 308 |
| sparse | croaring-avx2-v3 | 20501214 | +0 | 703546.000 | 880 |
| sparse | croaring-default-v3 | 20501214 | +0 | 703546.000 | 880 |
| sparse | roaring-rs-v3 | 20501214 | +0 | 457203.286 | 334 |
| sparse | go-v3 | 20501214 | +0 | 522804.000 | 308 |
| dense1 | roarproof | 2099208 | +0 | n/a | 382 |
| dense1 | roarproof-encode_sorted | 2099208 | +0 | n/a | 382 |
| dense1 | roarproof-encode_sorted_checked | 2099208 | +0 | n/a | 382 |
| dense1 | c-encoder | 2099208 | +0 | 1.000 | 59 |
| dense1 | croaring-avx2 | 2099208 | +0 | 5898.000 | 912 |
| dense1 | croaring-default | 2099208 | +0 | 5898.000 | 912 |
| dense1 | roaring-rs | 2099208 | +0 | 3336.286 | 322 |
| dense1 | go | 2099208 | +0 | 4131.000 | 308 |
| dense1 | croaring-avx2-v3 | 2099208 | +0 | 5898.000 | 912 |
| dense1 | croaring-default-v3 | 2099208 | +0 | 5898.000 | 912 |
| dense1 | roaring-rs-v3 | 2099208 | +0 | 3336.286 | 334 |
| dense1 | go-v3 | 2099208 | +0 | 4131.000 | 308 |
| runs | roarproof | 279716 | +0 | n/a | 386 |
| runs | roarproof-encode_sorted | 279716 | +0 | n/a | 386 |
| runs | roarproof-encode_sorted_checked | 279716 | +0 | n/a | 386 |
| runs | c-encoder | 279716 | +0 | 1.000 | 149 |
| runs | croaring-avx2 | 279716 | +0 | 25612.000 | 1040 |
| runs | croaring-default | 279716 | +0 | 25612.000 | 1040 |
| runs | roaring-rs | 279716 | +0 | 19103.286 | 344 |
| runs | go | 279716 | +0 | 19496.000 | 333 |
| runs | croaring-avx2-v3 | 279716 | +0 | 25612.000 | 1040 |
| runs | croaring-default-v3 | 279716 | +0 | 25612.000 | 1040 |
| runs | roaring-rs-v3 | 279716 | +0 | 19103.286 | 336 |
| runs | go-v3 | 279716 | +0 | 19496.000 | 333 |
| census-income | roarproof | 2246711 | +89 | n/a | 386 |
| census-income | roarproof-encode_sorted | 2246622 | +0 | n/a | 386 |
| census-income | roarproof-encode_sorted_checked | 2246622 | +0 | n/a | 386 |
| census-income | c-encoder | 2246622 | +0 | 1.000 | 149 |
| census-income | croaring-avx2 | 2246711 | +89 | 60.370 | 1066 |
| census-income | croaring-default | 2246711 | +89 | 60.370 | 1040 |
| census-income | roaring-rs | 2246711 | +89 | 36.286 | 344 |
| census-income | go | 2246711 | +89 | 51.425 | 333 |
| census-income | croaring-avx2-v3 | 2246711 | +89 | 60.370 | 1066 |
| census-income | croaring-default-v3 | 2246711 | +89 | 60.370 | 1040 |
| census-income | roaring-rs-v3 | 2246711 | +89 | 36.286 | 336 |
| census-income | go-v3 | 2246711 | +89 | 51.425 | 333 |
| census-income_srt | roarproof | 455805 | +131 | n/a | 386 |
| census-income_srt | roarproof-encode_sorted | 455674 | +0 | n/a | 386 |
| census-income_srt | roarproof-encode_sorted_checked | 455674 | +0 | n/a | 386 |
| census-income_srt | c-encoder | 455674 | +0 | 1.000 | 149 |
| census-income_srt | croaring-avx2 | 455805 | +131 | 59.555 | 1066 |
| census-income_srt | croaring-default | 455805 | +131 | 59.555 | 1063 |
| census-income_srt | roaring-rs | 455805 | +131 | 41.051 | 344 |
| census-income_srt | go | 455805 | +131 | 53.010 | 333 |
| census-income_srt | croaring-avx2-v3 | 455805 | +131 | 59.555 | 1066 |
| census-income_srt | croaring-default-v3 | 455805 | +131 | 59.555 | 1063 |
| census-income_srt | roaring-rs-v3 | 455805 | +131 | 41.051 | 336 |
| census-income_srt | go-v3 | 455805 | +131 | 53.010 | 333 |
| census1881 | roarproof | 1891964 | +387 | n/a | 386 |
| census1881 | roarproof-encode_sorted | 1891577 | +0 | n/a | 386 |
| census1881 | roarproof-encode_sorted_checked | 1891577 | +0 | n/a | 386 |
| census1881 | c-encoder | 1891577 | +0 | 1.000 | 149 |
| census1881 | croaring-avx2 | 1891964 | +387 | 85.435 | 1066 |
| census1881 | croaring-default | 1891964 | +387 | 85.435 | 1066 |
| census1881 | roaring-rs | 1891964 | +387 | 51.271 | 344 |
| census1881 | go | 1891964 | +387 | 68.400 | 333 |
| census1881 | croaring-avx2-v3 | 1891964 | +387 | 85.435 | 1066 |
| census1881 | croaring-default-v3 | 1891964 | +387 | 85.435 | 1066 |
| census1881 | roaring-rs-v3 | 1891964 | +387 | 51.271 | 336 |
| census1881 | go-v3 | 1891964 | +387 | 68.400 | 333 |
| census1881_srt | roarproof | 184033 | +447 | n/a | 386 |
| census1881_srt | roarproof-encode_sorted | 183586 | +0 | n/a | 386 |
| census1881_srt | roarproof-encode_sorted_checked | 183586 | +0 | n/a | 386 |
| census1881_srt | c-encoder | 183586 | +0 | 1.000 | 149 |
| census1881_srt | croaring-avx2 | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | croaring-default | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | roaring-rs | 184033 | +447 | 54.556 | 344 |
| census1881_srt | go | 184033 | +447 | 88.395 | 333 |
| census1881_srt | croaring-avx2-v3 | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | croaring-default-v3 | 184033 | +447 | 93.750 | 1066 |
| census1881_srt | roaring-rs-v3 | 184033 | +447 | 54.556 | 336 |
| census1881_srt | go-v3 | 184033 | +447 | 88.395 | 333 |
| dimension_003 | roarproof | 268633 | +23359 | n/a | 386 |
| dimension_003 | roarproof-encode_sorted | 245274 | +0 | n/a | 386 |
| dimension_003 | roarproof-encode_sorted_checked | 245274 | +0 | n/a | 386 |
| dimension_003 | c-encoder | 245274 | +0 | 1.000 | 149 |
| dimension_003 | croaring-avx2 | 268633 | +23359 | 11.380 | 1080 |
| dimension_003 | croaring-default | 268633 | +23359 | 11.380 | 1081 |
| dimension_003 | roaring-rs | 268633 | +23359 | 7.114 | 344 |
| dimension_003 | go | 268633 | +23359 | 14.110 | 333 |
| dimension_003 | croaring-avx2-v3 | 268633 | +23359 | 11.380 | 1080 |
| dimension_003 | croaring-default-v3 | 268633 | +23359 | 11.380 | 1081 |
| dimension_003 | roaring-rs-v3 | 268633 | +23359 | 7.114 | 336 |
| dimension_003 | go-v3 | 268633 | +23359 | 14.110 | 333 |
| dimension_008 | roarproof | 114002 | +10602 | n/a | 386 |
| dimension_008 | roarproof-encode_sorted | 103400 | +0 | n/a | 386 |
| dimension_008 | roarproof-encode_sorted_checked | 103400 | +0 | n/a | 386 |
| dimension_008 | c-encoder | 103400 | +0 | 1.000 | 149 |
| dimension_008 | croaring-avx2 | 114002 | +10602 | 12.160 | 1091 |
| dimension_008 | croaring-default | 114002 | +10602 | 12.160 | 1092 |
| dimension_008 | roaring-rs | 114002 | +10602 | 7.512 | 344 |
| dimension_008 | go | 114002 | +10602 | 15.677 | 333 |
| dimension_008 | croaring-avx2-v3 | 114002 | +10602 | 12.160 | 1091 |
| dimension_008 | croaring-default-v3 | 114002 | +10602 | 12.160 | 1092 |
| dimension_008 | roaring-rs-v3 | 114002 | +10602 | 7.512 | 336 |
| dimension_008 | go-v3 | 114002 | +10602 | 15.677 | 333 |
| dimension_033 | roarproof | 72865 | +109 | n/a | 386 |
| dimension_033 | roarproof-encode_sorted | 72756 | +0 | n/a | 386 |
| dimension_033 | roarproof-encode_sorted_checked | 72756 | +0 | n/a | 386 |
| dimension_033 | c-encoder | 72756 | +0 | 1.000 | 149 |
| dimension_033 | croaring-avx2 | 72865 | +109 | 155.676 | 1106 |
| dimension_033 | croaring-default | 72865 | +109 | 155.676 | 1107 |
| dimension_033 | roaring-rs | 72865 | +109 | 97.539 | 344 |
| dimension_033 | go | 72865 | +109 | 133.162 | 333 |
| dimension_033 | croaring-avx2-v3 | 72865 | +109 | 155.676 | 1106 |
| dimension_033 | croaring-default-v3 | 72865 | +109 | 155.676 | 1107 |
| dimension_033 | roaring-rs-v3 | 72865 | +109 | 97.539 | 336 |
| dimension_033 | go-v3 | 72865 | +109 | 133.162 | 333 |
| uscensus2000 | roarproof | 31308 | +704 | n/a | 386 |
| uscensus2000 | roarproof-encode_sorted | 30604 | +0 | n/a | 386 |
| uscensus2000 | roarproof-encode_sorted_checked | 30604 | +0 | n/a | 386 |
| uscensus2000 | c-encoder | 30604 | +0 | 1.000 | 149 |
| uscensus2000 | croaring-avx2 | 31308 | +704 | 35.080 | 1106 |
| uscensus2000 | croaring-default | 31308 | +704 | 35.080 | 1107 |
| uscensus2000 | roaring-rs | 31308 | +704 | 16.586 | 344 |
| uscensus2000 | go | 31308 | +704 | 34.955 | 333 |
| uscensus2000 | croaring-avx2-v3 | 31308 | +704 | 35.080 | 1106 |
| uscensus2000 | croaring-default-v3 | 31308 | +704 | 35.080 | 1107 |
| uscensus2000 | roaring-rs-v3 | 31308 | +704 | 16.586 | 336 |
| uscensus2000 | go-v3 | 31308 | +704 | 34.955 | 333 |
| weather_sept_85 | roarproof | 8656773 | +7 | n/a | 386 |
| weather_sept_85 | roarproof-encode_sorted | 8656766 | +0 | n/a | 386 |
| weather_sept_85 | roarproof-encode_sorted_checked | 8656766 | +0 | n/a | 386 |
| weather_sept_85 | c-encoder | 8656766 | +0 | 1.000 | 149 |
| weather_sept_85 | croaring-avx2 | 8656773 | +7 | 211.070 | 1155 |
| weather_sept_85 | croaring-default | 8656773 | +7 | 211.070 | 1156 |
| weather_sept_85 | roaring-rs | 8656773 | +7 | 122.156 | 344 |
| weather_sept_85 | go | 8656773 | +7 | 159.665 | 333 |
| weather_sept_85 | croaring-avx2-v3 | 8656773 | +7 | 211.070 | 1155 |
| weather_sept_85 | croaring-default-v3 | 8656773 | +7 | 211.070 | 1156 |
| weather_sept_85 | roaring-rs-v3 | 8656773 | +7 | 122.156 | 336 |
| weather_sept_85 | go-v3 | 8656773 | +7 | 159.665 | 333 |
| weather_sept_85_srt | roarproof | 684777 | +15 | n/a | 386 |
| weather_sept_85_srt | roarproof-encode_sorted | 684762 | +0 | n/a | 386 |
| weather_sept_85_srt | roarproof-encode_sorted_checked | 684762 | +0 | n/a | 386 |
| weather_sept_85_srt | c-encoder | 684762 | +0 | 1.000 | 149 |
| weather_sept_85_srt | croaring-avx2 | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | croaring-default | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | roaring-rs | 684777 | +15 | 112.996 | 344 |
| weather_sept_85_srt | go | 684777 | +15 | 137.385 | 333 |
| weather_sept_85_srt | croaring-avx2-v3 | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | croaring-default-v3 | 684777 | +15 | 165.380 | 1217 |
| weather_sept_85_srt | roaring-rs-v3 | 684777 | +15 | 112.996 | 336 |
| weather_sept_85_srt | go-v3 | 684777 | +15 | 137.385 | 333 |
| wikileaks-noquotes | roarproof | 202770 | +196 | n/a | 386 |
| wikileaks-noquotes | roarproof-encode_sorted | 202574 | +0 | n/a | 386 |
| wikileaks-noquotes | roarproof-encode_sorted_checked | 202574 | +0 | n/a | 386 |
| wikileaks-noquotes | c-encoder | 202574 | +0 | 1.000 | 149 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | croaring-default | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | roaring-rs | 202770 | +196 | 77.916 | 344 |
| wikileaks-noquotes | go | 202770 | +196 | 96.935 | 333 |
| wikileaks-noquotes | croaring-avx2-v3 | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | croaring-default-v3 | 202770 | +196 | 102.650 | 1217 |
| wikileaks-noquotes | roaring-rs-v3 | 202770 | +196 | 77.916 | 336 |
| wikileaks-noquotes | go-v3 | 202770 | +196 | 96.935 | 333 |
| wikileaks-noquotes_srt | roarproof | 58726 | +229 | n/a | 386 |
| wikileaks-noquotes_srt | roarproof-encode_sorted | 58497 | +0 | n/a | 386 |
| wikileaks-noquotes_srt | roarproof-encode_sorted_checked | 58497 | +0 | n/a | 386 |
| wikileaks-noquotes_srt | c-encoder | 58497 | +0 | 1.000 | 149 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +229 | 49.086 | 344 |
| wikileaks-noquotes_srt | go | 58726 | +229 | 75.795 | 333 |
| wikileaks-noquotes_srt | croaring-avx2-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs-v3 | 58726 | +229 | 49.086 | 336 |
| wikileaks-noquotes_srt | go-v3 | 58726 | +229 | 75.795 | 333 |
