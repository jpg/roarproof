| Case | roarproof-deserialize | roarproof-View::new | croaring-safe+validate | croaring-frozen+validate | roaring-rs-deserialize_from | goaring-UnmarshalBinary | goaring-Open | go-ReadFrom+Validate | go-FromBuffer+Validate |
|---|---|---|---|---|---|---|---|---|---|
| ok-array {1,5,9} | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 |
| ok-run [0,10) | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 |
| ok-bitset 4500 values | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 | yes: 4500 values, 0..13497 |
| truncated: last byte cut | no | no | no | no | no | no | no | no | no |
| truncated: header only (6 bytes) | no | no | no | no | no | no | no | no | no |
| truncated: empty file | no | no | no | no | no | no | no | no | no |
| truncated: bitset cut by 8 bytes | no | no | no | no | no | no | no | no | no |
| truncated: run cut in a pair | no | no | no | no | no | no | no | no | no |
| count: container count 2, one container | no | no | no | no | no | no | no | no | no |
| count: array card 2, 3 values follow | no | no | yes: 2 values, 1..5 | yes: 2 values, 1..5 | yes: 2 values, 1..5 | no | no | yes: 2 values, 1..5 | yes: 2 values, 1..5 |
| count: array card 4, 3 values follow | no | no | no | no | no | no | no | no | no |
| count: bitset card 5000, 4500 bits set | no | no | no | no | no | no | no | no | no |
| count: run card 5, runs hold 10 | no | no | yes: 10 values, 0..9 | yes: 10 values, 0..9 | yes: 10 values, 0..9 | no | no | yes: 10 values, 0..9 | yes: 10 values, 0..9 |
| count: zero runs, card 1 | no | no | no | no | no | no | no | no | no |
| unsorted: array {9,5,1} | no | no | no | no | no | no | no | no | no |
| repeated: array {1,5,5} | no | no | no | no | no | no | no | no | no |
| unsorted: keys 2, 1 | no | no | no | no | no | no | no | no | no |
| repeated: keys 1, 1 | no | no | no | no | no | no | no | no | no |
| unsorted: runs [100,101) then [10,11) | no | no | no | no | no | no | no | no | no |
| overlap: runs [0,10) and [5,7) | no | no | no | no | no | no | no | no | no |
| adjacent: runs [0,5) and [5,10) | no | no | no | no | no | no | no | no | no |
| past 65535: run [65530,65541) | no | no | no | no | no | no | no | no | no |
| trailing: 1 byte | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 |
| trailing: 4 zero bytes | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 |
| trailing: a second bitmap | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 | yes: 3 values, 1..9 | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 |
| offset: 20 instead of 16 | no | no | yes: 3 values, 1..9 | no | yes: 3 values, 1..9 | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 |
| offset: 0 | no | no | yes: 3 values, 1..9 | no | yes: 3 values, 1..9 | no | no | yes: 3 values, 1..9 | yes: 3 values, 1..9 |
| cookie: 12345 | no | no | no | no | no | no | no | no | no |
