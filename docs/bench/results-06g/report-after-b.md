
Result checks: 4050 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 821 [820–821] | 509 [508–511] | 812 [811–814] | 815 [815–817] | 817 [816–818] |
| croaring-avx2 | 927 [922–937] | 497 [495–500] | 851 [847–857] | 856 [854–860] | 860 [855–868] |
| croaring-default | 2710 [2695–2737] | 455 [454–459] | 2662 [2641–2680] | 2654 [2637–2676] | 2662 [2649–2677] |
| roaring-rs | 2642 [2623–2673] | 704 [695–708] | 2626 [2614–2647] | 2637 [2617–2657] | 2644 [2630–2662] |
| go | 1571 [1569–1585] | 471 [464–503] | 1370 [1362–1376] | 1587 [1581–1604] | 1604 [1598–1642] |
| croaring-avx2-v3 | 929 [926–932] | 501 [500–504] | 854 [850–857] | 859 [853–863] | 856 [852–859] |
| croaring-default-v3 | 2731 [2716–2745] | 458 [453–461] | 2655 [2634–2670] | 2635 [2628–2643] | 2674 [2669–2679] |
| roaring-rs-v3 | 2235 [2215–2246] | 466 [465–471] | 2227 [2218–2242] | 2232 [2217–2240] | 2236 [2228–2258] |
| go-v3 | 1571 [1566–1578] | 470 [458–516] | 1372 [1368–1374] | 1586 [1576–1598] | 1598 [1591–1607] |
| roarproof ÷ fastest | 1.00× | 1.12× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 248 [245–250] | 185 [184–186] | 249 [246–250] | 250 [248–250] | 250 [247–250] |
| croaring-avx2 | 379 [377–387] | 169 [168–172] | 323 [318–325] | 326 [323–333] | 328 [324–331] |
| croaring-default | 279 [275–282] | 67.3 [67.0–71.7] | 251 [247–267] | 240 [239–243] | 238 [237–240] |
| roaring-rs | 801 [793–809] | 698 [689–703] | 802 [799–806] | 800 [795–806] | 798 [785–803] |
| go | 1155 [1149–1170] | 66.0 [64.7–71.9] | 1122 [1104–1148] | 1193 [1185–1207] | 1194 [1186–1220] |
| croaring-avx2-v3 | 379 [375–384] | 170 [168–172] | 319 [316–324] | 321 [314–327] | 330 [322–336] |
| croaring-default-v3 | 284 [279–287] | 68.5 [61.3–71.5] | 245 [243–251] | 241 [239–245] | 242 [239–245] |
| roaring-rs-v3 | 345 [341–349] | 218 [217–220] | 345 [343–349] | 345 [338–348] | 346 [340–349] |
| go-v3 | 1157 [1150–1164] | 67.5 [64.0–70.1] | 1127 [1102–1148] | 1187 [1176–1196] | 1180 [1169–1190] |
| roarproof ÷ fastest | 1.00× | 2.80× | 1.02× | 1.04× | 1.05× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1897 [1862–1971] | 601 [593–662] | 572 [546–626] | 858 [843–874] | 1670 [1628–1713] | 574 [564–617] | 543 [529–625] | 827 [793–870] | 1568 [1536–1711] | 3.50× |
| census-income_srt | 947 [929–961] | 399 [385–414] | 392 [386–441] | 922 [889–1002] | 701 [666–747] | 380 [370–404] | 385 [375–415] | 885 [840–940] | 687 [649–754] | 2.49× |
| census1881 | 18.9 [18.8–22.1] | 10.0 [9.9–14.0] | 10.2 [10.1–14.3] | 15.3 [15.0–18.9] | 14.4 [12.3–18.7] | 9.88 [9.74–14.68] | 10.2 [9.9–14.4] | 15.6 [15.5–18.8] | 16.3 [13.4–19.7] | 1.92× |
| census1881_srt | 13.5 [13.3–21.0] | 21.8 [20.6–29.2] | 22.1 [20.3–29.4] | 23.6 [23.2–30.8] | 31.8 [25.3–36.5] | 21.3 [20.1–28.2] | 20.7 [20.0–29.0] | 24.3 [23.8–31.9] | 28.0 [25.2–36.3] | 1.00× |
| dimension_003 | 193 [192–252] | 598 [575–687] | 611 [598–742] | 286 [281–382] | 562 [536–593] | 572 [560–640] | 576 [573–618] | 296 [289–386] | 548 [535–618] | 1.00× |
| dimension_008 | 188 [183–198] | 378 [376–410] | 418 [415–470] | 310 [305–347] | 631 [611–658] | 381 [374–414] | 397 [385–430] | 317 [311–332] | 623 [601–659] | 1.00× |
| dimension_033 | 53.0 [50.5–63.1] | 97.2 [83.0–104.2] | 82.9 [80.2–96.2] | 80.4 [77.4–92.1] | 150 [141–182] | 83.4 [79.8–96.0] | 89.8 [84.7–120.9] | 77.5 [76.2–89.8] | 146 [137–154] | 1.00× |
| uscensus2000 | 7.47 [7.42–11.24] | 8.30 [8.19–12.44] | 8.57 [8.31–12.16] | 12.3 [10.7–15.9] | 10.7 [9.0–13.3] | 8.26 [7.95–11.93] | 8.32 [7.99–12.47] | 10.5 [10.1–14.3] | 10.9 [10.0–13.3] | 1.00× |
| weather_sept_85 | 4778 [4724–5021] | 2036 [1949–2448] | 1894 [1849–2261] | 2653 [2517–2937] | 6394 [6231–6701] | 1956 [1882–2343] | 1891 [1794–2254] | 2555 [2453–3029] | 6550 [6204–6664] | 2.53× |
| weather_sept_85_srt | 951 [927–957] | 565 [551–585] | 566 [558–578] | 896 [860–913] | 1000 [962–1053] | 549 [544–591] | 564 [548–623] | 878 [863–947] | 1017 [969–1040] | 1.73× |
| wikileaks-noquotes | 140 [133–160] | 155 [147–174] | 143 [139–169] | 168 [166–196] | 271 [264–299] | 150 [142–157] | 151 [146–166] | 170 [166–183] | 264 [258–338] | 1.00× |
| wikileaks-noquotes_srt | 33.4 [31.6–47.5] | 53.9 [48.8–64.8] | 56.9 [53.3–72.8] | 43.5 [41.6–57.9] | 80.0 [70.8–104.8] | 49.9 [47.9–59.5] | 52.6 [47.9–60.6] | 45.9 [43.8–59.9] | 76.2 [71.3–83.0] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1245 [1218–1302] | 433 [429–459] | 442 [432–497] | 507 [495–572] | 1311 [1289–1351] | 426 [411–487] | 446 [430–493] | 497 [476–520] | 1256 [1236–1320] | 2.92× |
| census-income_srt | 316 [309–336] | 324 [305–354] | 311 [306–320] | 507 [503–511] | 495 [487–553] | 303 [298–315] | 314 [308–321] | 504 [490–576] | 479 [474–539] | 1.04× |
| census1881 | 7.20 [7.19–9.02] | 2.29 [2.27–6.45] | 2.30 [2.21–5.45] | 10.5 [10.4–12.3] | 7.39 [6.77–11.11] | 2.09 [2.03–5.61] | 2.24 [2.18–6.49] | 7.24 [7.17–9.60] | 6.84 [6.58–10.41] | 3.44× |
| census1881_srt | 5.22 [4.76–11.52] | 5.05 [4.79–13.51] | 5.03 [4.65–12.05] | 11.4 [11.2–17.5] | 8.22 [7.07–16.53] | 4.68 [4.46–12.80] | 5.77 [5.48–12.65] | 9.76 [9.64–16.55] | 8.06 [7.20–17.30] | 1.12× |
| dimension_003 | 127 [122–144] | 149 [141–154] | 154 [148–172] | 229 [224–260] | 168 [162–199] | 149 [146–161] | 143 [139–157] | 218 [216–234] | 167 [158–171] | 1.00× |
| dimension_008 | 80.1 [72.7–99.9] | 93.1 [88.7–116.7] | 101 [97–118] | 119 [117–130] | 108 [105–123] | 101 [97–118] | 96.9 [93.0–117.0] | 108 [106–140] | 117 [106–125] | 1.00× |
| dimension_033 | 37.5 [32.7–51.3] | 53.2 [49.5–64.5] | 54.0 [47.7–63.7] | 65.0 [61.5–74.7] | 110 [97–123] | 56.6 [47.8–63.4] | 51.9 [44.6–67.2] | 71.7 [68.6–85.3] | 106 [100–114] | 1.00× |
| uscensus2000 | 1.79 [1.76–4.14] | 2.10 [2.07–4.42] | 1.99 [1.97–4.54] | 9.60 [8.07–12.19] | 3.77 [3.48–8.53] | 2.30 [2.25–4.99] | 2.04 [2.01–4.82] | 6.78 [6.72–9.88] | 4.14 [3.63–8.81] | 1.00× |
| weather_sept_85 | 3865 [3826–4104] | 1675 [1637–1754] | 1638 [1626–1758] | 1814 [1777–1910] | 5503 [5383–5567] | 1613 [1569–1667] | 1625 [1587–1722] | 1860 [1788–1973] | 5385 [5299–5469] | 2.40× |
| weather_sept_85_srt | 415 [410–429] | 444 [432–537] | 446 [440–475] | 530 [525–551] | 733 [724–810] | 458 [436–509] | 456 [446–472] | 541 [520–594] | 728 [710–762] | 1.00× |
| wikileaks-noquotes | 88.6 [77.2–96.7] | 117 [110–134] | 111 [106–125] | 144 [142–154] | 204 [194–211] | 117 [113–136] | 112 [107–123] | 150 [144–158] | 206 [199–223] | 1.00× |
| wikileaks-noquotes_srt | 11.6 [10.3–24.1] | 12.7 [10.0–32.1] | 17.1 [13.7–32.5] | 26.9 [24.6–38.7] | 34.4 [31.1–46.5] | 12.5 [9.0–27.7] | 15.8 [14.1–28.3] | 37.2 [31.9–52.8] | 35.2 [31.1–49.0] | 1.00× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2315 [2287–2340] | 725 [705–755] | 656 [650–698] | 985 [981–1029] | 2018 [1929–2252] | 720 [702–745] | 673 [645–703] | 890 [883–964] | 1971 [1880–2199] | 3.53× |
| census-income_srt | 1743 [1728–1793] | 765 [755–838] | 737 [722–743] | 2180 [2133–2258] | 1274 [1234–1407] | 762 [745–831] | 749 [727–831] | 2135 [2081–2246] | 1250 [1214–1398] | 2.37× |
| census1881 | 189 [185–206] | 735 [724–798] | 714 [693–747] | 540 [522–582] | 574 [544–645] | 724 [714–773] | 736 [711–748] | 508 [500–556] | 555 [537–730] | 1.00× |
| census1881_srt | 130 [125–152] | 234 [233–247] | 236 [229–261] | 260 [251–271] | 366 [346–434] | 229 [226–246] | 244 [234–270] | 251 [240–265] | 361 [347–474] | 1.00× |
| dimension_003 | 849 [832–873] | 1668 [1667–1796] | 1741 [1690–1787] | 1088 [1058–1134] | 3395 [3362–3517] | 1671 [1612–1738] | 1730 [1687–1804] | 1092 [1055–1116] | 3261 [3230–3419] | 1.00× |
| dimension_008 | 615 [598–633] | 743 [712–832] | 742 [733–804] | 478 [464–517] | 1411 [1375–1514] | 698 [679–719] | 736 [735–774] | 478 [476–557] | 1364 [1316–1482] | 1.29× |
| dimension_033 | 244 [236–264] | 248 [243–263] | 249 [245–266] | 316 [309–359] | 465 [447–502] | 233 [229–255] | 253 [246–267] | 317 [313–327] | 438 [428–479] | 1.04× |
| uscensus2000 | 64.4 [61.9–71.0] | 211 [209–239] | 203 [197–210] | 175 [172–189] | 256 [248–289] | 211 [207–245] | 213 [211–246] | 173 [169–181] | 238 [233–263] | 1.00× |
| weather_sept_85 | 7471 [7422–7496] | 2665 [2644–2790] | 2408 [2361–2532] | 4299 [4222–4398] | 8220 [8091–8377] | 2635 [2531–2719] | 2424 [2382–2468] | 4008 [3871–4047] | 8462 [8351–8788] | 3.10× |
| weather_sept_85_srt | 2777 [2734–2803] | 1150 [1124–1182] | 1157 [1140–1256] | 2449 [2405–2539] | 1895 [1870–2046] | 1154 [1095–1292] | 1147 [1116–1225] | 2396 [2359–2422] | 1904 [1839–2097] | 2.42× |
| wikileaks-noquotes | 394 [380–404] | 398 [384–404] | 390 [378–418] | 651 [642–736] | 760 [734–794] | 393 [390–428] | 394 [378–441] | 647 [626–708] | 752 [723–804] | 1.01× |
| wikileaks-noquotes_srt | 141 [128–150] | 216 [211–257] | 218 [209–236] | 391 [378–421] | 395 [371–435] | 217 [204–231] | 232 [220–258] | 385 [366–422] | 377 [349–418] | 1.00× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 2428 [2403–2452] | 1019 [1000–1123] | 960 [949–1071] | 1710 [1687–1811] | 2065 [2007–2221] | 917 [900–990] | 915 [904–926] | 1651 [1616–1746] | 1978 [1943–2141] | 2.65× |
| census-income_srt | 2151 [2133–2201] | 798 [794–823] | 780 [763–806] | 4613 [4576–4659] | 2710 [2648–3143] | 749 [737–809] | 778 [759–869] | 4545 [4477–4621] | 2664 [2536–3109] | 2.87× |
| census1881 | 185 [181–194] | 696 [680–719] | 695 [683–771] | 499 [491–564] | 547 [545–601] | 685 [680–776] | 695 [683–738] | 488 [481–559] | 571 [540–836] | 1.00× |
| census1881_srt | 140 [132–154] | 236 [233–262] | 245 [240–256] | 277 [269–312] | 811 [766–886] | 253 [237–265] | 230 [226–239] | 270 [266–288] | 784 [770–888] | 1.00× |
| dimension_003 | 910 [881–922] | 1735 [1711–1848] | 1734 [1695–1844] | 1135 [1111–1215] | 6733 [6561–7264] | 1720 [1659–1748] | 1705 [1684–1821] | 1125 [1100–1213] | 6664 [6519–7323] | 1.00× |
| dimension_008 | 688 [681–696] | 761 [760–836] | 763 [741–781] | 578 [569–614] | 11342 [10720–12345] | 754 [738–772] | 756 [751–812] | 583 [573–632] | 11353 [11264–12177] | 1.19× |
| dimension_033 | 421 [410–434] | 278 [258–309] | 272 [253–286] | 480 [468–552] | 1962 [1905–2832] | 249 [248–260] | 261 [254–300] | 488 [483–567] | 1970 [1851–2690] | 1.69× |
| uscensus2000 | 68.3 [66.8–73.8] | 209 [207–217] | 202 [199–206] | 179 [175–187] | 252 [248–273] | 210 [208–232] | 210 [208–214] | 178 [176–188] | 236 [234–255] | 1.00× |
| weather_sept_85 | 7898 [7840–8025] | 3727 [3668–3768] | 3678 [3603–3761] | 5180 [5098–5323] | 8011 [7803–8181] | 3324 [3204–3378] | 3305 [3245–3419] | 5003 [4914–5052] | 8081 [7960–8132] | 2.39× |
| weather_sept_85_srt | 3598 [3574–3625] | 1292 [1263–1383] | 1270 [1231–1375] | 4952 [4933–5149] | 6261 [5883–6985] | 1253 [1248–1327] | 1273 [1263–1365] | 4958 [4856–5056] | 5727 [5472–6861] | 2.87× |
| wikileaks-noquotes | 737 [724–745] | 358 [352–366] | 372 [365–407] | 981 [973–1003] | 2738 [2706–3353] | 362 [354–381] | 374 [355–405] | 970 [923–997] | 2723 [2644–3320] | 2.06× |
| wikileaks-noquotes_srt | 189 [180–216] | 186 [179–204] | 202 [194–215] | 426 [421–456] | 1463 [1411–1733] | 183 [174–212] | 185 [179–204] | 425 [409–473] | 1499 [1460–1848] | 1.04× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1921 [1883–1934] | 910 [848–954] | 711 [689–764] | 1684 [1652–1821] | 2031 [1962–2098] | 904 [881–924] | 707 [688–749] | 1649 [1590–1690] | 1982 [1958–2028] | 2.72× |
| census-income_srt | 1420 [1400–1452] | 549 [533–592] | 540 [537–565] | 2266 [2239–2374] | 1238 [1202–1309] | 552 [532–624] | 546 [527–559] | 2239 [2186–2261] | 1195 [1158–1214] | 2.63× |
| census1881 | 128 [124–140] | 371 [366–391] | 379 [370–405] | 178 [171–198] | 304 [300–321] | 371 [364–424] | 359 [351–403] | 193 [186–200] | 307 [295–352] | 1.00× |
| census1881_srt | 72.4 [68.4–92.5] | 134 [124–166] | 140 [130–158] | 139 [131–149] | 395 [391–479] | 129 [124–147] | 137 [127–144] | 131 [125–145] | 395 [390–469] | 1.00× |
| dimension_003 | 587 [575–590] | 1181 [1145–1264] | 1190 [1173–1278] | 850 [824–949] | 2906 [2785–3019] | 1144 [1134–1201] | 1161 [1144–1190] | 826 [807–840] | 2845 [2731–2880] | 1.00× |
| dimension_008 | 427 [420–438] | 651 [648–732] | 664 [642–691] | 403 [392–423] | 2405 [2363–2816] | 642 [640–678] | 635 [633–665] | 398 [388–448] | 2382 [2300–2769] | 1.07× |
| dimension_033 | 182 [175–191] | 194 [187–216] | 198 [193–211] | 204 [194–224] | 354 [329–420] | 196 [184–205] | 200 [193–215] | 207 [201–235] | 338 [316–396] | 1.00× |
| uscensus2000 | 35.4 [34.6–44.5] | 101 [98–108] | 95.9 [93.6–102.9] | 93.4 [92.7–102.5] | 146 [138–159] | 106 [98–115] | 104 [100–115] | 93.4 [89.2–118.0] | 136 [130–143] | 1.00× |
| weather_sept_85 | 4386 [4343–4421] | 2414 [2345–2445] | 2160 [2107–2226] | 4320 [4225–4358] | 8328 [8249–8577] | 2341 [2305–2431] | 2193 [2122–2279] | 4390 [4344–4474] | 8604 [8502–8721] | 2.03× |
| weather_sept_85_srt | 2020 [1993–2044] | 947 [929–1001] | 952 [911–971] | 2213 [2153–2237] | 2098 [2068–2194] | 942 [927–1052] | 933 [911–947] | 2207 [2180–2271] | 2086 [2040–2174] | 2.16× |
| wikileaks-noquotes | 350 [346–366] | 267 [251–291] | 279 [262–310] | 360 [347–373] | 598 [572–690] | 262 [254–274] | 276 [265–306] | 355 [351–385] | 591 [575–645] | 1.34× |
| wikileaks-noquotes_srt | 97.4 [89.9–119.3] | 133 [113–152] | 123 [117–156] | 118 [114–141] | 292 [280–311] | 116 [109–137] | 121 [115–141] | 120 [111–139] | 280 [275–319] | 1.00× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 14.7 [11.1–14.7] | 5.60 [4.59–6.32] | 6.65 [5.95–6.73] | 7.11 [4.34–7.33] |
| croaring-avx2 | 16.1 [11.0–16.2] | 5.83 [2.49–7.46] | 10.9 [9.5–11.1] | 7.87 [5.31–8.16] |
| croaring-default | 16.0 [11.5–16.0] | 7.74 [2.66–8.46] | 9.68 [7.25–11.93] | 7.61 [5.20–7.88] |
| roaring-rs | 15.6 [12.5–15.7] | 6.74 [5.30–8.72] | 2.40 [2.05–2.48] | 6.05 [4.54–6.23] |
| go | 3.56 [2.92–3.67] | 1.85 [1.81–1.88] | 1.32 [1.07–1.40] | 2.45 [1.84–2.68] |
| croaring-avx2-v3 | 16.1 [12.0–16.2] | 7.06 [2.51–8.43] | 11.2 [8.8–12.1] | 7.86 [5.32–8.04] |
| croaring-default-v3 | 16.0 [11.1–16.0] | 6.16 [2.47–7.13] | 11.7 [9.1–12.0] | 7.67 [5.22–7.88] |
| roaring-rs-v3 | 15.6 [12.6–15.6] | 8.53 [5.90–8.95] | 2.67 [2.20–2.70] | 6.10 [4.66–6.30] |
| go-v3 | 3.53 [2.90–3.66] | 1.85 [1.79–1.90] | 1.35 [1.16–1.43] | 2.57 [1.90–2.69] |
| memcpy | 16.9 [13.7–16.9] | 14.2 [9.3–16.2] | 49.6 [49.4–50.0] | 14.2 [10.2–14.5] |
| roarproof ÷ fastest library | 1.10× slower | 1.52× slower | 1.76× slower | 1.11× slower |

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
| dense1 | croaring-default-v3 | 2099208 | +0 | 1.000 | 436 |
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
| census-income_srt | croaring-default | 455805 | +0 | 1.000 | 614 |
| census-income_srt | roaring-rs | 455805 | +0 | 1.606 | 322 |
| census-income_srt | go | 455805 | +0 | 7.075 | 308 |
| census-income_srt | croaring-avx2-v3 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | croaring-default-v3 | 455805 | +0 | 1.000 | 614 |
| census-income_srt | roaring-rs-v3 | 455805 | +0 | 1.606 | 334 |
| census-income_srt | go-v3 | 455805 | +0 | 7.075 | 308 |
| census1881 | roarproof | 1891964 | +0 | n/a | 382 |
| census1881 | croaring-avx2 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default | 1891964 | +0 | 1.000 | 614 |
| census1881 | roaring-rs | 1891964 | +0 | 1.351 | 322 |
| census1881 | go | 1891964 | +0 | 4.290 | 308 |
| census1881 | croaring-avx2-v3 | 1891964 | +0 | 1.000 | 614 |
| census1881 | croaring-default-v3 | 1891964 | +0 | 1.000 | 614 |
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
| dimension_033 | croaring-default | 72865 | +0 | 1.000 | 661 |
| dimension_033 | roaring-rs | 72865 | +0 | 1.846 | 322 |
| dimension_033 | go | 72865 | +0 | 13.254 | 308 |
| dimension_033 | croaring-avx2-v3 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | croaring-default-v3 | 72865 | +0 | 1.000 | 661 |
| dimension_033 | roaring-rs-v3 | 72865 | +0 | 1.846 | 334 |
| dimension_033 | go-v3 | 72865 | +0 | 13.254 | 308 |
| uscensus2000 | roarproof | 31308 | +0 | n/a | 382 |
| uscensus2000 | croaring-avx2 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | roaring-rs | 31308 | +0 | 1.011 | 322 |
| uscensus2000 | go | 31308 | +0 | 3.255 | 308 |
| uscensus2000 | croaring-avx2-v3 | 31308 | +0 | 1.000 | 661 |
| uscensus2000 | croaring-default-v3 | 31308 | +0 | 1.000 | 661 |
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
| weather_sept_85_srt | croaring-default | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | roaring-rs | 684777 | +0 | 1.771 | 322 |
| weather_sept_85_srt | go | 684777 | +0 | 12.075 | 308 |
| weather_sept_85_srt | croaring-avx2-v3 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | croaring-default-v3 | 684777 | +0 | 1.000 | 797 |
| weather_sept_85_srt | roaring-rs-v3 | 684777 | +0 | 1.771 | 334 |
| weather_sept_85_srt | go-v3 | 684777 | +0 | 12.075 | 308 |
| wikileaks-noquotes | roarproof | 202770 | +0 | n/a | 382 |
| wikileaks-noquotes | croaring-avx2 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | roaring-rs | 202770 | +0 | 1.721 | 322 |
| wikileaks-noquotes | go | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes | croaring-avx2-v3 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | croaring-default-v3 | 202770 | +0 | 1.000 | 797 |
| wikileaks-noquotes | roaring-rs-v3 | 202770 | +0 | 1.721 | 334 |
| wikileaks-noquotes | go-v3 | 202770 | +0 | 13.090 | 308 |
| wikileaks-noquotes_srt | roarproof | 58726 | +0 | n/a | 382 |
| wikileaks-noquotes_srt | croaring-avx2 | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | croaring-default | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | roaring-rs | 58726 | +0 | 1.706 | 322 |
| wikileaks-noquotes_srt | go | 58726 | +0 | 10.865 | 308 |
| wikileaks-noquotes_srt | croaring-avx2-v3 | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | croaring-default-v3 | 58726 | +0 | 1.000 | 797 |
| wikileaks-noquotes_srt | roaring-rs-v3 | 58726 | +0 | 1.706 | 334 |
| wikileaks-noquotes_srt | go-v3 | 58726 | +0 | 10.865 | 308 |

#### 3. Building an index (ns per ID)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 5.87 [5.82–5.88] | 5.63 [5.59–5.72] | 7.90 [7.88–7.92] | 7.51 [7.49–7.55] |
| roarproof-encode_sorted | 0.784 [0.778–0.914] | 0.894 [0.878–1.538] | 1.00 [1.00–1.01] | 0.648 [0.624–0.753] |
| roarproof-encode_sorted_checked | 1.06 [1.05–1.13] | 1.19 [1.14–1.22] | 1.50 [1.48–1.50] | 0.957 [0.932–1.013] |
| c-encoder | 0.916 [0.886–1.035] | 1.58 [1.54–2.09] | 1.17 [1.16–1.17] | 0.707 [0.688–0.754] |
| croaring-avx2 | 4.05 [4.01–4.06] | 6.26 [6.24–6.31] | 3.92 [3.90–3.94] | 4.20 [4.16–4.24] |
| croaring-default | 3.93 [3.89–3.95] | 6.06 [5.95–6.19] | 3.89 [3.84–3.90] | 4.19 [4.15–4.24] |
| roaring-rs | 3.11 [3.09–3.25] | 5.97 [5.94–6.03] | 3.19 [3.18–3.22] | 3.61 [3.57–3.73] |
| go | 3.35 [3.31–3.52] | 6.60 [6.59–6.64] | 3.36 [3.33–3.40] | 3.87 [3.83–3.97] |
| croaring-avx2-v3 | 3.03 [3.02–3.11] | 6.04 [5.96–6.13] | 3.11 [3.09–3.16] | 3.51 [3.47–3.55] |
| croaring-default-v3 | 3.07 [3.01–3.09] | 5.96 [5.94–6.07] | 3.15 [3.13–3.18] | 3.52 [3.48–3.55] |
| roaring-rs-v3 | 3.22 [3.17–3.23] | 5.69 [5.66–5.72] | 3.29 [3.28–3.32] | 3.56 [3.53–3.60] |
| go-v3 | 3.30 [3.29–3.48] | 6.49 [6.45–6.55] | 3.31 [3.29–3.34] | 3.83 [3.79–3.91] |
| roarproof ÷ fastest library | 1.94× slower | 1.01× faster | 2.54× slower | 2.14× slower |
| roarproof-encode_sorted ÷ fastest library | 3.86× faster | 6.36× faster | 3.11× faster | 5.42× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 2.86× faster | 4.78× faster | 2.08× faster | 3.67× faster |
| c-encoder ÷ fastest library | 3.31× faster | 3.61× faster | 2.66× faster | 4.96× faster |
| roarproof-encode_sorted ÷ c-encoder | 0.86× | 0.57× | 0.86× | 0.92× |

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
| sparse | croaring-default-v3 | 20501214 | +0 | 703546.000 | 879 |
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
| dense1 | croaring-default-v3 | 2099208 | +0 | 5898.000 | 911 |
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
| dimension_033 | croaring-default-v3 | 72865 | +109 | 155.676 | 1106 |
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
| uscensus2000 | croaring-default-v3 | 31308 | +704 | 35.080 | 1106 |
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
