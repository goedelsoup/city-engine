---
name: city-engine midblock crossing probe
description: An example that gives every block of the starter city a crossing with no signal and prints a walker's wait for the HCM critical gap in the block's routed flow, beside the wait for WALK at a signal, over the day.
type: report
location:
  - kind: file
    value: crates/game/examples/midblock-crossing-probe.rs
---

Run with `cargo run --release -p game --example midblock-crossing-probe`, read at commit 1d29459.
It gives each block a crossing across the street's whole width, its critical gap the HCM's
tc = L/Sp + ts with traffic-design's start-up time and the game's 1.07 m/s clearance speed,
and the wait Adams' delay for that gap in the block's two-way flow as the assignment routes it
under the level's plan. It prints each block at the busiest hour beside the mean wait for WALK
at a signalled crossing, (C − walk)²/2C for a walker arriving at random, then for each hour the
blocks quicker than the signal and the spread of waits. As probes beside the defaults it gives
each block's wait at the 4 ft/s NCHRP 562 used and with a refuge halving the crossing, each half
waited out in half the block's flow. The wait form and the speed are gameplay defaults, the
start-up time traffic-design's. Nothing is fitted and nothing in the loop crosses so. It
printed:

    nchrp-562: tc = L/Sp + 3 s; a crossing of 18.0 m at 1.07 m/s needs a gap of 19.8 s; at a signal a walker waits 38.3 s for a 7 s WALK in a 90 s cycle
    17:00, each block: veh/h both ways, wait s (default | at 4 ft/s | with a refuge)
      links  0 and  7     656       177.8 |     116.3 |    17.3
      links  1 and  6     670       189.8 |     123.4 |    17.8
      links  2 and  5     671       190.3 |     123.7 |    17.9
      links  3 and  4     701       218.9 |     140.4 |    19.0
      links  8 and 15     656       177.8 |     116.3 |    17.3
      links  9 and 14     768       297.0 |     184.8 |    21.8
      links 10 and 13     739       260.6 |     164.3 |    20.6
      links 11 and 12     701       218.9 |     140.4 |    19.0
      links 16 and 23     656       177.8 |     116.3 |    17.3
      links 17 and 22     598       136.5 |      91.5 |    15.2
      links 18 and 21     652       175.0 |     114.7 |    17.2
      links 19 and 20     701       218.9 |     140.4 |    19.0
      links 24 and 31     640       165.7 |     109.1 |    16.7
      links 25 and 30     626       155.2 |     102.8 |    16.2
      links 26 and 29     627       155.5 |     103.0 |    16.2
      links 27 and 28     569       119.2 |      80.9 |    14.2
      links 32 and 39     640       165.7 |     109.1 |    16.7
      links 33 and 38     759       284.7 |     177.9 |    21.4
      links 34 and 37     660       180.9 |     118.2 |    17.4
      links 35 and 36     569       119.2 |      80.9 |    14.2
      links 40 and 47     640       165.7 |     109.1 |    16.7
      links 41 and 46     671       190.7 |     123.9 |    17.9
      links 42 and 45     725       243.9 |     154.8 |    20.0
      links 43 and 44     569       119.2 |      80.9 |    14.2
    hour  blocks quicker than the signal (of 24)   wait s: least  median  most
     0:00   24                                         0.4      1.7      4.1
     1:00   24                                         0.4      0.9      2.0
     2:00   24                                         0.0      0.9      1.7
     3:00   24                                         0.4      0.9      1.7
     4:00   24                                         0.8      2.4      4.0
     5:00   24                                         3.2      5.9      9.0
     6:00   24                                        11.6     30.5     36.0
     7:00    0                                        63.0     86.2    142.9
     8:00    0                                        63.8    102.6    578.7
     9:00   11                                        25.4     39.9     62.2
    10:00   11                                        18.9     44.7     61.6
    11:00   11                                        23.7     51.5     65.0
    12:00   10                                        33.7     55.7     82.4
    13:00   10                                        30.8     50.3     88.1
    14:00    5                                        25.9     69.2     93.2
    15:00    0                                        38.9    107.9    594.8
    16:00    0                                        83.7    128.8    222.4
    17:00    0                                       119.2    177.8    297.0
    18:00    0                                        53.9    140.7    178.0
    19:00    5                                        28.7     73.9     93.3
    20:00    8                                        13.9     44.5     61.9
    21:00   24                                         7.6     26.1     34.8
    22:00   24                                         4.7     13.8     23.3
    23:00   24                                         1.7      4.8     10.9

The 18 m street needs a gap of 19.8 s. From 21:00 to 06:00 every block is quicker to cross
than waiting for WALK, and from 15:00 to 18:00 and at 07:00 and 08:00 none is; at 17:00 the
waits are 119 to 297 s against 38.3 s at a signal. A refuge cuts the busiest hour's waits to
14 to 22 s, below the signal's on every block, and the faster walk to about two thirds.

At f9b44eba the probe walks the set midblock-crossing-gap-set names, elderly-over-20-percent at
1 m/s, and sets the other set's 1.2 m/s beside it in place of 4 ft/s. The 18 m street needs a gap
of 21.0 s, where main at 40be2fd3 gave 19.8 s at 1.07 m/s. At 17:00 the waits run 71.6 to 292.7 s,
median 134.1, where main's ran 59.6 to 227.8, median 108.7; at 1.2 m/s they run 44.4 to 153.4, and
a refuge gives 10.9 to 21.9. At 07:00 and 08:00 no block is quicker to cross than waiting 38.3 s
for WALK, where main had 4, and at 20:00 28 of 40 are, where main had 35.
