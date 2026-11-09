---
name: city-engine closure sweep probe
description: An example that closes each of the starter city's two-way streets to vehicles in turn, with the streets beside homes unsigned and signed 30 km/h, and gives the vehicle-km beside homes and the average dwelling's level for each, or why the closure is refused.
type: report
location:
  - kind: file
    value: crates/game/examples/closure-sweep-probe.rs
---

Run with `cargo run --release -p game --example closure-sweep-probe`, read at commit
b96be086, the game at adfdabf7. A weekday stands for every day and the city is as founded. A
street is a link and the link back along it; a closure that is refused gives its reason, and a
refused closure is not tried signed. Its output:

    limit 30 km/h on 44 links beside homes; 40 streets
    every street open: vehicle-km beside homes 15153, average dwelling's Lden 66.86 dB; signed 14927, 64.04 dB
    links    kerbs of                beside homes  vehicles a day open  unsigned: vehicle-km beside homes  Lden    signed: vehicle-km beside homes  Lden
    0,9                                        no                 4904    refused: links 0 and 9 are a gate's, and a gate is never closed
    1,8      1,1 south                        yes                 5755    refused: the trips from link 5 could no longer reach link 41
    2,7      2,1 south                        yes                 6421                             15824  67.46                             15643  64.78
    3,6      3,1 south                        yes                 5696    refused: the trips from link 78 could no longer reach link 9
    4,5                                        no                 4681    refused: links 5 and 4 are a gate's, and a gate is never closed
    10,19                                      no                 4899    refused: links 10 and 19 are a gate's, and a gate is never closed
    11,18    1,1 north / 1,2 south            yes                 5234                             15327  67.40                             15127  64.69
    12,17    2,1 north / 2,2 south            yes                 5783                             15384  67.27                             15254  64.51
    13,16    3,1 north / 3,2 south            yes                 5089                             15349  67.32                             15104  64.46
    14,15                                      no                 4674    refused: links 15 and 14 are a gate's, and a gate is never closed
    20,29                                      no                 4902    refused: links 20 and 29 are a gate's, and a gate is never closed
    21,28    1,2 north / 1,3 south            yes                 5277                             15350  67.35                             15138  64.66
    22,27    2,2 north / 2,3 south            yes                 6062                             15388  67.27                             15262  64.47
    23,26    3,2 north / 3,3 south            yes                 5231                             15363  67.21                             15121  64.36
    24,25                                      no                 4679    refused: links 25 and 24 are a gate's, and a gate is never closed
    30,39                                      no                 4916    refused: links 30 and 39 are a gate's, and a gate is never closed
    31,38    1,3 north                        yes                 6143    refused: the trips from link 43 could no longer reach link 9
    32,37    2,3 north                        yes                 6925                             16008  67.33                             15809  64.52
    33,36    3,3 north                        yes                 6021    refused: the trips from link 0 could no longer reach link 76
    34,35                                      no                 4697    refused: links 35 and 34 are a gate's, and a gate is never closed
    40,49                                      no                 4308    refused: links 40 and 49 are a gate's, and a gate is never closed
    41,48    1,1 west                         yes                 5760    refused: the trips from link 8 could no longer reach link 4
    42,47    1,2 west                         yes                 6607                             15751  67.49                             15626  64.68
    43,46    1,3 west                         yes                 5980    refused: the trips from link 0 could no longer reach link 31
    44,45                                      no                 5016    refused: links 45 and 44 are a gate's, and a gate is never closed
    50,59                                      no                 4297    refused: links 50 and 59 are a gate's, and a gate is never closed
    51,58    2,1 west / 1,1 east              yes                 5016                             15335  67.20                             15136  64.39
    52,57    2,2 west / 1,2 east              yes                 5834                             15080  67.27                             14963  64.41
    53,56    2,3 west / 1,3 east              yes                 5453                             15350  67.24                             15157  64.43
    54,55                                      no                 5012    refused: links 55 and 54 are a gate's, and a gate is never closed
    60,69                                      no                 4296    refused: links 60 and 69 are a gate's, and a gate is never closed
    61,68    3,1 west / 2,1 east              yes                 4985                             15381  67.22                             15148  64.37
    62,67    3,2 west / 2,2 east               no                 5795                             15836  67.09                             15702  64.27
    63,66    3,3 west / 2,3 east              yes                 5451                             15423  67.22                             15193  64.38
    64,65                                      no                 5012    refused: links 65 and 64 are a gate's, and a gate is never closed
    70,79                                      no                 4303    refused: links 70 and 79 are a gate's, and a gate is never closed
    71,78    3,1 east                         yes                 5627    refused: the trips from link 0 could no longer reach link 6
    72,77    3,2 east                          no                 6518                             16149  67.28                             15917  64.42
    73,76    3,3 east                         yes                 5923    refused: the trips from link 33 could no longer reach link 9
    74,75                                      no                 5015    refused: links 75 and 74 are a gate's, and a gate is never closed

Of the 40 streets, 16 are a gate's and their closure is refused, and 8 more, the outer kerbs
of the corner blocks 1,1, 3,1, 1,3 and 3,3, are refused because a trip could no longer reach
its end. Each of the other 16 closed alone raises the average dwelling's Lden, from 66.86 dB to
between 67.09 and 67.49 dB with no limit, and from 64.04 dB to between 64.27 and 64.78 dB with
the homes' streets signed. The least rise in both is closing links 62 and 67, the street
between the office blocks 2,2 and 3,2. Only closing links 52 and 57, between blocks 1,2 and
2,2, lowers the vehicle-km beside homes, from 15153 to 15080 with no limit, and the level still
rises to 67.27 dB; signed, they rise from 14927 to 14963. Every other closure raises them.
