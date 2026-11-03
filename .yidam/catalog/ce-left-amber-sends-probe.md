---
name: city-engine left-amber-sends probe
description: What each tier's left turn sends in the permissive part with both crossings free split by its own line green or amber, by route seed, from the city-engine left-amber-sends probe
type: report
location:
  - kind: file
    value: crates/game/examples/left-amber-sends-probe.rs
---

# city-engine left-amber-sends probe

`crates/game/examples/left-amber-sends-probe.rs`, in its own words: "What each tier's left turn sends in the amber of its own line, permissive with both crossings free, against the green before it, on a link from a gate to a signal or between signals, over route seeds, in the starter city from empty at the busiest hour over `minutes` of game time (default 60): for each of `seeds` lens route seeds from 1 (default 6), the lens with walkers and meso alone held for the crossings it has in use, stepped as the link probe steps them. Left turns, their states and each tier's sends in them are the left-part-sends probe's, with permissive and both crossings free split by whether the left turn's own line is green or amber. It prints, for each seed and on the mean over them, by the kind of link, the left turns watched and, for each tier, the seconds a left turn spends in each state over the run, the sends a left turn in each, and the sends a minute of each. A probe; output is evidence about the engine, never about cities."

At 8676d6f, over 60 minutes and route seeds 1 to 8. The means over the seeds, as the probe prints them:

```
  mean:
    from a gate: 12 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 79.83, sends a minute 8.55
        permissive, crossing in use: seconds a left turn 562, sends a left turn 0.32, sends a minute 0.03
        permissive, crossings free, green: seconds a left turn 448, sends a left turn 25.49, sends a minute 3.42
        permissive, crossings free, amber: seconds a left turn 190, sends a left turn 4.48, sends a minute 1.41
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 74.61, sends a minute 7.99
        permissive, crossing in use: seconds a left turn 579, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 432, sends a left turn 26.34, sends a minute 3.66
        permissive, crossings free, amber: seconds a left turn 189, sends a left turn 9.27, sends a minute 2.94
    between signals: 24 left turns
      micro:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 75.97, sends a minute 8.14
        permissive, crossing in use: seconds a left turn 546, sends a left turn 0.11, sends a minute 0.01
        permissive, crossings free, green: seconds a left turn 461, sends a left turn 17.35, sends a minute 2.26
        permissive, crossings free, amber: seconds a left turn 193, sends a left turn 2.05, sends a minute 0.64
      meso:
        red: seconds a left turn 1840, sends a left turn 0.00, sends a minute 0.00
        arrow: seconds a left turn 560, sends a left turn 71.76, sends a minute 7.69
        permissive, crossing in use: seconds a left turn 561, sends a left turn 0.00, sends a minute 0.00
        permissive, crossings free, green: seconds a left turn 447, sends a left turn 22.91, sends a minute 3.08
        permissive, crossings free, amber: seconds a left turn 192, sends a left turn 6.19, sends a minute 1.93
```

Permissive with both crossings free, with its own line green, micro's left turn sends 25.49 left-turners a left turn over the hour from a gate and 17.35 between signals, 3.42 and 2.26 a minute. Meso's sends 26.34 and 22.91, 3.66 and 3.08 a minute. With its own line amber, micro's sends 4.48 and 2.05, 1.41 and 0.64 a minute, 1.29 to 1.68 and 0.58 to 0.69 seed by seed. Meso's sends 9.27 and 6.19, 2.94 and 1.93 a minute, the same on every seed. Each left turn spends some 190 s of the hour in that amber on either tier.

Of micro's 5.64 fewer left-turners than meso's in that part from a gate, 4.79 fall in the amber. Between signals, 4.14 of its 9.70 fewer do.
