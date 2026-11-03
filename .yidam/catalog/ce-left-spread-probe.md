---
name: city-engine left-spread-probe probe
description: How each of micro's left-turners' times on the link to their left turn spread, by whether the pocket's line was green when it came on.
type: report
location:
  - kind: file
    value: crates/game/examples/left-spread-probe.rs
---

# city-engine left-spread-probe probe

`crates/game/examples/left-spread-probe.rs`, in its own words: "How each of micro's left-turners' times on the link to their left turn spread, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers, as the level has it. Left turns, left-turners and their sends are the left-trials probe's. Each left-turner is timed from the step it is first seen on the link bound for the left turn to the step it crosses on to the link it goes to, and sorted by whether the line of the link's pocket was green when it was first seen. It prints, for each seed and over all of them, by the kind of link and by that, the sends timed, their mean time, the 10th, 50th, 90th and 99th percentiles, and the shares over 45 s and over 90 s, the cycle. A probe; output is evidence about the engine, never about cities."

At 7a2b49b, over 60 minutes and route seeds 1 to 8. Over all the seeds pooled, as the probe prints them:

```
  all seeds:
    from a gate:
      came on with the line green: 4558 sends, mean 43.78 s; 10th 11.2, 50th 31.1, 90th 83.2, 99th 165.0; over 45 s 0.455, over 90 s 0.044
      came on with it not green: 6014 sends, mean 36.80 s; 10th 13.4, 50th 33.2, 90th 52.2, 99th 143.2; over 45 s 0.238, over 90 s 0.045
    between signals:
      came on with the line green: 6581 sends, mean 54.01 s; 10th 10.5, 50th 61.0, 90th 78.1, 99th 259.0; over 45 s 0.557, over 90 s 0.058
      came on with it not green: 11751 sends, mean 38.18 s; 10th 12.2, 50th 30.5, 90th 51.7, 99th 195.5; over 45 s 0.279, over 90 s 0.075
```

As the level has it, over all eight seeds, micro's left-turners timed on a link from a gate that came on with the pocket's line green, 4558 of them, spend a mean of 43.78 s there, with a 10th percentile of 11.2 s, a median of 31.1 s, a 90th of 83.2 s and a 99th of 165.0 s, 0.455 of them over 45 s and 0.044 over 90 s; the 6014 that came on with it not green spend 36.80 s, with 13.4, 33.2, 52.2 and 143.2 s, 0.238 over 45 s and 0.045 over 90 s. Between signals the 6581 that came on with it green spend 54.01 s, with 10.5, 61.0, 78.1 and 259.0 s, 0.557 over 45 s and 0.058 over 90 s; the 11751 that came on with it not green 38.18 s, with 12.2, 30.5, 51.7 and 195.5 s, 0.279 over 45 s and 0.075 over 90 s. Seed by seed, the median of those that came on with it green between signals runs 55.4 to 66.0 s and of those with it not green 28.5 to 31.6 s; the share over 90 s runs 0.025 to 0.073 from a gate and 0.041 to 0.102 between signals. The mean over all those timed is 39.81 s from a gate and 43.86 s between signals, against 40.46 and 45.70 s by Little's law, which also counts those still on the link at the end.
