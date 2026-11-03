---
name: city-engine left-stand probe
description: An example that splits each tier's left-turners' standing time on the link to their left turn in the starter city by distance back from the line, in meso's 20 m cells and for micro also within 8 m of the line, per left send, over lens route seeds.
type: report
location:
  - kind: file
    value: crates/game/examples/left-stand-probe.rs
---

# city-engine left-stand probe

`crates/game/examples/left-stand-probe.rs`, in its own words: "Where on the link to their left turn each tier's left-turners stand, by distance back from the line, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Left turns and left-turners are the left-time probe's: micro's the vehicles on the link bound for the link the left turn goes to, standing below 0.1 m/s, at the distance from the front of each to the end of its lane; meso's the left movement's vehicles in the cells back from the line while each is past the critical density. Each is summed over each step times the step into bands of distance by meso's cells on the link, the first cell back from the line, the second, the third, and the rest, and divided by the tier's sends. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched, the cell length on the mean, and, for each tier, its sends and the seconds each send spent standing in each band and in all; and for micro, the seconds a send spent standing within 8 m of the line, about where the first vehicle stands. A probe; output is evidence about the engine, never about cities."

At f375ca3, over 60 minutes and route seeds 1 to 8. The walkers and meso take no route seed, so meso's figures are the same on every seed. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns, cells 20.0 m
      micro: sent 1321.5; seconds a send standing in the first cell 17.59, second 1.65, third 0.82, the rest 0.49, all 20.56
        within 8 m of the line 10.77
      meso: sent 1322.6; seconds a send standing in the first cell 11.26, second 0.10, third 0.01, the rest 0.00, all 11.37
    between signals: 24 left turns, cells 20.0 m
      micro: sent 2291.5; seconds a send standing in the first cell 20.38, second 3.28, third 2.02, the rest 1.37, all 27.05
        within 8 m of the line 11.28
      meso: sent 2420.7; seconds a send standing in the first cell 10.92, second 0.84, third 0.51, the rest 0.76, all 13.04
```

The cells on the watched links are 20 m on the mean. From a gate micro's left-turners stand 17.59 s a send in the first cell back from the line against meso's 11.26, and 2.96 s beyond it against 0.11; between signals 20.38 s against 10.92 in the first cell, and 6.67 s beyond it against 2.11. Micro's stand 10.77 s a send within 8 m of the line from a gate and 11.28 s between signals; over the seeds 10.14 to 11.27 s from a gate and 10.95 to 11.68 s between signals.
