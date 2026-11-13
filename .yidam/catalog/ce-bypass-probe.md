---
name: city-engine bypass probe
description: An example that builds a street round the starter city's grid, alone and with each closable street closed, with the streets beside homes unsigned and signed 30 km/h, and gives the vehicles a day on it, the vehicle-km beside homes and those between gates, the average dwelling's level, the seconds straight on at no flow into a signalled junction and along it, and what it costs.
type: report
location:
  - kind: file
    value: crates/game/examples/bypass-probe.rs
---

Run with `cargo run --release -p game --example bypass-probe`, read at commit cdc25adb, the
game at b4ededbb. The ring is every segment StarterCity::buildable gives, built with
Game::build: in the rows for the ring being built it holds its works, and in the rest it opens
at once, its junctions giving way as they do by default in the band. A weekday stands for every
day and the city is as founded. The links' vehicles are the equilibrium's, and how they divide
among trips is one division of many it allows. A street is a link and the link back along it;
a closure that is refused gives its reason, and a refused closure is not tried signed. Its
output:

    limit 30 km/h on 44 links beside homes; the ring is 20 segments, the office street links [67, 62]
    city                     homes' streets  vehicles a day on the ring  vehicle-km beside homes  between gates  average dwelling's Lden  loudest home
    as founded                     unsigned                           0                    15153          11135                    66.86         67.31
    as founded                       signed                           0                    14927          10941                    64.04         64.54
    ring being built               unsigned                           0                    15153          11135                    66.91         67.34
    ring being built                 signed                           0                    14936          10949                    64.10         64.59
    ring open                      unsigned                      104713                     1883              0                    59.20         59.43
    ring open                        signed                      105169                     1866              0                    56.48         56.78
    ring, office street shut       unsigned                      106165                     1971              0                    59.28         59.77
    ring, office street shut         signed                      106631                     1955              0                    56.62         57.12
    with the ring open, each street closed in turn
    links    unsigned: vehicle-km beside homes  between gates  Lden    signed: vehicle-km beside homes  between gates  Lden
    0,9        refused: links 0 and 9 are a gate's, and a gate is never closed
    1,8                                  1895              0  59.33                              1878              0  56.61
    2,7                                  1902              0  59.35                              1883              0  56.64
    3,6                                  1892              0  59.30                              1874              0  56.59
    4,5        refused: links 5 and 4 are a gate's, and a gate is never closed
    10,19      refused: links 10 and 19 are a gate's, and a gate is never closed
    11,18                                1892              0  59.71                              1874              0  56.99
    12,17                                1808              0  59.37                              1800              0  56.57
    13,16                                1871              0  59.62                              1856              0  56.86
    14,15      refused: links 15 and 14 are a gate's, and a gate is never closed
    20,29      refused: links 20 and 29 are a gate's, and a gate is never closed
    21,28                                1895              0  59.69                              1879              0  56.96
    22,27                                1797              0  59.30                              1779              0  56.50
    23,26                                1871              0  59.63                              1850              0  56.89
    24,25      refused: links 25 and 24 are a gate's, and a gate is never closed
    30,39      refused: links 30 and 39 are a gate's, and a gate is never closed
    31,38                                1895              0  59.35                              1877              0  56.63
    32,37                                1914              0  59.37                              1894              0  56.67
    33,36                                1890              0  59.31                              1874              0  56.60
    34,35      refused: links 35 and 34 are a gate's, and a gate is never closed
    40,49      refused: links 40 and 49 are a gate's, and a gate is never closed
    41,48                                1895              0  59.33                              1877              0  56.61
    42,47                                1902              0  59.41                              1884              0  56.67
    43,46                                1894              0  59.35                              1877              0  56.63
    44,45      refused: links 45 and 44 are a gate's, and a gate is never closed
    50,59      refused: links 50 and 59 are a gate's, and a gate is never closed
    51,58                                1893              0  59.71                              1878              0  56.93
    52,57                                1795              0  59.29                              1784              0  56.63
    53,56                                1893              0  59.67                              1874              0  56.92
    54,55      refused: links 55 and 54 are a gate's, and a gate is never closed
    60,69      refused: links 60 and 69 are a gate's, and a gate is never closed
    61,68                                1897              0  59.68                              1878              0  56.92
    62,67                                1971              0  59.28                              1955              0  56.62
    63,66                                1897              0  59.63                              1882              0  56.90
    64,65      refused: links 65 and 64 are a gate's, and a gate is never closed
    70,79      refused: links 70 and 79 are a gate's, and a gate is never closed
    71,78                                1892              0  59.30                              1875              0  56.59
    72,77                                1925              0  59.26                              1907              0  56.54
    73,76                                1892              0  59.31                              1875              0  56.60
    74,75      refused: links 75 and 74 are a gate's, and a gate is never closed
    straight on at no flow: 25.6 s on average along a link into a signalled junction (96 arcs), 5.7 s along the ring (50 arcs)
    the ring lays 8960 lane-metres of through lane, costing 4916090 dollars of 2002 at the price of Reconstruct

Run at ffeec9a4 its last line read:

    the ring lays 8960 lane-metres of through lane, costing 11928789 dollars of 2021 at the price of new construction

and every other line was as before.

Run at 4ca6ced0 against main 52620e39, three of the closure rows moved by one vehicle a day in some
1800 and one by a hundredth of a decibel; every other line was as before. The ring gives way at
every junction and gains no crossing, only kerbs, so this is the walkers spreading over a larger
walkway and the founded crossings' flows shifting with them [inference].
