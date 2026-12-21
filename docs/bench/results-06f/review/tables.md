
Result checks: 4050 pairs of implementations compared, 0 mismatches.
Medians, with [min–max] over the timed passes.

#### 1. Dense intersections, synthetic, 256 pairs (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 881 [879–882] | 555 [553–555] | 884 [882–887] | 883 [880–883] | 883 [880–887] |
| croaring-avx2 | 973 [970–975] | 536 [534–537] | 889 [887–891] | 894 [893–896] | 895 [893–897] |
| croaring-default | 2712 [2704–2714] | 484 [482–485] | 2639 [2635–2646] | 2633 [2631–2645] | 2632 [2628–2639] |
| roaring-rs | 2634 [2628–2634] | 694 [691–698] | 2620 [2614–2629] | 2626 [2618–2632] | 2626 [2615–2635] |
| go | 1493 [1474–1575] | 496 [488–544] | 1342 [1301–1380] | 1509 [1502–1522] | 1490 [1489–1499] |
| croaring-avx2-v3 | 973 [970–975] | 535 [534–536] | 893 [892–895] | 896 [894–896] | 893 [890–894] |
| croaring-default-v3 | 2719 [2707–2725] | 485 [482–487] | 2644 [2637–2646] | 2638 [2636–2644] | 2643 [2635–2646] |
| roaring-rs-v3 | 2240 [2237–2244] | 492 [492–494] | 2240 [2237–2242] | 2244 [2239–2247] | 2247 [2242–2253] |
| go-v3 | 1554 [1518–1568] | 502 [489–543] | 1270 [1263–1308] | 1499 [1479–1535] | 1502 [1482–1518] |
| roarproof ÷ fastest | 1.00× | 1.15× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 514.000; croaring-default 514.000; roaring-rs 263.003; go 535.006; croaring-avx2-v3 514.000; croaring-default-v3 514.000; roaring-rs-v3 263.003; go-v3 535.006; checks (cardinalities): and 4195388 and_count 4195388 or 12587262 xor 8391874 andnot 4196463.

#### 1. Dense intersections, one pair, in the cache (`hot`) (ns per container pair)

| Implementation | and | and count | or | xor | andnot |
|---|---|---|---|---|---|
| roarproof | 252 [241–254] | 189 [188–192] | 252 [248–256] | 253 [251–254] | 251 [249–255] |
| croaring-avx2 | 378 [373–381] | 168 [165–169] | 318 [311–320] | 325 [324–327] | 321 [319–325] |
| croaring-default | 284 [282–286] | 60.4 [60.0–65.8] | 252 [251–258] | 254 [250–256] | 254 [248–257] |
| roaring-rs | 778 [773–779] | 685 [681–687] | 775 [772–781] | 776 [773–778] | 778 [774–780] |
| go | 1012 [1005–1015] | 64.8 [62.4–69.5] | 1004 [979–1063] | 1104 [1089–1130] | 1104 [1092–1129] |
| croaring-avx2-v3 | 376 [373–380] | 167 [164–168] | 326 [323–334] | 333 [317–334] | 318 [304–332] |
| croaring-default-v3 | 286 [283–288] | 63.6 [59.7–71.0] | 258 [251–259] | 255 [252–257] | 255 [252–258] |
| roaring-rs-v3 | 336 [330–339] | 216 [212–219] | 338 [336–343] | 335 [333–337] | 337 [333–343] |
| go-v3 | 1073 [1002–1088] | 65.6 [62.9–69.0] | 1055 [1037–1065] | 1092 [1078–1116] | 1068 [1057–1070] |
| roarproof ÷ fastest | 1.00× | 3.12× | 1.00× | 1.00× | 1.00× |

Allocations per operation: roarproof n/a; croaring-avx2 4.000; croaring-default 4.000; roaring-rs 2.000; go 6.000; croaring-avx2-v3 4.000; croaring-default-v3 4.000; roaring-rs-v3 2.000; go-v3 6.000; checks (cardinalities): and 16199 and_count 16199 or 49122 xor 32923 andnot 16439.

#### 1. Successive `and` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 978 [954–1017] | 585 [581–676] | 541 [530–578] | 837 [825–931] | 1620 [1568–1680] | 569 [564–648] | 518 [515–580] | 809 [789–835] | 1596 [1547–1666] | 1.89× |
| census-income_srt | 470 [457–545] | 389 [382–442] | 386 [374–446] | 918 [890–961] | 692 [662–727] | 371 [365–400] | 375 [372–410] | 871 [856–941] | 677 [667–741] | 1.27× |
| census1881 | 12.2 [12.1–15.8] | 9.68 [9.60–13.93] | 10.0 [9.9–14.1] | 15.2 [15.1–19.2] | 15.0 [13.2–23.1] | 9.68 [9.47–14.18] | 9.59 [9.56–13.80] | 15.5 [15.2–19.2] | 17.1 [12.8–25.5] | 1.27× |
| census1881_srt | 12.9 [12.8–22.3] | 21.9 [19.1–28.6] | 21.4 [20.9–28.9] | 27.9 [23.9–38.2] | 28.8 [24.9–35.5] | 20.4 [19.3–28.4] | 21.8 [21.0–28.8] | 24.3 [24.0–31.7] | 27.6 [25.0–42.0] | 1.00× |
| dimension_003 | 162 [160–192] | 574 [567–617] | 597 [595–633] | 303 [283–314] | 545 [538–568] | 569 [566–652] | 571 [564–627] | 296 [294–308] | 536 [529–600] | 1.00× |
| dimension_008 | 175 [173–183] | 369 [368–403] | 404 [403–454] | 299 [297–332] | 625 [621–702] | 366 [365–375] | 392 [391–397] | 304 [303–312] | 600 [589–622] | 1.00× |
| dimension_033 | 55.1 [40.1–71.8] | 89.9 [84.9–95.7] | 85.2 [82.0–96.8] | 77.0 [75.2–88.9] | 146 [140–160] | 84.6 [81.4–93.8] | 85.1 [81.2–95.5] | 78.7 [75.6–88.7] | 145 [136–153] | 1.00× |
| uscensus2000 | 7.42 [7.39–10.60] | 8.38 [8.02–12.55] | 8.43 [8.23–12.31] | 10.3 [10.2–14.3] | 11.0 [10.0–15.8] | 8.33 [7.82–11.93] | 8.25 [7.84–11.87] | 11.9 [11.9–17.1] | 11.4 [10.6–14.6] | 1.00× |
| weather_sept_85 | 3200 [3142–3233] | 1992 [1919–2150] | 1872 [1818–2249] | 2514 [2467–2597] | 6225 [6169–6491] | 1926 [1866–2111] | 1849 [1769–1900] | 2456 [2381–2506] | 6100 [6072–6251] | 1.73× |
| weather_sept_85_srt | 594 [585–644] | 556 [549–658] | 560 [549–640] | 880 [856–931] | 986 [973–1068] | 543 [531–605] | 553 [548–600] | 860 [848–948] | 1010 [963–1112] | 1.09× |
| wikileaks-noquotes | 114 [111–125] | 141 [134–153] | 141 [137–187] | 164 [160–203] | 261 [248–300] | 146 [141–179] | 148 [143–193] | 163 [159–195] | 262 [250–304] | 1.00× |
| wikileaks-noquotes_srt | 23.2 [21.3–38.5] | 46.9 [44.9–57.1] | 51.4 [50.1–60.9] | 45.1 [42.4–59.6] | 76.6 [71.7–89.3] | 47.8 [45.8–57.3] | 49.9 [46.2–58.4] | 50.6 [43.6–60.5] | 75.9 [70.5–92.9] | 1.00× |

#### 1. Successive `and_count` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 606 [598–677] | 425 [422–517] | 432 [429–468] | 502 [493–565] | 1280 [1262–1393] | 420 [415–433] | 427 [421–445] | 486 [474–528] | 1244 [1240–1267] | 1.44× |
| census-income_srt | 324 [320–355] | 299 [297–308] | 297 [295–308] | 503 [491–548] | 487 [479–540] | 299 [294–307] | 311 [298–357] | 489 [484–540] | 486 [485–572] | 1.09× |
| census1881 | 9.79 [9.73–11.81] | 2.22 [2.19–5.25] | 2.26 [2.17–5.68] | 10.2 [10.1–12.1] | 6.77 [6.28–10.62] | 2.00 [1.95–5.60] | 2.27 [2.14–6.69] | 7.35 [7.30–9.34] | 6.84 [6.58–10.60] | 4.89× |
| census1881_srt | 9.98 [9.69–16.26] | 5.05 [4.73–12.16] | 5.16 [4.51–12.37] | 10.8 [10.6–17.5] | 8.46 [7.10–34.79] | 4.83 [4.50–12.27] | 4.92 [4.67–13.29] | 9.29 [9.18–16.43] | 8.07 [7.30–16.38] | 2.06× |
| dimension_003 | 126 [123–136] | 153 [143–174] | 163 [152–195] | 230 [229–237] | 163 [159–172] | 163 [145–172] | 141 [138–157] | 219 [206–247] | 167 [161–174] | 1.00× |
| dimension_008 | 80.9 [71.7–110.3] | 90.5 [85.5–112.9] | 104 [98–114] | 115 [112–126] | 108 [103–119] | 99.9 [97.3–137.7] | 102 [91–131] | 112 [99–120] | 115 [106–134] | 1.00× |
| dimension_033 | 29.3 [27.3–44.7] | 53.9 [48.1–64.2] | 50.1 [47.0–63.5] | 64.3 [61.6–72.6] | 102 [95–114] | 51.4 [47.1–61.3] | 57.9 [53.9–66.0] | 64.1 [60.7–72.3] | 102 [96–121] | 1.00× |
| uscensus2000 | 7.07 [7.02–10.51] | 2.07 [2.03–4.46] | 2.37 [2.32–4.73] | 8.35 [8.26–10.35] | 4.12 [3.54–6.93] | 1.94 [1.89–4.40] | 2.02 [1.92–4.45] | 7.69 [7.65–10.74] | 3.92 [3.52–7.11] | 3.65× |
| weather_sept_85 | 2453 [2386–2486] | 1622 [1595–1699] | 1622 [1602–1720] | 1800 [1755–1856] | 5414 [5369–5512] | 1593 [1565–1681] | 1586 [1556–1679] | 1800 [1781–1905] | 5343 [5318–5403] | 1.55× |
| weather_sept_85_srt | 418 [407–483] | 432 [429–514] | 442 [429–503] | 518 [512–603] | 722 [715–804] | 435 [425–485] | 450 [437–511] | 520 [501–588] | 718 [701–802] | 1.00× |
| wikileaks-noquotes | 93.5 [89.5–106.3] | 111 [106–125] | 110 [106–123] | 142 [140–147] | 198 [190–257] | 113 [109–149] | 109 [103–121] | 140 [138–156] | 201 [190–237] | 1.00× |
| wikileaks-noquotes_srt | 14.4 [11.5–26.5] | 17.3 [14.1–28.6] | 14.8 [12.1–27.7] | 31.6 [25.9–41.9] | 36.7 [33.8–47.8] | 13.0 [9.3–30.0] | 15.6 [12.8–27.9] | 34.4 [31.7–41.4] | 36.2 [31.8–46.8] | 1.11× |

#### 1. Successive `or` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1688 [1656–1783] | 708 [696–771] | 653 [639–684] | 966 [957–1065] | 1937 [1889–2133] | 702 [687–762] | 652 [641–731] | 890 [880–987] | 1962 [1883–2099] | 2.59× |
| census-income_srt | 986 [934–1008] | 736 [723–868] | 722 [716–792] | 2152 [2113–2212] | 1241 [1207–1296] | 737 [726–822] | 729 [715–769] | 2089 [2071–2173] | 1247 [1204–1359] | 1.37× |
| census1881 | 386 [366–415] | 705 [702–761] | 706 [672–751] | 517 [492–558] | 570 [554–681] | 718 [704–759] | 721 [688–747] | 513 [493–595] | 556 [547–663] | 1.00× |
| census1881_srt | 139 [132–166] | 234 [230–246] | 236 [230–257] | 249 [245–270] | 364 [353–493] | 226 [222–249] | 248 [234–267] | 240 [233–260] | 360 [349–503] | 1.00× |
| dimension_003 | 816 [787–839] | 1668 [1627–1733] | 1699 [1681–1783] | 1061 [1058–1179] | 3428 [3367–3450] | 1637 [1594–1702] | 1712 [1652–1762] | 1087 [1062–1116] | 3274 [3196–3341] | 1.00× |
| dimension_008 | 341 [339–347] | 707 [693–759] | 722 [718–814] | 462 [452–513] | 1486 [1377–1522] | 686 [682–745] | 720 [718–750] | 466 [459–513] | 1356 [1314–1414] | 1.00× |
| dimension_033 | 218 [207–225] | 242 [235–255] | 246 [240–265] | 308 [299–358] | 461 [434–524] | 238 [230–273] | 244 [236–261] | 309 [301–324] | 439 [421–485] | 1.00× |
| uscensus2000 | 84.2 [80.9–95.4] | 207 [204–216] | 204 [203–254] | 171 [167–186] | 243 [241–304] | 207 [204–213] | 204 [200–211] | 170 [166–195] | 249 [233–296] | 1.00× |
| weather_sept_85 | 7388 [7322–7565] | 2604 [2549–2680] | 2422 [2322–2464] | 4245 [4178–4298] | 7607 [7563–8210] | 2584 [2542–2632] | 2378 [2334–2438] | 3868 [3841–3895] | 7603 [7464–8003] | 3.11× |
| weather_sept_85_srt | 1264 [1257–1279] | 1131 [1115–1217] | 1137 [1112–1208] | 2437 [2380–2469] | 1925 [1825–1989] | 1126 [1108–1221] | 1122 [1101–1214] | 2390 [2332–2430] | 1859 [1823–1941] | 1.13× |
| wikileaks-noquotes | 416 [407–421] | 383 [369–396] | 378 [372–414] | 633 [625–694] | 741 [724–830] | 383 [372–424] | 389 [382–441] | 621 [608–733] | 756 [712–831] | 1.10× |
| wikileaks-noquotes_srt | 166 [152–181] | 210 [203–226] | 221 [219–240] | 380 [356–435] | 371 [356–392] | 207 [198–268] | 214 [210–235] | 368 [353–395] | 351 [346–425] | 1.00× |

#### 1. Successive `xor` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1735 [1697–1802] | 994 [973–1063] | 1003 [941–1020] | 1683 [1666–1766] | 2057 [2010–2143] | 911 [902–995] | 903 [884–945] | 1632 [1596–1698] | 2003 [1905–2075] | 1.92× |
| census-income_srt | 1013 [979–1077] | 785 [769–827] | 762 [759–809] | 4560 [4516–4602] | 2715 [2641–2822] | 750 [739–848] | 752 [739–862] | 4501 [4408–4512] | 2641 [2529–3035] | 1.35× |
| census1881 | 370 [365–430] | 682 [657–713] | 661 [654–760] | 497 [483–538] | 573 [560–621] | 673 [662–742] | 669 [658–740] | 491 [482–514] | 563 [558–649] | 1.00× |
| census1881_srt | 135 [131–156] | 232 [227–269] | 242 [229–281] | 277 [266–319] | 788 [782–848] | 228 [224–239] | 233 [224–244] | 262 [254–302] | 825 [792–857] | 1.00× |
| dimension_003 | 810 [800–870] | 1698 [1677–1790] | 1736 [1684–1784] | 1091 [1080–1166] | 5929 [5881–6239] | 1684 [1632–1740] | 1686 [1644–1780] | 1092 [1084–1189] | 6102 [5985–7064] | 1.00× |
| dimension_008 | 379 [368–442] | 745 [741–820] | 749 [740–805] | 574 [565–631] | 10189 [8895–10784] | 726 [725–815] | 741 [736–818] | 564 [561–621] | 8650 [8565–9787] | 1.00× |
| dimension_033 | 206 [200–231] | 249 [241–280] | 256 [250–318] | 474 [466–539] | 1894 [1854–2311] | 249 [242–262] | 256 [248–287] | 469 [462–543] | 1876 [1839–2022] | 1.00× |
| uscensus2000 | 87.5 [83.6–96.9] | 210 [208–225] | 206 [203–212] | 173 [169–209] | 245 [240–306] | 215 [213–225] | 204 [201–242] | 173 [168–181] | 247 [233–285] | 1.00× |
| weather_sept_85 | 7417 [7360–7535] | 3714 [3678–3723] | 3649 [3610–3696] | 5089 [5043–5209] | 7634 [7544–7712] | 3265 [3235–3334] | 3236 [3190–3292] | 4856 [4812–4897] | 7238 [7143–7423] | 2.29× |
| weather_sept_85_srt | 1315 [1277–1360] | 1257 [1243–1386] | 1252 [1227–1343] | 4909 [4841–4996] | 5258 [5216–6386] | 1244 [1219–1318] | 1230 [1220–1317] | 4880 [4842–4922] | 5140 [5017–6063] | 1.07× |
| wikileaks-noquotes | 408 [403–429] | 357 [344–413] | 363 [351–365] | 955 [937–1044] | 2710 [2652–2782] | 351 [344–359] | 372 [363–424] | 942 [920–1046] | 2742 [2627–2812] | 1.16× |
| wikileaks-noquotes_srt | 158 [153–174] | 183 [172–215] | 193 [186–206] | 409 [404–421] | 1450 [1421–1493] | 174 [169–193] | 188 [177–211] | 411 [401–424] | 1457 [1441–1512] | 1.00× |

#### 1. Successive `andnot` on real data (µs per pass; all container kinds)

| Data set | roarproof | croaring-avx2 | croaring-default | roaring-rs | go | croaring-avx2-v3 | croaring-default-v3 | roaring-rs-v3 | go-v3 | roarproof ÷ fastest |
|---|---|---|---|---|---|---|---|---|---|---|
| census-income | 1132 [1118–1226] | 857 [851–939] | 703 [698–799] | 1656 [1628–1773] | 1986 [1933–2076] | 862 [846–879] | 690 [689–787] | 1617 [1587–1694] | 1974 [1922–2084] | 1.64× |
| census-income_srt | 716 [691–767] | 528 [519–561] | 519 [510–624] | 2207 [2186–2255] | 1212 [1193–1278] | 531 [522–622] | 529 [517–617] | 2228 [2151–2274] | 1214 [1166–1282] | 1.38× |
| census1881 | 196 [191–204] | 358 [354–380] | 355 [346–389] | 183 [179–202] | 313 [307–347] | 357 [352–367] | 356 [347–428] | 192 [183–212] | 313 [302–344] | 1.07× |
| census1881_srt | 82.3 [77.2–95.1] | 130 [122–144] | 137 [126–145] | 129 [128–146] | 408 [395–445] | 134 [123–165] | 127 [121–143] | 125 [119–137] | 394 [388–401] | 1.00× |
| dimension_003 | 569 [547–623] | 1151 [1119–1175] | 1169 [1157–1265] | 822 [816–926] | 2862 [2790–2920] | 1120 [1111–1212] | 1129 [1114–1204] | 819 [791–853] | 2788 [2701–2818] | 1.00× |
| dimension_008 | 278 [265–307] | 625 [624–697] | 644 [639–661] | 402 [399–464] | 2341 [2304–2435] | 627 [623–724] | 626 [623–668] | 377 [376–384] | 2381 [2292–2442] | 1.00× |
| dimension_033 | 140 [129–184] | 189 [183–244] | 203 [193–211] | 201 [196–224] | 334 [324–397] | 186 [181–243] | 192 [188–207] | 209 [196–223] | 323 [316–406] | 1.00× |
| uscensus2000 | 42.9 [41.1–51.7] | 104 [98–121] | 105 [99–130] | 90.1 [87.0–100.9] | 151 [137–169] | 99.6 [98.3–104.6] | 98.3 [95.6–109.3] | 93.7 [87.8–107.2] | 153 [132–163] | 1.00× |
| weather_sept_85 | 3361 [3294–3374] | 2383 [2296–2422] | 2179 [2117–2213] | 4218 [4196–4245] | 8151 [8091–8191] | 2349 [2260–2364] | 2140 [2105–2221] | 4301 [4252–4319] | 8053 [7997–8116] | 1.57× |
| weather_sept_85_srt | 922 [916–1030] | 938 [918–1002] | 920 [907–994] | 2166 [2129–2265] | 2095 [2027–2179] | 921 [908–1003] | 909 [888–999] | 2183 [2124–2250] | 2053 [1997–2125] | 1.01× |
| wikileaks-noquotes | 268 [266–323] | 252 [248–263] | 257 [253–318] | 343 [339–423] | 595 [567–651] | 248 [244–277] | 263 [256–281] | 348 [342–420] | 592 [571–655] | 1.08× |
| wikileaks-noquotes_srt | 105 [98–119] | 120 [109–141] | 124 [117–139] | 135 [119–146] | 287 [278–326] | 118 [109–133] | 119 [114–135] | 135 [116–150] | 283 [275–325] | 1.00× |

#### 2. Writing an existing bitmap (output GB/s)

| Implementation | bitset-heavy (dense1) | array-heavy (sparse) | run-heavy (runs) | real data (12 sets) |
|---|---|---|---|---|
| roarproof | 12.8 [11.2–13.8] | 8.02 [5.99–8.31] | 6.24 [6.07–6.59] | 6.97 [4.96–7.30] |
| croaring-avx2 | 15.7 [13.4–15.8] | 8.33 [2.89–8.43] | 11.3 [9.8–11.8] | 7.64 [6.51–7.84] |
| croaring-default | 15.8 [14.4–15.8] | 8.20 [2.91–8.32] | 11.7 [9.5–11.9] | 7.57 [5.72–7.75] |
| roaring-rs | 14.5 [13.2–14.8] | 9.11 [7.15–9.31] | 2.46 [2.41–2.49] | 6.13 [5.17–6.24] |
| go | 3.37 [3.14–3.52] | 2.17 [2.06–2.18] | 1.36 [1.26–1.39] | 2.55 [1.97–2.66] |
| croaring-avx2-v3 | 15.8 [15.7–15.8] | 8.36 [2.89–8.49] | 12.3 [10.0–12.5] | 7.83 [6.23–8.03] |
| croaring-default-v3 | 15.7 [15.7–15.8] | 8.33 [2.91–8.47] | 11.9 [9.6–12.3] | 7.61 [6.29–7.77] |
| roaring-rs-v3 | 14.8 [13.2–14.9] | 9.01 [6.99–9.18] | 2.76 [2.66–2.77] | 6.19 [5.46–6.30] |
| go-v3 | 3.39 [3.03–3.51] | 2.20 [2.07–2.21] | 1.33 [1.21–1.39] | 2.53 [1.98–2.66] |
| memcpy | 17.0 [16.7–17.0] | 16.4 [11.1–16.8] | 51.1 [51.0–51.3] | 14.2 [10.7–14.3] |
| roarproof ÷ fastest library | 1.24× slower | 1.14× slower | 1.98× slower | 1.12× slower |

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
| roarproof | 5.72 [5.70–5.74] | 5.61 [5.52–5.73] | 8.51 [8.50–8.56] | 7.76 [7.72–7.79] |
| roarproof-encode_sorted | 0.759 [0.747–0.769] | 0.852 [0.847–1.326] | 0.816 [0.802–0.870] | 0.591 [0.566–0.694] |
| roarproof-encode_sorted_checked | 1.02 [1.02–1.03] | 1.15 [1.10–1.21] | 1.41 [1.33–1.46] | 0.867 [0.836–0.941] |
| c-encoder | 0.847 [0.845–0.854] | 0.854 [0.835–1.814] | 1.01 [1.00–1.03] | 0.607 [0.590–0.672] |
| croaring-avx2 | 3.89 [3.77–3.94] | 5.55 [5.46–5.78] | 3.83 [3.80–3.84] | 4.10 [4.06–4.13] |
| croaring-default | 3.87 [3.76–3.91] | 5.56 [5.51–5.67] | 3.82 [3.79–3.84] | 4.14 [4.09–4.17] |
| roaring-rs | 3.06 [3.03–3.10] | 5.38 [5.31–5.41] | 3.14 [3.13–3.22] | 3.59 [3.53–3.69] |
| go | 3.28 [3.24–3.39] | 6.05 [5.94–6.34] | 3.31 [3.29–3.35] | 3.77 [3.72–3.85] |
| croaring-avx2-v3 | 2.99 [2.95–3.01] | 5.55 [5.41–5.91] | 3.08 [3.06–3.10] | 3.45 [3.42–3.48] |
| croaring-default-v3 | 3.00 [2.95–3.03] | 5.43 [5.38–5.61] | 3.07 [3.05–3.09] | 3.46 [3.44–3.48] |
| roaring-rs-v3 | 3.16 [3.14–3.20] | 5.16 [5.10–5.35] | 3.24 [3.23–3.25] | 3.52 [3.49–3.55] |
| go-v3 | 3.29 [3.20–3.35] | 6.11 [5.95–6.25] | 3.24 [3.22–3.28] | 3.74 [3.69–3.81] |
| roarproof ÷ fastest library | 1.92× slower | 1.09× slower | 2.77× slower | 2.25× slower |
| roarproof-encode_sorted ÷ fastest library | 3.93× faster | 6.05× faster | 3.77× faster | 5.84× faster |
| roarproof-encode_sorted_checked ÷ fastest library | 2.92× faster | 4.48× faster | 2.18× faster | 3.98× faster |
| c-encoder ÷ fastest library | 3.52× faster | 6.04× faster | 3.04× faster | 5.69× faster |
| roarproof-encode_sorted ÷ c-encoder | 0.90× | 1.00× | 0.81× | 0.97× |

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
