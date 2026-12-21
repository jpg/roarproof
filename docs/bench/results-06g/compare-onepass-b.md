| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| write | sparse | serialize | 3.664e+06 | 2.708e+06 | 0.739 | — |
| write | dense1 | serialize | 1.43e+05 | 1.481e+05 | 1.036 | — |
| write | runs | serialize | 4.209e+04 | 4.867e+04 | 1.156 | — |
| write | census-income | serialize | 1.934e+05 | 1.887e+05 | 0.976 | — |
| write | census-income_srt | serialize | 5.286e+04 | 5.983e+04 | 1.132 | — |
| write | census1881 | serialize | 1.869e+05 | 1.884e+05 | 1.008 | — |
| write | census1881_srt | serialize | 4.67e+04 | 4.741e+04 | 1.015 | — |
| write | dimension_003 | serialize | 4.527e+05 | 4.26e+05 | 0.941 | — |
| write | dimension_008 | serialize | 1.648e+05 | 1.766e+05 | 1.071 | — |
| write | dimension_033 | serialize | 4.244e+04 | 3.672e+04 | 0.865 | — |
| write | uscensus2000 | serialize | 2.246e+04 | 1.995e+04 | 0.888 | — |
| write | weather_sept_85 | serialize | 7.397e+05 | 7.659e+05 | 1.035 | — |
| write | weather_sept_85_srt | serialize | 9.731e+04 | 9.797e+04 | 1.007 | — |
| write | wikileaks-noquotes | serialize | 5.98e+04 | 6.194e+04 | 1.036 | — |
| write | wikileaks-noquotes_srt | serialize | 3.352e+04 | 3.708e+04 | 1.106 | — |

write: after ÷ before geomean 0.995 over 15 rows

All: after ÷ before geomean 0.995 over 15 rows
