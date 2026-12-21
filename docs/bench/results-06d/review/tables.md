
Result checks: 4050 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 821 [820–826] | 508 [508–510] | 822 [819–823] | 815 [812–821] | 819 [817–821] |
| croaring-avx2 | 910 [907–912] | 493 [490–496] | 842 [840–847] | 844 [840–848] | 844 [839–848] |
| croaring-default | 2667 [2662–2677] | 450 [449–451] | 2598 [2593–2604] | 2594 [2589–2600] | 2598 [2594–2607] |
| roaring-rs | 2602 [2596–2613] | 688 [686–694] | 2596 [2585–2607] | 2596 [2595–2602] | 2598 [2596–2614] |
| go | 1551 [1517–1566] | 467 [452–502] | 1360 [1338–1366] | 1585 [1579–1598] | 1577 [1570–1592] |
| croaring-avx2-v3 | 911 [908–915] | 493 [491–494] | 842 [840–846] | 844 [838–847] | 842 [840–843] |
| croaring-default-v3 | 2674 [2672–2683] | 450 [447–452] | 2606 [2596–2609] | 2597 [2595–2600] | 2597 [2589–2608] |
| roaring-rs-v3 | 2202 [2196–2205] | 458 [452–458] | 2192 [2188–2196] | 2200 [2195–2205] | 2206 [2198–2211] |
| go-v3 | 1513 [1502–1527] | 464 [453–500] | 1347 [1344–1359] | 1568 [1559–1582] | 1595 [1592–1608] |
| roarproof ÷ fastest | 1.00× | 1.13× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 254 [253–256] | 188 [183–190] | 256 [253–258] | 256 [251–259] | 255 [253–259] |
| croaring-avx2 | 377 [375–380] | 166 [164–167] | 316 [314–319] | 323 [321–327] | 321 [320–324] |
| croaring-default | 276 [270–278] | 61.9 [59.7–66.4] | 236 [232–243] | 237 [234–246] | 239 [238–244] |
| roaring-rs | 779 [777–781] | 686 [684–688] | 780 [779–783] | 779 [777–781] | 776 [773–777] |
| go | 1159 [1135–1172] | 69.3 [67.8–73.5] | 1074 [1066–1098] | 1151 [1126–1155] | 1138 [1122–1147] |
| croaring-avx2-v3 | 376 [370–379] | 165 [164–167] | 316 [305–319] | 318 [309–319] | 316 [312–319] |
| croaring-default-v3 | 268 [266–272] | 61.4 [59.7–64.8] | 242 [235–247] | 238 [235–243] | 243 [235–245] |
| roaring-rs-v3 | 338 [334–339] | 215 [215–218] | 342 [339–344] | 338 [335–341] | 340 [338–341] |
| go-v3 | 1151 [1148–1176] | 71.3 [70.7–74.6] | 1085 [1078–1113] | 1141 [1139–1147] | 1155 [1144–1174] |
| roarproof ÷ fastest | 1.00× | 3.06× | 1.08× | 1.08× | 1.07× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 3369 [3282–3391] | 588 [579–664] | 536 [531–598] | 837 [821–895] | 1586 [1568–1665] | 572 [562–623] | 517 [512–563] | 809 [784–840] | 1569 [1530–1645] | 6.52× |
| census-income_srt | 1019 [1016–1050] | 389 [377–412] | 392 [382–403] | 938 [893–958] | 679 [671–743] | 374 [370–405] | 387 [373–410] | 880 [852–957] | 695 [654–788] | 2.72× |
| census1881 | 19.9 [19.8–23.4] | 9.85 [9.66–13.99] | 10.1 [10.0–14.1] | 15.2 [15.1–18.8] | 14.3 [12.4–23.4] | 9.91 [9.77–13.86] | 10.3 [10.1–14.1] | 14.8 [14.7–18.8] | 16.8 [13.9–25.7] | 2.02× |
| census1881_srt | 13.6 [13.5–21.5] | 21.6 [21.2–28.9] | 21.5 [20.8–29.8] | 22.9 [22.3–29.6] | 27.4 [24.8–35.4] | 24.5 [22.4–34.1] | 22.6 [20.2–30.0] | 23.8 [23.6–32.5] | 28.3 [25.4–35.2] | 1.00× |
| dimension_003 | 158 [155–194] | 566 [559–597] | 602 [591–631] | 284 [278–299] | 542 [532–580] | 557 [553–655] | 579 [570–683] | 284 [281–323] | 538 [529–562] | 1.00× |
| dimension_008 | 182 [178–213] | 371 [367–416] | 404 [403–430] | 304 [300–345] | 618 [613–658] | 366 [362–414] | 395 [391–450] | 309 [306–367] | 594 [587–628] | 1.00× |
| dimension_033 | 59.8 [47.5–67.8] | 82.2 [78.3–94.8] | 85.8 [82.4–98.6] | 76.9 [74.1–90.3] | 144 [136–149] | 89.3 [80.2–100.0] | 91.7 [86.0–98.9] | 78.1 [74.5–88.5] | 160 [138–169] | 1.00× |
| uscensus2000 | 7.49 [7.42–10.53] | 8.25 [7.74–12.32] | 8.39 [8.25–12.03] | 10.3 [10.1–13.9] | 11.8 [10.8–14.4] | 8.08 [7.91–12.17] | 8.20 [7.88–11.88] | 11.8 [11.7–16.4] | 11.8 [10.7–14.5] | 1.00× |
| weather_sept_85 | 7964 [7862–8127] | 1964 [1906–2164] | 1865 [1802–2019] | 2564 [2452–2589] | 6253 [6171–6387] | 1878 [1864–2057] | 1796 [1743–1927] | 2441 [2365–2477] | 6093 [6017–6279] | 4.44× |
| weather_sept_85_srt | 1023 [1005–1099] | 554 [544–589] | 551 [545–570] | 882 [872–962] | 1002 [975–1068] | 539 [537–584] | 550 [539–632] | 870 [863–909] | 981 [966–1064] | 1.90× |
| wikileaks-noquotes | 173 [133–187] | 156 [148–173] | 143 [137–157] | 163 [160–170] | 256 [253–298] | 147 [140–165] | 162 [143–174] | 162 [159–172] | 257 [255–287] | 1.21× |
| wikileaks-noquotes_srt | 37.3 [35.0–54.5] | 46.7 [45.5–73.6] | 51.3 [50.3–61.1] | 45.1 [42.7–60.4] | 78.2 [71.0–94.2] | 50.9 [47.6–58.4] | 48.5 [46.4–64.1] | 44.8 [42.4–60.7] | 76.5 [70.0–91.2] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1701 [1679–1821] | 430 [421–454] | 430 [428–440] | 486 [482–556] | 1267 [1259–1343] | 414 [407–457] | 418 [414–455] | 483 [466–500] | 1248 [1237–1355] | 4.11× |
| census-income_srt | 384 [381–394] | 300 [299–323] | 297 [295–351] | 501 [486–550] | 480 [476–568] | 300 [296–309] | 312 [308–316] | 499 [488–544] | 483 [476–510] | 1.29× |
| census1881 | 9.66 [9.63–11.39] | 2.33 [2.29–6.01] | 2.25 [2.14–6.49] | 10.2 [10.2–11.9] | 6.72 [6.34–10.45] | 2.18 [2.11–5.32] | 2.28 [2.18–5.51] | 7.44 [7.26–19.60] | 7.19 [6.62–12.58] | 4.43× |
| census1881_srt | 9.55 [9.47–15.80] | 4.88 [4.56–13.25] | 7.16 [6.16–12.75] | 10.6 [10.4–16.9] | 8.68 [7.22–16.22] | 4.62 [4.43–13.29] | 5.13 [4.86–12.98] | 9.09 [8.82–16.38] | 10.3 [7.6–20.2] | 2.07× |
| dimension_003 | 130 [126–145] | 142 [135–197] | 144 [142–150] | 225 [223–248] | 161 [157–193] | 171 [148–188] | 152 [137–167] | 209 [207–214] | 168 [162–181] | 1.00× |
| dimension_008 | 84.1 [69.6–95.7] | 91.6 [86.3–113.2] | 96.6 [92.2–112.6] | 115 [112–126] | 112 [103–139] | 102 [97–130] | 101 [97–117] | 99.8 [96.6–130.4] | 108 [105–144] | 1.00× |
| dimension_033 | 42.1 [36.6–57.9] | 52.3 [45.8–66.0] | 63.6 [49.6–75.4] | 68.3 [65.9–78.8] | 97.6 [93.5–113.5] | 56.5 [47.9–64.3] | 57.1 [53.7–66.4] | 69.1 [61.4–81.6] | 99.1 [95.2–118.8] | 1.00× |
| uscensus2000 | 7.09 [7.06–10.60] | 2.04 [2.00–4.64] | 2.06 [2.01–4.56] | 7.94 [7.80–10.08] | 4.10 [3.36–7.51] | 1.89 [1.87–4.51] | 2.00 [1.92–4.52] | 8.20 [6.96–11.76] | 3.45 [3.33–7.94] | 3.75× |
| weather_sept_85 | 6137 [6085–6222] | 1643 [1597–1716] | 1610 [1593–1681] | 1763 [1737–1868] | 5435 [5383–5525] | 1578 [1546–1683] | 1579 [1545–1691] | 1809 [1779–1911] | 5323 [5248–5418] | 3.89× |
| weather_sept_85_srt | 469 [449–522] | 440 [430–463] | 434 [429–455] | 527 [512–576] | 738 [716–747] | 426 [423–454] | 451 [438–513] | 517 [509–534] | 714 [699–756] | 1.10× |
| wikileaks-noquotes | 84.2 [80.9–99.0] | 113 [108–126] | 111 [105–124] | 143 [138–148] | 197 [189–222] | 123 [111–133] | 107 [102–122] | 167 [141–175] | 202 [193–239] | 1.00× |
| wikileaks-noquotes_srt | 12.5 [11.2–25.9] | 13.9 [8.7–28.4] | 16.4 [14.2–28.2] | 34.2 [31.3–42.7] | 33.9 [30.7–46.5] | 17.8 [12.7–32.9] | 18.2 [10.5–29.0] | 34.7 [32.1–42.1] | 39.3 [32.0–56.8] | 1.00× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2620 [2548–2666] | 715 [699–798] | 648 [635–733] | 965 [957–993] | 1954 [1866–2019] | 696 [689–804] | 655 [636–712] | 918 [875–961] | 1955 [1877–2111] | 4.04× |
| census-income_srt | 2313 [2234–2336] | 759 [737–838] | 725 [716–754] | 2135 [2094–2217] | 1241 [1210–1328] | 734 [722–844] | 731 [712–815] | 2108 [2069–2195] | 1225 [1208–1380] | 3.19× |
| census1881 | 369 [359–402] | 701 [698–783] | 708 [674–728] | 506 [493–634] | 560 [537–634] | 701 [688–739] | 731 [705–806] | 527 [503–568] | 558 [537–646] | 1.00× |
| census1881_srt | 177 [170–192] | 233 [226–243] | 232 [230–284] | 256 [249–269] | 359 [347–656] | 225 [219–248] | 237 [224–250] | 244 [237–263] | 353 [344–470] | 1.00× |
| dimension_003 | 874 [859–988] | 1656 [1621–1750] | 1723 [1670–1786] | 1086 [1057–1168] | 3415 [3302–3477] | 1675 [1574–1697] | 1683 [1648–1744] | 1074 [1057–1165] | 3227 [3167–3362] | 1.00× |
| dimension_008 | 646 [644–671] | 694 [691–724] | 727 [719–819] | 461 [453–470] | 1393 [1373–1544] | 686 [680–799] | 736 [721–789] | 466 [466–531] | 1334 [1313–1422] | 1.40× |
| dimension_033 | 275 [270–300] | 256 [230–290] | 250 [241–263] | 305 [298–362] | 455 [431–508] | 237 [232–258] | 255 [243–285] | 311 [304–321] | 455 [432–487] | 1.16× |
| uscensus2000 | 85.5 [81.7–96.8] | 206 [205–215] | 213 [208–221] | 172 [167–186] | 249 [247–326] | 210 [207–240] | 202 [200–210] | 175 [166–181] | 265 [235–297] | 1.00× |
| weather_sept_85 | 8487 [8336–8555] | 2592 [2549–2693] | 2393 [2309–2455] | 4264 [4179–4302] | 7528 [7436–8059] | 2563 [2492–2637] | 2363 [2340–2489] | 3867 [3821–3899] | 7555 [7497–8060] | 3.59× |
| weather_sept_85_srt | 3417 [3369–3475] | 1130 [1114–1248] | 1140 [1115–1223] | 2435 [2391–2476] | 1856 [1823–1979] | 1152 [1118–1227] | 1121 [1108–1211] | 2366 [2339–2440] | 1859 [1818–2015] | 3.05× |
| wikileaks-noquotes | 472 [456–530] | 379 [371–433] | 384 [373–408] | 630 [626–701] | 734 [721–852] | 390 [382–435] | 392 [384–447] | 622 [612–691] | 735 [712–903] | 1.25× |
| wikileaks-noquotes_srt | 217 [195–223] | 220 [211–228] | 219 [213–229] | 380 [355–409] | 376 [354–427] | 212 [205–244] | 222 [215–235] | 372 [353–438] | 363 [343–402] | 1.02× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2646 [2628–2678] | 986 [977–1068] | 979 [949–1045] | 1702 [1668–1768] | 2055 [1983–2164] | 912 [891–1011] | 900 [882–936] | 1620 [1596–1640] | 1965 [1895–2055] | 2.94× |
| census-income_srt | 2680 [2641–2758] | 774 [769–865] | 761 [754–842] | 4570 [4487–4582] | 2690 [2612–2941] | 757 [748–823] | 749 [734–797] | 4496 [4423–4519] | 2599 [2517–3050] | 3.58× |
| census1881 | 361 [357–376] | 665 [659–735] | 661 [653–723] | 483 [478–499] | 563 [546–609] | 661 [657–724] | 678 [675–735] | 494 [475–535] | 544 [537–591] | 1.00× |
| census1881_srt | 172 [167–187] | 231 [225–251] | 236 [231–262] | 274 [266–309] | 780 [767–904] | 238 [225–258] | 230 [222–275] | 258 [252–266] | 782 [777–891] | 1.00× |
| dimension_003 | 881 [871–920] | 1688 [1666–1776] | 1728 [1688–1805] | 1089 [1081–1177] | 5907 [5869–6606] | 1647 [1626–1756] | 1679 [1642–1778] | 1087 [1066–1178] | 6052 [5916–6796] | 1.00× |
| dimension_008 | 736 [719–837] | 764 [744–778] | 745 [742–816] | 566 [559–619] | 9007 [8747–10263] | 732 [731–836] | 741 [732–832] | 562 [560–625] | 8897 [8785–10614] | 1.31× |
| dimension_033 | 464 [455–555] | 254 [245–261] | 266 [259–299] | 483 [466–526] | 1912 [1825–2208] | 249 [242–268] | 254 [248–264] | 475 [467–495] | 1887 [1813–2174] | 1.86× |
| uscensus2000 | 84.0 [78.7–96.6] | 229 [208–236] | 208 [205–212] | 175 [173–191] | 251 [244–291] | 208 [207–222] | 221 [201–232] | 171 [167–180] | 244 [237–271] | 1.00× |
| weather_sept_85 | 8102 [7964–8331] | 3642 [3601–3704] | 3649 [3596–3712] | 5097 [5023–5165] | 7559 [7533–7605] | 3274 [3199–3306] | 3244 [3181–3305] | 4836 [4783–4884] | 7133 [7050–7242] | 2.50× |
| weather_sept_85_srt | 4236 [4163–4252] | 1270 [1237–1342] | 1247 [1228–1323] | 4925 [4838–4949] | 5207 [5101–6481] | 1228 [1210–1330] | 1254 [1212–1328] | 4887 [4808–4951] | 5041 [4946–6374] | 3.45× |
| wikileaks-noquotes | 816 [798–905] | 355 [341–366] | 367 [357–429] | 949 [942–1052] | 2685 [2595–2771] | 356 [348–371] | 360 [353–375] | 965 [936–1007] | 2642 [2623–2830] | 2.30× |
| wikileaks-noquotes_srt | 265 [254–274] | 182 [175–200] | 187 [181–202] | 412 [405–467] | 1475 [1404–1560] | 177 [171–199] | 190 [180–200] | 418 [399–447] | 1478 [1422–1564] | 1.50× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 4283 [4234–4319] | 853 [848–962] | 712 [690–731] | 1644 [1621–1732] | 1988 [1921–2058] | 856 [845–898] | 694 [679–791] | 1630 [1591–1711] | 2005 [1912–2136] | 6.17× |
| census-income_srt | 1733 [1711–1813] | 536 [523–565] | 524 [515–534] | 2216 [2166–2292] | 1204 [1192–1308] | 519 [516–543] | 525 [514–587] | 2213 [2173–2266] | 1174 [1168–1278] | 3.34× |
| census1881 | 208 [206–251] | 357 [349–381] | 355 [343–360] | 193 [170–207] | 302 [295–340] | 355 [348–375] | 372 [353–403] | 179 [169–187] | 297 [293–315] | 1.17× |
| census1881_srt | 96.1 [91.5–109.5] | 130 [125–145] | 136 [125–147] | 132 [125–142] | 398 [392–472] | 127 [121–164] | 128 [120–143] | 130 [124–137] | 392 [379–471] | 1.00× |
| dimension_003 | 594 [592–658] | 1132 [1111–1249] | 1165 [1151–1255] | 812 [804–852] | 2883 [2766–2939] | 1138 [1122–1199] | 1131 [1119–1199] | 805 [787–879] | 2753 [2696–2815] | 1.00× |
| dimension_008 | 449 [445–503] | 630 [627–723] | 642 [639–718] | 383 [380–442] | 2380 [2274–2421] | 632 [631–659] | 625 [622–655] | 377 [375–444] | 2342 [2272–2487] | 1.19× |
| dimension_033 | 206 [196–211] | 209 [193–223] | 197 [190–209] | 208 [194–224] | 331 [321–340] | 193 [187–212] | 192 [187–225] | 211 [197–233] | 325 [314–367] | 1.07× |
| uscensus2000 | 44.9 [42.8–54.5] | 98.9 [96.5–105.8] | 98.3 [97.9–104.7] | 101 [97–111] | 147 [141–153] | 99.9 [98.0–105.7] | 99.9 [96.0–103.7] | 102 [95–111] | 138 [130–175] | 1.00× |
| weather_sept_85 | 9736 [9586–9873] | 2350 [2301–2410] | 2184 [2114–2246] | 4233 [4173–4267] | 8201 [8108–8301] | 2309 [2261–2378] | 2149 [2090–2229] | 4311 [4261–4337] | 8012 [7965–8057] | 4.53× |
| weather_sept_85_srt | 2266 [2183–2305] | 923 [902–1041] | 908 [903–1019] | 2224 [2136–2245] | 2084 [2007–2139] | 915 [902–988] | 941 [897–1026] | 2150 [2117–2222] | 2018 [1977–2141] | 2.50× |
| wikileaks-noquotes | 386 [380–408] | 254 [246–298] | 261 [257–271] | 347 [340–363] | 595 [575–661] | 262 [254–290] | 267 [252–280] | 360 [348–387] | 579 [567–615] | 1.52× |
| wikileaks-noquotes_srt | 118 [109–136] | 140 [113–160] | 125 [116–140] | 114 [111–137] | 299 [280–318] | 132 [120–137] | 122 [114–137] | 116 [110–137] | 303 [277–331] | 1.03× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 14.5 [11.5–14.7] | 8.08 [6.29–8.38] | 6.63 [6.09–6.73] | 7.20 [4.52–7.39] |
| croaring-avx2 | 16.5 [13.9–16.6] | 8.46 [2.64–8.77] | 11.6 [9.9–11.7] | 8.05 [6.34–8.25] |
| croaring-default | 16.4 [14.1–16.4] | 8.56 [2.84–8.84] | 11.9 [9.5–12.1] | 7.72 [6.10–7.95] |
| roaring-rs | 15.8 [13.1–15.8] | 9.67 [7.07–9.81] | 2.16 [2.12–2.44] | 6.21 [5.53–6.36] |
| go | 3.52 [3.03–3.68] | 2.18 [1.99–2.24] | 1.31 [1.24–1.36] | 2.61 [2.04–2.71] |
| croaring-avx2-v3 | 16.6 [15.8–16.6] | 8.75 [2.88–8.95] | 12.3 [10.3–12.4] | 8.02 [6.33–8.24] |
| croaring-default-v3 | 16.4 [16.3–16.4] | 8.76 [2.89–8.93] | 11.9 [9.8–12.1] | 7.72 [6.07–7.95] |
| roaring-rs-v3 | 15.7 [12.3–15.8] | 9.48 [7.10–9.76] | 2.70 [2.62–2.74] | 6.17 [5.11–6.30] |
| go-v3 | 3.56 [3.09–3.66] | 2.13 [1.96–2.19] | 1.34 [1.20–1.42] | 2.61 [2.03–2.71] |
| memcpy | 17.4 [17.3–17.4] | 16.5 [11.4–17.3] | 51.1 [50.8–51.4] | 14.3 [10.9–14.7] |
| roarproof ÷ fastest library | 1.14× slower | 1.20× slower | 1.86× slower | 1.12× slower |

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
| roarproof | 6.00 [5.89–6.08] | 6.01 [5.95–6.07] | 8.34 [8.32–8.37] | 7.78 [7.74–7.82] |
| roarproof-encode_sorted | 0.758 [0.745–0.786] | 0.975 [0.883–1.479] | 0.939 [0.929–0.982] | 0.602 [0.582–0.682] |
| roarproof-encode_sorted_checked | 1.02 [1.02–1.03] | 1.16 [1.12–1.27] | 1.44 [1.42–1.46] | 0.868 [0.824–0.941] |
| c-encoder | 0.843 [0.836–0.858] | 0.889 [0.858–1.656] | 1.06 [1.06–1.07] | 0.617 [0.599–0.694] |
| croaring-avx2 | 3.91 [3.84–3.93] | 5.53 [5.48–5.61] | 3.81 [3.79–3.82] | 4.09 [4.06–4.13] |
| croaring-default | 3.84 [3.78–3.90] | 5.61 [5.54–5.65] | 3.81 [3.79–3.82] | 4.12 [4.08–4.15] |
| roaring-rs | 3.04 [3.02–3.06] | 5.44 [5.36–5.50] | 3.11 [3.10–3.14] | 3.54 [3.49–3.66] |
| go | 3.44 [3.34–3.50] | 6.38 [6.31–6.67] | 3.38 [3.34–3.44] | 3.83 [3.79–3.93] |
| croaring-avx2-v3 | 2.96 [2.93–2.97] | 5.47 [5.40–5.52] | 3.06 [3.05–3.08] | 3.44 [3.42–3.46] |
| croaring-default-v3 | 2.99 [2.98–3.02] | 5.56 [5.50–5.60] | 3.07 [3.06–3.08] | 3.45 [3.42–3.47] |
| roaring-rs-v3 | 3.25 [3.24–3.31] | 5.32 [5.26–5.38] | 3.34 [3.33–3.35] | 3.56 [3.53–3.61] |
| go-v3 | 3.23 [3.19–3.35] | 6.28 [6.17–6.38] | 3.25 [3.24–3.30] | 3.74 [3.71–3.82] |
| roarproof ÷ fastest library | 2.03× slower | 1.13× slower | 2.73× slower | 2.26× slower |
| roarproof-encode_sorted ÷ fastest library | 3.90× faster | 5.46× faster | 3.26× faster | 5.71× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 2.89× faster | 4.61× faster | 2.12× faster | 3.96× faster |
| c-encoder ÷ fastest library | 3.51× faster | 5.98× faster | 2.88× faster | 5.57× faster |
| roarproof-encode_sorted ÷ c-encoder | 0.90× | 1.10× | 0.88× | 0.98× |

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
