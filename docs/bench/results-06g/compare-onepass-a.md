| workload | input | op | before | after | after ÷ before | after ÷ fastest library |
|---|---|---|---|---|---|---|
| write | sparse | serialize | 3.339e+06 | 2.397e+06 | 0.718 | — |
| write | dense1 | serialize | 1.444e+05 | 1.433e+05 | 0.992 | — |
| write | runs | serialize | 4.435e+04 | 4.491e+04 | 1.013 | — |
| write | census-income | serialize | 1.859e+05 | 1.803e+05 | 0.970 | — |
| write | census-income_srt | serialize | 5.326e+04 | 5.359e+04 | 1.006 | — |
| write | census1881 | serialize | 1.838e+05 | 1.837e+05 | 1.000 | — |
| write | census1881_srt | serialize | 4.736e+04 | 4.878e+04 | 1.030 | — |
| write | dimension_003 | serialize | 4.495e+05 | 4.17e+05 | 0.928 | — |
| write | dimension_008 | serialize | 1.669e+05 | 1.551e+05 | 0.930 | — |
| write | dimension_033 | serialize | 4.213e+04 | 3.812e+04 | 0.905 | — |
| write | uscensus2000 | serialize | 2.186e+04 | 1.973e+04 | 0.903 | — |
| write | weather_sept_85 | serialize | 7.337e+05 | 7.461e+05 | 1.017 | — |
| write | weather_sept_85_srt | serialize | 9.924e+04 | 9.856e+04 | 0.993 | — |
| write | wikileaks-noquotes | serialize | 6.02e+04 | 5.686e+04 | 0.944 | — |
| write | wikileaks-noquotes_srt | serialize | 3.165e+04 | 3.737e+04 | 1.181 | — |

write: after ÷ before geomean 0.964 over 15 rows

All: after ÷ before geomean 0.964 over 15 rows
