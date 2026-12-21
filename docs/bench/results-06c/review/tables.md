
Result checks: 3885 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 823 [823–827] | 512 [512–514] | 825 [824–828] | 830 [830–832] | 828 [825–829] |
| croaring-avx2 | 924 [923–925] | 497 [495–498] | 848 [845–850] | 873 [867–879] | 864 [858–868] |
| croaring-default | 2701 [2694–2704] | 455 [451–457] | 2623 [2615–2635] | 2621 [2618–2636] | 2624 [2618–2626] |
| roaring-rs | 2630 [2624–2638] | 689 [685–691] | 2620 [2614–2641] | 2626 [2623–2631] | 2625 [2614–2631] |
| go | 1439 [1432–1468] | 464 [458–508] | 1231 [1224–1240] | 1438 [1434–1440] | 1443 [1439–1457] |
| croaring-avx2-v3 | 921 [920–921] | 498 [495–499] | 850 [849–854] | 852 [850–854] | 850 [847–853] |
| croaring-default-v3 | 2703 [2691–2705] | 454 [452–456] | 2625 [2622–2633] | 2618 [2612–2622] | 2625 [2619–2630] |
| roaring-rs-v3 | 2235 [2230–2238] | 460 [458–461] | 2229 [2228–2255] | 2232 [2225–2235] | 2236 [2230–2240] |
| go-v3 | 1432 [1423–1449] | 460 [453–508] | 1229 [1223–1244] | 1441 [1437–1447] | 1466 [1452–1483] |
| roarproof ÷ fastest | 1.00× | 1.13× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 251 [248–255] | 187 [184–189] | 252 [250–254] | 253 [251–255] | 252 [251–255] |
| croaring-avx2 | 374 [373–376] | 162 [161–163] | 316 [313–318] | 318 [314–320] | 314 [312–317] |
| croaring-default | 275 [269–276] | 60.2 [59.8–66.4] | 241 [236–245] | 243 [234–245] | 239 [235–245] |
| roaring-rs | 780 [775–781] | 686 [680–689] | 781 [775–783] | 775 [772–778] | 778 [776–780] |
| go | 1014 [1006–1019] | 65.3 [61.9–68.4] | 977 [973–988] | 1039 [1034–1046] | 1035 [1024–1051] |
| croaring-avx2-v3 | 377 [374–380] | 166 [163–167] | 316 [307–319] | 321 [319–323] | 320 [315–320] |
| croaring-default-v3 | 275 [273–280] | 61.7 [59.9–68.0] | 238 [236–242] | 239 [237–241] | 239 [235–242] |
| roaring-rs-v3 | 338 [336–344] | 216 [213–219] | 342 [335–344] | 337 [336–340] | 340 [335–341] |
| go-v3 | 1007 [1003–1021] | 65.4 [62.7–69.2] | 973 [970–984] | 1035 [1029–1041] | 1031 [1027–1042] |
| roarproof ÷ fastest | 1.00× | 3.11× | 1.06× | 1.06× | 1.06× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 3299 [3242–3362] | 607 [584–653] | 561 [524–585] | 843 [825–915] | 1613 [1562–1687] | 565 [560–618] | 516 [514–572] | 818 [786–854] | 1595 [1524–1656] | 6.40× |
| census-income_srt | 1053 [1043–1147] | 386 [378–429] | 392 [373–425] | 904 [876–1000] | 673 [653–777] | 377 [371–379] | 389 [370–424] | 887 [850–979] | 671 [657–747] | 2.79× |
| census1881 | 22.6 [22.5–25.6] | 11.8 [11.4–13.6] | 9.95 [9.92–14.49] | 17.8 [15.3–22.5] | 14.1 [12.6–23.7] | 9.87 [9.69–13.99] | 9.84 [9.63–13.71] | 15.2 [15.0–18.9] | 18.2 [12.6–23.8] | 2.29× |
| census1881_srt | 15.9 [15.6–25.2] | 21.8 [20.7–29.5] | 21.4 [20.5–29.5] | 22.7 [21.7–30.2] | 30.3 [27.6–34.9] | 21.2 [20.0–28.7] | 22.5 [19.5–29.0] | 23.7 [22.9–32.2] | 32.8 [24.9–35.0] | 1.00× |
| dimension_003 | 168 [167–197] | 586 [573–655] | 612 [598–692] | 290 [287–328] | 539 [533–569] | 555 [547–616] | 582 [565–614] | 286 [283–323] | 536 [525–599] | 1.00× |
| dimension_008 | 176 [174–186] | 362 [360–372] | 425 [414–431] | 306 [299–322] | 617 [611–638] | 366 [363–380] | 396 [394–433] | 311 [305–339] | 606 [589–664] | 1.00× |
| dimension_033 | 53.3 [47.9–67.2] | 80.9 [76.0–94.1] | 83.3 [80.9–96.4] | 88.9 [82.1–104.2] | 145 [136–150] | 87.3 [81.2–93.8] | 85.7 [83.6–95.8] | 77.7 [71.2–87.9] | 140 [136–167] | 1.00× |
| uscensus2000 | 7.47 [7.42–10.74] | 9.64 [9.20–14.47] | 10.5 [9.6–15.0] | 10.1 [10.0–14.1] | 12.1 [10.2–20.4] | 8.35 [8.02–11.96] | 9.78 [9.38–13.83] | 10.3 [10.2–14.2] | 12.5 [11.1–14.1] | 1.00× |
| weather_sept_85 | 7896 [7771–7997] | 1950 [1909–2072] | 1892 [1812–2030] | 2541 [2459–2614] | 6172 [6103–6433] | 1933 [1834–2052] | 1769 [1750–1923] | 2420 [2369–2450] | 6107 [6011–6267] | 4.46× |
| weather_sept_85_srt | 1043 [1033–1104] | 556 [545–643] | 553 [546–593] | 868 [864–892] | 981 [961–1070] | 544 [537–600] | 551 [539–630] | 858 [838–958] | 971 [963–1050] | 1.92× |
| wikileaks-noquotes | 161 [145–172] | 137 [134–155] | 147 [139–159] | 170 [162–188] | 258 [249–264] | 147 [143–155] | 150 [147–161] | 172 [163–193] | 259 [250–308] | 1.17× |
| wikileaks-noquotes_srt | 36.3 [34.5–52.3] | 48.5 [47.5–57.4] | 51.0 [48.3–60.4] | 43.8 [41.9–58.3] | 75.1 [70.4–105.8] | 48.9 [47.0–57.3] | 51.3 [48.6–59.4] | 45.0 [42.6–60.1] | 75.3 [71.3–89.4] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1706 [1676–1784] | 424 [422–462] | 436 [432–506] | 497 [484–547] | 1293 [1264–1377] | 411 [408–483] | 426 [421–494] | 480 [475–558] | 1268 [1235–1353] | 4.15× |
| census-income_srt | 380 [375–394] | 314 [302–355] | 301 [299–309] | 500 [489–597] | 484 [477–517] | 308 [297–350] | 302 [297–325] | 503 [484–554] | 483 [475–537] | 1.26× |
| census1881 | 9.75 [9.65–11.52] | 2.66 [2.63–6.78] | 2.33 [2.16–6.21] | 12.4 [12.3–14.4] | 8.27 [6.53–18.29] | 2.13 [2.06–6.15] | 2.25 [2.18–5.75] | 7.65 [7.61–10.17] | 7.27 [6.58–10.82] | 4.58× |
| census1881_srt | 11.5 [11.4–17.9] | 5.01 [4.62–12.23] | 5.23 [4.66–11.91] | 10.8 [10.8–17.6] | 11.8 [7.8–16.4] | 4.71 [4.48–14.01] | 4.96 [4.63–11.74] | 9.68 [9.38–16.54] | 7.66 [6.95–16.22] | 2.44× |
| dimension_003 | 132 [129–134] | 135 [132–152] | 154 [141–164] | 222 [219–234] | 160 [156–171] | 147 [143–158] | 141 [136–177] | 209 [208–214] | 163 [159–195] | 1.00× |
| dimension_008 | 76.2 [62.8–95.2] | 96.4 [92.0–129.9] | 115 [103–121] | 118 [113–130] | 108 [104–119] | 103 [95–122] | 99.0 [95.1–118.2] | 109 [106–129] | 109 [104–128] | 1.00× |
| dimension_033 | 35.7 [33.2–46.5] | 51.3 [45.5–63.8] | 51.7 [47.2–62.9] | 64.6 [62.0–77.1] | 97.4 [92.8–114.1] | 54.9 [53.0–63.5] | 48.4 [43.7–61.1] | 67.0 [65.5–72.8] | 99.7 [95.5–122.1] | 1.00× |
| uscensus2000 | 7.05 [7.00–10.55] | 2.42 [2.36–5.04] | 2.35 [2.29–5.30] | 8.15 [8.09–10.52] | 4.35 [3.78–7.14] | 1.98 [1.91–4.53] | 2.39 [2.34–5.17] | 6.68 [6.56–9.54] | 3.60 [3.26–7.23] | 3.56× |
| weather_sept_85 | 6209 [6153–6261] | 1613 [1591–1688] | 1633 [1580–1677] | 1748 [1722–1835] | 5445 [5342–5496] | 1585 [1565–1687] | 1561 [1548–1651] | 1863 [1782–1887] | 5308 [5239–5347] | 3.98× |
| weather_sept_85_srt | 452 [445–540] | 451 [430–479] | 453 [443–522] | 523 [513–531] | 713 [711–774] | 430 [426–474] | 435 [433–463] | 516 [508–608] | 719 [712–786] | 1.05× |
| wikileaks-noquotes | 85.7 [83.1–95.4] | 126 [107–147] | 112 [106–152] | 139 [137–147] | 194 [189–210] | 120 [113–133] | 108 [103–123] | 144 [142–154] | 198 [191–232] | 1.00× |
| wikileaks-noquotes_srt | 13.6 [12.1–23.9] | 15.1 [11.9–28.2] | 11.5 [8.7–27.2] | 40.3 [30.2–53.3] | 33.6 [30.2–46.4] | 12.9 [10.1–27.3] | 15.3 [12.4–27.5] | 42.1 [39.8–54.8] | 33.8 [31.1–46.2] | 1.18× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2556 [2470–2630] | 708 [698–810] | 655 [640–691] | 999 [970–1034] | 1983 [1877–2014] | 689 [683–757] | 641 [638–703] | 885 [875–941] | 1950 [1874–2044] | 3.99× |
| census-income_srt | 2231 [2169–2297] | 736 [727–790] | 720 [710–777] | 2166 [2103–2193] | 1233 [1210–1338] | 746 [724–795] | 728 [716–796] | 2138 [2089–2190] | 1228 [1207–1294] | 3.10× |
| census1881 | 370 [359–423] | 731 [710–775] | 713 [679–753] | 530 [512–560] | 583 [542–711] | 721 [704–765] | 721 [692–812] | 517 [503–574] | 551 [532–681] | 1.00× |
| census1881_srt | 175 [168–195] | 229 [220–275] | 233 [227–247] | 268 [252–298] | 375 [351–462] | 255 [220–270] | 232 [223–247] | 261 [232–291] | 355 [339–452] | 1.00× |
| dimension_003 | 873 [838–919] | 1650 [1617–1706] | 1712 [1682–1807] | 1084 [1060–1121] | 3402 [3331–3465] | 1639 [1600–1718] | 1689 [1641–1748] | 1062 [1057–1151] | 3299 [3195–3334] | 1.00× |
| dimension_008 | 634 [619–690] | 693 [691–770] | 735 [725–794] | 465 [462–529] | 1448 [1390–1502] | 683 [681–772] | 736 [717–800] | 466 [460–528] | 1409 [1315–1441] | 1.36× |
| dimension_033 | 288 [268–336] | 254 [241–262] | 247 [239–267] | 309 [301–317] | 457 [451–496] | 258 [234–277] | 245 [236–296] | 312 [304–358] | 448 [429–518] | 1.17× |
| uscensus2000 | 83.1 [81.3–94.2] | 207 [206–215] | 208 [205–238] | 169 [165–184] | 248 [241–303] | 205 [202–210] | 203 [201–224] | 174 [164–181] | 268 [232–307] | 1.00× |
| weather_sept_85 | 8121 [8005–8225] | 2620 [2547–2660] | 2353 [2302–2429] | 4241 [4187–4260] | 7541 [7483–8042] | 2597 [2504–2656] | 2397 [2315–2436] | 3852 [3815–3903] | 7617 [7493–8066] | 3.45× |
| weather_sept_85_srt | 3358 [3276–3369] | 1133 [1127–1209] | 1139 [1112–1226] | 2405 [2378–2474] | 1860 [1837–1966] | 1138 [1110–1210] | 1159 [1114–1200] | 2363 [2325–2446] | 1868 [1839–1911] | 2.96× |
| wikileaks-noquotes | 447 [435–483] | 375 [369–389] | 381 [372–390] | 626 [622–661] | 731 [713–822] | 383 [375–394] | 389 [381–398] | 623 [618–680] | 729 [700–812] | 1.19× |
| wikileaks-noquotes_srt | 192 [187–229] | 217 [201–228] | 208 [205–234] | 372 [361–383] | 370 [353–392] | 215 [203–236] | 243 [211–265] | 371 [358–383] | 360 [346–390] | 1.00× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2691 [2583–2730] | 996 [981–1060] | 981 [946–1023] | 1713 [1656–1752] | 2062 [1975–2134] | 906 [895–957] | 910 [888–936] | 1640 [1596–1740] | 1987 [1883–2022] | 2.97× |
| census-income_srt | 2676 [2655–2708] | 775 [758–879] | 761 [753–856] | 4553 [4480–4574] | 2697 [2606–2841] | 749 [738–843] | 753 [739–846] | 4512 [4416–4529] | 2587 [2501–2650] | 3.57× |
| census1881 | 365 [357–374] | 671 [667–703] | 662 [656–686] | 480 [477–521] | 562 [544–609] | 668 [663–755] | 659 [653–749] | 487 [476–523] | 547 [541–609] | 1.00× |
| census1881_srt | 170 [166–191] | 234 [229–248] | 244 [229–281] | 272 [260–279] | 781 [773–925] | 231 [225–247] | 225 [220–262] | 258 [253–270] | 810 [781–885] | 1.00× |
| dimension_003 | 908 [900–966] | 1731 [1661–1774] | 1733 [1712–1788] | 1101 [1086–1192] | 5884 [5841–6052] | 1664 [1650–1773] | 1699 [1649–1735] | 1082 [1080–1218] | 5858 [5761–6214] | 1.00× |
| dimension_008 | 719 [716–812] | 746 [740–810] | 757 [749–843] | 559 [558–624] | 8493 [8432–9220] | 735 [732–775] | 738 [733–824] | 575 [566–600] | 8574 [8467–9588] | 1.29× |
| dimension_033 | 459 [447–489] | 247 [241–274] | 263 [250–268] | 479 [462–544] | 1897 [1820–2023] | 242 [238–258] | 255 [249–284] | 479 [468–496] | 1912 [1815–1928] | 1.90× |
| uscensus2000 | 90.6 [85.9–111.6] | 209 [206–215] | 206 [205–210] | 185 [170–205] | 245 [243–285] | 209 [201–225] | 201 [199–207] | 171 [168–210] | 268 [236–278] | 1.00× |
| weather_sept_85 | 8068 [8002–8123] | 3691 [3636–3737] | 3639 [3587–3667] | 5094 [5061–5222] | 7514 [7425–7562] | 3256 [3200–3295] | 3237 [3175–3282] | 4843 [4814–4902] | 7145 [7091–7221] | 2.49× |
| weather_sept_85_srt | 4216 [4188–4230] | 1254 [1248–1336] | 1235 [1220–1329] | 4913 [4894–4942] | 5210 [5131–6144] | 1244 [1218–1298] | 1250 [1222–1305] | 4845 [4782–4950] | 5076 [4966–6212] | 3.41× |
| wikileaks-noquotes | 808 [799–876] | 353 [344–379] | 365 [356–369] | 945 [935–1044] | 2714 [2594–2829] | 360 [344–405] | 368 [353–432] | 945 [936–1030] | 2644 [2601–2725] | 2.29× |
| wikileaks-noquotes_srt | 262 [256–273] | 179 [175–196] | 188 [181–200] | 416 [403–465] | 1445 [1404–1529] | 179 [171–211] | 187 [180–198] | 414 [400–444] | 1457 [1421–1528] | 1.47× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 4318 [4267–4365] | 857 [847–953] | 698 [686–776] | 1646 [1619–1719] | 1989 [1928–2065] | 857 [841–894] | 700 [681–808] | 1622 [1595–1745] | 1956 [1924–2036] | 6.18× |
| census-income_srt | 1737 [1702–1824] | 540 [527–585] | 525 [519–534] | 2238 [2180–2287] | 1202 [1186–1312] | 528 [518–601] | 536 [522–592] | 2218 [2172–2307] | 1192 [1163–1272] | 3.31× |
| census1881 | 206 [205–255] | 360 [354–421] | 358 [352–388] | 176 [172–187] | 299 [297–341] | 360 [356–388] | 362 [349–396] | 174 [170–187] | 303 [292–347] | 1.18× |
| census1881_srt | 95.8 [82.6–105.0] | 138 [123–161] | 138 [124–146] | 132 [126–143] | 398 [386–480] | 137 [125–148] | 131 [121–143] | 143 [121–151] | 396 [378–470] | 1.00× |
| dimension_003 | 597 [595–639] | 1131 [1125–1222] | 1183 [1168–1236] | 815 [802–875] | 2879 [2783–2912] | 1186 [1125–1261] | 1150 [1119–1237] | 784 [782–802] | 2738 [2666–2809] | 1.00× |
| dimension_008 | 448 [437–500] | 633 [623–683] | 651 [643–714] | 387 [381–455] | 2360 [2304–2415] | 626 [623–711] | 633 [632–692] | 381 [380–411] | 2282 [2241–2384] | 1.18× |
| dimension_033 | 186 [180–210] | 198 [188–208] | 197 [193–210] | 218 [197–237] | 328 [317–341] | 203 [180–219] | 190 [186–207] | 205 [201–224] | 319 [312–388] | 1.00× |
| uscensus2000 | 44.8 [42.8–54.3] | 102 [99–122] | 115 [102–116] | 91.7 [90.3–105.0] | 150 [135–182] | 98.0 [96.7–103.4] | 113 [102–117] | 92.9 [86.6–107.2] | 136 [130–153] | 1.00× |
| weather_sept_85 | 9738 [9673–9813] | 2346 [2291–2429] | 2144 [2099–2231] | 4201 [4144–4225] | 8132 [8052–8157] | 2298 [2270–2352] | 2139 [2102–2198] | 4325 [4288–4373] | 8043 [7969–8071] | 4.55× |
| weather_sept_85_srt | 2241 [2192–2283] | 936 [904–1001] | 921 [899–989] | 2201 [2127–2236] | 2057 [2019–2148] | 916 [905–967] | 911 [903–1020] | 2194 [2128–2228] | 2018 [1976–2097] | 2.46× |
| wikileaks-noquotes | 383 [380–459] | 261 [253–292] | 269 [256–291] | 368 [338–380] | 589 [563–662] | 250 [244–263] | 261 [255–294] | 355 [340–408] | 582 [559–693] | 1.53× |
| wikileaks-noquotes_srt | 133 [106–156] | 121 [119–139] | 130 [120–139] | 117 [113–142] | 304 [281–391] | 115 [110–135] | 120 [114–140] | 117 [112–142] | 297 [273–349] | 1.16× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 1.20 [1.13–1.20] | 2.61 [2.59–2.62] | 1.48 [1.45–1.49] | 1.60 [1.47–1.63] |
| croaring-avx2 | 14.5 [14.4–16.4] | 8.76 [2.91–8.92] | 11.3 [9.8–11.7] | 8.07 [6.63–8.25] |
| croaring-default | 16.4 [16.2–16.4] | 8.59 [2.90–8.78] | 10.1 [8.3–11.1] | 7.72 [6.44–7.92] |
| roaring-rs | 15.7 [13.7–15.8] | 9.65 [7.33–9.86] | 2.48 [2.42–2.48] | 6.15 [5.51–6.37] |
| go | 3.61 [3.25–3.68] | 2.26 [2.14–2.28] | 1.31 [1.25–1.37] | 2.60 [2.20–2.72] |
| croaring-avx2-v3 | 16.5 [14.9–16.6] | 8.74 [2.90–8.89] | 10.4 [8.5–10.5] | 7.95 [6.56–8.14] |
| croaring-default-v3 | 16.3 [16.3–16.4] | 8.71 [2.93–8.91] | 11.6 [9.6–12.1] | 7.73 [6.34–7.91] |
| roaring-rs-v3 | 15.7 [13.7–15.7] | 9.37 [7.15–9.72] | 2.73 [2.33–2.76] | 6.25 [5.58–6.36] |
| go-v3 | 3.59 [3.14–3.66] | 2.27 [2.14–2.29] | 1.34 [1.28–1.38] | 2.62 [2.18–2.72] |
| memcpy | 17.5 [17.4–17.5] | 17.2 [11.6–17.3] | 51.0 [50.7–51.1] | 14.4 [10.7–14.6] |
| roarproof ÷ fastest library | 13.77× slower | 3.70× slower | 7.86× slower | 5.04× slower |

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
| roarproof | 5.98 [5.96–5.99] | 6.61 [6.61–6.67] | 8.11 [8.10–8.13] | 7.97 [7.95–8.01] |
| roarproof-encode_sorted | 1.46 [1.45–1.47] | 0.845 [0.835–1.308] | 0.834 [0.812–0.873] | 0.875 [0.840–0.966] |
| roarproof-encode_sorted_checked | 1.73 [1.71–1.77] | 1.12 [1.10–1.13] | 1.23 [1.20–1.25] | 1.12 [1.09–1.21] |
| croaring-avx2 | 3.91 [3.89–3.92] | 5.50 [5.46–5.52] | 3.81 [3.79–3.81] | 4.11 [4.07–4.14] |
| croaring-default | 3.85 [3.80–3.87] | 5.47 [5.41–5.51] | 3.81 [3.78–3.85] | 4.14 [4.09–4.17] |
| roaring-rs | 3.06 [3.02–3.14] | 5.36 [5.32–5.49] | 3.12 [3.11–3.13] | 3.56 [3.50–3.67] |
| go | 3.27 [3.22–3.35] | 5.95 [5.84–6.15] | 3.27 [3.26–3.32] | 3.79 [3.74–3.85] |
| croaring-avx2-v3 | 2.97 [2.94–3.00] | 5.41 [5.33–5.46] | 3.07 [3.05–3.09] | 3.44 [3.42–3.47] |
| croaring-default-v3 | 2.98 [2.96–3.05] | 5.38 [5.35–5.43] | 3.07 [3.05–3.09] | 3.46 [3.43–3.49] |
| roaring-rs-v3 | 3.15 [3.15–3.17] | 5.12 [5.08–5.20] | 3.24 [3.22–3.24] | 3.52 [3.49–3.56] |
| go-v3 | 3.20 [3.18–3.36] | 5.84 [5.77–6.10] | 3.24 [3.22–3.27] | 3.71 [3.67–3.78] |
| roarproof ÷ fastest library | 2.01× slower | 1.29× slower | 2.64× slower | 2.31× slower |
| roarproof-encode_sorted ÷ fastest library | 2.04× faster | 6.06× faster | 3.68× faster | 3.93× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 1.72× faster | 4.59× faster | 2.50× faster | 3.09× faster |

Output bytes (excess over the smallest), allocations per bitmap, peak RSS (MiB):

| Input | Implementation | bytes | excess | allocations | peak RSS |
|---|---|---|---|---|---|
| sparse | roarproof | 20501214 | +0 | n/a | 380 |
| sparse | roarproof-encode_sorted | 20501214 | +0 | n/a | 380 |
| sparse | roarproof-encode_sorted_checked | 20501214 | +0 | n/a | 380 |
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
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +229 | 49.086 | 344 |
| wikileaks-noquotes_srt | go | 58726 | +229 | 75.795 | 333 |
| wikileaks-noquotes_srt | croaring-avx2-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | croaring-default-v3 | 58726 | +229 | 78.030 | 1217 |
| wikileaks-noquotes_srt | roaring-rs-v3 | 58726 | +229 | 49.086 | 336 |
| wikileaks-noquotes_srt | go-v3 | 58726 | +229 | 75.795 | 333 |
